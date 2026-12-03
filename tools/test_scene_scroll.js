// Real Chromium wheel input against the shipped gallery markup and styles.
// The native bridge and application scripts are omitted; no hardware is accessed.
const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const path = require('node:path');
const { createServer } = require('node:http');
const { spawn } = require('node:child_process');

async function main() {
  const root = path.resolve(__dirname, '..', 'dist');
  const candidates = [process.env.LUNIVRA_TEST_BROWSER,
    path.join(process.env['PROGRAMFILES(X86)'] || '', 'Microsoft/Edge/Application/msedge.exe'),
    path.join(process.env.PROGRAMFILES || '', 'Microsoft/Edge/Application/msedge.exe')];
  let browserPath;
  for (const file of candidates.filter(Boolean)) {
    try { await fs.access(file); browserPath = file; break; } catch {}
  }
  assert(browserPath, 'Microsoft Edge is required for the gallery wheel regression.');
  const work = path.resolve(__dirname, '..', 'tmp', `scene-scroll-test-${Date.now()}`);
  await fs.mkdir(work, { recursive: true });
  const html = (await fs.readFile(path.join(root, 'index.html'), 'utf8'))
    .replace(/<script\b[^>]*>[\s\S]*?<\/script>/gi, '');
  const server = createServer(async (req, res) => {
    try {
      const route = decodeURIComponent(new URL(req.url, 'http://localhost').pathname);
      if (route === '/') { res.setHeader('content-type', 'text/html'); res.end(html); return; }
      const file = path.resolve(root, '.' + route);
      assert(file.startsWith(root + path.sep));
      const mime = { '.css': 'text/css', '.js': 'text/javascript', '.woff2': 'font/woff2', '.webp': 'image/webp' };
      res.setHeader('content-type', mime[path.extname(file)] || 'application/octet-stream');
      res.end(await fs.readFile(file));
    } catch { res.writeHead(404); res.end(); }
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  const browser = spawn(browserPath, ['--headless=new', '--no-first-run', '--remote-debugging-port=0',
    '--user-data-dir=' + work, 'about:blank'], { windowsHide: true, stdio: 'ignore' });
  const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
  let ws;
  try {
    let port;
    for (let i = 0; i < 100; i++) {
      try { port = Number((await fs.readFile(path.join(work, 'DevToolsActivePort'), 'utf8')).split('\n')[0]); } catch {}
      if (port) break;
      await sleep(100);
    }
    assert(port, 'Headless browser did not start.');
    const pages = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
    ws = new WebSocket(pages.find(p => p.type === 'page').webSocketDebuggerUrl);
    await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = reject; });
    let id = 0;
    const pending = new Map();
    ws.onmessage = event => {
      const m = JSON.parse(event.data), callback = pending.get(m.id);
      if (!callback) return;
      pending.delete(m.id); clearTimeout(callback.timer);
      m.error ? callback.reject(Error(m.error.message)) : callback.resolve(m.result);
    };
    const send = (method, params = {}) => new Promise((resolve, reject) => {
      const n = ++id;
      pending.set(n, { resolve, reject, timer: setTimeout(() => reject(Error(method + ' timeout')), 10000) });
      ws.send(JSON.stringify({ id: n, method, params }));
    });
    const evaluate = async expression => {
      const r = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
      assert(!r.exceptionDetails, JSON.stringify(r.exceptionDetails));
      return r.result.value;
    };
    await send('Page.enable');
    await send('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/` });
    for (let i = 0; i < 100; i++) {
      if (await evaluate('!!document.getElementById("sceneLibraryGrid")')) break;
      await sleep(50);
    }
    await evaluate('document.fonts.ready');
    await evaluate(`(() => {
      document.getElementById('sceneLibraryModal').classList.remove('hidden');
      document.getElementById('sceneLibraryGrid').innerHTML=Array.from({length:22},(_,i)=>
        '<div class="scene-tile"><button class="scene-tile-main"><span class="tile-art"></span><span class="tile-name">Scene '+i+'</span><span class="tile-detail">Palette</span></button></div>').join('');
    })()`);
    const results = [];
    for (const theme of ['light', 'dark']) for (const [width, height] of [[492, 744], [380, 700]]) {
      await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
      await evaluate(`document.documentElement.dataset.theme='${theme}';sceneLibraryGrid.scrollTop=0;`);
      const before = await evaluate(`(() => {
        const grid=document.getElementById('sceneLibraryGrid'),r=grid.getBoundingClientRect();
        return {top:grid.scrollTop,client:grid.clientHeight,scroll:grid.scrollHeight,bottom:r.bottom,
          x:r.x+r.width/4,y:r.y+50,header:sceneLibraryTitle.getBoundingClientRect().y};
      })()`);
      assert(before.scroll > before.client + 100, `${theme} ${width}: list must overflow`);
      assert(before.bottom <= height, `${theme} ${width}: list must fit the window`);
      const wheel = deltaY => send('Input.dispatchMouseEvent', {
        type: 'mouseWheel', x: before.x, y: before.y, deltaX: 0, deltaY
      });
      await wheel(250); await sleep(150);
      assert(await evaluate('sceneLibraryGrid.scrollTop>100'), `${theme} ${width}: wheel must scroll over a card`);
      await wheel(5000); await sleep(150);
      const bottom = await evaluate(`(() => {
        const grid=sceneLibraryGrid,last=grid.lastElementChild.getBoundingClientRect(),r=grid.getBoundingClientRect();
        return {atEnd:Math.abs(grid.scrollHeight-grid.clientHeight-grid.scrollTop)<=1,lastVisible:last.bottom<=r.bottom+1,
          header:sceneLibraryTitle.getBoundingClientRect().y,bodyTop:document.documentElement.scrollTop};
      })()`);
      assert(bottom.atEnd && bottom.lastVisible, `${theme} ${width}: last scene must be reachable`);
      assert.equal(bottom.header, before.header, 'Gallery header must remain stationary');
      assert.equal(bottom.bodyTop, 0, 'Wheel must not scroll the underlying window');
      await wheel(-5000); await sleep(150);
      assert.equal(await evaluate('sceneLibraryGrid.scrollTop'), 0, 'Wheel must return to the beginning');
      // A short category should stay bounded without manufacturing scrollable space.
      await evaluate('[...sceneLibraryGrid.children].forEach((el,i)=>el.hidden=i>=2)');
      assert(await evaluate('sceneLibraryGrid.scrollHeight<=sceneLibraryGrid.clientHeight+1'), 'Short category should fit');
      await evaluate('[...sceneLibraryGrid.children].forEach(el=>el.hidden=false)');
      results.push({ theme, width, height, passed: true });
    }
    console.log(JSON.stringify({ galleryWheelRegression: results }));
    await send('Browser.close');
  } finally {
    ws?.close(); if (browser.exitCode === null) browser.kill(); server.close();
  }
}
main().catch(error => { console.error(error); process.exitCode = 1; });
