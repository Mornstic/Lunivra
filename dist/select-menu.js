// Shared, event-driven select menus. Native selects remain the value models.
(() => {
  "use strict";
  const controls = new Map();
  let opened = null;

  function close() {
    if (!opened) return;
    opened.menu.hidden = true;
    opened.button.setAttribute("aria-expanded", "false");
    opened.button.removeAttribute("aria-activedescendant");
    opened = null;
  }

  function sync(select) {
    const control = controls.get(select);
    if (!control) return;
    control.value.textContent = select.selectedOptions[0]?.textContent || "";
    control.button.disabled = select.disabled;
    control.button.setAttribute("aria-busy", select.getAttribute("aria-busy") || "false");
    if (select.disabled && opened === control) close();
  }

  function highlight(control, index) {
    const options = [...control.menu.children];
    if (!options[index]) return;
    control.active = index;
    options.forEach((option, i) => option.classList.toggle("is-active", i === index));
    control.button.setAttribute("aria-activedescendant", options[index].id);
    options[index].scrollIntoView({ block: "nearest" });
  }

  function commit(control, index) {
    if (control.select.disabled || control.select.options[index].disabled) return;
    const changed = control.select.selectedIndex !== index;
    control.select.selectedIndex = index;
    close();
    sync(control.select);
    if (changed) control.select.dispatchEvent(new Event("change", { bubbles: true }));
  }

  function open(control) {
    if (control.select.disabled) return;
    close();
    control.menu.replaceChildren();
    [...control.select.options].forEach((source, index) => {
      const option = document.createElement("div");
      option.className = "setting-menu-option";
      option.id = `${control.select.id}Option${index}`;
      option.setAttribute("role", "option");
      option.setAttribute("aria-selected", String(index === control.select.selectedIndex));
      option.setAttribute("aria-disabled", String(source.disabled));
      const text = document.createElement("span");
      text.textContent = source.textContent;
      const check = document.createElementNS("http://www.w3.org/2000/svg", "svg");
      check.setAttribute("viewBox", "0 0 20 20");
      check.setAttribute("aria-hidden", "true");
      const path = document.createElementNS(check.namespaceURI, "path");
      path.setAttribute("d", "m5 10 3 3 7-7");
      check.append(path);
      option.append(text, check);
      option.addEventListener("pointermove", () => { if (!source.disabled) highlight(control, index); });
      option.addEventListener("click", () => commit(control, index));
      control.menu.append(option);
    });
    opened = control;
    control.button.setAttribute("aria-expanded", "true");
    control.menu.hidden = false;
    control.menu.style.visibility = "hidden";
    const anchor = control.button.getBoundingClientRect();
    control.menu.style.width = `${anchor.width}px`;
    const box = control.menu.getBoundingClientRect();
    const above = anchor.bottom + 6 + box.height > innerHeight - 12 && anchor.top > box.height + 12;
    control.menu.style.left = `${Math.max(12, Math.min(anchor.left, innerWidth - box.width - 12))}px`;
    control.menu.style.top = `${above ? anchor.top - box.height - 6 : Math.min(anchor.bottom + 6, innerHeight - box.height - 12)}px`;
    control.menu.style.transformOrigin = above ? "bottom center" : "top center";
    control.menu.style.visibility = "";
    const enabled = [...control.select.options].findIndex((option) => !option.disabled);
    if (enabled < 0) { close(); return; }
    highlight(control, Math.max(enabled, control.select.selectedIndex));
  }

  function enhance(select) {
    const label = document.querySelector(`label[for="${select.id}"]`);
    const button = document.createElement("button");
    button.type = "button";
    button.id = `${select.id}Control`;
    button.className = "setting-select";
    button.setAttribute("role", "combobox");
    button.setAttribute("aria-haspopup", "listbox");
    button.setAttribute("aria-expanded", "false");
    button.setAttribute("aria-controls", `${select.id}Menu`);
    const value = document.createElement("span");
    value.id = `${select.id}Value`;
    const icon = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    icon.setAttribute("viewBox", "0 0 24 24");
    icon.setAttribute("aria-hidden", "true");
    const path = document.createElementNS(icon.namespaceURI, "path");
    path.setAttribute("d", "m8 10 4 4 4-4");
    icon.append(path);
    button.append(value, icon);
    if (label) {
      label.id ||= `${select.id}Label`;
      label.htmlFor = button.id;
      button.setAttribute("aria-labelledby", `${label.id} ${value.id}`);
    } else { button.setAttribute("aria-label", select.getAttribute("aria-label") || "选择"); }
    if (select.hasAttribute("aria-describedby")) button.setAttribute("aria-describedby", select.getAttribute("aria-describedby"));
    const menu = document.createElement("div");
    menu.id = `${select.id}Menu`;
    menu.className = "setting-menu";
    menu.setAttribute("role", "listbox");
    menu.setAttribute("aria-labelledby", label?.id || button.id);
    menu.hidden = true;
    (select.closest('[role="dialog"]') || document.body).append(menu);
    select.hidden = true;
    select.setAttribute("aria-hidden", "true");
    select.tabIndex = -1;
    select.classList.add("setting-select-model");
    select.parentElement.classList.add("has-styled-select");
    select.after(button);
    const control = { select, button, menu, value, active: select.selectedIndex };
    controls.set(select, control);
    sync(select);
    select.addEventListener("change", () => sync(select));
    button.addEventListener("click", () => opened === control ? close() : open(control));
    button.addEventListener("blur", () => { if (opened === control) close(); });
    menu.addEventListener("pointerdown", (event) => event.preventDefault());
    button.addEventListener("keydown", (event) => {
      if (event.repeat && ["Enter", " "].includes(event.key)) { event.preventDefault(); return; }
      if (event.key === "Tab") { close(); return; }
      if (event.key === "Escape" && opened === control) {
        event.preventDefault(); event.stopPropagation(); close(); return;
      }
      if (["Enter", " "].includes(event.key)) {
        event.preventDefault();
        if (opened === control) commit(control, control.active); else open(control);
        return;
      }
      if (["ArrowDown", "ArrowUp", "Home", "End"].includes(event.key)) {
        event.preventDefault();
        if (opened !== control) { open(control); return; }
        const enabled = [...select.options].map((option, i) => option.disabled ? -1 : i).filter((i) => i >= 0);
        const current = enabled.indexOf(control.active);
        const next = event.key === "Home" ? 0 : event.key === "End" ? enabled.length - 1
          : (current + (event.key === "ArrowDown" ? 1 : -1) + enabled.length) % enabled.length;
        highlight(control, enabled[next]);
      } else if (event.key.length === 1 && !event.ctrlKey && !event.metaKey && !event.altKey) {
        const index = [...select.options].findIndex((option) => !option.disabled && option.textContent.startsWith(event.key));
        if (index >= 0) { event.preventDefault(); if (opened !== control) open(control); highlight(control, index); }
      }
    });
  }

  window.LunivraSelect = {
    sync,
    focus(id) { const select = document.getElementById(id); (controls.get(select)?.button || select)?.focus({ preventScroll: true }); },
    close,
  };
  document.addEventListener("pointerdown", (event) => {
    if (opened && !opened.button.contains(event.target) && !opened.menu.contains(event.target)) close();
  }, true);
  document.addEventListener("scroll", (event) => {
    if (opened && !opened.menu.contains(event.target)) close();
  }, true);
  window.addEventListener("blur", close);
  window.addEventListener("resize", close);
  document.addEventListener("DOMContentLoaded", () => {
    document.querySelectorAll(".appearance-select-wrap select").forEach(enhance);
  }, { once: true });
})();
