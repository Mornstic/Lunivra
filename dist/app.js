(() => {
  const BUILTIN_PRESETS = [
    { id: "wave_rainbow", name: "流光波浪", mode: "wave" },
    { id: "ocean_static", name: "海蓝静谧", mode: "static" },
    { id: "prism_wave", name: "全机虹彩", mode: "wave" },
    { id: "moonlight", name: "极简月白", mode: "static" },
    { id: "amber_warm", name: "暖琥珀光", mode: "static" },
    { id: "cyber_duo", name: "暮光双调", mode: "breathing" },
    { id: "mist_dawn", name: "晨雾", mode: "static" },
    { id: "forest_calm", name: "林间", mode: "static" },
    { id: "afterglow", name: "晚霞", mode: "static" },
    { id: "blue_hour", name: "蓝调时刻", mode: "static" },
    { id: "celadon", name: "青瓷", mode: "static", requiresPalette: true },
    { id: "sakura", name: "樱雪", mode: "static", requiresPalette: true },
    { id: "sand", name: "砂金", mode: "static", requiresPalette: true },
    { id: "aurora", name: "极光", mode: "breathing", requiresPalette: true },
    { id: "bamboo", name: "竹影", mode: "static", requiresPalette: true },
    { id: "glacier", name: "冰川", mode: "static", requiresPalette: true },
    { id: "iris", name: "鸢尾", mode: "static", requiresPalette: true },
    { id: "terracotta", name: "陶土", mode: "static", requiresPalette: true },
    { id: "crimson_moon", name: "绯月", mode: "static", requiresPalette: true },
    { id: "tide", name: "潮汐", mode: "breathing", requiresPalette: true },
    { id: "firefly", name: "萤火", mode: "breathing", requiresPalette: true },
    { id: "starlit", name: "星河", mode: "breathing", requiresPalette: true },
    { id: "peach_cloud", name: "桃云", mode: "gradient", requiresPalette: true },
    { id: "deep_sea", name: "深海", mode: "gradient", requiresPalette: true },
    { id: "rose_nebula", name: "玫瑰星云", mode: "gradient", requiresPalette: true },
    { id: "jade_stream", name: "翡翠溪", mode: "gradient", requiresPalette: true },
    { id: "autumn_glow", name: "金秋", mode: "gradient", requiresPalette: true },
    { id: "rain_neon", name: "雨夜霓虹", mode: "gradient", requiresPalette: true },
    { id: "opal", name: "欧泊", mode: "gradient", requiresPalette: true },
    { id: "mountain_haze", name: "远山", mode: "gradient", requiresPalette: true },
    { id: "candlelight", name: "烛影", mode: "breathing", requiresPalette: true },
    { id: "pine_wind", name: "松风", mode: "breathing", requiresPalette: true },
    { id: "moon_tide", name: "月潮", mode: "breathing", requiresPalette: true },
    { id: "velvet_night", name: "丝绒夜", mode: "breathing", requiresPalette: true },
  ];

  const SWATCHES = [
    "#FFFFFF", "#D8E6FF", "#5EC8FF", "#0088FF", "#6366F1", "#A855F7",
    "#EC4899", "#F43F5E", "#FF7A18", "#FACC15", "#22C55E", "#14B8A6",
  ];

  const state = {
    data: null,
    screen: "main",
    target: "mb",
    zoneIdx: null,
    zoneMgrOpen: false,
    zoneEditing: null,
    zonePrefsBusy: false,
    zonePending: null,
    zoneIdentifying: null,
    hsv: { h: 200, s: 0.63, v: 1 },
    colorContext: null,
    throttleTimer: null,
    modeQueue: [],
    modeWaiters: [],
    modeInFlight: false,
    modeApplying: false,
    blinking: false,
    settingsInFlight: false,
    startup: null,
    startupBusy: false,
    startupSaving: false,
    startupError: null,
    lightingSettings: null,
    lightingBusy: false,
    lightingSaving: false,
    lightingError: null,
    memoryErrorShown: null,
    startupRecoveryBusy: false,
    gestureSerial: 0,
    activePreset: null,
    adjustedPreset: null,
    previousScene: null,
    sceneApplying: null,
    returnFocus: null,
    modalReturnFocus: null,
    managePresetId: null,
    manageAction: null,
    manageBusy: false,
    savingPreset: false,
    manageReturnFocus: null,
    scroll: { modes: 0, scenes: 0 },
  };

  let sceneLibrary = null;

  const hasTauri = !!(window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke);

  async function invoke(cmd, args = {}) {
    if (hasTauri) return await window.__TAURI__.core.invoke(cmd, args);
    if (window.__MOCK_INVOKE__) return await window.__MOCK_INVOKE__(cmd, args);
    throw new Error("Tauri IPC 不可用");
  }

  const $ = (id) => document.getElementById(id);
  const focusSetting = (id) => window.LunivraSelect ? window.LunivraSelect.focus(id) : $(id)?.focus({ preventScroll: true });
  const systemDark = window.matchMedia("(prefers-color-scheme: dark)");

  function renderAppearance() {
    const prefs = state.data?.prefs || {};
    const appearance = ["system", "light", "dark"].includes(prefs.appearance) ? prefs.appearance : "system";
    const dark = appearance === "dark" || (appearance === "system" && systemDark.matches);
    document.documentElement.dataset.theme = dark ? "dark" : "light";
    document.body.classList.toggle("motion-disabled", prefs.preview_motion === false);
    if (!state.settingsInFlight) $("appearanceSelect").value = appearance;
    $("appearanceSelect").disabled = !state.data || !!state.data.prefs_error || state.settingsInFlight;
    $("appearanceSelect").setAttribute("aria-busy", String(state.settingsInFlight));
    $("motionSwitch").setAttribute("aria-checked", String(prefs.preview_motion !== false));
    $("motionSwitch").disabled = !state.data || !!state.data.prefs_error || state.settingsInFlight;
    window.LunivraSelect?.sync($("appearanceSelect"));
  }

  function showToast(msg) {
    const el = $("toast");
    el.textContent = msg;
    el.classList.remove("hidden");
    clearTimeout(el._t);
    el._t = setTimeout(() => el.classList.add("hidden"), 3800);
  }

  function renderStartupRecovery(sync) {
    const message = sync.startup_error;
    const button = $("retryStartupLightingBtn");
    const visible = !!message || state.startupRecoveryBusy;
    const text = state.startupRecoveryBusy ? "正在恢复启动灯光…"
      : message?.replace(/，可选择场景或点击开灯重试$/, "") || "";
    const status = $("startupRecoveryMessage");
    if (status.textContent !== text) status.textContent = text;
    $("startupRecovery").classList.toggle("hidden", !visible);
    button.classList.toggle("hidden", !sync.startup_can_retry);
    button.disabled = state.startupRecoveryBusy || !!state.sceneApplying;
  }

  function renderStartup() {
    const value = state.startup;
    const issue = state.startupError || value?.error;
    const toggle = $("startupSwitch");
    toggle.setAttribute("aria-checked", String(!!value?.enabled));
    toggle.setAttribute("aria-busy", String(state.startupBusy));
    toggle.disabled = state.startupBusy || !value || !!state.startupError;
    $("startupRow").dataset.error = String(!!issue);
    $("startupHelp").textContent = state.startupBusy
      ? (state.startupSaving ? "正在设置后台服务，请留意 Windows 授权…" : "正在读取后台状态…")
      : issue || (value?.needs_update ? "后台有更新，更新后即可使用新功能"
        : value?.enabled ? "系统后台已启用，无需打开界面" : "开机自动恢复，首次设置需管理员授权");
    $("startupRetryBtn").classList.toggle("hidden", (!issue && !value?.needs_update) || state.startupBusy);
    $("startupRetryBtn").textContent = value?.needs_update ? "更新后台服务" : "重试";
  }

  async function refreshStartup() {
    if (state.startupBusy) return;
    state.startupBusy = true;
    renderStartup();
    try {
      state.startup = await invoke("get_service_state");
      state.startupError = null;
    } catch (error) {
      state.startup = null;
      state.startupError = String(error);
    } finally {
      state.startupBusy = false;
      renderStartup();
    }
  }

  async function toggleStartup(force) {
    if (state.startupBusy || !state.startup || state.startupError) return;
    const enabled = typeof force === "boolean" ? force : !state.startup.enabled;
    state.startupBusy = true;
    state.startupSaving = true;
    state.startupError = null;
    renderStartup();
    try {
      state.startup = await invoke("set_service_enabled", { enabled });
      if (state.startup.enabled === enabled && !state.startup.error) {
        showToast(enabled ? "已开启开机恢复，关闭界面也会继续工作" : "已关闭系统后台恢复");
        // Service setup and SDK availability are separate outcomes.
        // A disconnected device must not invalidate successful Windows setup.
        try {
          state.data = await invoke("get_studio_state");
          await refreshLightingSettings();
          renderAll();
        } catch { /* The normal connection UI retains its retry action. */ }
      }
    } catch (error) {
      try { state.startup = await invoke("get_service_state"); }
      catch { state.startup = null; }
      state.startupError = String(error);
    } finally {
      state.startupBusy = false;
      state.startupSaving = false;
      renderStartup();
      if (!$("appearanceModal").classList.contains("hidden")) {
        (state.startupError || state.startup?.error || state.startup?.needs_update ? $("startupRetryBtn") : $("startupSwitch")).focus({ preventScroll: true });
      }
    }
  }

  function renderLightingSettings() {
    const value = state.lightingSettings;
    const select = $("startupLightingSelect");
    select.value = value?.mode || "last";
    select.options[1].textContent = value?.has_fixed ? "固定灯光" : "使用当前灯光";
    select.disabled = state.lightingBusy || !value || !!state.lightingError;
    select.setAttribute("aria-busy", String(state.lightingBusy));
    $("lightingPreference").dataset.error = String(!!state.lightingError);
    $("startupLightingHelp").textContent = state.lightingBusy
      ? (state.lightingSaving ? "正在保存…" : "正在读取…")
      : state.lightingError || (value?.mode === "fixed"
        ? `每次启动使用「${value.fixed_name || "已保存的灯光"}」`
        : "记住上次选择，包括手动关灯");
    $("updateStartupLightingBtn").classList.toggle("hidden", value?.mode !== "fixed" || !!state.lightingError);
    $("updateStartupLightingBtn").disabled = state.lightingBusy || !state.data?.connected || state.sceneApplying || state.modeApplying;
    $("lightingRetryBtn").classList.toggle("hidden", !state.lightingError || state.lightingBusy);
    window.LunivraSelect?.sync(select);
  }

  async function refreshLightingSettings() {
    if (state.lightingBusy) return;
    const focused = document.activeElement;
    state.lightingBusy = true;
    renderLightingSettings();
    try {
      state.lightingSettings = await invoke("get_lighting_settings");
      state.lightingError = null;
    } catch (error) {
      state.lightingSettings = null;
      state.lightingError = String(error);
    } finally {
      state.lightingBusy = false;
      renderLightingSettings();
      if (focused?.id === "lightingRetryBtn" && !$("appearanceModal").classList.contains("hidden")) {
        focusSetting(state.lightingError ? "lightingRetryBtn" : "startupLightingSelect");
      }
    }
  }

  async function saveStartupLighting(capture) {
    if (state.lightingBusy || !state.lightingSettings) return;
    const mode = $("startupLightingSelect").value;
    const useCurrent = capture || (mode === "fixed" && !state.lightingSettings.has_fixed);
    if (useCurrent && !state.data?.connected) {
      renderLightingSettings();
      showToast("连接灯控服务后，就能保存当前灯光");
      return;
    }
    state.lightingBusy = true;
    state.lightingSaving = true;
    state.lightingError = null;
    renderLightingSettings();
    try {
      if (useCurrent) await waitForModeIdle();
      state.lightingSettings = useCurrent
        ? await invoke("capture_startup_lighting", { name: ($("heroTitle").textContent || "当前灯光").slice(0, 40) })
        : await invoke("set_startup_lighting", { mode });
      showToast(state.lightingSettings.mode === "last" ? "启动时恢复上次灯光" : "启动灯光已固定，日常调整不会改变它");
    } catch (error) {
      try { state.lightingSettings = await invoke("get_lighting_settings"); } catch { state.lightingSettings = null; }
      state.lightingError = String(error);
    } finally {
      state.lightingBusy = false;
      state.lightingSaving = false;
      renderLightingSettings();
      if (!$("appearanceModal").classList.contains("hidden")) {
        focusSetting(state.lightingError ? "lightingRetryBtn" : "startupLightingSelect");
      }
    }
  }

  function reportAction(data, successMessage = "", notify = showToast) {
    const results = data && data.action_report && data.action_report.results;
    if (!Array.isArray(results)) {
      notify("无法确认设备是否收到指令");
      return false;
    }
    if (results.length === 0) {
      notify("没有检测到可控制的灯光设备");
      return false;
    }
    const failures = results.filter((item) => !item.applied);
    const succeeded = results.length - failures.length;
    if (failures.length) {
      const first = failures[0];
      const device = (data.controllers || []).find((item) => item.id === first.device_id);
      const label = device?.friendly_name || first.device_name;
      const prefix = succeeded ? `${label} 未应用（${succeeded}/${results.length} 已完成）` : `${label} 未能应用`;
      notify(`${prefix}，${first.detail || "请检查设备连接"}`);
      return false;
    }
    if (!data.connected) {
      notify("指令已发送，但无法重新读取设备状态");
      return false;
    }
    if (successMessage) notify(successMessage);
    return true;
  }

  function actionChangedAny(data) {
    const results = data && data.action_report && data.action_report.results;
    return !Array.isArray(results) || results.some((item) => item.applied);
  }

  function hexToRgba(hex, alpha) {
    const c = (hex || "#5EC8FF").replace("#", "");
    const channel = (part, fallback) => { const value = parseInt(part, 16); return Number.isNaN(value) ? fallback : value; };
    const r = channel(c.slice(0, 2), 94);
    const g = channel(c.slice(2, 4), 200);
    const b = channel(c.slice(4, 6), 255);
    return `rgba(${r}, ${g}, ${b}, ${alpha})`;
  }

  function hsvToHex(h, s, v) {
    const c = v * s;
    const x = c * (1 - Math.abs(((h / 60) % 2) - 1));
    const m = v - c;
    let r = 0, g = 0, b = 0;
    if (h < 60) [r, g, b] = [c, x, 0];
    else if (h < 120) [r, g, b] = [x, c, 0];
    else if (h < 180) [r, g, b] = [0, c, x];
    else if (h < 240) [r, g, b] = [0, x, c];
    else if (h < 300) [r, g, b] = [x, 0, c];
    else [r, g, b] = [c, 0, x];
    const to2 = (n) => Math.round((n + m) * 255).toString(16).padStart(2, "0").toUpperCase();
    return `#${to2(r)}${to2(g)}${to2(b)}`;
  }

  function hexToHsv(hex) {
    const c = (hex || "#5EC8FF").replace("#", "");
    if (c.length < 6) return { h: 200, s: 0.63, v: 1 };
    const r = parseInt(c.slice(0, 2), 16) / 255;
    const g = parseInt(c.slice(2, 4), 16) / 255;
    const b = parseInt(c.slice(4, 6), 16) / 255;
    const max = Math.max(r, g, b), min = Math.min(r, g, b), d = max - min;
    let h = 0;
    if (d !== 0) {
      if (max === r) h = 60 * (((g - b) / d) % 6);
      else if (max === g) h = 60 * ((b - r) / d + 2);
      else h = 60 * ((r - g) / d + 4);
    }
    if (h < 0) h += 360;
    return { h, s: max === 0 ? 0 : d / max, v: max };
  }

  function hexToRgbText(hex) {
    const c = (hex || "#5EC8FF").replace("#", "");
    const r = parseInt(c.slice(0, 2), 16) || 0;
    const g = parseInt(c.slice(2, 4), 16) || 0;
    const b = parseInt(c.slice(4, 6), 16) || 0;
    return `R${r} G${g} B${b}`;
  }

  function getDevicesByRole() {
    const list = (state.data && state.data.controllers) || [];
    const mb = list.find((c) => c.role === "motherboard") || null;
    const rams = list.filter((c) => c.role === "ram");
    return { mb, rams, all: list };
  }

  function getActiveTargets() {
    const { mb, rams, all } = getDevicesByRole();
    const prefs = (state.data && state.data.prefs) || {};
    if (prefs.case_sync && all.length > 0) {
      return { primary: mb || all[0], ids: all.map((c) => c.id), isGlobal: true };
    }
    if (/^ram\d+$/.test(state.target)) {
      if (rams.length === 0) return { primary: null, ids: [], isGlobal: false };
      const selected = Number(state.target.slice(3));
      if (prefs.ram_sync !== false) {
        const primary = rams[selected] || rams[0];
        return { primary, ids: rams.map((r) => r.id), isGlobal: false };
      }
      const pick = rams[selected] || rams[0];
      return { primary: pick, ids: [pick.id], isGlobal: false };
    }
    return { primary: mb, ids: mb ? [mb.id] : [], isGlobal: false };
  }

  function activeModeOf(ctrl) {
    if (!ctrl) return null;
    return ctrl.modes.find((m) => m.index === ctrl.active_mode) || null;
  }

  const SCENE_MEMORY_KEY = "openrgb-studio.active-scene.v1";

  function forgetRememberedScene() {
    try { localStorage.removeItem(SCENE_MEMORY_KEY); } catch {}
  }

  function presetById(id) {
    return id && (BUILTIN_PRESETS.find(p => p.id === id) || state.data?.prefs?.custom_presets?.find(p => p.id === id));
  }

  function currentScene() {
    const id = state.activePreset || state.adjustedPreset;
    const signature = state.data?.lighting_signature;
    return id && signature && state.data.connected && !state.data.prefs_error && !state.data.sync?.startup_pending
      ? { id, signature, adjusted: !!state.adjustedPreset } : null;
  }

  function rememberActiveScene(id, adjusted = false) {
    // A source name is useful after a brightness edit. Only exact matches get a checkmark.
    state.activePreset = adjusted ? null : id;
    state.adjustedPreset = adjusted ? id : null;
    const signature = state.data?.lighting_signature;
    if (!id || !state.data?.connected || !signature || state.data.prefs_error) {
      forgetRememberedScene();
      return;
    }
    try { localStorage.setItem(SCENE_MEMORY_KEY, JSON.stringify({ id, signature, adjusted })); } catch {}
  }

  function reconcileRememberedScene() {
    state.adjustedPreset = null;
    let saved = null;
    try { saved = JSON.parse(localStorage.getItem(SCENE_MEMORY_KEY) || "null"); } catch {}
    if (!saved || typeof saved.id !== "string" || typeof saved.signature !== "string") {
      state.activePreset = null;
      return;
    }
    // Hardware may still show its boot state before startup restore finishes.
    // Preserve the choice until a settled readback can confirm or reject it.
    if (!state.data?.connected || state.data.prefs_error || state.data.sync?.turned_off_by_sync || state.data.sync?.startup_pending) {
      state.activePreset = null;
      return;
    }
    const exists = BUILTIN_PRESETS.some((preset) => preset.id === saved.id)
      || (state.data.prefs?.custom_presets || []).some((preset) => preset.id === saved.id);
    if (exists && state.data.lighting_signature === saved.signature) {
      state.activePreset = saved.adjusted === true ? null : saved.id;
      state.adjustedPreset = saved.adjusted === true ? saved.id : null;
    } else {
      state.activePreset = null;
      forgetRememberedScene();
    }
  }

  function clearPreset() {
    forgetRememberedScene();
    if (state.activePreset || state.adjustedPreset) {
      state.activePreset = state.adjustedPreset = null;
      renderHeroText();
      if (state.screen === "main") renderScenes();
    }
  }

  /* ================= screens ================= */

  function showScreen(name) {
    if (name === state.screen || state.modeApplying) return;
    state.scroll.modes = $("modeList").scrollTop;
    state.scroll.scenes = $("presetGrid").scrollLeft;
    state.screen = name;
    document.body.dataset.screen = name;

    const screens = { main: $("screenMain"), modes: $("screenModes"), color: $("screenColor") };
    Object.entries(screens).forEach(([key, el]) => {
      el.classList.toggle("hidden", key !== name);
      if (key !== name) el.classList.remove("screen-enter");
    });
    $("backBtn").classList.toggle("hidden", name === "main");
    $("emblem").classList.toggle("hidden", name !== "main");
    $("screenTitle").textContent = name === "main" ? "Lunivra" : name === "modes" ? "灯效设置" : "调色板";
    $("screenTitle").removeAttribute("title");
    $("hwCaption").classList.toggle("is-context-spacer", name !== "main");

    const active = screens[name];
    active.classList.add("screen-enter");

    renderScreen();
    if (name === "main") {
      $("presetGrid").scrollLeft = state.scroll.scenes;
      if (state.returnFocus && document.contains(state.returnFocus)) state.returnFocus.focus({ preventScroll: true });
    } else {
      $("screenTitle").focus({ preventScroll: true });
    }
  }

  function renderScreen() {
    if (state.screen === "main") {
      renderScenes();
      renderMaster();
      renderRows();
    } else if (state.screen === "modes") {
      renderModesScreen();
    } else {
      renderColorScreen();
    }
  }

  /* ================= light window ================= */

  function paintSvg(el, opts) {
    if (!el) return;
    if (opts.stroke !== undefined) el.style.stroke = opts.stroke;
    if (opts.fill !== undefined) el.style.fill = opts.fill;
    if (opts.glow) el.style.setProperty("--led-glow", opts.glow);
    else el.style.removeProperty("--led-glow");
    el.style.filter = opts.glow ? `drop-shadow(0 0 5px ${opts.glow})` : "";
    if (opts.dim !== undefined) {
      el.style.opacity = String(opts.dim);
      el.style.setProperty("--led-base-opacity", String(opts.dim));
    } else {
      el.style.opacity = "";
      el.style.removeProperty("--led-base-opacity");
    }
  }

  function paintFanUnit(unit, hex, dim, rainbow = false) {
    if (!unit) return;
    const rings = [...unit.querySelectorAll(".fan-ring, .fan-core")];
    const blooms = [...unit.querySelectorAll(".fan-bloom")];
    if (!hex) {
      unit.style.color = "#262b33";
      unit.style.setProperty("--fan-blade-fill", "rgba(226,232,240,0.055)");
      unit.style.setProperty("--fan-blade-stroke", "rgba(226,232,240,0.08)");
      rings.forEach((ring) => paintSvg(ring, { stroke: "#262b33" }));
      blooms.forEach((bloom) => paintSvg(bloom, { fill: "#262b33", dim: 0.08 }));
      return;
    }
    unit.style.color = hex;
    unit.style.setProperty("--fan-blade-fill", hexToRgba(hex, 0.16 * dim));
    unit.style.setProperty("--fan-blade-stroke", hexToRgba(hex, 0.34 * dim));
    const glow = hexToRgba(hex, 0.5 * dim);
    rings.forEach((ring) => paintSvg(ring, {
      stroke: rainbow ? "url(#rainbowH)" : hex,
      glow: rainbow ? "rgba(167,139,250,.5)" : glow,
      dim,
    }));
    blooms.forEach((bloom) => paintSvg(bloom, {
      fill: rainbow ? "url(#rainbowH)" : hex,
      dim: 0.22 * dim,
    }));
  }

  function targetColors(controller) {
    const mode = activeModeOf(controller);
    if (!mode || controller.is_off || mode.color_mode === 0) return [];
    // Use the intended LED colours. Brightness-calibrated output bytes are not palette stops.
    const colors = mode.name === "Direct" ? controller.zones?.filter(z => !z.hidden).map(z => z.color_hex)
      : controller.role === "ram" && mode.color_mode === 1 ? controller.preview_colors : null;
    return (colors?.length ? colors : [mode.color_hex]).filter(hex => /^#[0-9a-f]{6}$/i.test(hex));
  }

  function hasRamGradient(c) {
    return c.role === "ram" && new Set(targetColors(c)).size > 1;
  }

  function staticGradient(targets) {
    return targets.some(hasRamGradient) && targets.every(c => !c.is_off && activeModeOf(c)?.name === "Static");
  }

  function targetStrip(targets) {
    const colors = [...new Set(targets.flatMap(targetColors))];
    return colors.length > 1 ? `linear-gradient(100deg, ${colors.join(",")})` : colors[0] || "var(--secondary)";
  }

  function sceneContent(data) {
    // Preserve the source only when mode, device membership and intended colours survive a brightness write.
    return JSON.stringify(data.controllers.map(c => {
      const m = activeModeOf(c);
      return [c.id, c.name, c.role, c.is_off, c.led_count, c.active_mode, m?.name, m?.color_mode,
        m?.speed_pct, m?.direction, targetColors(c)];
    }).sort((a, b) => a[0] - b[0]));
  }

  function effectLabel(targets) {
    const labels = targets.map(c => c.is_off ? "已关闭" : (activeModeOf(c)?.label_zh || "状态未知"));
    return !state.data?.connected ? "未连接" : !labels.length ? "暂无设备"
      : staticGradient(targets) ? "多色常亮" : new Set(labels).size > 1 ? "多种灯效"
      : labels[0] === "已关闭" ? "灯光已关闭" : labels[0];
  }

  function renderHeroText() {
    const { ids } = getActiveTargets();
    const targets = (state.data?.controllers || []).filter(c => ids.includes(c.id));
    const modeLabel = effectLabel(targets);
    const gradient = staticGradient(targets);
    const preset = state.data?.connected && presetById(state.activePreset || state.adjustedPreset);
    const title = preset?.name || modeLabel;
    $("heroTitle").textContent = title;
    $("heroTitle").title = title;
    $("heroTitle").classList.toggle("long-title", title.length > 5);
    const detail = gradient ? (state.adjustedPreset ? "内存渐变" : "内存渐变 · 静态常亮") : modeLabel;
    $("heroMode").textContent = preset ? detail + (state.adjustedPreset ? " · 已调亮度" : "") : "";
    $("heroMode").classList.toggle("hidden", !preset);
    $("lightWindow").style.setProperty("--target-strip", targetStrip(targets));
  }

  function renderLightWindow() {
    const { mb, rams } = getDevicesByRole();
    const prefs = (state.data && state.data.prefs) || {};
    const win = $("lightWindow");
    const scene = $("caseScene");
    const { primary, isGlobal } = getActiveTargets();
    renderHeroText();
    const heroMode = activeModeOf(primary);
    const mixedZones = primary?.role === "motherboard" && heroMode?.color_mode === 1
      && new Set(primary.zones.filter((zone) => !zone.hidden).map((zone) => zone.color_hex)).size > 1;
    const tint = !primary || primary.is_off ? "#B0A9A3" : heroMode?.color_mode === 0 ? "#AAA3CF" : mixedZones ? "#A8B0B7" : (heroMode?.color_hex || "#B6BDCA");
    win.style.setProperty("--hero-tint", hexToRgba(tint, .15));
    win.style.setProperty("--device-accent", hexToRgba(tint, .8));
    document.documentElement.style.setProperty("--control-accent", hexToRgba(tint, .68));

    const sel = prefs.case_sync ? "global" : (/^ram\d+$/.test(state.target) ? "ram" : "mb");
    win.setAttribute("data-sel", sel);

    const controllers = [mb, ...rams].filter(Boolean);
    const anyOn = controllers.some((c) => {
      if (c.is_off) return false;
      const mode = activeModeOf(c);
      return !mode || !mode.name.includes("Off");
    });
    win.setAttribute("data-off", anyOn ? "0" : "1");
    const fanUnits = [...document.querySelectorAll("#caseScene .fan-unit")];
    const fanSpinners = $("fanSpinners");
    const mbBar = $("mbLightBar");
    const mbMode = activeModeOf(mb);
    const mbOff = !mb || mb.is_off || !mbMode || mbMode.name.includes("Off");
    const mbSpectrum = !mbOff && mbMode.color_mode === 0 && /wave|rainbow|cycle|spectrum/i.test(mbMode.name);
    const mbBreathing = !mbOff && /breathing/i.test(mbMode.name);
    const mbFlashing = !mbOff && /flashing|double flash/i.test(mbMode.name);
    fanSpinners.classList.toggle("is-spectrum", mbSpectrum);
    fanSpinners.classList.toggle("is-breathing", mbBreathing);
    fanSpinners.classList.toggle("is-flashing", mbFlashing);
    const cycle = mbBreathing ? 3.4 : mbFlashing ? 1.8 : 6;
    fanSpinners.style.setProperty("--light-duration", `${cycle}s`);
    fanUnits.forEach((unit) => unit.classList.toggle("flowing", mbSpectrum));
    const boardLights = [...document.querySelectorAll("#caseScene .fan-ring, #caseScene .fan-core"), mbBar];
    boardLights.forEach((el) => {
      el.classList.toggle("led-rainbow", mbSpectrum);
      el.classList.toggle("led-breath", mbBreathing);
      el.classList.toggle("led-flash", mbFlashing);
    });

    if (mbOff) {
      fanUnits.forEach((unit) => paintFanUnit(unit, null));
      paintSvg(mbBar, { fill: "#262b33" });
      scene.style.setProperty("--ambient-light", "#262b33");
      scene.style.setProperty("--ambient-strength", "0.025");
      fanSpinners.style.setProperty("--fan-intensity", "0");
    } else {
      const dim = Math.sqrt(Math.max(0, Math.min(1, (mbMode.brightness_pct ?? 100) / 100)));
      let ambient = "#5EC8FF";
      if (mbSpectrum) {
        ambient = "#A78BFA";
        fanUnits.forEach((unit) => paintFanUnit(unit, "#A78BFA", dim, true));
        paintSvg(mbBar, { fill: "url(#rainbowV)", glow: "rgba(167,139,250,.5)", dim });
      } else if (mbMode.color_mode === 0) {
        ambient = "#AAB8C8";
        fanUnits.forEach((unit) => paintFanUnit(unit, ambient, dim));
        paintSvg(mbBar, { fill: ambient, dim });
      } else if (mbMode.color_mode === 1 && mb.zones.length > 0) {
        const zones = mb.zones.filter((z) => !z.hidden);
        const distinctColors = new Set(zones.map((zone) => zone.color_hex));
        // Physical header-to-fan mapping is not known until the user identifies it.
        // Do not assign zone colors to specific fan positions by array order.
        const representative = distinctColors.size === 1 ? zones[0]?.color_hex : "#AAB8C8";
        ambient = representative || "#AAB8C8";
        fanUnits.forEach((unit) => paintFanUnit(unit, ambient, dim));
        paintSvg(mbBar, {
          fill: ambient,
          glow: hexToRgba(ambient, 0.5 * dim),
          dim,
        });
      } else {
        const hex = mbMode.color_hex || "#5EC8FF";
        ambient = hex;
        fanUnits.forEach((unit) => paintFanUnit(unit, hex, dim));
        paintSvg(mbBar, { fill: hex, glow: hexToRgba(hex, 0.5 * dim), dim });
      }
      scene.style.setProperty("--ambient-light", ambient);
      scene.style.setProperty("--ambient-strength", String(0.16 * dim));
      fanSpinners.style.setProperty("--fan-light-color", ambient);
      fanSpinners.style.setProperty("--fan-intensity", String(dim === 0 ? 0 : Math.min(1, .20 + .80 * dim)));
    }

    for (let i = 0; i < 2; i++) {
      const ram = rams[i];
      const el = $(`ramLed${i}`);
      const mode = activeModeOf(ram);
      if (!el) continue;
      el.classList.toggle("ram-unselected", sel === "ram" && prefs.ram_sync === false && i !== Number(state.target.slice(3)));
      const spectrum = !!mode && !ram.is_off && mode.color_mode === 0 && /wave|rainbow|cycle|spectrum/i.test(mode.name);
      el.classList.toggle("led-rainbow", spectrum);
      el.classList.toggle("led-breath", !!mode && !ram.is_off && /breathing/i.test(mode.name));
      if (!mode) { paintSvg(el, { fill: "#262b33" }); continue; }
      if (ram.is_off || mode.name.includes("Off")) {
        paintSvg(el, { fill: "#262b33" });
        continue;
      }
      const multi = spectrum;
      const hex = mode.color_mode === 0 ? "#AAB8C8" : (mode.color_hex || "#5EC8FF");
      // The reported RAM color is the undimmed target. Brightness is separate.
      const dim = Math.sqrt(Math.max(0, Math.min(1, (mode.brightness_pct ?? 100) / 100)));
      if (multi) {
        paintSvg(el, { fill: "url(#rainbowV)", glow: "rgba(167,139,250,.5)", dim });
      } else {
        const colors = (ram.preview_colors || []).filter(color => /^#[0-9a-f]{6}$/i.test(color));
        let fill = hex;
        if (new Set(colors).size > 1) {
          const id = `ramTargetGradient${i}`;
          let gradient = $(id);
          if (!gradient) {
            gradient = document.createElementNS("http://www.w3.org/2000/svg", "linearGradient");
            gradient.id = id;
            gradient.setAttribute("x1", "0"); gradient.setAttribute("y1", "0");
            gradient.setAttribute("x2", "0"); gradient.setAttribute("y2", "1");
            scene.querySelector("defs").appendChild(gradient);
          }
          const signature = colors.join();
          if (gradient.dataset.colors !== signature) {
            gradient.replaceChildren(...colors.map((color, index) => {
              const stop = document.createElementNS("http://www.w3.org/2000/svg", "stop");
              stop.setAttribute("offset", String(index / (colors.length - 1)));
              stop.setAttribute("stop-color", color);
              return stop;
            }));
            gradient.dataset.colors = signature;
          }
          fill = `url(#${id})`;
        }
        paintSvg(el, { fill, glow: hexToRgba(hex, 0.5 * dim), dim });
      }
    }
  }

  function renderTargetSeg() {
    const prefs = (state.data && state.data.prefs) || {};
    const { mb, rams, all } = getDevicesByRole();
    if (!mb && rams.length && state.target === "mb") state.target = "ram0";
    if (!rams.length && mb && /^ram\d+$/.test(state.target)) state.target = "mb";
    if (rams.length && /^ram\d+$/.test(state.target) && Number(state.target.slice(3)) >= rams.length) state.target = "ram0";
    const idx = prefs.case_sync ? 0 : (/^ram\d+$/.test(state.target) ? 2 : 1);
    const connected = !!state.data?.connected;
    $("targetSeg").style.setProperty("--selected-index", String(idx));
    $("targetSeg").dataset.available = String(connected && all.length > 0);
    document.querySelectorAll("#targetSeg button").forEach((b, i) => {
      const selected = connected && i === idx;
      b.classList.toggle("active", selected);
      b.setAttribute("aria-selected", String(selected));
      b.tabIndex = selected ? 0 : -1;
      b.disabled = !connected || (i === 0 ? !all.length : i === 1 ? !mb : !rams.length);
    });
    const zoneCount = mb && Array.isArray(mb.zones) ? mb.zones.filter((z) => !z.hidden).length : 0;
    const selectedRam = Math.min(Number(state.target.slice(3)) || 0, Math.max(0, rams.length - 1));
    $("heroScope").classList.toggle("hidden", !connected);
    $("scopeReadout").textContent = !state.data?.connected ? "暂无设备" : idx === 0
      ? `整机 · ${all.length} 个设备`
      : idx === 2
        ? (prefs.ram_sync === false ? `内存 · 设备 ${selectedRam + 1}` : `内存 · ${rams.length} 个设备`)
        : `主板与风扇 · ${zoneCount} 区`;
    const ramSeg = $("ramSeg");
    ramSeg.classList.toggle("hidden", idx !== 2 || rams.length < 2);
    const ramSignature = JSON.stringify([idx, rams.map((ram) => ram.id), prefs.ram_sync, selectedRam]);
    if (ramSeg._signature === ramSignature) return;
    ramSeg._signature = ramSignature;
    ramSeg.innerHTML = "";
    if (idx === 2 && rams.length > 1) {
      const options = [{ label: "全部", index: null }, ...rams.map((_, index) => ({ label: String(index + 1), index }))];
      options.forEach(({ label, index }) => {
        const button = document.createElement("button");
        button.type = "button";
        button.textContent = label;
        button.setAttribute("aria-label", index === null ? "控制全部内存" : `控制内存设备 ${index + 1}`);
        const active = index === null ? prefs.ram_sync !== false : prefs.ram_sync === false && selectedRam === index;
        button.classList.toggle("active", active);
        button.setAttribute("aria-pressed", String(active));
        button.addEventListener("click", async () => {
          const previousTarget = state.target;
          try {
            await waitForModeIdle();
            state.data = await invoke("update_prefs", { ramSync: index === null });
            state.target = `ram${index === null ? 0 : index}`;
            renderAll(true);
            $("ramSeg").querySelector(`button:nth-child(${index === null ? 1 : index + 2})`)?.focus({ preventScroll: true });
          } catch (error) {
            state.target = previousTarget;
            showToast(String(error));
          }
        });
        ramSeg.appendChild(button);
      });
    }
  }

  /* ================= commands ================= */

  async function flushModeRequest() {
    if (state.modeInFlight) return;
    const next = state.modeQueue.shift();
    if (!next) {
      state.modeWaiters.splice(0).forEach((resolve) => resolve());
      return;
    }
    const payload = next.req;
    const source = payload.brightness_pct != null ? currentScene() : null;
    const before = source && sceneContent(state.data);
    if (payload.record_undo) state.previousScene = source;
    state.modeInFlight = true;
    try {
      state.data = await invoke("apply_mode", { req: payload });
      const applied = reportAction(state.data);
      if (source && (state.activePreset || state.adjustedPreset) === source.id) {
        if (!applied || !state.data.lighting_signature || state.data.prefs_error || state.data.sync?.startup_pending
            || before !== sceneContent(state.data)) clearPreset();
        else {
          const changed = source.adjusted || state.data.lighting_signature !== source.signature;
          if (!state.modeQueue.length) rememberActiveScene(source.id, changed);
          else if (changed) {
            state.activePreset = null;
            state.adjustedPreset = source.id;
          }
        }
      }
    } catch (e) {
      if (source) clearPreset();
      showToast("指令下发失败: " + String(e));
      if (!state.modeQueue.length) {
        try { state.data = await invoke("get_studio_state"); } catch {}
      }
    } finally {
      state.modeInFlight = false;
      if (state.modeQueue.length) {
        clearTimeout(state.throttleTimer);
        state.throttleTimer = setTimeout(() => { state.throttleTimer = null; flushModeRequest(); }, 0);
      } else {
        if (state.data) renderAll(false);
        state.modeWaiters.splice(0).forEach((resolve) => resolve());
      }
    }
  }

  function sendModeThrottled(req, immediate = false, gesture = null) {
    const last = state.modeQueue[state.modeQueue.length - 1];
    if (gesture !== null && last && last.gesture === gesture) {
      req.record_undo = !!(req.record_undo || last.req.record_undo);
      last.req = req;
    } else {
      state.modeQueue.push({ req, gesture });
    }
    if (immediate) {
      clearTimeout(state.throttleTimer);
      state.throttleTimer = null;
      flushModeRequest();
    } else if (!state.throttleTimer) {
      state.throttleTimer = setTimeout(() => {
        state.throttleTimer = null;
        flushModeRequest();
      }, 45);
    }
  }

  function waitForModeIdle() {
    if (!state.modeInFlight && state.modeQueue.length === 0) return Promise.resolve();
    clearTimeout(state.throttleTimer);
    state.throttleTimer = null;
    return new Promise((resolve) => {
      state.modeWaiters.push(resolve);
      flushModeRequest();
    });
  }

  function sendColorChange(hex, recordUndo, immediate = recordUndo, gesture = null) {
    if (recordUndo) clearPreset();
    const { primary, ids, isGlobal } = getActiveTargets();
    if (!primary) return;
    const activeMode = activeModeOf(primary);
    const req = {
      device_ids: ids,
      mode_name: ids.length > 1 ? (activeMode && activeMode.color_mode > 0 ? activeMode.name : "Static") : undefined,
      mode_index: ids.length === 1 && activeMode ? activeMode.index : undefined,
      color_hex: hex,
      zone_index: !isGlobal && primary.role === "motherboard" && state.zoneIdx !== null ? state.zoneIdx : undefined,
      record_undo: recordUndo,
    };
    if (!isGlobal && primary.role === "motherboard" && state.zoneIdx !== null) {
      req.mode_name = "Direct";
      delete req.mode_index;
    }
    sendModeThrottled(req, immediate, gesture);
  }

  /* ================= scenes ================= */

  function packedColorToHex(value, softwareDim = 100) {
    if (typeof value !== "number" || !Number.isFinite(value)) return null;
    const dim = Math.max(5, Math.min(100, Number(softwareDim) || 100));
    const channel = (shift) => Math.min(255, Math.floor((((value >>> shift) & 0xff) * 100 + dim / 2) / dim));
    const r = channel(0), g = channel(8), b = channel(16);
    return `#${[r, g, b].map((v) => v.toString(16).padStart(2, "0")).join("").toUpperCase()}`;
  }

  function customSceneColors(preset) {
    const controllers = Array.isArray(preset.controllers) ? preset.controllers : [];
    const savedColors = (c) => {
      const colorMode = c?.color_mode ?? c?.ColorMode;
      const raw = colorMode === 2 ? (c?.mode_colors || c?.ModeColors || []) : (c?.led_colors || c?.LedColors || []);
      const intent = c?.color_intent || c?.ColorIntent;
      const matches = intent?.version === 1 && intent.color_mode === colorMode
        && intent.mode_name === (c?.mode_name || c?.ModeName)
        && Array.isArray(intent.raw) && intent.raw.length === raw.length
        && intent.raw.every((value, index) => value === raw[index]);
      const flags = c?.flags ?? c?.Flags ?? 0;
      const dim = colorMode === 1 && !(flags & 16) ? (c?.ram_dim_pct ?? c?.RamDimPct ?? 100) : 100;
      return raw.map((value, index) => {
        const target = matches ? intent.targets?.[index] : null;
        return Number.isInteger(target) && target >= 0 && target <= 0xFFFFFF
          ? packedColorToHex(target) : packedColorToHex(value, dim);
      }).filter(Boolean);
    };
    const mb = controllers.find((c) => /Z890|GAMING|AORUS/i.test(c.name || c.Name || "")) || controllers[0];
    const rams = controllers.filter((c) => c !== mb);
    const mbHex = savedColors(mb)[0] || "#818B9A";
    // Sample the length of the strip instead of showing several near-identical adjacent LEDs.
    const ramHex = rams.flatMap(controller => {
      const colors = savedColors(controller);
      if (new Set(colors).size < 2) return colors.slice(0, 1);
      return colors.length > 2 ? [colors[0], colors[Math.floor(colors.length / 2)], colors.at(-1)] : colors;
    }).filter(Boolean);
    return {
      front: [mbHex, mbHex, mbHex],
      rear: mbHex,
      cpu: mbHex,
      ram: ramHex.length ? ramHex : [mbHex, mbHex],
    };
  }

  function customSceneBehavior(preset) {
    const names = (preset.controllers || []).map((c) => c.mode_name || c.ModeName || "");
    if (names.some((name) => /wave|rainbow|cycle|spectrum/i.test(name))) return "wave";
    if (names.some((name) => /breathing/i.test(name))) return "breathing";
    if ((preset.controllers || []).some(controller => new Set(controller.led_colors || controller.LedColors || []).size > 1)) return "gradient";
    return "static";
  }

  function builtinSceneColors(preset) {
    const palette = state.data?.scene_palettes?.find((item) => item.id === preset.id);
    // Automatic spectrum modes are generated by hardware, not fixed RGB values.
    const board = palette?.board_color || (preset.mode === "wave" ? "#5EC8FF" : "#8995A3");
    const ram = palette?.ram_color || (preset.mode === "wave" ? "#D4A0E8" : board);
    return { front: [board], rear: board, cpu: board, ram: palette?.ram_gradient?.length ? palette.ram_gradient : [ram, ram] };
  }

  function sceneArtSvg(preset, custom = false) {
    const layeredArtwork = {"peach_cloud":[0,0],"deep_sea":[1,0],"rose_nebula":[2,0],"jade_stream":[0,1],"autumn_glow":[1,1],"rain_neon":[2,1],"opal":[0,2],"mountain_haze":[1,2],"candlelight":[2,2],"pine_wind":[0,3],"moon_tide":[1,3],"velvet_night":[2,3]};
    if (!custom && layeredArtwork[preset.id]) {
      const [col,row] = layeredArtwork[preset.id];
      return `<svg viewBox="0 0 432 260" preserveAspectRatio="xMidYMid slice" aria-hidden="true"><image href="assets/scene-atlas-5.webp" x="${-col*432}" y="${-row*288-14}" width="1296" height="1152"/></svg>`;
    }
    const seasonalArtwork = {"bamboo":[0,0],"glacier":[1,0],"iris":[0,1],"terracotta":[1,1],"crimson_moon":[0,2],"tide":[1,2],"firefly":[0,3],"starlit":[1,3]};
    if (!custom && seasonalArtwork[preset.id]) {
      const [col,row] = seasonalArtwork[preset.id];
      return `<svg viewBox="0 0 543 327" preserveAspectRatio="xMidYMid slice" aria-hidden="true"><image href="assets/scene-atlas-4.webp" x="${-col*543}" y="${-row*362-17}" width="1086" height="1448"/></svg>`;
    }
    const sceneArtwork = {celadon:[0,0], sakura:[1,0], sand:[0,1], aurora:[1,1]};
    if (!custom && sceneArtwork[preset.id]) {
      const [col,row] = sceneArtwork[preset.id];
      return `<svg viewBox="0 0 768 448" preserveAspectRatio="xMidYMid slice" aria-hidden="true"><image href="assets/scene-atlas-3.webp" x="${-col*768}" y="${-row*512-32}" width="1536" height="1024"/></svg>`;
    }
    const newArtwork = { mist_dawn: [0, 0], forest_calm: [1, 0], afterglow: [0, 1], blue_hour: [1, 1] };
    if (!custom && newArtwork[preset.id]) {
      const [col, row] = newArtwork[preset.id];
      return `<svg viewBox="0 0 768 429" preserveAspectRatio="xMidYMid slice" aria-hidden="true"><image href="assets/scene-atlas-2.webp" x="${-col * 768}" y="${-row * 512 - 41}" width="1536" height="1024"/></svg>`;
    }
    const artwork = {
      moonlight: [0, 0], amber_warm: [1, 0],
      ocean_static: [0, 1], wave_rainbow: [1, 1],
      prism_wave: [0, 2], cyber_duo: [1, 2],
    };
    if (!custom && artwork[preset.id]) {
      const [col, row] = artwork[preset.id];
      const left = -79 - col * 768;
      const top = -row * 341;
      return `<svg viewBox="0 0 610 341" preserveAspectRatio="xMidYMid slice" aria-hidden="true"><image href="assets/scene-atlas.webp" x="${left}" y="${top}" width="1536" height="1024"/></svg>`;
    }
    const colors = custom ? customSceneColors(preset) : builtinSceneColors(preset);
    const behavior = custom ? customSceneBehavior(preset) : (preset.mode || "static");
    const tones = ["#394550", colors.front[0], colors.ram[0] || colors.cpu, "#f1f4f4"];
    const gradientId = `scene_${String(preset.id).replace(/[^a-zA-Z0-9_]/g, "_")}`;
    const shimmer = behavior === "wave"
      ? `<path d="M-8 44C13 15 27 22 41 35S70 56 96 20" fill="none" stroke="${tones[3]}" stroke-width="1.1" opacity=".52"/>`
      : behavior === "breathing"
      ? `<circle cx="44" cy="31" r="16" fill="none" stroke="${tones[3]}" stroke-width=".7" opacity=".24"/>`
      : "";
    return `
      <svg viewBox="0 0 88 66" preserveAspectRatio="none" aria-hidden="true">
        <defs>
          <linearGradient id="${gradientId}" x1="0" y1="1" x2="1" y2="0"><stop stop-color="${tones[0]}"/><stop offset=".58" stop-color="${tones[1]}"/><stop offset="1" stop-color="${tones[2]}"/></linearGradient>
          <radialGradient id="${gradientId}_light"><stop stop-color="${tones[3]}" stop-opacity=".8"/><stop offset="1" stop-color="${tones[3]}" stop-opacity="0"/></radialGradient>
        </defs>
        <rect width="88" height="66" fill="url(#${gradientId})"/>
        <ellipse cx="${behavior === "breathing" ? 45 : 62}" cy="20" rx="35" ry="30" fill="url(#${gradientId}_light)"/>
        <path d="M0 50C11 41 19 45 31 39C45 31 51 42 62 40C73 39 81 32 88 31V66H0Z" fill="${tones[0]}" opacity=".23"/>
        <path d="M0 57C13 51 22 57 35 50C48 43 54 53 65 51C75 49 82 46 88 47V66H0Z" fill="${tones[0]}" opacity=".32"/>
        <path d="M4 52C28 44 39 47 56 43S76 37 85 38" fill="none" stroke="${tones[3]}" stroke-width=".55" opacity=".28"/>
        ${shimmer}
      </svg>`;
  }

  function updateSceneNavigation() {
    const row = $("presetGrid");
    const maxScroll = Math.max(0, row.scrollWidth - row.clientWidth);
    $("scenePrevBtn").disabled = row.scrollLeft <= 1;
    $("sceneNextBtn").disabled = row.scrollLeft >= maxScroll - 1;
  }

  function sceneSupported(id) {
    return !BUILTIN_PRESETS.find(preset => preset.id === id)?.requiresPalette
      || !!state.data?.scene_palettes?.some(palette => palette.id === id);
  }

  function sceneMessage(message) {
    const status = $("galleryStatus");
    status.textContent = status.title = message;
    status.classList.toggle("hidden", !message);
    if (message && $("sceneLibraryModal").classList.contains("hidden")) showToast(message);
  }

  function undoSource() {
    const prev = state.previousScene, sync = state.data?.sync;
    return sync?.has_undo && prev && prev.signature === sync.undo_signature && presetById(prev.id) ? prev : null;
  }

  function renderUndo() {
    const button = $("galleryUndoBtn");
    const available = state.data?.connected && state.data.controllers?.length && state.data.sync?.has_undo;
    if (!available && button === document.activeElement) $("closeSceneLibraryBtn").focus({ preventScroll: true });
    button.classList.toggle("hidden", !available);
    const prev = undoSource();
    const name = prev && !prev.adjusted && prev.id !== state.activePreset && presetById(prev.id).name;
    const text = name ? `回到${name}` : "撤销上一步";
    $("galleryUndoLabel").textContent = button.title = text;
  }

  async function recoverSceneReadback(error) {
    try {
      state.data = await invoke("get_studio_state");
      reconcileRememberedScene();
    } catch {
      state.data = { ...state.data, connected: false, controllers: [], error: String(error) };
      reconcileRememberedScene();
    }
    renderAll();
    sceneMessage(String(error));
  }

  async function undoLighting() {
    if (state.sceneApplying || !state.data?.sync?.has_undo) return;
    state.sceneApplying = "undo";
    reflectScenePending();
    sceneMessage("");
    try {
      await waitForModeIdle();
      const previous = undoSource();
      state.data = await invoke("undo_last");
      const success = reportAction(state.data, "", sceneMessage);
      if (success && previous && state.data.lighting_signature === previous.signature) {
        rememberActiveScene(previous.id, previous.adjusted);
      } else if (actionChangedAny(state.data)) clearPreset();
      else reconcileRememberedScene();
      if (success && $("sceneLibraryModal").classList.contains("hidden")) showToast("已撤销上一步");
      renderAll();
    } catch (error) {
      await recoverSceneReadback(error);
    } finally {
      state.sceneApplying = null;
      reflectScenePending();
    }
  }

  function reflectScenePending() {
    const pending = state.sceneApplying;
    $("allScenesBtn").inert = !!pending && $("sceneLibraryModal").classList.contains("hidden");
    // Native disabled removes keyboard focus. Gate commands and mark only the busy card.
    for (const row of [$("presetGrid"), $("sceneLibraryGrid")]) {
      row.setAttribute("aria-busy", String(!!pending));
      const button = row._buttons?.get(pending) || row.querySelector(".is-applying .scene-tile-main");
      if (button) {
        button.closest(".scene-tile").classList.toggle("is-applying", !!pending);
        button.setAttribute("aria-busy", String(!!pending));
      }
    }
    $("galleryUndoBtn").setAttribute("aria-disabled", String(!!pending));
    ["targetSeg", "ramSeg", "blinkBtn", "masterSlider", "openModes", "openColor", "addSceneBtn", "settingsBtn"]
      .forEach((id) => { $(id).inert = !!pending; });
    document.querySelector(".dock").inert = !!pending;
  }

  function populateSceneCollection(row, customs, available, signature, inLibrary) {
    const scrollLeft = row.scrollLeft;
    row._sceneSignature = signature;
    row._buttons = new Map();
    row._selected = state.activePreset;
    row.innerHTML = "";

    const makeTile = (preset, custom) => {
      const tile = document.createElement("div");
      tile.className = `scene-tile${custom ? " is-custom" : ""}${state.activePreset === preset.id ? " playing" : ""}`;
      const main = document.createElement("button");
      main.type = "button";
      main.className = "scene-tile-main";
      main.dataset.sceneId = preset.id;
      row._buttons.set(preset.id, main);
      const supported = sceneSupported(preset.id);
      main.disabled = !available || !supported;
      const behavior = custom ? customSceneBehavior(preset) : (preset.mode || "static");
      const sceneColors = custom ? customSceneColors(preset) : builtinSceneColors(preset);
      const sceneColor = sceneColors.front[0];
      main.style.setProperty("--scene-color", sceneColor);
      main.title = behavior === "wave" ? "图片表示氛围，动态色彩由设备产生" : `图片表示氛围；目标配色：主板 ${sceneColors.front[0]} · 内存 ${[...new Set(sceneColors.ram)].join(" → ")}。实际光色因设备而异`;
      const behaviorLabel = behavior === "wave" ? "流动，实际色彩由设备产生" : behavior === "breathing" ? "呼吸" : behavior === "gradient" ? "内存静态渐变" : "常亮";
      const paletteLabel = behavior === "wave" ? "" : `，主板目标色 ${sceneColors.front[0]}，内存目标色 ${[...new Set(sceneColors.ram)].join("、")}`;
      main.setAttribute("aria-label", `${custom ? "已存设备" : "整机"}场景 ${preset.name}，${behaviorLabel}${paletteLabel}`);
      main.setAttribute("aria-pressed", String(state.activePreset === preset.id));

      const art = document.createElement("span");
      art.className = "tile-art";
      art.innerHTML = sceneArtSvg(preset, custom);
      const wash = document.createElement("span");
      wash.className = "scene-wash";
      wash.setAttribute("aria-hidden", "true");
      wash.style.background = behavior === "wave"
        ? "linear-gradient(110deg, #5EC8FF, #A78BFA, #F472B6)"
        : `linear-gradient(110deg, ${sceneColors.front[0]}, ${sceneColors.ram.join(", ")})`;
      art.appendChild(wash);
      const palette = document.createElement("span");
      palette.className = `scene-palette${behavior === "wave" ? " is-spectrum" : ""}`;
      palette.setAttribute("aria-hidden", "true");
      if (behavior !== "wave") {
        [...new Set([sceneColors.front[0], ...sceneColors.ram].filter(Boolean))].slice(0, 4).forEach((color) => {
          const dot = document.createElement("i");
          dot.style.backgroundColor = color;
          palette.appendChild(dot);
        });
      }
      art.appendChild(palette);
      const progress = document.createElement("span");
      progress.className = "scene-progress";
      progress.setAttribute("aria-hidden", "true");
      art.appendChild(progress);
      const name = document.createElement("span");
      name.className = "tile-name";
      name.textContent = preset.name;
      if (behavior === "wave" || behavior === "breathing") name.dataset.kind = behavior === "wave" ? "流动" : "呼吸";
      main.append(art, name);
      if (available && !supported) {
        main.title = "请在设置中更新系统后台，以使用此场景";
        main.setAttribute("aria-label", `${preset.name}，更新系统后台后可用`);
      }
      main.addEventListener("click", async () => {
        if (state.sceneApplying) return;
        state.sceneApplying = preset.id;
        reflectScenePending();
        sceneMessage("");
        try {
          await waitForModeIdle();
          state.zoneIdx = null;
          const previous = currentScene();
          state.data = await invoke("apply_preset", { presetId: preset.id });
          state.previousScene = previous;
          if (reportAction(state.data, "", sceneMessage)) rememberActiveScene(preset.id);
          else reconcileRememberedScene();
          renderAll();
          if (inLibrary && state.activePreset === preset.id) {
            $("presetGrid")._buttons.get(preset.id)?.scrollIntoView({ block: "nearest", inline: "nearest",
              behavior: window.matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth" });
          }
        } catch (error) {
          await recoverSceneReadback("切换失败，" + (error?.message || String(error)));
        } finally {
          state.sceneApplying = null;
          reflectScenePending();
        }
      });
      tile.appendChild(main);

      if (custom) {
        const manage = document.createElement("button");
        manage.type = "button";
        manage.className = "tile-del";
        manage.textContent = "⋯";
        manage.title = "管理场景";
        manage.setAttribute("aria-label", `管理场景 ${preset.name}`);
        manage.addEventListener("click", (ev) => {
          ev.stopPropagation();
          if (state.sceneApplying) return;
          if (inLibrary) closeSceneLibrary();
          openManagePreset(preset);
        });
        tile.appendChild(manage);
      }
      row.appendChild(tile);
    };

    const curatedOrder = ["peach_cloud", "deep_sea", "rose_nebula", "jade_stream", "autumn_glow", "rain_neon", "opal", "mountain_haze", "candlelight", "pine_wind", "moon_tide", "velvet_night", "bamboo", "glacier", "iris", "terracotta", "crimson_moon", "tide", "firefly", "starlit", "celadon", "sakura", "afterglow", "sand", "aurora", "blue_hour", "moonlight", "amber_warm", "ocean_static", "mist_dawn", "forest_calm", "cyber_duo", "wave_rainbow", "prism_wave"];
    curatedOrder.map((id) => BUILTIN_PRESETS.find((preset) => preset.id === id)).filter(Boolean).forEach((preset) => makeTile(preset, false));
    customs.forEach((preset) => makeTile(preset, true));

    const add = document.createElement("button");
    add.type = "button";
    add.className = "scene-tile is-add";
    add.disabled = !available;
    add.innerHTML = `<span class="tile-art"><span class="plus">+</span></span><span class="tile-name">存为场景</span>`;
    add.addEventListener("click", () => { if (state.sceneApplying) return; if (inLibrary) closeSceneLibrary(); openPresetModal(); });
    row.appendChild(add);
    if (!inLibrary) row.scrollLeft = scrollLeft;
  }

  function renderScenes() {
    const row = $("presetGrid");
    const customs = (state.data && state.data.prefs && state.data.prefs.custom_presets) || [];
    const available = !!state.data?.connected && !!state.data.controllers?.length;
    const signature = JSON.stringify([customs, available, state.data?.scene_palettes]);
    const library = $("sceneLibraryGrid");
    const open = !$("sceneLibraryModal").classList.contains("hidden");
    const rebuild = open && library._sceneSignature !== signature;
    const scrollTop = rebuild ? library.scrollTop : 0;
    for (const collection of open ? [row, library] : [row]) {
      if (collection._sceneSignature !== signature) {
        populateSceneCollection(collection, customs, available, signature, collection === library);
        if (collection === row) updateSceneNavigation();
      } else if (collection._selected !== state.activePreset) {
        for (const id of [collection._selected, state.activePreset]) {
          const button = collection._buttons.get(id);
          if (!button) continue;
          const active = id === state.activePreset;
          button.setAttribute("aria-pressed", String(active));
          button.closest(".scene-tile").classList.toggle("playing", active);
        }
        collection._selected = state.activePreset;
      }
    }
    if (!open) return;
    renderUndo();
    const devices = state.data?.controllers || [];
    sceneLibrary?.refresh({ preset: presetById(state.activePreset || state.adjustedPreset),
      adjusted: !!state.adjustedPreset, strip: targetStrip(devices), fallback: effectLabel(devices),
      gradient: staticGradient(devices), rebuild });
    if (rebuild) library.scrollTop = scrollTop;
  }

  /* ================= master brightness & rows ================= */

  function currentBrightness(primary, m) {
    if (!primary || !m || primary.is_off) return null;
    if (m.has_brightness) return m.brightness_pct;
    if (primary.role === "ram" && m.color_mode === 1) return primary.ram_dim_pct ?? 100;
    return null;
  }

  function adjustableTargets(field) {
    const { ids } = getActiveTargets();
    const targets = ((state.data && state.data.controllers) || []).filter((controller) => ids.includes(controller.id));
    const supported = targets.flatMap((controller) => {
      const mode = activeModeOf(controller);
      if (!mode || controller.is_off) return [];
      let value = null;
      if (field === "brightness_pct") value = currentBrightness(controller, mode);
      else if (field === "speed_pct" && mode.has_speed) value = mode.speed_pct;
      else if (field === "direction" && mode.has_direction) value = mode.direction;
      return Number.isFinite(value) ? [{ controller, value }] : [];
    });
    const minimum = field === "brightness_pct" ? supported.reduce((floor, { controller }) => {
      const mode = activeModeOf(controller);
      if (controller.role === "ram" && !mode.has_brightness) return Math.max(floor, 5);
      if (mode.has_brightness && mode.brightness_min === 0 && mode.brightness_max > 0) {
        // The SDK rounds to integer hardware steps. Keep the lowest position lit.
        return Math.max(floor, Math.ceil(50 / mode.brightness_max));
      }
      return floor;
    }, 0) : 0;
    return {
      targets,
      supported,
      mixed: supported.length > 1 && new Set(supported.map((item) => item.value)).size > 1,
      partial: supported.length > 0 && supported.length < targets.length,
      minimum,
    };
  }

  function paintRangeProgress(input, value) {
    const min = Number(input.min) || 0;
    const max = Number(input.max) || 100;
    const position = max > min ? Math.max(0, Math.min(100, (value - min) * 100 / (max - min))) : 0;
    input.style.setProperty("--pct", `${position}%`);
  }

  function renderAdjustableRange(input, output, info, label) {
    const connected = !!state.data?.connected;
    const available = connected && info.supported.length > 0;
    // A marked thumb remains operable in the mixed state; the output and range
    // band describe the real values rather than claiming a shared brightness.
    const ordered = info.supported.map((item) => item.value).sort((a, b) => a - b);
    const value = info.mixed ? ordered[Math.floor(ordered.length / 2)] : (ordered[0] ?? 0);
    const count = `${info.supported.length}/${info.targets.length}`;
    const detail = !connected ? "设备未连接"
      : !available ? `当前灯效不支持调节${label}`
      : info.partial ? `仅 ${count} 台设备支持调节${label}`
      : info.mixed ? `各设备${label}不同，调整后将统一` : `${label} ${Math.round(value)}%`;
    const valueText = !available ? detail
      : `${info.mixed ? `各设备${label}不同，调整后将统一` : `${label} ${Math.round(value)}%`}${info.partial ? `；${detail}` : ""}${info.minimum > 1 ? `；最低 ${info.minimum}%` : ""}`;
    input.disabled = !available;
    input.min = String(info.minimum);
    input.title = valueText;
    input.setAttribute("aria-valuetext", valueText);
    if (input.dataset.editing !== "true") {
      input.classList.toggle("is-mixed", info.mixed);
      const span = 100 - info.minimum || 1;
      input.style.setProperty("--mix-min", `${((ordered[0] ?? 0) - info.minimum) / span * 100}%`);
      input.style.setProperty("--mix-max", `${((ordered.at(-1) ?? 0) - info.minimum) / span * 100}%`);
      input.value = value;
      paintRangeProgress(input, value);
      output.innerHTML = !available ? "—" : info.mixed ? `${Math.round(ordered[0])}–${Math.round(ordered.at(-1))}<span class="unit">%</span>` : `${Math.round(value)}<span class="unit">%</span>`;
    }
  }

  function renderMaster() {
    const info = adjustableTargets("brightness_pct");
    $("masterDetail").textContent = !state.data?.connected ? ""
      : !info.supported.length ? "当前灯效不可调"
      : info.partial ? `${info.supported.length}/${info.targets.length} 可调`
      : info.mixed ? "拖动以统一" : info.minimum > 1 ? `最低 ${info.minimum}%` : "";
    const { primary, isGlobal } = getActiveTargets();
    const { rams } = getDevicesByRole();
    const label = !primary || isGlobal ? "亮度" : primary.role === "motherboard" ? "主板与风扇亮度"
      : state.data.prefs.ram_sync === false && rams.length > 1 ? `内存 ${rams.indexOf(primary) + 1} 亮度` : "内存亮度";
    $("masterLabel").textContent = label;
    $("masterSlider").setAttribute("aria-label", label);
    renderAdjustableRange($("masterSlider"), $("statusBri"), info, "亮度");
  }

  function renderRows() {
    const { primary, ids } = getActiveTargets();
    const m = activeModeOf(primary);
    const targets = ((state.data && state.data.controllers) || []).filter((c) => ids.includes(c.id));
    $("rowModeName").textContent = primary ? effectLabel(targets) : "—";
    const zone = state.zoneIdx !== null && primary && primary.role === "motherboard"
      ? primary.zones.find((z) => z.index === state.zoneIdx)
      : null;
    const hex = zone ? zone.color_hex : (m ? m.color_hex : "#5EC8FF");
    const showHex = m && (m.color_mode === 1 || m.color_mode === 2);
    const visible = zone ? [zone.color_hex] : targets.flatMap(c => {
      const colors = targetColors(c);
      return colors.length ? colors : [c.is_off ? "off" : "auto"];
    });
    const multi = new Set(visible).size > 1;
    const row = $("rowColorText");
    row.textContent = multi ? (targets.every(hasRamGradient) ? "内存渐变" : "多种配色")
      : primary?.is_off ? "已关闭" : (showHex ? visible[0] || hex : (m ? "自动配色" : "—"));
    row.classList.toggle("has-strip", !zone && targets.some(hasRamGradient));
    if (row.classList.contains("has-strip")) row.style.setProperty("--target-strip", targetStrip(targets));
  }

  /* ================= modes screen ================= */

  function modeGroup(mode) {
    const name = mode.name.toLowerCase();
    if (name.includes("off")) return "off";
    if (name === "static" || name === "direct") return "solid";
    if (/Wave|Rainbow|Cycle|Spectrum/i.test(mode.name)) return "flow";
    return "dynamic";
  }

  function modeIconSvg(mode) {
    const group = modeGroup(mode);
    if (group === "off") return `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v8"/><path d="M7.2 5.8a8 8 0 1 0 9.6 0"/></svg>`;
    if (mode.name.toLowerCase() === "direct") return `<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="7" cy="7" r="1.4"/><circle cx="17" cy="7" r="1.4"/><circle cx="7" cy="17" r="1.4"/><circle cx="17" cy="17" r="1.4"/></svg>`;
    if (group === "solid") return `<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="5.2"/></svg>`;
    if (group === "flow") return `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 8c3-4 6 4 9 0s6 4 9 0"/><path d="M3 15c3-4 6 4 9 0s6 4 9 0"/></svg>`;
    if (/double.*flash/i.test(mode.name)) return `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M2 16h3V7h4v9h6V7h4v9h3"/></svg>`;
    if (/flash/i.test(mode.name)) return `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M2 16h7V7h6v9h7"/></svg>`;
    return `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 12h3l2.5-6 4 12 2.5-6H21"/></svg>`;
  }

  function previewLightGroup(controllers) {
    const colors = [];
    let automatic = false;
    controllers.filter((c) => !c.is_off).forEach((controller) => {
      const mode = activeModeOf(controller);
      if (mode?.color_mode === 0) { automatic = true; return; }
      colors.push(...targetColors(controller));
    });
    const unique = [...new Set(colors)];
    const paint = automatic ? "conic-gradient(#85c9dd,#ab9ddb,#e8a1bb,#edb37a,#85c9dd)"
      : unique.length > 1 ? `conic-gradient(${unique.concat(unique[0]).join(",")})` : (unique[0] || "#68717e");
    return { colors: unique, automatic, paint, color: unique[0] || "#91B8E0" };
  }

  function updateModeOverflow() {
    const list = $("modeList");
    list.classList.toggle("can-scroll-down", list.scrollHeight > list.clientHeight + list.scrollTop + 2);
    const chips = $("zoneChips");
    chips.classList.toggle("has-after", chips.scrollWidth > chips.clientWidth + chips.scrollLeft + 2);
    chips.classList.toggle("has-before", chips.scrollLeft > 2);
    const zones = $("zoneMgrList");
    zones.classList.toggle("can-scroll-down", zones.scrollHeight > zones.clientHeight + zones.scrollTop + 2);
  }

  function renderModesScreen() {
    const { mb, rams } = getDevicesByRole();
    const { primary, ids, isGlobal } = getActiveTargets();
    if (!primary) {
      state.zoneMgrOpen = false;
      $("screenTitle").textContent = "灯效设置";
      $("screenModes").querySelector(".sub-head").classList.remove("hidden");
      $("advancedSettings").classList.remove("hidden");
      $("modesTargetLabel").textContent = "设备未连接";
      $("modesCurrent").textContent = "";
      $("zoneChips").classList.add("hidden");
      $("modeContext").classList.add("hidden");
      $("modeShowcase").classList.add("hidden");
      $("dynamicsSection").classList.add("hidden");
      $("zoneManager").classList.add("hidden");
      $("manageZonesBtn").disabled = true;
      const list = $("modeList");
      list.classList.remove("hidden", "compact");
      list._modeSignature = null;
      list.textContent = "连接灯控服务后，可选择设备灯效。";
      list.classList.add("mode-empty");
      return;
    }

    $("modesTargetLabel").textContent = isGlobal
      ? "整机联动"
      : (primary.role === "ram" ? "内存" : "主板与风扇");
    const selectedControllers = ((state.data && state.data.controllers) || []).filter((controller) => ids.includes(controller.id));
    const currentLabels = selectedControllers.map((controller) => controller.is_off ? "已关闭" : (activeModeOf(controller)?.label_zh || "—"));
    const gradient = staticGradient(selectedControllers);
    $("modesCurrent").textContent = gradient ? "多色常亮" : new Set(currentLabels).size > 1 ? "多种灯效" : (currentLabels[0] || "暂无灯效");
    $("manageZonesBtn").disabled = !mb;
    $("manageZonesBtn").title = mb ? "整理主板接口" : "未检测到主板";
    if (state.zoneMgrOpen && !mb) {
      state.zoneMgrOpen = false;
      showToast("主板已断开，无法整理接口");
    }
    $("screenTitle").textContent = state.zoneMgrOpen ? "接口管理" : "灯效设置";
    $("screenModes").querySelector(".sub-head").classList.toggle("hidden", state.zoneMgrOpen);
    $("advancedSettings").classList.toggle("hidden", state.zoneMgrOpen);

    const chips = $("zoneChips");
    const chipsContext = JSON.stringify([primary.id, isGlobal]);
    const chipsScroll = chips._context === chipsContext ? chips.scrollLeft : 0;
    const focusedZone = chips.contains(document.activeElement) ? document.activeElement.dataset.zone : null;
    const showZones = !state.zoneMgrOpen && !isGlobal && primary.role === "motherboard" && primary.zones.length > 0;
    chips.classList.toggle("hidden", !showZones);
    chips.innerHTML = "";
    if (showZones) {
      const whole = document.createElement("button");
      whole.type = "button";
      whole.className = `ch-strip ${state.zoneIdx === null ? "active" : ""}`;
      whole.dataset.zone = "all";
      whole.textContent = "整板";
      whole.setAttribute("aria-pressed", String(state.zoneIdx === null));
      whole.addEventListener("click", () => {
        state.zoneIdx = null;
        renderAll(false);
      });
      chips.appendChild(whole);
      primary.zones.filter((z) => !z.hidden).forEach((z) => {
        const b = document.createElement("button");
        b.type = "button";
        b.className = `ch-strip ${state.zoneIdx === z.index ? "active" : ""}`;
        b.dataset.zone = String(z.index);
        b.setAttribute("aria-pressed", String(state.zoneIdx === z.index));
        const led = document.createElement("span");
        led.className = "ch-led";
        led.style.setProperty("--dot", z.color_hex);
        const txt = document.createElement("span");
        txt.textContent = z.label_zh;
        b.append(led, txt);
        b.addEventListener("click", () => {
          state.zoneIdx = z.index;
          renderAll(false);
        });
        chips.appendChild(b);
      });
    }
    chips._context = chipsContext;
    chips.scrollLeft = chipsScroll;
    if (focusedZone !== null) [...chips.children].find((button) => button.dataset.zone === focusedZone)?.focus({ preventScroll: true });

    $("zoneManager").classList.toggle("hidden", !state.zoneMgrOpen);
    $("modeShowcase").classList.toggle("hidden", state.zoneMgrOpen);
    $("modeList").classList.toggle("hidden", state.zoneMgrOpen);
    $("dynamicsSection").classList.toggle("hidden", state.zoneMgrOpen);
    if (state.zoneMgrOpen) {
      $("modeContext").classList.add("hidden");
      renderZoneManager(mb);
      return;
    }

    const list = $("modeList");
    list.classList.remove("mode-empty");
    const listScroll = state.screen === "modes" ? list.scrollTop : state.scroll.modes;
    const currentM = activeModeOf(primary);
    const selectedModes = selectedControllers.map((controller) => (activeModeOf(controller)?.name || "").toLowerCase());
    const mixedModes = selectedModes.length > 1 && new Set(selectedModes).size > 1;
    const showcase = $("modeShowcase");
    const allOff = selectedControllers.every((controller) => controller.is_off);
    const automatic = !mixedModes && currentM?.color_mode === 0;
    const modeName = (currentM?.name || "").toLowerCase();
    showcase.dataset.effect = allOff ? "off" : mixedModes ? "mixed" : automatic ? "spectrum" : modeName;
    // Keep role identity separate from colour deduplication: a board's second
    // zone must never become the memory preview, even when colours match.
    const boards = selectedControllers.filter((c) => c.role === "motherboard");
    const memories = selectedControllers.filter((c) => c.role === "ram");
    const firstGroup = boards.length ? boards : memories.length ? memories : selectedControllers;
    const secondGroup = boards.length ? memories : [];
    const outer = previewLightGroup(firstGroup);
    const inner = previewLightGroup(secondGroup);
    showcase.style.setProperty("--light-a", outer.color);
    showcase.style.setProperty("--light-b", inner.color);
    showcase.style.setProperty("--orbit-a", outer.paint);
    showcase.style.setProperty("--orbit-b", inner.paint);
    showcase.querySelector(".light-orbit.inner").classList.toggle("hidden", !secondGroup.length);
    list.style.setProperty("--light-a", outer.color);
    $("modeShowcaseTitle").textContent = allOff ? "灯光已关闭" : mixedModes ? "多种灯效" : gradient ? "多色常亮" : (currentM?.label_zh || "设备灯效");
    const previews = [{ name: boards.length ? "主板与风扇" : memories.length ? "内存" : "设备", ...outer },
      ...(secondGroup.length ? [{ name: "内存", ...inner }] : [])];
    showcase.setAttribute("aria-label", `${$("modeShowcaseTitle").textContent}；${previews.map((p) => `${p.name}：${p.automatic ? "设备自动配色" : p.colors.join("、") || "已关闭"}`).join("；")}`);
    const paletteSignature = JSON.stringify([previews, allOff]);
    if ($("modePalette")._signature !== paletteSignature) {
      $("modePalette")._signature = paletteSignature;
      $("modePalette").replaceChildren(...(allOff ? [] : previews).map((preview) => {
        const swatch = document.createElement("span");
        swatch.style.setProperty("--swatch", preview.paint);
        swatch.textContent = preview.name;
        swatch.title = preview.automatic ? "设备自动配色" : preview.colors.join("、") || "已关闭";
        return swatch;
      }));
    }
    const candidates = isGlobal
      ? primary.modes.filter((mm) => ["static", "breathing", "flashing", "direct"].includes(mm.name.toLowerCase())
        && selectedControllers.every((controller) => controller.modes.some((mode) => mode.name.toLowerCase() === mm.name.toLowerCase())))
      : primary.modes;
    list.classList.toggle("compact", candidates.length > 0 && candidates.length <= 4);
    list.style.setProperty("--mode-columns", String(candidates.length === 4 ? 2 : Math.min(3, candidates.length || 1)));
    list.classList.toggle("mode-empty", candidates.length === 0);
    const showContext = isGlobal && mixedModes && candidates.length > 0 && candidates.length <= 4;
    const context = $("modeContext");
    context.classList.toggle("hidden", !showContext);
    if (showContext) {
      const items = [...selectedControllers].sort((a, b) => Number(b.role === "motherboard") - Number(a.role === "motherboard"));
      const details = items.map((controller) => ({
        name: controller.role === "motherboard" ? "主板与风扇"
          : controller.role === "ram" ? (rams.length > 1 ? `内存 ${rams.findIndex((ram) => ram.id === controller.id) + 1}` : "内存")
          : (controller.friendly_name || controller.name),
        mode: controller.is_off ? "已关闭" : staticGradient([controller]) ? "多色常亮" : (activeModeOf(controller)?.label_zh || "—"),
      }));
      const contextList = $("modeContextList");
      const contextSignature = JSON.stringify(details);
      if (contextList._signature !== contextSignature) {
        contextList._signature = contextSignature;
        contextList.replaceChildren(...details.map((detail) => {
          const row = document.createElement("div");
          row.className = "mode-context-row";
          const name = document.createElement("span");
          const mode = document.createElement("span");
          name.textContent = detail.name;
          mode.textContent = detail.mode;
          row.append(name, mode);
          return row;
        }));
      }
    }
    const groups = [
      ["solid", "纯色"],
      ["dynamic", "动态"],
      ["flow", "流动"],
      ["off", "开关"],
    ];

    const contextKey = JSON.stringify([isGlobal, ids]);
    const signature = JSON.stringify([contextKey, selectedModes, currentM?.index, gradient,
      candidates.map((mode) => [mode.index, mode.name, mode.label_zh, mode.color_mode])]);
    if (list._modeSignature !== signature) {
      const focusedName = document.activeElement?.closest?.(".mode-row")?.dataset.modeName;
      const previousScroll = list._modeContext === contextKey ? listScroll : 0;
      list.innerHTML = "";
      groups.forEach(([key, label]) => {
        const modes = candidates.filter((mm) => modeGroup(mm) === key);
        if (modes.length === 0) return;
        const title = document.createElement("div");
        title.className = "mode-group-title";
        title.textContent = label;
        list.appendChild(title);
        modes.forEach((mm) => {
          const rowBtn = document.createElement("button");
          rowBtn.type = "button";
          const isCurrent = !mixedModes && !!currentM && currentM.index === mm.index;
          rowBtn.className = `mode-row${isCurrent ? " active" : ""}`;
          rowBtn.dataset.modeName = mm.name;
          rowBtn.dataset.effect = mm.name.toLowerCase();
          rowBtn.setAttribute("role", "option");
          rowBtn.setAttribute("aria-selected", String(isCurrent));
          rowBtn.innerHTML = `<span class="m-icon">${modeIconSvg(mm)}</span><span class="m-label"></span>${isCurrent ? '<span class="m-tag" aria-hidden="true">✓</span>' : ""}`;
          rowBtn.title = isCurrent && gradient ? "多色常亮" : mm.label_zh;
          rowBtn.querySelector(".m-label").textContent = rowBtn.title;
          rowBtn.addEventListener("click", async () => {
            if (state.modeApplying || state.sceneApplying) return;
            const returnFocus = document.activeElement === rowBtn;
            state.modeApplying = true;
            $("backBtn").disabled = true;
            list.inert = true;
            list.setAttribute("aria-busy", "true");
            rowBtn.classList.add("is-applying");
            $("dynamicsSection").inert = true;
            document.querySelector(".dock").inert = true;
            const isDirect = mm.name.toLowerCase() === "direct";
            if (!isDirect) state.zoneIdx = null;
            const { ids } = getActiveTargets();
            try {
              await waitForModeIdle();
              state.data = await invoke("apply_mode", {
                req: {
                  device_ids: ids,
                  mode_name: ids.length > 1 ? mm.name : undefined,
                  mode_index: ids.length > 1 ? undefined : mm.index,
                  preserve_current_color: mm.color_mode > 0 && !(isDirect && state.zoneIdx !== null),
                  zone_index: !isGlobal && isDirect && state.zoneIdx !== null ? state.zoneIdx : undefined,
                  record_undo: true,
                },
              });
              reportAction(state.data);
              if (actionChangedAny(state.data)) clearPreset();
              renderAll(true);
            } catch (e) {
              showToast("切换模式失败: " + String(e));
            } finally {
              state.modeApplying = false;
              $("backBtn").disabled = false;
              list.inert = false;
              list.setAttribute("aria-busy", "false");
              rowBtn.classList.remove("is-applying");
              $("dynamicsSection").inert = !!state.sceneApplying;
              document.querySelector(".dock").inert = !!state.sceneApplying;
              if (returnFocus && state.screen === "modes" && !document.querySelector(".modal-backdrop:not(.hidden)")) {
                [...list.querySelectorAll(".mode-row")].find((button) => button.dataset.modeName === mm.name)?.focus({ preventScroll: true });
              }
            }
          });
          list.appendChild(rowBtn);
        });
      });
      if (!candidates.length) list.textContent = isGlobal ? "暂无可统一切换的常用灯效，可分别设置设备。" : "设备未提供可用灯效。";
      list._modeSignature = signature;
      list._modeContext = contextKey;
      list.scrollTop = previousScroll;
      if (state.screen === "modes" && previousScroll === 0) {
        const activeRow = list.querySelector(".mode-row.active");
        if (activeRow) {
          const listBox = list.getBoundingClientRect();
          const rowBox = activeRow.getBoundingClientRect();
          const target = list.scrollTop + rowBox.top - listBox.top - list.clientHeight * 0.38;
          list.scrollTop = Math.max(0, target);
        }
      }
      if (focusedName) [...list.querySelectorAll(".mode-row")].find((row) => row.dataset.modeName === focusedName)?.focus({ preventScroll: true });
    }

    const speedInfo = adjustableTargets("speed_pct");
    const directionInfo = adjustableTargets("direction");
    const brightnessInfo = adjustableTargets("brightness_pct");
    const showSpd = speedInfo.supported.length > 0;
    const showDir = directionInfo.supported.length > 0;
    const showBri = brightnessInfo.supported.length > 0;
    const describeScope = (rowId, info) => {
      const label = $(rowId).querySelector(".dyn-label");
      label.dataset.count = info.partial ? `${info.supported.length}/${info.targets.length}` : "";
      label.title = info.partial ? `仅 ${info.supported.length}/${info.targets.length} 台设备支持此项` : "";
    };
    $("dynamicsSection").classList.toggle("hidden", !(showSpd || showDir || showBri));
    $("spdRow").classList.toggle("hidden", !showSpd);
    if (showSpd) {
      describeScope("spdRow", speedInfo);
      renderAdjustableRange($("spdSlider"), $("spdVal"), speedInfo, "速度");
    }
    $("dirRow").classList.toggle("hidden", !showDir);
    if (showDir) {
      describeScope("dirRow", directionInfo);
      $("dirStatus").textContent = directionInfo.mixed ? "不同" : "";
      document.querySelectorAll(".dir-key").forEach((b) => {
        const active = !directionInfo.mixed && Number(b.dataset.dir) === directionInfo.supported[0].value;
        b.classList.toggle("active", active);
        b.setAttribute("aria-pressed", String(active));
      });
    }
    $("briRow").classList.toggle("hidden", !showBri);
    if (showBri) {
      describeScope("briRow", brightnessInfo);
      renderAdjustableRange($("briSlider"), $("briVal"), brightnessInfo, "亮度");
    }
    updateModeOverflow();
  }

  // Lucide icons, ISC; check/x also carry the Feather MIT notice.
  // Source 3eed6ae68ecea9ca3534f7ada9833ff9b00cd01a; see assets/vendor/lucide-LICENSE.txt.
  const INTERFACE_ICONS = {
    "pencil": '<path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z" /> <path d="m15 5 4 4" />',
    "eye": '<path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0" /> <circle cx="12" cy="12" r="3" />',
    "eye-off": '<path d="M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49" /> <path d="M14.084 14.158a3 3 0 0 1-4.242-4.242" /> <path d="M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143" /> <path d="m2 2 20 20" />',
    "check": '<path d="M20 6 9 17l-5-5" />',
    "x": '<path d="M18 6 6 18" /> <path d="m6 6 12 12" />',
    "zap": '<path d="M15.914 4a1.5 1.5 0 00-2.474-1.561l-9 9A1.5 1.5 0 005.5 14h4.002a.5.5 0 01.471.666L8.086 20a1.5 1.5 0 002.475 1.56l9-9A1.5 1.5 0 0018.5 10h-3.997a.5.5 0 01-.472-.667z" />',
  };
  function interfaceIcon(name) {
    return `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${INTERFACE_ICONS[name]}</svg>`;
  }

  function renderZoneManager(mb) {
    const list = $("zoneMgrList");
    const scroll = list.scrollTop;
    const focused = list.contains(document.activeElement) ? document.activeElement : null;
    const focusKey = focused?.closest(".zone-mgr-row")?.dataset.zoneKey;
    const focusAction = focused?.dataset.zoneAction;
    const selection = focused?.tagName === "INPUT" ? [focused.selectionStart, focused.selectionEnd] : null;
    const blocked = state.zonePrefsBusy || !!state.data.prefs_error;
    list.setAttribute("aria-busy", String(state.zonePrefsBusy));
    list.innerHTML = "";
    const rowFor = (key) => [...list.children].find((row) => row.dataset.zoneKey === key);
    const focusRow = (key, action) => rowFor(key)?.querySelector(`[data-zone-action="${action}"]`)?.focus({ preventScroll:true });
    mb.zones.forEach((z) => {
      const row = document.createElement("div");
      row.className = "zone-mgr-row";
      row.classList.toggle("is-hidden", z.hidden);
      row.dataset.zoneKey = z.key;
      const editing = state.zoneEditing?.key === z.key;
      row.classList.toggle("is-editing", editing);

      const raw = document.createElement("span");
      raw.className = "zone-raw";
      raw.textContent = `${z.raw_name} · ${z.leds_count} 灯位${z.hidden ? " · 已隐藏" : ""}`;
      raw.title = raw.textContent;
      const identity = document.createElement("div");
      identity.className = "zone-identity";
      const actions = document.createElement("div");
      actions.className = "zone-actions";
      const action = (kind, icon, label, title = label) => {
        const button = document.createElement("button");
        button.type = "button";
        button.className = "zone-action";
        button.dataset.zoneAction = kind;
        button.innerHTML = interfaceIcon(icon);
        button.setAttribute("aria-label", label);
        button.title = title;
        button.disabled = blocked;
        if (state.zonePending?.key === z.key && state.zonePending.action === kind) {
          button.classList.add("is-pending");
          button.setAttribute("aria-busy", "true");
          button.title = kind === "save" ? "正在保存名称…" : "正在更新可见性…";
        }
        actions.append(button);
        return button;
      };

      if (editing) {
        const input = document.createElement("input");
        input.type = "text";
        input.maxLength = 32;
        input.dataset.zoneAction = "name";
        input.className = "zone-alias-input";
        input.value = state.zoneEditing.draft;
        input.placeholder = z.default_label_zh;
        input.disabled = blocked;
        input.setAttribute("aria-label", `${z.raw_name} 的显示名称`);
        identity.append(input, raw);
        const save = action("save", "check", `保存 ${z.label_zh} 的名称`);
        const cancel = action("cancel", "x", "取消重命名");
        save.classList.add("zone-action-save");
        const updateSave = () => {
          save.disabled = blocked || !input.value.trim() || input.value.trim() === z.label_zh;
        };
        input.addEventListener("input", () => {
          state.zoneEditing.draft = input.value;
          updateSave();
        });
        cancel.addEventListener("click", () => {
          if (state.zonePrefsBusy) return;
          state.zoneEditing = null;
          renderZoneManager(mb);
          focusRow(z.key, "name");
        });
        save.addEventListener("click", async () => {
          if (save.disabled || state.zonePrefsBusy) return;
          state.zonePrefsBusy = true;
          state.zonePending = { key:z.key, action:"save" };
          renderZoneManager(mb);
          try {
            state.data = await invoke("update_prefs", { zoneKey:z.key, zoneAlias:input.value.trim() });
            state.zoneEditing = null;
            showToast("接口名称已更新");
          } catch (e) { showToast(String(e)); }
          finally {
            state.zonePrefsBusy = false;
            state.zonePending = null;
            renderAll(false);
            focusRow(z.key, "name");
          }
        });
        input.addEventListener("keydown", (e) => {
          if (e.isComposing) return;
          if (e.key === "Enter") { e.preventDefault(); save.click(); }
          if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); cancel.click(); }
        });
        updateSave();
      } else {
        const name = document.createElement("button");
        name.type = "button";
        name.className = "zone-name";
        name.dataset.zoneAction = "name";
        const text = document.createElement("span");
        text.textContent = z.label_zh;
        name.append(text);
        name.insertAdjacentHTML("beforeend", interfaceIcon("pencil"));
        name.setAttribute("aria-label", `重命名 ${z.label_zh}`);
        name.title = "重命名接口";
        name.disabled = blocked;
        name.addEventListener("click", () => {
          state.zoneEditing = { key:z.key, draft:z.label_zh };
          renderZoneManager(mb);
          const input = rowFor(z.key)?.querySelector("input");
          input?.focus({ preventScroll:true });
          input?.select();
        });
        identity.append(name, raw);
        const blink = action("locate", "zap", `闪灯定位 ${z.label_zh}`, "闪灯定位，完成后恢复原灯效");
        blink.disabled = z.leds_count === 0 || state.blinking || blocked;
        if (!z.leds_count) blink.title = "此接口没有可定位的灯位";
        if (state.zoneIdentifying === z.key) {
          blink.classList.add("is-identifying");
          blink.setAttribute("aria-busy", "true");
        }
        blink.addEventListener("click", async () => {
          if (state.blinking) return;
          state.blinking = true;
          state.zoneIdentifying = z.key;
          renderZoneManager(mb);
          try {
            await waitForModeIdle();
            await invoke("blink_identify", { deviceId:mb.id, zoneIndex:z.index });
            showToast("定位完成，已恢复原灯效");
          } catch (e) { showToast(String(e)); }
          finally {
            state.blinking = false;
            state.zoneIdentifying = null;
            renderZoneManager(getDevicesByRole().mb || mb);
            focusRow(z.key, "locate");
          }
        });
        const visibility = action("visibility", z.hidden ? "eye-off" : "eye", `在控制页面显示 ${z.label_zh}`, z.hidden ? "在控制页面显示" : "从控制页面隐藏，不改变灯光");
        visibility.setAttribute("aria-pressed", String(!z.hidden));
        visibility.addEventListener("click", async () => {
          if (state.zonePrefsBusy) return;
          state.zonePrefsBusy = true;
          state.zonePending = { key:z.key, action:"visibility" };
          renderZoneManager(mb);
          try {
            state.data = await invoke("update_prefs", { zoneKey:z.key, zoneHidden:!z.hidden });
          } catch (e) { showToast(String(e)); }
          finally {
            state.zonePrefsBusy = false;
            state.zonePending = null;
            renderAll(false);
            focusRow(z.key, "visibility");
          }
        });
      }
      row.append(identity, actions);
      list.append(row);
    });
    list.scrollTop = scroll;
    if (focusKey && focusAction) {
      focusRow(focusKey, focusAction);
      if (selection && document.activeElement?.tagName === "INPUT") document.activeElement.setSelectionRange(...selection);
    }
    updateModeOverflow();
  }

  /* ================= color screen ================= */

  function drawHueBar() {
    const c = $("hueCanvas");
    const ctx = c.getContext("2d");
    const g = ctx.createLinearGradient(0, 0, c.width, 0);
    ["#ff0000", "#ffff00", "#00ff00", "#00ffff", "#0000ff", "#ff00ff", "#ff0000"].forEach((col, i) => g.addColorStop(i / 6, col));
    ctx.fillStyle = g;
    ctx.fillRect(0, 0, c.width, c.height);
  }

  function drawSvPad() {
    const c = $("svCanvas");
    const renderKey = `${state.hsv.h}|${c.width}|${c.height}`;
    if (c._renderKey === renderKey) return;
    c._renderKey = renderKey;
    const ctx = c.getContext("2d");
    ctx.fillStyle = `hsl(${state.hsv.h}, 100%, 50%)`;
    ctx.fillRect(0, 0, c.width, c.height);
    const white = ctx.createLinearGradient(0, 0, c.width, 0);
    white.addColorStop(0, "rgba(255,255,255,1)");
    white.addColorStop(1, "rgba(255,255,255,0)");
    ctx.fillStyle = white;
    ctx.fillRect(0, 0, c.width, c.height);
    const black = ctx.createLinearGradient(0, 0, 0, c.height);
    black.addColorStop(0, "rgba(0,0,0,0)");
    black.addColorStop(1, "rgba(0,0,0,1)");
    ctx.fillStyle = black;
    ctx.fillRect(0, 0, c.width, c.height);
  }

  function updateColorCursors(hex) {
    drawSvPad();
    const sv = $("svCanvas");
    const cx = Math.min(sv.clientWidth - 7, Math.max(7, state.hsv.s * sv.clientWidth));
    const cy = Math.min(sv.clientHeight - 7, Math.max(7, (1 - state.hsv.v) * sv.clientHeight));
    $("svCursor").style.left = `${cx}px`;
    $("svCursor").style.top = `${cy}px`;
    $("hueThumb").style.left = `${(state.hsv.h / 360) * $("hueCanvas").clientWidth}px`;
    $("hueCanvas").setAttribute("aria-valuenow", String(Math.round(state.hsv.h)));
    $("hueCanvas").setAttribute("aria-valuetext", `${Math.round(state.hsv.h)} 度`);
    $("svCanvas").setAttribute("aria-label", `饱和度与明度取色板，当前饱和度 ${Math.round(state.hsv.s * 100)}%，明度 ${Math.round(state.hsv.v * 100)}%，使用方向键调整`);
    $("colorPreviewDot").style.background = hex;
    $("colorPreviewDot").style.color = hex;
    $("hexInput").value = hex;
    $("hexInput").dataset.lastValid = hex;
    $("rgbReadout").textContent = hexToRgbText(hex);
    document.querySelectorAll(".swatch").forEach((el) => {
      const selected = el.dataset.hex === hex.toUpperCase();
      el.classList.toggle("active", selected);
      el.setAttribute("aria-pressed", String(selected));
    });
  }

  function buildSwatches() {
    const grid = $("swatchGrid");
    grid.innerHTML = "";
    SWATCHES.forEach((hex) => {
      const b = document.createElement("button");
      b.type = "button";
      b.className = "swatch";
      b.dataset.hex = hex;
      b.style.background = hex;
      b.title = hex;
      b.setAttribute("aria-label", `颜色 ${hex}`);
      b.addEventListener("click", () => {
        state.hsv = hexToHsv(hex);
        updateColorCursors(hex);
        sendColorChange(hex, true);
      });
      grid.appendChild(b);
    });
  }

  function renderColorScreen() {
    const { primary, ids, isGlobal } = getActiveTargets();
    const currentM = activeModeOf(primary);
    const zone = !isGlobal && primary?.role === "motherboard" && state.zoneIdx !== null ? primary.zones.find((z) => z.index === state.zoneIdx) : null;
    const needsDirect = !!zone && currentM?.name !== "Direct";
    const acceptsColor = !!(currentM && (currentM.color_mode === 1 || currentM.color_mode === 2) && primary && !primary.is_off && !needsDirect);

    const { rams } = getDevicesByRole();
    $("screenTitle").textContent = !primary ? "调色板" : isGlobal ? "调色 · 整机" : zone
      ? `调色 · ${zone.label_zh}`
      : primary && primary.role === "ram"
        ? `调色 · ${ids.length > 1 ? "全部内存" : rams.length > 1 ? `内存 ${rams.findIndex((c) => c.id === primary.id) + 1}` : "内存"}`
        : "调色 · 主板与风扇";
    $("screenTitle").title = $("screenTitle").textContent;
    const targets = (state.data?.controllers || []).filter(c => ids.includes(c.id));
    const colors = zone ? [zone.color_hex] : targets.flatMap(c => c.is_off ? ["off"]
      : activeModeOf(c)?.color_mode === 0 ? ["auto"] : targetColors(c));
    const gradient = !zone && targets.some(hasRamGradient);
    const note = $("colorMixedNote");
    note.textContent = gradient ? "当前为内存渐变，选色将改为单色" : "当前为多种配色，调整后统一";
    note.classList.toggle("has-strip", gradient);
    if (gradient) note.style.setProperty("--target-strip", targetStrip(targets));
    note.classList.toggle("hidden", !acceptsColor || new Set(colors).size < 2);

    $("colorBlock").classList.toggle("hidden", !acceptsColor);
    $("autoColorNote").classList.toggle("hidden", acceptsColor);
    if (!acceptsColor) {
      $("autoColorTitle").textContent = !primary ? "设备未连接" : needsDirect ? "单独调节灯区" : primary.is_off ? "灯光已关闭" : "当前灯效不支持直接调色";
      $("autoColorText").textContent = !primary ? "连接灯控服务后，可在这里调色。" : needsDirect
        ? "主板需要切换为分区逐灯模式，才能调整所选灯区。"
        : "切换到纯色常亮后，可在这里精确调色。";
      $("toStaticBtn").textContent = needsDirect ? "切换为分区逐灯" : "切换为纯色常亮";
      $("toStaticBtn").disabled = !primary || !state.data?.connected;
      return;
    }

    const activeHex = zone ? zone.color_hex : (currentM.color_hex || "#5EC8FF");
    const colorContext = JSON.stringify([ids, zone?.index ?? null]);
    // Exact RGB readback confirms the chosen colour. Retain the user's HSV
    // position, especially hue at zero saturation where RGB has no hue.
    if (state.colorContext !== colorContext || hsvToHex(state.hsv.h, state.hsv.s, state.hsv.v) !== activeHex.toUpperCase()) {
      state.hsv = hexToHsv(activeHex);
    }
    state.colorContext = colorContext;
    updateColorCursors(activeHex);
  }

  /* ================= dock ================= */

  function renderDock() {
    if (!state.data) return;
    const { sync, connected, error, controllers, prefs_error: prefsError } = state.data;
    const saveError = sync.memory_error;
    if (saveError && saveError !== state.memoryErrorShown) showToast(saveError);
    state.memoryErrorShown = saveError || null;
    renderStartupRecovery(sync);
    document.body.classList.toggle("is-display-off", sync.display_state === 0);
    $("retryConnectionBtn").classList.toggle("hidden", connected);
    const available = connected && controllers.length > 0;
    $("hwCaption").textContent = connected ? `${controllers.length} 个设备` : "";

    $("autoSyncSwitch").setAttribute("aria-checked", String(!sync.paused));
    $("autoSyncSettingsSwitch").setAttribute("aria-checked", String(!sync.paused));
    $("syncTitle").textContent = sync.paused ? "随屏关灯已暂停" : "随屏关灯";
    $("syncSub").textContent = sync.paused
      ? "手动控灯模式"
      : "屏幕关闭时自动关灯";

    const allOff = controllers.length > 0 && controllers.every((c) => c.is_off);
    $("quickOffBtn").textContent = allOff || sync.turned_off_by_sync ? "恢复开灯" : "关灯";
    $("quickOffBtn").disabled = !available;
    $("addSceneBtn").disabled = !available;
    $("replacePresetBtn").disabled = !available;
    $("openColor").disabled = !available || !getActiveTargets().primary;
    $("blinkBtn").disabled = !available || !getActiveTargets().primary || state.blinking;
    const targetCount = getActiveTargets().ids.length;
    const identifyLabel = targetCount > 1 ? `同时闪灯定位 ${targetCount} 个设备` : "闪灯定位当前设备";
    $("blinkBtn").setAttribute("aria-label", identifyLabel);
    $("blinkBtn").title = `${identifyLabel}，完成后恢复原灯效`;
    $("undoBtn").disabled = !available;
    $("undoBtn").classList.toggle("hidden", !sync.has_undo);

    $("connLed").classList.toggle("err", !connected || !!prefsError);
    $("connLed").title = !connected ? (error || "服务未连接") : (prefsError || "灯控服务正常");
    $("connLabel").textContent = !connected ? "未连接" : "设置异常";
    $("connLabel").title = prefsError || error || "";
    $("connLabel").classList.toggle("hidden", connected && !prefsError);

  }

  function renderAll() {
    renderAppearance();
    renderLightingSettings();
    renderTargetSeg();
    renderDock();
    renderLightWindow();
    renderScreen();
  }

  /* ================= wiring ================= */

  function closeSceneLibrary() {
    $("sceneLibraryModal").classList.add("hidden");
    $("allScenesBtn").focus({ preventScroll: true });
  }

  function openPresetModal() {
    const modal = $("presetModal");
    const nameIn = $("presetNameInput");
    state.modalReturnFocus = document.activeElement;
    nameIn.value = "";
    $("confirmPresetBtn").disabled = true;
    modal.classList.remove("hidden");
    requestAnimationFrame(() => nameIn.focus());
  }

  function closePresetModal() {
    if (state.savingPreset) return;
    const modal = $("presetModal");
    if (modal.classList.contains("hidden")) return;
    modal.classList.add("hidden");
    if (state.modalReturnFocus && document.contains(state.modalReturnFocus)) {
      state.modalReturnFocus.focus({ preventScroll: true });
    }
  }

  function openManagePreset(preset) {
    state.managePresetId = preset.id;
    state.manageAction = null;
    state.manageReturnFocus = document.activeElement;
    $("managePresetName").value = preset.name;
    $("managePresetTitle").textContent = "管理场景";
    $("managePresetModal").querySelector(".manage-box").classList.remove("is-confirming");
    $("confirmManageBtn").classList.remove("is-destructive");
    $("manageConfirm").classList.add("hidden");
    $("managePresetModal").classList.remove("hidden");
    updateManageNameState();
    requestAnimationFrame(() => $("managePresetName").focus());
  }

  function closeManagePreset() {
    if (state.manageBusy) return;
    $("managePresetModal").classList.add("hidden");
    $("manageConfirm").classList.add("hidden");
    state.managePresetId = null;
    state.manageAction = null;
    if (state.manageReturnFocus && document.contains(state.manageReturnFocus)) state.manageReturnFocus.focus({ preventScroll: true });
    else ($("addSceneBtn").disabled ? $("openModes") : $("addSceneBtn")).focus({ preventScroll: true });
  }

  function updateManageNameState() {
    const name = $("managePresetName").value.trim();
    const original = state.data?.prefs?.custom_presets?.find((p) => p.id === state.managePresetId)?.name;
    $("renamePresetBtn").disabled = state.manageBusy || !name || name === original;
  }

  function wireTargets() {
    let pending = null;
    let changing = false;
    const setTarget = async (requested) => {
      pending = requested;
      if (changing) return;
      changing = true;
      try {
        while (pending !== null) {
          const target = pending;
          pending = null;
          const oldTarget = state.target;
          const oldZone = state.zoneIdx;
          try {
            await waitForModeIdle();
            if (target === "global") {
              state.data = await invoke("update_prefs", { caseSync: true });
            } else {
              const prefs = (state.data && state.data.prefs) || {};
              state.target = target === "ram" ? "ram0" : "mb";
              state.zoneIdx = null;
              state.data = prefs.case_sync ? await invoke("update_prefs", { caseSync: false }) : state.data;
            }
            renderAll(true);
          } catch (error) {
            state.target = oldTarget;
            state.zoneIdx = oldZone;
            showToast(String(error));
            renderAll(true);
          }
        }
      } finally { changing = false; }
    };
    document.querySelectorAll("#targetSeg button").forEach((b) => {
      b.addEventListener("click", () => setTarget(b.dataset.target));
    });
    $("targetSeg").addEventListener("keydown", (event) => {
      if (!["ArrowLeft", "ArrowRight", "Home", "End"].includes(event.key)) return;
      const options = [...$("targetSeg").querySelectorAll("button:not(:disabled)")];
      if (!options.length) return;
      const current = Math.max(0, options.indexOf(document.activeElement));
      const next = event.key === "Home" ? 0 : event.key === "End" ? options.length - 1
        : (current + (event.key === "ArrowRight" ? 1 : options.length - 1)) % options.length;
      event.preventDefault();
      options[next].focus();
      options[next].click();
    });
  }

  function wireCanvasPickers() {
    const svCanvas = $("svCanvas");
    const hueCanvas = $("hueCanvas");

    const pickSv = (x, y, recordUndo, immediate, gesture) => {
      const r = svCanvas.getBoundingClientRect();
      state.hsv.s = Math.max(0, Math.min(1, (x - r.left) / r.width));
      state.hsv.v = Math.max(0.05, Math.min(1, 1 - (y - r.top) / r.height));
      const hex = hsvToHex(state.hsv.h, state.hsv.s, state.hsv.v);
      updateColorCursors(hex);
      sendColorChange(hex, recordUndo, immediate, gesture);
    };
    const pickHue = (x, recordUndo, immediate, gesture) => {
      const r = hueCanvas.getBoundingClientRect();
      state.hsv.h = Math.max(0, Math.min(359, ((x - r.left) / r.width) * 360));
      const hex = hsvToHex(state.hsv.h, state.hsv.s, state.hsv.v);
      updateColorCursors(hex);
      sendColorChange(hex, recordUndo, immediate, gesture);
    };
    const bindDrag = (el, onMove) => {
      let dragging = false;
      let gesture = null;
      el.addEventListener("pointerdown", (e) => {
        if (e.button !== 0) return;
        dragging = true;
        gesture = ++state.gestureSerial;
        el.setPointerCapture(e.pointerId);
        onMove(e.clientX, e.clientY, true, true, gesture);
      });
      el.addEventListener("pointermove", (e) => {
        if (dragging) onMove(e.clientX, e.clientY, false, false, gesture);
      });
      el.addEventListener("pointerup", (e) => {
        if (!dragging) return;
        dragging = false;
        onMove(e.clientX, e.clientY, false, true, gesture);
        gesture = null;
      });
      el.addEventListener("pointercancel", () => { dragging = false; gesture = null; });
      el.addEventListener("lostpointercapture", () => { dragging = false; gesture = null; });
    };
    bindDrag(svCanvas, pickSv);
    bindDrag(hueCanvas, (x, _y, recordUndo, immediate, gesture) => pickHue(x, recordUndo, immediate, gesture));

    svCanvas.addEventListener("keydown", (e) => {
      const step = e.shiftKey ? 0.1 : 0.01;
      if (e.key === "ArrowLeft") state.hsv.s -= step;
      else if (e.key === "ArrowRight") state.hsv.s += step;
      else if (e.key === "ArrowUp") state.hsv.v += step;
      else if (e.key === "ArrowDown") state.hsv.v -= step;
      else if (e.key === "Home") state.hsv.s = 0;
      else if (e.key === "End") state.hsv.s = 1;
      else if (e.key === "PageUp") state.hsv.v = 1;
      else if (e.key === "PageDown") state.hsv.v = 0;
      else return;
      e.preventDefault();
      state.hsv.s = Math.max(0, Math.min(1, state.hsv.s));
      state.hsv.v = Math.max(0.05, Math.min(1, state.hsv.v));
      const hex = hsvToHex(state.hsv.h, state.hsv.s, state.hsv.v);
      updateColorCursors(hex);
      sendColorChange(hex, true);
    });

    hueCanvas.addEventListener("keydown", (e) => {
      const step = e.shiftKey ? 10 : 1;
      if (e.key === "ArrowLeft" || e.key === "ArrowDown") state.hsv.h -= step;
      else if (e.key === "ArrowRight" || e.key === "ArrowUp") state.hsv.h += step;
      else if (e.key === "Home") state.hsv.h = 0;
      else if (e.key === "End") state.hsv.h = 359;
      else return;
      e.preventDefault();
      state.hsv.h = (state.hsv.h + 360) % 360;
      const hex = hsvToHex(state.hsv.h, state.hsv.s, state.hsv.v);
      updateColorCursors(hex);
      sendColorChange(hex, true);
    });

    $("hexInput").addEventListener("change", (e) => {
      let val = e.target.value.trim().toUpperCase();
      if (!val.startsWith("#")) val = "#" + val;
      if (/^#[0-9A-F]{6}$/.test(val)) {
        state.hsv = hexToHsv(val);
        updateColorCursors(val);
        sendColorChange(val, true);
      } else {
        updateColorCursors(e.target.dataset.lastValid || "#5EC8FF");
        showToast("请输入 6 位十六进制颜色，例如 #5EC8FF");
      }
    });
  }

  function wireControls() {
    $("closeBtn").addEventListener("click", () => {
      if (hasTauri) invoke("close_main_window").catch(() => {});
    });

    const titlebar = $("titlebar");
    titlebar.addEventListener("pointerdown", (e) => {
      if (e.button !== 0) return;
      if (e.target.closest("button")) return;
      if (hasTauri) invoke("drag_main_window").catch(() => {});
    });

    $("backBtn").addEventListener("click", () => {
      if (state.screen === "modes" && state.zoneMgrOpen) {
        state.zoneMgrOpen = false;
        renderAll(false);
      } else showScreen("main");
    });
    $("retryConnectionBtn").addEventListener("click", async () => {
      const button = $("retryConnectionBtn");
      button.disabled = true;
      button.textContent = "正在连接…";
      try {
        await waitForModeIdle();
        state.data = await invoke("get_studio_state");
        reconcileRememberedScene();
        renderAll();
        showToast(state.data.connected ? "已连接灯控服务" : "仍无法连接，请检查 OpenRGB 服务");
      } catch (error) {
        showToast(`连接失败：${error}`);
      } finally {
        button.disabled = false;
        button.textContent = "重试连接";
      }
    });
    const sceneLibraryModal = $("sceneLibraryModal");
    $("allScenesBtn").addEventListener("click", () => {
      $("toast").classList.add("hidden");
      sceneLibraryModal.classList.remove("hidden");
      sceneMessage("");
      renderScenes();
      requestAnimationFrame(() => $("closeSceneLibraryBtn").focus());
    });
    $("sceneInfoBtn").addEventListener("click", () => {
      const open = $("sceneInfoBtn").getAttribute("aria-expanded") !== "true";
      $("sceneInfoBtn").setAttribute("aria-expanded", String(open));
      $("sceneLibraryHint").classList.toggle("hidden", !open);
    });
    $("closeSceneLibraryBtn").addEventListener("click", closeSceneLibrary);
    sceneLibraryModal.addEventListener("pointerdown", (event) => { if (event.target === sceneLibraryModal) closeSceneLibrary(); });
    sceneLibraryModal.addEventListener("keydown", (event) => {
      if (event.key === "Escape") { event.preventDefault(); closeSceneLibrary(); return; }
      if (event.key !== "Tab") return;
      const focusable = [...sceneLibraryModal.querySelectorAll("button:not(:disabled)")].filter(button => button.offsetParent !== null);
      if (!focusable.length) return;
      if (event.shiftKey && document.activeElement === focusable[0]) { event.preventDefault(); focusable[focusable.length - 1].focus(); }
      else if (!event.shiftKey && document.activeElement === focusable[focusable.length - 1]) { event.preventDefault(); focusable[0].focus(); }
    });
    const appearanceModal = $("appearanceModal");
    const closeAppearance = () => {
      window.LunivraSelect?.close();
      appearanceModal.classList.add("hidden");
      $("settingsBtn").focus({ preventScroll: true });
    };
    $("settingsBtn").addEventListener("click", () => {
      appearanceModal.classList.remove("hidden");
      refreshStartup();
      refreshLightingSettings();
      requestAnimationFrame(() => focusSetting($("appearanceSelect").disabled ? "closeAppearanceBtn" : "appearanceSelect"));
    });
    $("closeAppearanceBtn").addEventListener("click", closeAppearance);
    appearanceModal.addEventListener("pointerdown", (event) => { if (event.target === appearanceModal) closeAppearance(); });
    appearanceModal.addEventListener("keydown", (event) => {
      if (event.key === "Escape") { event.preventDefault(); closeAppearance(); return; }
      if (event.key !== "Tab") return;
      const focusable = [...appearanceModal.querySelectorAll("button:not(:disabled), select:not(:disabled)")].filter((el) => el.getClientRects().length);
      if (!focusable.length) return;
      if (event.shiftKey && document.activeElement === focusable[0]) { event.preventDefault(); focusable[focusable.length - 1].focus(); }
      else if (!event.shiftKey && document.activeElement === focusable[focusable.length - 1]) { event.preventDefault(); focusable[0].focus(); }
    });
    const setDisplayPreference = async (values) => {
      if (state.settingsInFlight) return;
      const focused = document.activeElement;
      state.settingsInFlight = true;
      renderAppearance();
      try {
        await waitForModeIdle();
        state.data = await invoke("update_prefs", values);
        renderAll();
      } catch (error) { showToast(`无法保存外观设置：${error}`); }
      finally {
        state.settingsInFlight = false;
        renderAppearance();
        if (!appearanceModal.classList.contains("hidden") && focused?.isConnected && !focused.disabled) focused.focus({ preventScroll: true });
      }
    };
    $("appearanceSelect").addEventListener("change", () => setDisplayPreference({ appearance: $("appearanceSelect").value }));
    $("motionSwitch").addEventListener("click", () => setDisplayPreference({ previewMotion: state.data?.prefs?.preview_motion === false }));
    $("startupSwitch").addEventListener("click", () => toggleStartup());
    $("startupRetryBtn").addEventListener("click", () => {
      if (state.startup?.enabled && (state.startup.error || state.startup.needs_update)) toggleStartup(true);
      else refreshStartup();
    });
    $("startupLightingSelect").addEventListener("change", () => saveStartupLighting(false));
    $("updateStartupLightingBtn").addEventListener("click", () => saveStartupLighting(true));
    $("lightingRetryBtn").addEventListener("click", refreshLightingSettings);
    window.addEventListener("focus", () => {
      if (!appearanceModal.classList.contains("hidden")) { refreshStartup(); refreshLightingSettings(); }
    });
    $("openModes").addEventListener("click", () => {
      state.returnFocus = $("openModes");
      showScreen("modes");
    });
    $("openColor").addEventListener("click", () => {
      state.returnFocus = $("openColor");
      showScreen("color");
    });

    $("presetGrid").addEventListener("scroll", () => {
      state.scroll.scenes = $("presetGrid").scrollLeft;
      updateSceneNavigation();
    }, { passive: true });
    const scrollScenes = (left) => $("presetGrid").scrollBy({
      left,
      behavior: window.matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth",
    });
    const pageWidth = () => {
      const grid = $("presetGrid");
      return grid.children.length > 3 ? grid.children[3].offsetLeft - grid.firstElementChild.offsetLeft : grid.clientWidth;
    };
    $("scenePrevBtn").addEventListener("click", () => scrollScenes(-pageWidth()));
    $("sceneNextBtn").addEventListener("click", () => scrollScenes(pageWidth()));
    window.addEventListener("resize", updateSceneNavigation, { passive: true });
    window.addEventListener("resize", updateModeOverflow, { passive: true });
    window.addEventListener("resize", () => {
      if (state.screen === "color" && !$("colorBlock").classList.contains("hidden")) updateColorCursors(hsvToHex(state.hsv.h, state.hsv.s, state.hsv.v));
    }, { passive: true });
    $("zoneChips").addEventListener("scroll", updateModeOverflow, { passive: true });
    $("zoneMgrList").addEventListener("scroll", updateModeOverflow, { passive: true });
    $("addSceneBtn").addEventListener("click", openPresetModal);
    $("modeList").addEventListener("scroll", () => {
      state.scroll.modes = $("modeList").scrollTop;
      updateModeOverflow();
    }, { passive: true });
    $("modeList").addEventListener("keydown", (e) => {
      if (!["ArrowDown", "ArrowUp", "ArrowLeft", "ArrowRight", "Home", "End"].includes(e.key)) return;
      const rows = [...$("modeList").querySelectorAll(".mode-row")];
      if (rows.length === 0) return;
      e.preventDefault();
      const current = rows.indexOf(document.activeElement);
      let next = current;
      if (e.key === "ArrowDown" || e.key === "ArrowRight") next = current < 0 ? 0 : (current + 1) % rows.length;
      else if (e.key === "ArrowUp" || e.key === "ArrowLeft") next = current < 0 ? rows.length - 1 : (current - 1 + rows.length) % rows.length;
      else if (e.key === "Home") next = 0;
      else next = rows.length - 1;
      rows[next].focus({ preventScroll: false });
    });

    $("blinkBtn").addEventListener("click", async () => {
      const { primary, ids } = getActiveTargets();
      if (!primary || state.blinking) return;
      const btn = $("blinkBtn");
      state.blinking = true;
      btn.disabled = true;
      showToast("正在闪烁定位…");
      try {
        await waitForModeIdle();
        if (ids.length > 1) await invoke("blink_identify_group", { deviceIds: ids });
        else await invoke("blink_identify", {
          deviceId: primary.id,
          zoneIndex: primary.role === "motherboard" ? state.zoneIdx : null,
        });
        showToast("定位完成，已恢复原灯效");
      } catch (e) {
        showToast(String(e));
      } finally {
        state.blinking = false;
        btn.disabled = !state.data?.connected || !getActiveTargets().primary;
      }
    });

    const bindRange = (input, field, output) => {
      let gesture = null;
      let lastValue = null;
      const send = (commit) => {
        const eligible = adjustableTargets(field).supported.map((item) => item.controller.id);
        if (!eligible.length) {
          input.dataset.editing = "false";
          gesture = null;
          showToast("当前灯效不支持此项调整");
          renderScreen();
          return;
        }
        const first = gesture === null;
        if (first) {
          gesture = ++state.gestureSerial;
          if (field !== "brightness_pct") clearPreset();
        }
        const value = Number(input.value);
        input.classList.remove("is-mixed");
        paintRangeProgress(input, value);
        output.innerHTML = `${value}<span class="unit">%</span>`;
        if (commit && !first && value === lastValue) {
          clearTimeout(state.throttleTimer);
          state.throttleTimer = null;
          flushModeRequest();
          gesture = null;
          return;
        }
        sendModeThrottled({ device_ids: eligible, [field]: value, record_undo: first }, first || commit, gesture);
        lastValue = value;
        if (commit) gesture = null;
      };
      input.addEventListener("input", () => { input.dataset.editing = "true"; send(false); });
      const finishEditing = () => {
        input.dataset.editing = "false";
        if (!state.modeInFlight && state.modeQueue.length === 0) renderScreen();
      };
      input.addEventListener("change", () => { send(true); finishEditing(); });
      input.addEventListener("blur", () => { if (gesture !== null) send(true); finishEditing(); });
      // Selecting the existing starting value still needs to unify mixed values,
      // even though a native range would not emit an input/change event.
      const commitUnchangedMixed = () => {
        if (!input.disabled && input.classList.contains("is-mixed")) {
          input.dataset.editing = "true";
          send(true);
          finishEditing();
        }
      };
      input.addEventListener("pointerup", commitUnchangedMixed);
      input.addEventListener("keyup", (event) => {
        if (["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "PageUp", "PageDown", "Home", "End"].includes(event.key)) {
          commitUnchangedMixed();
        }
      });
    };
    bindRange($("masterSlider"), "brightness_pct", $("statusBri"));
    bindRange($("briSlider"), "brightness_pct", $("briVal"));
    bindRange($("spdSlider"), "speed_pct", $("spdVal"));

    document.querySelectorAll(".dir-key").forEach((b) => {
      b.addEventListener("click", () => {
        const ids = adjustableTargets("direction").supported.map((item) => item.controller.id);
        if (!ids.length) { showToast("当前灯效不支持调整方向"); return; }
        clearPreset();
        $("dirStatus").textContent = "";
        document.querySelectorAll(".dir-key").forEach((x) => {
          x.classList.toggle("active", x === b);
          x.setAttribute("aria-pressed", String(x === b));
        });
        sendModeThrottled({ device_ids: ids, direction: Number(b.dataset.dir), record_undo: true }, true);
      });
    });

    $("manageZonesBtn").addEventListener("click", () => {
      $("advancedSettings").open = false;
      state.zoneMgrOpen = true;
      renderAll(false);
    });

    const toggleScreenSync = async () => {
      if ($("autoSyncSettingsSwitch").disabled) return;
      $("autoSyncSettingsSwitch").disabled = true;
      $("autoSyncSwitch").disabled = true;
      try {
        const curPaused = !!(state.data && state.data.sync && state.data.sync.paused);
        state.data = await invoke("toggle_sync_paused", { paused: !curPaused });
        renderDock();
      } catch (e) {
        showToast(String(e));
      } finally {
        $("autoSyncSettingsSwitch").disabled = false;
        $("autoSyncSwitch").disabled = false;
      }
    };
    $("autoSyncSwitch").addEventListener("click", toggleScreenSync);
    $("autoSyncSettingsSwitch").addEventListener("click", toggleScreenSync);

    $("retryStartupLightingBtn").addEventListener("click", async () => {
      if (state.startupRecoveryBusy || state.sceneApplying || !state.data?.sync?.startup_can_retry) return;
      state.startupRecoveryBusy = true;
      renderStartupRecovery(state.data.sync);
      try {
        await waitForModeIdle();
        state.data = await invoke("retry_startup_lighting");
        if (!state.data.sync.startup_pending) showToast("已恢复启动灯光");
      } catch (error) {
        showToast(`恢复失败：${error}`);
      } finally {
        state.startupRecoveryBusy = false;
        renderAll(true);
      }
    });

    $("quickOffBtn").addEventListener("click", async () => {
      try {
        await waitForModeIdle();
        const allOff = state.data && state.data.controllers.every((c) => c.is_off);
        const cmd = allOff || (state.data && state.data.sync.turned_off_by_sync) ? "restore_now" : "turn_off_now";
        state.data = await invoke(cmd);
        reportAction(state.data, cmd === "restore_now" ? "已发送恢复灯光指令" : "已发送关灯指令");
        if (actionChangedAny(state.data)) clearPreset();
        renderAll(true);
      } catch (e) {
        showToast("开关灯失败: " + String(e));
      }
    });

    $("undoBtn").addEventListener("click", undoLighting);
    $("galleryUndoBtn").addEventListener("click", undoLighting);

    $("toStaticBtn").addEventListener("click", async () => {
      const { primary, ids, isGlobal } = getActiveTargets();
      const zoneIndex = !isGlobal && primary?.role === "motherboard" ? state.zoneIdx : null;
      const zone = zoneIndex === null ? null : primary?.zones.find((item) => item.index === zoneIndex);
      const chosenColor = zone ? (zone.color_hex === "#000000" ? "#D8E6FF" : zone.color_hex) : undefined;
      try {
        await waitForModeIdle();
        state.data = await invoke("apply_mode", {
          req: { device_ids: ids, mode_name: zoneIndex === null ? "Static" : "Direct", zone_index: zoneIndex ?? undefined, color_hex: chosenColor, preserve_current_color: zoneIndex === null, record_undo: true },
        });
        reportAction(state.data);
        if (actionChangedAny(state.data)) clearPreset();
        renderAll(true);
      } catch (e) {
        showToast(String(e));
      }
    });

    $("restartSvcLink").addEventListener("click", async () => {
      try {
        await invoke("restart_lighting_service");
        showToast("已请求重启灯控服务，请在系统弹窗中确认");
      } catch (e) {
        showToast(String(e));
      }
    });

    $("logLink").addEventListener("click", () => invoke("open_log_file").catch((e) => showToast(String(e))));

    const modal = $("presetModal");
    const nameIn = $("presetNameInput");
    $("cancelPresetBtn").addEventListener("click", closePresetModal);
    modal.addEventListener("pointerdown", (e) => {
      if (e.target === modal) closePresetModal();
    });
    $("confirmPresetBtn").addEventListener("click", async () => {
      const name = nameIn.value.trim();
      if (state.savingPreset) return;
      if (!name) {
        nameIn.focus();
        return;
      }
      const confirmBtn = $("confirmPresetBtn");
      confirmBtn.disabled = true;
      state.savingPreset = true;
      nameIn.disabled = true;
      $("cancelPresetBtn").disabled = true;
      modal.setAttribute("aria-busy", "true");
      $("presetModalTitle").tabIndex = -1;
      $("presetModalTitle").focus();
      confirmBtn.textContent = "保存中…";
      try {
        await waitForModeIdle();
        state.data = await invoke("save_custom_preset", { name });
        state.savingPreset = false;
        closePresetModal();
        renderScenes();
        showToast(`已保存「${name}」`);
      } catch (e) {
        showToast(String(e));
      } finally {
        state.savingPreset = false;
        nameIn.disabled = false;
        $("cancelPresetBtn").disabled = false;
        modal.setAttribute("aria-busy", "false");
        confirmBtn.disabled = !nameIn.value.trim();
        confirmBtn.textContent = "保存";
        if (!modal.classList.contains("hidden")) nameIn.focus();
      }
    });

    const manageModal = $("managePresetModal");
    const setManageBusy = (busy) => {
      if (state.manageBusy === busy) return;
      state.manageBusy = busy;
      manageModal.setAttribute("aria-busy", String(busy));
      ["managePresetName", "renamePresetBtn", "replacePresetBtn", "deletePresetBtn", "confirmManageBtn", "cancelManageConfirmBtn", "closeManagePresetBtn"]
        .forEach((id) => { $(id).disabled = busy; });
      if (busy) {
        $("managePresetTitle").tabIndex = -1;
        $("managePresetTitle").focus();
      } else { renderDock(); updateManageNameState(); }
    };
    $("closeManagePresetBtn").addEventListener("click", closeManagePreset);
    $("managePresetName").addEventListener("input", updateManageNameState);
    $("managePresetName").addEventListener("keydown", (event) => {
      if (event.key === "Enter" && !state.manageAction && !state.manageBusy) {
        event.preventDefault();
        $("renamePresetBtn").click();
      }
    });
    manageModal.addEventListener("pointerdown", (event) => { if (event.target === manageModal) closeManagePreset(); });
    $("renamePresetBtn").addEventListener("click", async () => {
      if (state.manageBusy) return;
      const name = $("managePresetName").value.trim();
      if (!name) { $("managePresetName").focus(); return; }
      const button = $("renamePresetBtn");
      setManageBusy(true);
      button.textContent = "保存中…";
      try {
        await waitForModeIdle();
        state.data = await invoke("rename_custom_preset", { id: state.managePresetId, name });
        renderHeroText();
        renderScenes();
        setManageBusy(false);
        closeManagePreset();
        showToast("场景名称已保存");
      } catch (e) { showToast(String(e)); }
      finally {
        setManageBusy(false);
        button.textContent = "保存";
        if (!manageModal.classList.contains("hidden")) button.focus({ preventScroll:true });
      }
    });
    const requestManageConfirmation = (action) => {
      if (state.manageBusy) return;
      state.manageAction = action;
      const preset = state.data?.prefs?.custom_presets?.find((item) => item.id === state.managePresetId);
      $("managePresetTitle").textContent = `${action === "delete" ? "删除" : "更新"}“${preset?.name || "此场景"}”？`;
      manageModal.querySelector(".manage-box").classList.add("is-confirming");
      $("manageConfirmText").textContent = action === "delete"
        ? "删除后无法恢复这个自定义场景。"
        : "将用当前设备的灯光设置替换此场景。";
      $("confirmManageBtn").textContent = action === "delete" ? "删除" : "更新";
      $("confirmManageBtn").classList.toggle("is-destructive", action === "delete");
      $("manageConfirm").classList.remove("hidden");
      $("cancelManageConfirmBtn").focus();
    };
    $("replacePresetBtn").addEventListener("click", () => requestManageConfirmation("replace"));
    $("deletePresetBtn").addEventListener("click", () => requestManageConfirmation("delete"));
    const cancelManageConfirmation = () => {
      if (state.manageBusy) return;
      const action = state.manageAction;
      $("manageConfirm").classList.add("hidden");
      manageModal.querySelector(".manage-box").classList.remove("is-confirming");
      $("managePresetTitle").textContent = "管理场景";
      state.manageAction = null;
      updateManageNameState();
      $(action === "delete" ? "deletePresetBtn" : "replacePresetBtn").focus();
    };
    $("cancelManageConfirmBtn").addEventListener("click", cancelManageConfirmation);
    $("confirmManageBtn").addEventListener("click", async () => {
      const id = state.managePresetId;
      const action = state.manageAction;
      if (!id || !action || state.manageBusy) return;
      const button = $("confirmManageBtn");
      setManageBusy(true);
      button.textContent = action === "delete" ? "删除中…" : "更新中…";
      try {
        await waitForModeIdle();
        state.data = await invoke(action === "delete" ? "delete_custom_preset" : "update_custom_preset", { id });
        if (state.previousScene?.id === id) state.previousScene = null;
        if (action === "delete" && (state.activePreset || state.adjustedPreset) === id) clearPreset();
        // Capturing a scene and reading the devices are separate SDK operations;
        // don't claim a match if an external app changed the lights between them.
        if (action === "replace") clearPreset();
        renderScenes();
        setManageBusy(false);
        closeManagePreset();
        showToast(action === "delete" ? "场景已删除" : "场景已更新");
      } catch (e) { showToast(String(e)); }
      finally {
        setManageBusy(false);
        button.textContent = action === "delete" ? "删除" : "更新";
        if (!manageModal.classList.contains("hidden")) $("cancelManageConfirmBtn").focus({ preventScroll:true });
      }
    });
    manageModal.addEventListener("keydown", (event) => {
      if (state.manageBusy && ["Escape", "Tab"].includes(event.key)) { event.preventDefault(); return; }
      if (event.key === "Escape") { event.preventDefault(); if (state.manageAction) cancelManageConfirmation(); else closeManagePreset(); return; }
      if (event.key !== "Tab") return;
      const items = [...manageModal.querySelectorAll("button:not(:disabled), input")].filter((item) => item.offsetParent !== null);
      if (!items.length) return;
      if (event.shiftKey && document.activeElement === items[0]) { event.preventDefault(); items[items.length - 1].focus(); }
      else if (!event.shiftKey && document.activeElement === items[items.length - 1]) { event.preventDefault(); items[0].focus(); }
    });
    nameIn.addEventListener("keydown", (e) => {
      if (e.key === "Enter") $("confirmPresetBtn").click();
    });
    nameIn.addEventListener("input", () => { $("confirmPresetBtn").disabled = state.savingPreset || !nameIn.value.trim(); });
    modal.addEventListener("keydown", (e) => {
      if (state.savingPreset && ["Tab", "Escape"].includes(e.key)) { e.preventDefault(); return; }
      if (e.key === "Escape") {
        e.preventDefault();
        closePresetModal();
        return;
      }
      if (e.key !== "Tab") return;
      const focusable = [...modal.querySelectorAll("button:not(:disabled), input")];
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      if (e.shiftKey && document.activeElement === first) {
        e.preventDefault();
        last.focus();
      } else if (!e.shiftKey && document.activeElement === last) {
        e.preventDefault();
        first.focus();
      }
    });
  }

  async function init() {
    sceneLibrary = window.LunivraSceneLibrary.create({ notify: sceneMessage });
    renderAppearance();
    // Bind once. A hidden screen cancels its animation, so per-navigation
    // once-listeners would remain attached when switching quickly or reducing motion.
    document.querySelectorAll(".screen").forEach((screen) => {
      screen.addEventListener("animationend", (event) => {
        if (event.target === screen && event.animationName === "screenIn") screen.classList.remove("screen-enter");
      });
    });
    systemDark.addEventListener("change", renderAppearance);
    try {
      const cur = window.__TAURI__ && window.__TAURI__.webview && window.__TAURI__.webview.getCurrentWebview
        ? window.__TAURI__.webview.getCurrentWebview()
        : null;
      if (cur && cur.setZoom) await cur.setZoom(1);
    } catch {}
    document.addEventListener("wheel", (e) => { if (e.ctrlKey) e.preventDefault(); }, { passive: false });
    const updateActivity = () => document.body.classList.toggle("is-inactive", document.hidden || !document.hasFocus());
    document.addEventListener("visibilitychange", updateActivity);
    window.addEventListener("focus", updateActivity);
    window.addEventListener("blur", updateActivity);
    updateActivity();
    window.addEventListener("keydown", (e) => {
      if ((e.ctrlKey || e.metaKey) && ["+", "-", "=", "0"].includes(e.key)) e.preventDefault();
    });

    drawHueBar();
    buildSwatches();
    wireTargets();
    wireCanvasPickers();
    wireControls();
    try {
      state.data = await invoke("get_studio_state");
      reconcileRememberedScene();
      renderAll(true);
      if (state.activePreset || state.adjustedPreset) {
        const row = $("presetGrid");
        const selected = row._buttons.get(state.activePreset || state.adjustedPreset);
        if (selected) {
          const card = selected.getBoundingClientRect();
          const viewport = row.getBoundingClientRect();
          if (card.right > viewport.right) row.scrollLeft += card.right - viewport.right + 4;
          else if (card.left < viewport.left) row.scrollLeft += card.left - viewport.left - 4;
          updateSceneNavigation();
        }
      }
    } catch (e) {
      $("retryConnectionBtn").classList.remove("hidden");
      showToast("连接灯控服务失败: " + String(e));
    }

    if (window.__TAURI__ && window.__TAURI__.event) {
      window.__TAURI__.event.listen("sync-changed", async () => {
        state.data = await invoke("get_studio_state");
        reconcileRememberedScene();
        renderAll(true);
      });
      window.__TAURI__.event.listen("sync-error", (event) => showToast(String(event.payload)));
      window.__TAURI__.event.listen("lighting-save-error", (event) => showToast(String(event.payload)));
      window.__TAURI__.event.listen("display-state-changed", (event) => document.body.classList.toggle("is-display-off", event.payload === 0));
    }

    // Refresh once when returning to the window, rather than polling devices in
    // the background. Ignore a response superseded by an interaction in flight.
    let focusRefresh = false;
    window.addEventListener("focus", async () => {
      if (!state.data || focusRefresh || state.sceneApplying || state.modeApplying || state.modeInFlight || state.modeQueue.length
          || state.blinking || state.settingsInFlight || state.zonePrefsBusy) return;
      const previous = state.data;
      focusRefresh = true;
      try {
        const latest = await invoke("get_studio_state");
        if (state.data !== previous || state.sceneApplying || state.modeApplying || state.modeInFlight || state.modeQueue.length
            || state.blinking || state.settingsInFlight || state.zonePrefsBusy) return;
        state.data = latest;
        reconcileRememberedScene();
        renderAll();
      } catch {} finally {
        focusRefresh = false;
      }
    });
  }

  window.addEventListener("DOMContentLoaded", init);
})();
