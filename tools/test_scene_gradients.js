// Production frontend with isolated device data. No native bridge or hardware writes.
const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const path = require('node:path');
const vm = require('node:vm');
const { createServer } = require('node:http');
const { spawn } = require('node:child_process');

async function main() {
  const repo = path.resolve(__dirname, '..'), root = path.join(repo, 'dist');
  const work = path.resolve(process.env.LUNIVRA_SCENE_TEST_OUTPUT || path.join(repo, 'tmp', `scene-gradients-${Date.now()}`));
  const profile = path.join(work, `profile-${Date.now()}`);
  await fs.mkdir(work, { recursive: true });
  const source = await fs.readFile(path.join(root, 'app.js'), 'utf8');
  const scenes = vm.runInNewContext(source.match(/const BUILTIN_PRESETS = (\[[\s\S]*?\n  \]);/)[1]);
  const rust = await fs.readFile(path.join(repo, 'src-tauri/src/commands.rs'), 'utf8');
  const gradients = new Map([...rust.matchAll(/"([a-z_]+)" => &\[([^\]]+)\]/g)]
    .map(([, id, list]) => [id, [...list.matchAll(/"(#[0-9A-F]{6})"/g)].map(m => m[1])]));
  const palettes = [...rust.matchAll(/ScenePalette \{ id: "([^"]+)", board_color: "(#[0-9A-F]{6})", ram_color: "(#[0-9A-F]{6})", board_brightness_pct: (\d+), ram_brightness_pct: (\d+) \}/g)]
    .map(([, id, board_color, ram_color, board, ram]) => ({ id, board_color, ram_color, board_brightness_pct: +board, ram_brightness_pct: +ram, ram_gradient: gradients.get(id) || [] }));
  const addedIds = Object.keys(JSON.parse(source.match(/const layeredArtwork = (\{[^;]+\});/)[1]));
  function fixture(palettes, scenes) {
    const mode = (name, index, ram) => ({ index, name, label_zh: name === 'Breathing' ? '柔和呼吸' : '纯色常亮',
      color_mode: ram ? 1 : 2, has_speed: name === 'Breathing', has_direction: false, has_brightness: !ram,
      speed_pct: 35, speed_min: 0, speed_max: 10, brightness_pct: ram ? 60 : 46,
      brightness_min: 0, brightness_max: 100, direction: 0, color_hex: '#D8A0BC' });
    const controllers = [0, 1, 2].map(id => ({ id, name: id < 2 ? 'ENE DRAM' : 'Z890 GAMING X WIFI7',
      friendly_name: id < 2 ? `内存 ${id + 1}` : '主板与风扇', role: id < 2 ? 'ram' : 'motherboard',
      subtitle: id < 2 ? '8 颗灯珠' : '主板灯区', active_mode: 0, is_off: false, led_count: 8,
      modes: [mode('Static', 0, id < 2), mode('Breathing', 1, id < 2)], zones: [], ram_dim_pct: 60, preview_colors: [] }));
    const data = { connected: true, error: null, prefs_error: null, controllers, scene_palettes: palettes,
      lighting_signature: 'scene-fixture-initial', prefs: { appearance: 'light', case_sync: true, ram_sync: true,
        preview_motion: false, ram_dim: { 0: 60, 1: 60 }, zone_aliases: {}, hidden_zones: [], custom_presets: [], sync_paused: false },
      sync: { paused: false, turned_off_by_sync: false, display_state: 1, display_idle_minutes: 0,
        last_saved_time: null, has_undo: false, memory_error: null, startup_pending: false, startup_error: null }, action_report: null };
    const clone = () => structuredClone(data);
    const sample = stops => Array.from({ length: 8 }, (_, i) => {
      const t = i * (stops.length - 1) / 7, left = Math.min(Math.floor(t), stops.length - 2), f = t - left;
      return '#' + [1, 3, 5].map(offset => {
        const a = parseInt(stops[left].slice(offset, offset + 2), 16), b = parseInt(stops[left + 1].slice(offset, offset + 2), 16);
        return Math.round(a + (b - a) * f).toString(16).padStart(2, '0');
      }).join('').toUpperCase();
    });
    let sequence = 0, undo = null;
    const remember = () => {
      undo = { controllers: structuredClone(controllers), signature: data.lighting_signature };
      Object.assign(data.sync, { has_undo:true, undo_signature:undo.signature });
    };
    window.sceneFixture = { data, calls: [], failNext: false };
    window.__MOCK_INVOKE__ = async (command, args = {}) => {
      window.sceneFixture.calls.push({ command, args: structuredClone(args) });
      if (command === 'get_studio_state') return clone();
      if (command === 'get_service_state') return { installed: true, enabled: true, running: true, needs_update: false, error: null };
      if (command === 'get_lighting_settings') return { mode: 'last', fixed_name: null, has_fixed: false };
      if (command === 'retry_startup_lighting') {
        Object.assign(data.sync, { startup_error: null, startup_pending: false, startup_can_retry: false });
        return clone();
      }
      if (command === 'undo_last') {
        if (!undo) throw Error('Nothing to undo');
        controllers.splice(0, controllers.length, ...undo.controllers);
        data.lighting_signature = undo.signature;
        undo = null;
        Object.assign(data.sync, { has_undo:false, undo_signature:null });
        data.action_report = { action:'undo', results:controllers.map(c => ({ device_id:c.id, applied:true })) };
        return clone();
      }
      if (command === 'apply_preset') {
        if (window.sceneFixture.failNext) { window.sceneFixture.failNext = false; throw Error('示例设备未接受颜色'); }
        const palette = palettes.find(p => p.id === args.presetId), scene = scenes.find(s => s.id === args.presetId);
        if (!palette || !scene) throw Error('Missing fixture palette');
        remember();
        const partial = window.sceneFixture.skipBoard;
        window.sceneFixture.skipBoard = false;
        controllers.forEach(c => {
          if (partial && c.role === 'motherboard') return;
          const ram = c.role === 'ram'; c.is_off = false; c.active_mode = scene.mode === 'breathing' ? 1 : 0;
          const active = c.modes[c.active_mode]; active.color_hex = ram ? palette.ram_color : palette.board_color;
          active.brightness_pct = ram ? palette.ram_brightness_pct : palette.board_brightness_pct;
          c.ram_dim_pct = active.brightness_pct;
          c.preview_colors = ram && palette.ram_gradient.length ? sample(palette.ram_gradient) : [];
          if (c.preview_colors.length) active.color_hex = c.preview_colors[0];
        });
        data.lighting_signature = 'scene-fixture-' + (++sequence);
        data.action_report = { action: 'scene', results: controllers.map(c => ({ device_id: c.id, device_name: c.friendly_name, applied: !(partial && c.role === 'motherboard'), detail: '' })) };
        return clone();
      }
      if (command === 'apply_mode') {
        const req = args.req || {};
        if (req.record_undo) remember();
        controllers.filter(c => req.device_ids?.includes(c.id)).forEach(c => {
          if (req.brightness_pct != null) { c.modes[c.active_mode].brightness_pct = req.brightness_pct; c.ram_dim_pct = req.brightness_pct; }
          if (req.color_hex) { c.modes[c.active_mode].color_hex = req.color_hex; c.preview_colors = []; }
        });
        if (window.sceneFixture.externalEdit) {
          controllers[0].preview_colors[3] = '#FFFFFF';
          window.sceneFixture.externalEdit = false;
        }
        data.lighting_signature = 'scene-adjusted-' + (++sequence);
        data.action_report = { action: 'mode', results: controllers.map(c => ({ device_id: c.id, applied: true, detail: '' })) };
        return clone();
      }
      if (command === 'update_prefs') {
        if (args.caseSync != null) data.prefs.case_sync = args.caseSync;
        if (args.ramSync != null) data.prefs.ram_sync = args.ramSync;
        if (args.appearance) data.prefs.appearance = args.appearance;
        return clone();
      }
      if (['close_main_window', 'start_dragging'].includes(command)) return null;
      throw Error('Unexpected fixture command: ' + command);
    };
  }
  const fixtureJs = `(${fixture.toString()})(${JSON.stringify(palettes)}, ${JSON.stringify(scenes)});`;
  const html = (await fs.readFile(path.join(root, 'index.html'), 'utf8'))
    .replace('<script src="app.js">', '<script src="scene-fixture.js"></script><script src="app.js">');
  let atlasRequests = 0;
  const server = createServer(async (req, res) => {
    try {
      const route = decodeURIComponent(new URL(req.url, 'http://localhost').pathname);
      if (route === '/') { res.setHeader('content-type', 'text/html'); res.end(html); return; }
      if (route === '/scene-fixture.js') { res.setHeader('content-type', 'text/javascript'); res.end(fixtureJs); return; }
      const file = path.resolve(root, '.' + route); assert(file.startsWith(root + path.sep));
      if (route === '/assets/scene-atlas-5.webp') atlasRequests++;
      res.setHeader('content-type', ({ '.css': 'text/css', '.js': 'text/javascript', '.woff2': 'font/woff2', '.webp': 'image/webp', '.svg': 'image/svg+xml' })[path.extname(file)] || 'application/octet-stream');
      res.end(await fs.readFile(file));
    } catch { res.writeHead(404); res.end(); }
  });
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  let browser, ws;
  const checks = [], errors = [];
  try {
    const browserPath = process.env.LUNIVRA_TEST_BROWSER || path.join(process.env['PROGRAMFILES(X86)'], 'Microsoft/Edge/Application/msedge.exe');
    browser = spawn(browserPath, ['--headless=new', '--no-first-run', '--remote-debugging-port=0', '--user-data-dir=' + profile, 'about:blank'], { windowsHide: true, stdio: 'ignore' });
    const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
    let port;
    for (let i = 0; i < 100; i++) { try { port = +(await fs.readFile(path.join(profile, 'DevToolsActivePort'), 'utf8')).split('\n')[0]; } catch {} if (port) break; await sleep(100); }
    assert(port, 'Headless browser did not start');
    const pages = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
    ws = new WebSocket(pages.find(p => p.type === 'page').webSocketDebuggerUrl);
    await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = reject; });
    let sequence = 0; const pending = new Map();
    ws.onmessage = event => { const m = JSON.parse(event.data); if (m.method === 'Runtime.exceptionThrown') errors.push(m.params.exceptionDetails.text); const p = pending.get(m.id); if (p) { pending.delete(m.id); clearTimeout(p.timer); m.error ? p.reject(Error(m.error.message)) : p.resolve(m.result); } };
    const send = (method, params = {}) => new Promise((resolve, reject) => { const id = ++sequence; pending.set(id, { resolve, reject, timer: setTimeout(() => reject(Error(method + ' timeout')), 10000) }); ws.send(JSON.stringify({ id, method, params })); });
    const ev = async expression => { const r = await send('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true }); assert(!r.exceptionDetails, JSON.stringify(r.exceptionDetails)); return r.result.value; };
    const check = (name, ok) => { assert(ok, name); checks.push(name); };
    const click = selector => ev(`document.querySelector(${JSON.stringify(selector)}).click()`);
    const shot = async name => { await ev('document.activeElement.blur(); toast.classList.add("hidden")'); await sleep(150); const r = await send('Page.captureScreenshot', { format: 'png' }); await fs.writeFile(path.join(work, name + '.png'), Buffer.from(r.data, 'base64')); };
    await send('Runtime.enable'); await send('Page.enable'); await send('Performance.enable');
    await send('Emulation.setDeviceMetricsOverride', { width: 492, height: 744, deviceScaleFactor: 2, mobile: false });
    await send('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/` });
    for (let i = 0; i < 100; i++) { if (await ev('document.querySelectorAll("#presetGrid .scene-tile-main").length === 34')) break; await sleep(50); }
    await ev('document.fonts.ready');
    check('All 34 scene choices render', await ev('document.querySelectorAll("#presetGrid .scene-tile-main").length === 34'));
    await ev('Object.assign(sceneFixture.data.sync, { startup_pending:true, startup_can_retry:true, startup_error:"主板与风扇灯光未恢复" }); window.dispatchEvent(new Event("focus"))');
    await sleep(150);
    check('Partial startup failure offers an independent retry while some lights are on',
      await ev('!startupRecovery.classList.contains("hidden") && startupRecoveryMessage.textContent.includes("主板与风扇") && quickOffBtn.textContent === "关灯"'));
    await click('#retryStartupLightingBtn'); await sleep(150);
    check('Retry applies the startup policy and clears the notice on success',
      await ev('startupRecovery.classList.contains("hidden") && sceneFixture.calls.filter(c => c.command === "retry_startup_lighting").length === 1 && !sceneFixture.calls.some(c => ["turn_off_now","apply_preset"].includes(c.command))'));
    for (const theme of ['light', 'dark']) {
      await ev(`sceneFixture.data.prefs.appearance = '${theme}'; window.dispatchEvent(new Event('focus'))`);
      await sleep(100);
      check('Actual product appearance is ' + theme, await ev(`document.documentElement.dataset.theme === '${theme}'`));
      await click('#allScenesBtn');
      check('All 34 gallery entries render in ' + theme, await ev('document.querySelectorAll("#sceneLibraryGrid .scene-tile-main").length === 34'));
      await ev('window.originalCards = [...document.querySelectorAll(".scene-tile-main,.scene-favorite")]');
      for (const id of addedIds) {
        await click(`#sceneLibraryGrid [data-scene-id="${id}"]`); await sleep(65);
        assert(await ev(`document.documentElement.dataset.theme === '${theme}'`), 'Scene update reset the theme');
        check(id + ' applies and stays selected in ' + theme, await ev(`document.querySelector('#sceneLibraryGrid [data-scene-id="${id}"]').getAttribute('aria-pressed') === 'true'`));
        if (gradients.has(id)) check(id + ' has four truthful colour chips in ' + theme, await ev(`document.querySelector('#sceneLibraryGrid [data-scene-id="${id}"] .scene-palette').children.length === 4`));
      }
      await click('#sceneLibraryGrid [data-scene-id="peach_cloud"]');
      await click('#sceneLibraryGrid [data-scene-id="deep_sea"]'); await sleep(100);
      check('Selection preserves every card and favorite in ' + theme, await ev('originalCards.length === 102 && originalCards.every(c => c.isConnected)'));
      check('Undo names the verified previous scene in ' + theme, await ev('galleryUndoLabel.textContent === "回到桃云" && !galleryUndoBtn.classList.contains("hidden")'));
      check('Selection never covers the next card in ' + theme, await ev('toast.classList.contains("hidden") && galleryStatus.classList.contains("hidden")'));
      await ev('sceneLibraryGrid.scrollTop = 0'); await shot('gallery-' + theme);
      await click('#closeSceneLibraryBtn');
      check('RAM preview has eight real target stops in ' + theme, await ev('ramLed0.style.fill.includes("#ramTargetGradient0") && ramTargetGradient0.children.length === 8 && ramTargetGradient0.firstElementChild.getAttribute("stop-color") === "#62C1BF" && ramTargetGradient0.lastElementChild.getAttribute("stop-color") === "#927BD2"'));
      check('Home identifies a static gradient in ' + theme, await ev('heroMode.textContent === "内存渐变 · 静态常亮"'));
      check('Effect row does not describe a gradient as one solid colour in ' + theme, await ev('rowModeName.textContent === "多色常亮"'));
      await shot('home-gradient-' + theme);
      await click('#targetSeg [data-target="ram"]'); await sleep(100);
      check('RAM selector and target tabs have separate hit areas in ' + theme,
        await ev('!ramSeg.classList.contains("hidden") && targetSeg.getBoundingClientRect().top - ramSeg.getBoundingClientRect().bottom >= 12 && ramSeg.getBoundingClientRect().top > heroMode.getBoundingClientRect().bottom'));
      check('Scope and gradient survive RAM selection in ' + theme,
        await ev('masterLabel.textContent === "内存亮度" && rowColorText.textContent === "内存渐变" && masterSlider.getAttribute("aria-label") === masterLabel.textContent'));
      await shot('ram-' + theme);
      await click('#ramSeg button:nth-child(2)'); await sleep(90);
      check('Single device brightness is labelled in ' + theme, await ev('masterLabel.textContent === "内存 1 亮度"'));
      await click('#ramSeg button:first-child');
      await click('#openColor'); await sleep(230);
      check('Two identical gradients still warn before changing to one colour in ' + theme,
        await ev('colorMixedNote.offsetHeight > 0 && colorMixedNote.textContent.includes("单色") && getComputedStyle(colorMixedNote,"::before").backgroundImage.includes("linear-gradient")'));
      await shot('color-' + theme);
      await click('#backBtn'); await click('#openModes'); await sleep(220);
      check('Modes describe the actual gradient in ' + theme, await ev('modeShowcaseTitle.textContent === "多色常亮" && document.querySelector("#modeList .active .m-label").textContent === "多色常亮"'));
      await shot('modes-' + theme);
      await click('#backBtn'); await click('#targetSeg [data-target="global"]'); await sleep(120);
    }
    await ev('masterSlider.value = "47"; masterSlider.dispatchEvent(new Event("input", {bubbles:true})); masterSlider.dispatchEvent(new Event("change", {bubbles:true}))');
    await sleep(350);
    check('Brightness adjustment preserves the gradient instead of sending a solid colour', await ev('sceneFixture.calls.filter(c=>c.command==="apply_mode").length > 0 && sceneFixture.calls.filter(c=>c.command==="apply_mode").every(c=>!c.args.req.color_hex) && ramLed0.style.fill.includes("#ramTargetGradient0")'));
    check('Brightness retains source without claiming an exact match', await ev('heroTitle.textContent === "深海" && heroMode.textContent.includes("已调亮度") && !presetGrid.querySelector(".playing")'));
    await ev('window.dispatchEvent(new Event("focus"))'); await sleep(130);
    check('Source survives a settled readback', await ev('heroTitle.textContent === "深海" && heroMode.textContent.includes("已调亮度")'));
    await shot('adjusted');
    await click('#allScenesBtn'); await sleep(180);
    await ev('galleryUndoBtn.focus()'); await click('#galleryUndoBtn'); await sleep(120);
    check('Undo restores only a verified exact match and keeps focus in the dialog', await ev('galleryCurrentName.textContent === "深海" && sceneLibraryGrid.querySelector(".playing [data-scene-id=deep_sea]") && document.activeElement === closeSceneLibraryBtn && galleryUndoBtn.classList.contains("hidden")'));
    const key = async (key, code, text) => {
      for (const type of ['rawKeyDown', ...(text ? ['char'] : []), 'keyUp']) {
        await send('Input.dispatchKeyEvent', { type, key, code:key, windowsVirtualKeyCode:code, ...(type === 'char' ? {text} : {}) });
      }
    };
    await ev('sceneLibraryGrid.querySelector("[data-scene-id=rose_nebula]").focus()');
    await key('Enter', 13, '\r'); await sleep(150);
    check('Enter selects and retains card focus', await ev('galleryCurrentName.textContent === "玫瑰星云" && document.activeElement.dataset.sceneId === "rose_nebula"'));
    await key('Escape', 27); await sleep(80);
    check('Escape returns focus to the opener', await ev('sceneLibraryModal.classList.contains("hidden") && document.activeElement === allScenesBtn'));
    await click('#allScenesBtn'); await sleep(140);
    await click('#galleryUndoBtn'); await sleep(120);
    check('Undo uses the captured snapshot, not a second preset write', await ev('galleryCurrentName.textContent === "深海" && sceneFixture.calls.filter(c=>c.command === "undo_last").length === 2'));
    const originalGridY = await ev('sceneLibraryGrid.getBoundingClientRect().y');
    await ev('sceneFixture.failNext = true');
    await click('#sceneLibraryGrid [data-scene-id="peach_cloud"]'); await sleep(100);
    check('Rejected scene keeps prior confirmed selection and reports the failure inline',
      await ev('!galleryStatus.classList.contains("hidden") && galleryCurrentName.textContent === "深海" && galleryStatus.textContent.includes("未接受颜色")'));
    check('Rejected scene is not marked as current', await ev('!document.querySelector("#sceneLibraryGrid [data-scene-id=peach_cloud]").closest(".scene-tile").classList.contains("playing")'));
    check('Failure feedback leaves the next target in place', await ev('sceneLibraryGrid.getBoundingClientRect().y') === originalGridY);
    await ev('sceneFixture.skipBoard = true');
    await click('#sceneLibraryGrid [data-scene-id="peach_cloud"]'); await sleep(100);
    check('Partial success identifies the board and clears the exact marker', await ev('galleryStatus.textContent.includes("主板与风扇") && !sceneLibraryGrid.querySelector(".playing") && galleryCurrentName.textContent === "多色常亮"'));
    await click('#galleryUndoBtn'); await sleep(100);
    await click('#sceneLibraryGrid [data-scene-id="rose_nebula"]');
    await ev('delete sceneFixture.data.sync.undo_signature; window.dispatchEvent(new Event("focus"))'); await sleep(140);
    check('Older services cannot promise a previous scene name', await ev('galleryUndoLabel.textContent === "撤销上一步"'));
    await click('#galleryUndoBtn'); await sleep(100);
    check('Unverified undo does not invent a name', await ev('!sceneLibraryGrid.querySelector(".playing") && galleryCurrentName.textContent === "多色常亮"'));
    await click('#closeSceneLibraryBtn');
    await send('Emulation.setDeviceMetricsOverride', { width: 380, height: 650, deviceScaleFactor: 1.25, mobile: false });
    await click('#targetSeg [data-target="ram"]'); await sleep(100);
    await click('#ramSeg button:nth-child(2)'); await sleep(100);
    await click('#presetGrid [data-scene-id="deep_sea"]'); await sleep(100);
    const brightness = value => ev(`masterSlider.value = ${value}; masterSlider.dispatchEvent(new Event("input")); masterSlider.dispatchEvent(new Event("change"))`);
    await brightness(49); await sleep(100);
    check('Narrow view keeps both selectors reachable and brightness changes only RAM 1',
      await ev('targetSeg.getBoundingClientRect().top - ramSeg.getBoundingClientRect().bottom >= 12 && ramSeg.getBoundingClientRect().top > heroMode.getBoundingClientRect().bottom && sceneFixture.calls.filter(c=>c.command==="apply_mode").at(-1).args.req.device_ids.join() === "0" && heroMode.textContent.includes("已调亮度")'));
    await ev('sceneFixture.externalEdit = true');
    await brightness(52); await sleep(110);
    check('Concurrent colour change prevents a false source label', await ev('heroTitle.textContent === "多色常亮" && !presetGrid.querySelector(".playing")'));
    // Hosted Windows sessions may be unfocused or have animations disabled.
    // Exercise both system preferences on a visible page, independent of the host.
    const motion = value => send('Emulation.setEmulatedMedia', {
      features: [{ name: 'prefers-reduced-motion', value }]
    });
    await send('Emulation.setFocusEmulationEnabled', { enabled: true });
    await motion('no-preference');
    await ev('sceneFixture.data.prefs.preview_motion = true; window.dispatchEvent(new Event("focus"))');
    const expectPreview = async (name, condition) => {
      for (let i = 0; i < 40; i++) {
        if (await ev(condition)) return check(name, true);
        await sleep(50);
      }
      const state = await ev('({focus:document.hasFocus(), hidden:document.hidden, reduced:matchMedia("(prefers-reduced-motion: reduce)").matches, classes:document.body.className, scene:heroTitle.textContent})');
      assert.fail(name + ' ' + JSON.stringify(state));
    };
    await expectPreview('Preview has focus and motion is enabled',
      'document.hasFocus() && !document.hidden && !document.body.classList.contains("motion-disabled") && !matchMedia("(prefers-reduced-motion: reduce)").matches');
    await click('#presetGrid [data-scene-id="candlelight"]');
    const activePreview = 'lightWindow.getAnimations({subtree:true}).filter(a=>a.animationName && a.playState==="running")';
    const breathing = activePreview + '.some(a=>a.animationName==="ledBreath")';
    await expectPreview('Breathing LEDs run while the preview is visible', breathing);
    await click('#allScenesBtn');
    await expectPreview('Gallery suspends covered LEDs and fans', 'sceneLibraryGrid.getClientRects().length > 0 && ' + activePreview + '.length === 0');
    await click('#closeSceneLibraryBtn');
    await expectPreview('Closing the gallery resumes the visible preview', breathing);
    await motion('reduce');
    await expectPreview('Reduced motion stops LEDs and fans even with preview enabled',
      'matchMedia("(prefers-reduced-motion: reduce)").matches && !document.body.classList.contains("motion-disabled") && ' + activePreview + '.length === 0');
    await motion('no-preference');
    await expectPreview('Restoring normal motion resumes the breathing effect', breathing);
    await ev('sceneFixture.data.prefs.preview_motion = false; window.dispatchEvent(new Event("focus"))'); await sleep(130);
    await click('#allScenesBtn'); await sleep(130);
    await click('#sceneLibraryGrid .scene-favorite');
    await click('.gallery-filters [data-filter=mine]');
    await ev('sceneLibraryGrid.querySelector(".scene-tile:not([hidden]) .scene-favorite").focus();document.activeElement.click()');
    check('Removing the last favorite leaves focus on the active filter', await ev('document.activeElement.dataset.filter === "mine" && sceneLibraryGrid.classList.contains("hidden")'));
    await click('.gallery-filters [data-filter=all]');
    await ev('sceneFixture.data.scene_palettes = sceneFixture.data.scene_palettes.filter(p=>!'+JSON.stringify(addedIds)+'.includes(p.id)); window.dispatchEvent(new Event("focus"))'); await sleep(200);
    check('Older service disables every new scene', await ev(JSON.stringify(addedIds)+'.every(id=>document.querySelector(`#sceneLibraryGrid [data-scene-id="${id}"]`).disabled)'));
    await send('Emulation.setDeviceMetricsOverride', { width: 380, height: 700, deviceScaleFactor: 2, mobile: false });
    await send('Input.dispatchMouseEvent', { type: 'mouseWheel', x: 200, y: 450, deltaX: 0, deltaY: 12000 }); await sleep(200);
    check('All 34 entries remain reachable by wheel in a narrow window', await ev('sceneLibraryGrid.scrollTop > 0 && sceneLibraryGrid.scrollTop + sceneLibraryGrid.clientHeight >= sceneLibraryGrid.scrollHeight - 2'));
    await shot('gallery-narrow');
    await sleep(300); const before = await send('Performance.getMetrics'); await sleep(800); const after = await send('Performance.getMetrics');
    const metric = (r, name) => r.metrics.find(m => m.name === name)?.value || 0;
    const idle = { seconds: .8, motion: 'preview disabled in fixture', scriptSeconds: metric(after, 'ScriptDuration') - metric(before, 'ScriptDuration'), layouts: metric(after, 'LayoutCount') - metric(before, 'LayoutCount') };
    check('Static collection adds no idle layout work', idle.layouts === 0);
    check('One compact atlas serves twelve new covers', atlasRequests === 1);
    check('No frontend runtime errors', errors.length === 0);
    const result = { passed: true, checks, idle, atlasRequests, hardwareWritesPerformed: false };
    await fs.writeFile(path.join(work, 'verification.json'), JSON.stringify(result, null, 2));
    console.log(JSON.stringify({ ...result, output: work }));
  } finally { ws?.close(); if (browser && browser.exitCode === null) browser.kill(); await new Promise(resolve => server.close(resolve)); }
}
main().catch(error => { console.error(error); process.exitCode = 1; });
