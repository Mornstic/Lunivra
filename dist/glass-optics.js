/*
 * RGB displacement and blending adapted from rdev/liquid-glass-react,
 * copyright 2025 MAX ROVENSKY, MIT. The displacement image is also from that
 * project. Full notice: assets/vendor/liquid-glass-react-MIT.txt.
 */
(() => {
  "use strict";
  const NS = "http://www.w3.org/2000/svg";
  const svgElement = (tag, attributes = {}) => {
    const element = document.createElementNS(NS, tag);
    for (const [key, value] of Object.entries(attributes)) element.setAttribute(key, String(value));
    return element;
  };

  function init() {
    const control = document.getElementById("targetSeg");
    const panels = [...document.querySelectorAll(".modal-box")];
    if (!control || !window.CSS?.supports("backdrop-filter", "url(#studio-glass-optics)")) return;
    const blockers = ["(prefers-reduced-transparency: reduce)", "(prefers-contrast: more)", "(forced-colors: active)"]
      .map((query) => window.matchMedia(query));
    const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)");
    const svg = svgElement("svg", { width: 0, height: 0, "aria-hidden": "true" });
    svg.style.cssText = "position:absolute;width:0;height:0;overflow:hidden;pointer-events:none";
    const defs = svgElement("defs");
    const filter = svgElement("filter", { id: "studio-glass-optics", x: "-35%", y: "-35%", width: "170%", height: "170%", "color-interpolation-filters": "sRGB" });
    const mapImage = svgElement("feImage", { x: 0, y: 0, width: "100%", height: "100%", preserveAspectRatio: "xMidYMid slice", result: "map" });
    filter.append(mapImage, svgElement("feGaussianBlur", { in: "SourceGraphic", stdDeviation: 2, edgeMode: "duplicate", result: "source" }));
    const matrices = [
      "1 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 1 0",
      "0 0 0 0 0  0 1 0 0 0  0 0 0 0 0  0 0 0 1 0",
      "0 0 0 0 0  0 0 0 0 0  0 0 1 0 0  0 0 0 1 0",
    ];
    [-10, -10.4, -10.8].forEach((scale, index) => {
      filter.append(
        svgElement("feDisplacementMap", { in: "source", in2: "map", scale, xChannelSelector: "R", yChannelSelector: "B", result: `d${index}` }),
        svgElement("feColorMatrix", { in: `d${index}`, type: "matrix", values: matrices[index], result: `c${index}` }),
      );
    });
    filter.append(
      svgElement("feBlend", { in: "c1", in2: "c2", mode: "screen", result: "gb" }),
      svgElement("feBlend", { in: "c0", in2: "gb", mode: "screen", result: "rgb" }),
      svgElement("feGaussianBlur", { in: "rgb", stdDeviation: 0.35, result: "soft" }),
      svgElement("feColorMatrix", { in: "soft", type: "saturate", values: 1.12 }),
    );
    const panelFilter = filter.cloneNode(true);
    panelFilter.id = "studio-panel-optics";
    panelFilter.setAttribute("x", "-15%");
    panelFilter.setAttribute("y", "-20%");
    panelFilter.setAttribute("width", "130%");
    panelFilter.setAttribute("height", "140%");
    panelFilter.querySelector('feGaussianBlur[in="SourceGraphic"]').setAttribute("stdDeviation", "9");
    panelFilter.querySelectorAll("feDisplacementMap").forEach((node,index) => node.setAttribute("scale", [-14,-14.3,-14.6][index]));
    const panelMap = panelFilter.querySelector("feImage");
    // The selector sits over moving fans. A single displacement preserves its
    // optical surface without re-compositing three colour channels every frame.
    // Contextual panels keep RGB optics; opening them pauses the scene below.
    filter.setAttribute("x", "0%");
    filter.setAttribute("y", "0%");
    filter.setAttribute("width", "100%");
    filter.setAttribute("height", "100%");
    [...filter.children].forEach((node) => {
      if (node !== mapImage && !["source", "d0"].includes(node.getAttribute("result"))) node.remove();
    });
    defs.append(filter, panelFilter);
    svg.append(defs);
    document.body.append(svg);

    const image = new Image();
    const mapUrl = "assets/vendor/rdev-displacement.jpg";
    let loaded = false, pointerFrame = 0, pointerX = 25;
    const refresh = () => {
      [control,...panels].forEach((surface) => {
        if (loaded && !blockers.some((query) => query.matches)) surface.dataset.optics = "ready";
        else delete surface.dataset.optics;
      });
    };
    image.onload = () => { loaded = true; mapImage.setAttribute("href", mapUrl); panelMap.setAttribute("href", mapUrl); refresh(); };
    image.onerror = () => { loaded = false; refresh(); };
    image.src = mapUrl;
    blockers.forEach((query) => query.addEventListener("change", refresh));

    control.addEventListener("pointermove", (event) => {
      if (reducedMotion.matches || document.hidden || document.body.classList.contains("is-inactive")) return;
      const rect = control.getBoundingClientRect();
      pointerX = Math.max(0, Math.min(100, (event.clientX - rect.left) / (rect.width || 1) * 100));
      if (!pointerFrame) pointerFrame = requestAnimationFrame(() => {
        pointerFrame = 0;
        control.style.setProperty("--glass-light-x", `${pointerX}%`);
      });
    }, { passive: true });
    control.addEventListener("pointerleave", () => {
      if (pointerFrame) cancelAnimationFrame(pointerFrame);
      pointerFrame = 0;
      control.style.removeProperty("--glass-light-x");
    });
    window.addEventListener("pagehide", (event) => {
      if (event.persisted) return;
      if (pointerFrame) cancelAnimationFrame(pointerFrame);
      blockers.forEach((query) => query.removeEventListener("change", refresh));
    });
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", init, { once: true });
  else init();
})();
