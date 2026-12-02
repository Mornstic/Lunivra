// Exercise the shipped reconciliation function against startup transitions.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const source = fs.readFileSync(path.join(__dirname, "../dist/app.js"), "utf8");
const start = source.indexOf("  function reconcileRememberedScene() {");
const end = source.indexOf("\n  function clearPreset()", start);
assert(start >= 0 && end > start, "Scene reconciliation function is missing");
let stored = JSON.stringify({ id: "afterglow", signature: "confirmed-lighting" });
const state = { activePreset: null, data: {
  connected: true, prefs_error: null, prefs: { custom_presets: [] },
  lighting_signature: "temporary-boot-lighting", sync: { startup_pending: true },
} };
const context = vm.createContext({
  state, SCENE_MEMORY_KEY: "scene", BUILTIN_PRESETS: [{ id: "afterglow" }],
  localStorage: { getItem: () => stored },
  forgetRememberedScene: () => { stored = null; },
});
vm.runInContext(source.slice(start, end), context);
const reconcile = () => vm.runInContext("reconcileRememberedScene()", context);
reconcile();
assert(stored, "Temporary boot lighting erased the remembered scene");
assert.equal(state.activePreset, null, "Unconfirmed boot lighting was marked as applied");
state.data.sync.startup_pending = false;
state.data.lighting_signature = "confirmed-lighting";
reconcile();
assert.equal(state.activePreset, "afterglow", "Restored lighting did not recover its scene marker");
state.data.lighting_signature = "different-confirmed-lighting";
reconcile();
assert.equal(stored, null, "A settled mismatch retained an incorrect scene marker");
assert.equal(state.activePreset, null);
console.log("Scene memory regression passed: pending, restored and settled mismatch.");
