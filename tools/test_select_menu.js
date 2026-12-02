// Dependency-free browser regression for the shared select-only combobox.
const fs = require("node:fs");
const path = require("node:path");
const { pathToFileURL } = require("node:url");
const { spawnSync } = require("node:child_process");
const assert = require("node:assert/strict");
const root = path.resolve(__dirname, "..");
const browsers = [process.env.LUNIVRA_TEST_BROWSER,
  path.join(process.env["PROGRAMFILES(X86)"] || "", "Microsoft/Edge/Application/msedge.exe"),
  path.join(process.env.PROGRAMFILES || "", "Microsoft/Edge/Application/msedge.exe")];
const browser = browsers.find((file) => file && fs.existsSync(file));
assert(browser, "Microsoft Edge is required for the select-menu browser regression.");
const work = path.join(root, "tmp", `select-menu-test-${Date.now()}`);
fs.mkdirSync(work, { recursive: true });
const runner = `document.addEventListener('DOMContentLoaded', () => {
  const result = {checks:[]};
  const check = (value, message) => {if(!value)throw Error(message);result.checks.push(message)};
  const key = (element,value) => element.dispatchEvent(new KeyboardEvent('keydown',{key:value,bubbles:true,cancelable:true}));
  try {
    const select=document.getElementById('appearanceSelect'), trigger=document.getElementById('appearanceSelectControl'), menu=document.getElementById('appearanceSelectMenu');
    let changes=0,escapes=0;select.addEventListener('change',()=>changes++);document.getElementById('dialog').addEventListener('keydown',e=>{if(e.key==='Escape')escapes++});
    check(select.hidden && select.tabIndex===-1,'Native model is hidden and excluded from keyboard navigation');
    check(document.querySelector('label').htmlFor===trigger.id && trigger.getAttribute('role')==='combobox','Visible label names the combobox');
    check(document.getElementById('startupLightingSelectControl')!==null,'Both settings share the same component');
    trigger.focus();key(trigger,'ArrowDown');
    check(!menu.hidden && trigger.getAttribute('aria-expanded')==='true','Arrow key opens the menu');
    check(menu.closest('[role=dialog]').id==='dialog','Popup remains in its accessible dialog');
    check(menu.querySelectorAll('[role=option]').length===3 && menu.children[2].getAttribute('aria-selected')==='true','Options and selected checkmark follow the model');
    key(trigger,'Home');key(trigger,'ArrowDown');key(trigger,'Enter');
    check(select.value==='dark' && menu.hidden && changes===1,'Keyboard commit changes the model exactly once');
    trigger.click();key(trigger,'ArrowDown');key(trigger,'Escape');
    check(select.value==='dark' && menu.hidden && changes===1 && escapes===0,'Escape cancels the menu without closing its dialog');
    key(trigger,'Escape');check(escapes===1,'Escape reaches the dialog after the menu is closed');
    trigger.click();menu.children[0].dispatchEvent(new PointerEvent('pointermove',{bubbles:true}));
    check(select.value==='dark' && menu.children[0].classList.contains('is-active'),'Hover highlights without committing');
    menu.children[0].click();check(select.value==='light' && changes===2 && menu.hidden,'Pointer selection commits once');
    trigger.click();document.body.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}));check(menu.hidden,'Outside pointer closes the menu');
    trigger.click();check(key(trigger,'Tab') && menu.hidden,'Tab closes without trapping keyboard navigation');
    select.disabled=true;window.LunivraSelect.sync(select);check(trigger.disabled,'Pending model disables the visible control');
    select.disabled=false;select.value='system';window.LunivraSelect.sync(select);check(!trigger.disabled && trigger.textContent.includes('跟随系统'),'Readback restores the visible value');
    trigger.style.position='fixed';trigger.style.top=(innerHeight-40)+'px';trigger.style.right='15px';trigger.focus();trigger.click();
    const box=menu.getBoundingClientRect(),anchor=trigger.getBoundingClientRect();
    check(box.bottom<=anchor.top-4 && box.x>=11 && box.right<=innerWidth-10,'Menu flips above a low trigger and stays inside the viewport');
    window.LunivraSelect.close();select.options[1].disabled=true;trigger.click();key(trigger,'Home');key(trigger,'ArrowDown');key(trigger,'Enter');
    check(select.value==='system','Keyboard skips disabled options');
    result.passed=true;
  } catch(error) {result.error=String(error.stack||error)}
  document.body.dataset.testResult=result.passed?'passed':'failed';
  document.getElementById('result').textContent=JSON.stringify(result);
});`;
fs.writeFileSync(path.join(work, "runner.js"), runner);
fs.writeFileSync(path.join(work, "index.html"), `<!doctype html><meta charset="utf-8">
<link rel="stylesheet" href="${pathToFileURL(path.join(root, "dist/styles.css"))}">
<div id="dialog" role="dialog" style="position:fixed;inset:0;padding:35px">
<label for="appearanceSelect">外观</label><div class="appearance-select-wrap"><select id="appearanceSelect"><option value="light">浅色</option><option value="dark">深色</option><option value="system" selected>跟随系统</option></select></div>
<label for="startupLightingSelect">启动时灯光</label><div class="appearance-select-wrap"><select id="startupLightingSelect"><option value="last">恢复上次</option><option value="fixed">固定灯光</option></select></div></div>
<pre id="result"></pre><script src="${pathToFileURL(path.join(root, "dist/select-menu.js"))}"></script><script src="runner.js"></script>`);
const execution = spawnSync(browser, ["--headless=new", "--disable-gpu", "--no-first-run", "--allow-file-access-from-files",
  `--user-data-dir=${path.join(work, "browser")}`, "--virtual-time-budget=2500", "--dump-dom", pathToFileURL(path.join(work, "index.html")).href],
{ windowsHide: true, encoding: "utf8", timeout: 30000, maxBuffer: 4 * 1024 * 1024 });
fs.writeFileSync(path.join(work, "dom.html"), execution.stdout || "");
assert.equal(execution.status, 0, execution.error?.message || execution.stderr);
assert.match(execution.stdout, /data-test-result="passed"/, execution.stdout.slice(-8000));
console.log("Select-menu browser regression passed: 17 keyboard, pointer, state and placement checks.");
