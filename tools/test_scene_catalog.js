// Check the contract between scene choices, advertised palettes and cover assets.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const root = path.resolve(__dirname, '..');
const app = fs.readFileSync(path.join(root, 'dist/app.js'), 'utf8');
const definitions = app.match(/const BUILTIN_PRESETS = (\[[\s\S]*?\n  \]);/)[1];
const scenes = vm.runInNewContext(definitions);
const rust = fs.readFileSync(path.join(root, 'src-tauri/src/commands.rs'), 'utf8');
const palettes = [...rust.matchAll(/ScenePalette \{ id: "([^"]+)", board_color: "(#[0-9A-F]{6})", ram_color: "(#[0-9A-F]{6})", board_brightness_pct: (\d+), ram_brightness_pct: (\d+) \}/g)];
const ids = new Set(scenes.map(scene => scene.id));
assert.equal(ids.size, scenes.length, 'Scene identifiers must be unique');
assert.equal(new Set(palettes.map(p => p[1])).size, palettes.length, 'Palette identifiers must be unique');
const paletteIds = new Set(palettes.map(p => p[1]));
for (const scene of scenes) {
  assert(['static', 'gradient', 'breathing', 'wave'].includes(scene.mode));
  assert(scene.mode === 'wave' || paletteIds.has(scene.id), scene.id + ' requires a shared palette');
}
const library = require('../dist/scene-library.js');
const storage = new Map();
const favorites = library.createFavoriteStore({ getItem: key => storage.get(key), setItem: (key, value) => storage.set(key, value) });
for (const p of palettes) {
  assert(ids.has(p[1]), p[1] + ' is missing from the picker');
  assert(Number(p[4]) > 0 && Number(p[4]) <= 100 && Number(p[5]) > 0 && Number(p[5]) <= 100);
}
const artwork = JSON.parse(app.match(/const seasonalArtwork = (\{[^;]+\});/)[1]);
const cells = new Set();
for (const [id, [col, row]] of Object.entries(artwork)) {
  const scene = scenes.find(s => s.id === id);
  assert(scene?.requiresPalette, id + ' must remain unavailable on an older service');
  assert(col >= 0 && col < 2 && row >= 0 && row < 4);
  cells.add(`${col},${row}`);
  favorites.toggle(id);
  assert(favorites.has(id), id + ' must be collectable');
}
assert.equal(cells.size, 8, 'Each new scene needs its own cover');
assert(fs.statSync(path.join(root, 'dist/assets/scene-atlas-4.webp')).size < 400 * 1024, 'Keep the eight-cover atlas compact');
const layeredArtwork = JSON.parse(app.match(/const layeredArtwork = (\{[^;]+\});/)[1]);
const gradientBlock = rust.match(/fn scene_ram_gradient[\s\S]*?\r?\n}\r?\n/)[0];
const gradients = new Map([...gradientBlock.matchAll(/"([a-z_]+)" => &\[([^\]]+)\]/g)]
  .map(([, id, list]) => [id, [...list.matchAll(/"(#[0-9A-F]{6})"/g)].map(m => m[1])]));
const layeredCells = new Set();
for (const [id, [col, row]] of Object.entries(layeredArtwork)) {
  const scene = scenes.find(s => s.id === id);
  assert(scene?.requiresPalette, id + ' must be gated on a matching service palette');
  assert(paletteIds.has(id), id + ' requires real backend colour targets');
  assert(col >= 0 && col < 3 && row >= 0 && row < 4);
  layeredCells.add(`${col},${row}`);
  favorites.toggle(id); assert(favorites.has(id));
  if (scene.mode === 'gradient') assert(gradients.get(id)?.length >= 3, id + ' requires gradient stops');
}
assert.equal(layeredCells.size, 12, 'Each added scene needs a distinct cover');
assert.equal(scenes.filter(s => s.mode === 'gradient').length, 8);
assert.equal(gradients.size, 8);
assert(fs.statSync(path.join(root, 'dist/assets/scene-atlas-5.webp')).size < 400 * 1024, 'Keep the twelve-cover atlas compact');
console.log(`Scene catalog passed: ${scenes.length} choices, ${palettes.length} palettes, eight gradients and twelve distinct new covers.`);
