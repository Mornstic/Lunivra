// Inspect Chromium's actual range shadow nodes: normal, mixed and disabled in both themes.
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
  assert(browserPath, 'Microsoft Edge is required for the theme-control regression.');
  const work = path.resolve(__dirname, '..', 'tmp', `theme-controls-test-${Date.now()}`);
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

    await evaluate('document.readyState==="complete" ? Promise.resolve() : new Promise(resolve=>window.addEventListener("load",resolve,{once:true}))');
    await evaluate('document.fonts.ready');
    await send('DOM.enable'); await send('CSS.enable');
    const app = await fs.readFile(path.join(root, 'app.js'), 'utf8');
    const rangeCode = app.slice(app.indexOf('  function paintRangeProgress('), app.indexOf('  function renderMaster('));
    assert(rangeCode.includes('function renderAdjustableRange('));
    await evaluate(`window.state={data:{connected:true}};${rangeCode}
      document.getElementById('screenMain').classList.remove('hidden');
      const mini=document.createElement('input');mini.type='range';mini.className='mini-range';mini.id='themeMiniRange';
      document.querySelector('.master').append(mini);
      const output=document.createElement('span');output.id='themeMiniValue';document.querySelector('.master').append(output);
    `);
    const findId = (node, id) => node.attributes?.some((v,i,a) => v==='id' && a[i+1]===id) ? node
      : [...(node.children||[]), ...(node.shadowRoots||[])].map(n=>findId(n,id)).find(Boolean);
    const nativeStyles = async selector => {
      const doc=await send('DOM.getDocument',{depth:-1,pierce:true});
      const input=await send('DOM.querySelector',{nodeId:doc.root.nodeId,selector});
      const tree=await send('DOM.describeNode',{nodeId:input.nodeId,depth:6,pierce:true});
      const result={};
      for(const id of ['track','thumb']){
        const node=findId(tree.node,id);assert(node,'Native slider '+id+' must exist');
        const computed=await send('CSS.getComputedStyleForNode',{nodeId:node.nodeId});
        result[id]=Object.fromEntries(computed.computedStyle.map(p=>[p.name,p.value]));
      }
      return result;
    };
    const results=[],disabledOpacity={};let thumbGeometry;
    for(const theme of ['light','dark']) for(const state of ['mixed','uniform','disabled']) {
      await evaluate(`document.documentElement.dataset.theme='${theme}';window.state.data.connected=${state!=='disabled'};
        window.testInfo={minimum:5,mixed:${state==='mixed'},partial:false,targets:[{},{},{}],supported:${JSON.stringify((state==='mixed'?[52,62,62]:[62,62,62]).map(value=>({value})))}};
        renderAdjustableRange(document.getElementById('masterSlider'),document.getElementById('statusBri'),testInfo,'亮度');
        renderAdjustableRange(document.getElementById('themeMiniRange'),document.getElementById('themeMiniValue'),testInfo,'亮度');
      `);
      for(const selector of ['#masterSlider','#themeMiniRange']){
        const actual=await nativeStyles(selector);
        const geometry=Object.fromEntries(['width','height','margin-top','border-top-width','border-top-left-radius','box-shadow'].map(p=>[p,actual.thumb[p]]));
        thumbGeometry ??= geometry;
        assert.deepEqual(geometry,thumbGeometry,`${theme} ${state} ${selector}: thumb geometry must match`);
        assert.equal(actual.thumb['background-image'],'none',`${theme} ${state} ${selector}: keep the thumb plain`);
        assert.equal(actual.thumb['background-color'],'rgb(255, 255, 255)',`${theme} ${state} ${selector}: use the same white thumb`);
        assert.equal(actual.track.height,'4px','The thin track must not change with state');
        const stops=[...actual.track['background-image'].matchAll(/([\d.]+)%/g)].map(m=>m[1]);
        assert.equal(new Set(stops).size,2,'Use one continuous progress fill, not a different mixed-state band');
        const properties=await evaluate(`(()=>{const e=document.querySelector('${selector}');return {disabled:e.disabled,mixed:e.classList.contains('is-mixed'),label:e.getAttribute('aria-valuetext'),opacity:getComputedStyle(e).opacity}})()`);
        assert.equal(properties.disabled,state==='disabled');
        assert.equal(properties.mixed,state==='mixed');
        if(state==='disabled'){
          assert(Number(properties.opacity)<1,'Unavailable controls must remain visibly muted');
          disabledOpacity[selector] ??= properties.opacity;
          assert.equal(properties.opacity,disabledOpacity[selector],'Unavailable controls must match between themes');
        }
        if(state==='mixed')assert(properties.label.includes('各设备亮度不同，调整后将统一'));
        results.push({theme,state,selector,passed:true});
      }
      const text=await evaluate('document.getElementById("statusBri").textContent');
      assert.equal(text,state==='disabled'?'—':state==='mixed'?'52–62%':'62%','Keep the actual range in the readout');
    }
    await evaluate(`sceneLibraryModal.classList.remove('hidden');sceneLibraryGrid.innerHTML='<div class="scene-tile"><button class="scene-tile-main"><span class="tile-art"></span><span class="tile-name">场景标题</span></button></div>'`);
    await evaluate('document.fonts.ready');
    for(const selected of [false,true]){
      let caption;
      for(const theme of ['light','dark']){
        await evaluate(`document.documentElement.dataset.theme='${theme}';sceneLibraryGrid.firstElementChild.classList.toggle('playing',${selected})`);
        const style=await evaluate(`(()=>{const s=getComputedStyle(sceneLibraryGrid.querySelector('.tile-name'));return [s.fontSize,s.fontWeight,s.marginTop,s.lineHeight]})()`);
        caption ??= style;assert.deepEqual(style,caption,'Scene caption size, selection weight and spacing must match');
      }
    }
    console.log(JSON.stringify({themeControlRegression:results,sceneCaptionsMatch:true}));
    await send('Browser.close');
  } finally {
    ws?.close(); if (browser.exitCode === null) browser.kill(); server.close();
  }
}
main().catch(error => { console.error(error); process.exitCode = 1; });
