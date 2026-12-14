/**
 * Optical SDF Liquid Glass Engine
 * Builds per-element SVG squircle-bevel displacement filters (preserving true color fidelity)
 * and tracks pointer specular highlights across glass rims.
 */

const FILTER_SVG_ID = "lg-svg-defs";
let lensCounter = 0;

function ensureDefsRoot() {
  let svg = document.getElementById(FILTER_SVG_ID);
  if (svg) return svg.querySelector("defs");

  svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.id = FILTER_SVG_ID;
  svg.setAttribute("aria-hidden", "true");
  svg.style.cssText = "position:fixed;width:0;height:0;overflow:hidden;pointer-events:none;z-index:-1;";
  const defs = document.createElementNS("http://www.w3.org/2000/svg", "defs");
  svg.appendChild(defs);
  document.body.appendChild(svg);
  return defs;
}

function signedDistanceRoundedRect(px, py, halfW, halfH, radius) {
  const qx = Math.abs(px) - (halfW - radius);
  const qy = Math.abs(py) - (halfH - radius);
  return Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) + Math.min(Math.max(qx, qy), 0) - radius;
}

function smoothStep(edge0, edge1, x) {
  const t = Math.max(0, Math.min(1, (x - edge0) / (edge1 - edge0)));
  return t * t * (3 - 2 * t);
}

/**
 * Generates an optical convex-lens squircle displacement map:
 * neutral 128 in the flat interior so center text/content remains crisp,
 * smoothly curving outward along the refractive glass rim.
 */
function buildOpticalDisplacementMap(width, height, radius, bezelWidth = 22) {
  const w = Math.max(16, Math.min(960, Math.round(width)));
  const h = Math.max(16, Math.min(360, Math.round(height)));
  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;

  const ctx = canvas.getContext("2d");
  if (!ctx) return "";

  const img = ctx.createImageData(w, h);
  const data = img.data;
  const halfW = w / 2;
  const halfH = h / 2;
  const r = Math.min(radius, halfW, halfH);
  const effectiveBezel = Math.min(bezelWidth, Math.min(halfW, halfH) * 0.72);

  for (let y = 0; y < h; y += 1) {
    const py = y + 0.5 - halfH;
    for (let x = 0; x < w; x += 1) {
      const px = x + 0.5 - halfW;
      const idx = (y * w + x) * 4;
      const distIn = -signedDistanceRoundedRect(px, py, halfW, halfH, r);

      let red = 128;
      let green = 128;

      if (distIn >= 0 && distIn < effectiveBezel) {
        const eps = 1.1;
        const dx =
          signedDistanceRoundedRect(px + eps, py, halfW, halfH, r) -
          signedDistanceRoundedRect(px - eps, py, halfW, halfH, r);
        const dy =
          signedDistanceRoundedRect(px, py + eps, halfW, halfH, r) -
          signedDistanceRoundedRect(px, py - eps, halfW, halfH, r);
        const len = Math.hypot(dx, dy) || 1;

        const norm = 1 - distIn / effectiveBezel;
        const curve = smoothStep(0, 1, norm);
        const strength = Math.pow(curve, 1.5);

        red = Math.round(128 + (dx / len) * strength * 124);
        green = Math.round(128 + (dy / len) * strength * 124);
      }

      data[idx] = Math.max(0, Math.min(255, red));
      data[idx + 1] = Math.max(0, Math.min(255, green));
      data[idx + 2] = 128;
      data[idx + 3] = 255;
    }
  }

  ctx.putImageData(img, 0, 0);
  return canvas.toDataURL("image/png");
}

function createOpticalLensFilter(filterId) {
  const SVG_NS = "http://www.w3.org/2000/svg";
  const defs = ensureDefsRoot();

  const existing = document.getElementById(filterId);
  if (existing) existing.remove();

  const filter = document.createElementNS(SVG_NS, "filter");
  filter.id = filterId;
  filter.setAttribute("filterUnits", "userSpaceOnUse");
  filter.setAttribute("color-interpolation-filters", "sRGB");
  filter.setAttribute("x", "0");
  filter.setAttribute("y", "0");

  const feImg = document.createElementNS(SVG_NS, "feImage");
  feImg.setAttribute("x", "0");
  feImg.setAttribute("y", "0");
  feImg.setAttribute("preserveAspectRatio", "none");
  feImg.setAttribute("result", "dispMap");

  const disp = document.createElementNS(SVG_NS, "feDisplacementMap");
  disp.setAttribute("in", "SourceGraphic");
  disp.setAttribute("in2", "dispMap");
  disp.setAttribute("scale", "24");
  disp.setAttribute("xChannelSelector", "R");
  disp.setAttribute("yChannelSelector", "G");

  filter.append(feImg, disp);
  defs.appendChild(filter);
  return { filter, feImg };
}

const attachedSet = new WeakSet();

export function attachLiquidGlassRefraction(targetEl) {
  if (
    !targetEl ||
    attachedSet.has(targetEl) ||
    document.documentElement.classList.contains("webgl2-glass-active") ||
    document.documentElement.classList.contains("low-ram-mode")
  ) {
    return;
  }
  attachedSet.add(targetEl);

  const filterId = `lg-lens-${++lensCounter}`;
  const { filter, feImg } = createOpticalLensFilter(filterId);
  targetEl.style.setProperty("--lg-filter", `url(#${filterId})`);

  let rafPending = false;
  let lastKey = "";

  const update = () => {
    rafPending = false;
    const rect = targetEl.getBoundingClientRect();
    const w = Math.round(rect.width);
    const h = Math.round(rect.height);
    if (w <= 4 || h <= 4) return;

    const radius = Math.min(
      parseFloat(getComputedStyle(targetEl).borderTopLeftRadius) || 28,
      w / 2,
      h / 2
    );
    const key = `${w}x${h}r${Math.round(radius)}`;
    if (key === lastKey) return;
    lastKey = key;

    const bezel = Number(targetEl.dataset.lensBezel) || 22;
    const dataUrl = buildOpticalDisplacementMap(w, h, radius, bezel);
    if (!dataUrl) return;

    filter.setAttribute("width", String(w));
    filter.setAttribute("height", String(h));
    feImg.setAttribute("width", String(w));
    feImg.setAttribute("height", String(h));
    feImg.setAttribute("href", dataUrl);
  };

  const scheduleUpdate = () => {
    if (rafPending) return;
    rafPending = true;
    requestAnimationFrame(update);
  };

  scheduleUpdate();
  if (typeof ResizeObserver === "function") {
    const observer = new ResizeObserver(scheduleUpdate);
    observer.observe(targetEl);
  }
}

let pointerBound = false;

export function initLiquidGlassEngine() {
  if (
    document.documentElement.classList.contains("webgl2-glass-active") ||
    document.documentElement.classList.contains("low-ram-mode")
  ) {
    return;
  }
  document.querySelectorAll("[data-liquid-lens]").forEach((el) => attachLiquidGlassRefraction(el));

  if (!pointerBound) {
    pointerBound = true;
    let moveRaf = 0;
    let lastEvent = null;
    document.addEventListener(
      "pointermove",
      (e) => {
        if (document.documentElement.classList.contains("low-ram-mode")) return;
        lastEvent = e;
        if (moveRaf) return;
        moveRaf = requestAnimationFrame(() => {
          moveRaf = 0;
          const ev = lastEvent;
          lastEvent = null;
          const el = ev?.target?.closest?.(".glass-panel, [data-liquid-lens]");
          if (!el) return;
          const rect = el.getBoundingClientRect();
          if (rect.width <= 0 || rect.height <= 0) return;
          const px = ((ev.clientX - rect.left) / rect.width) * 100;
          const py = ((ev.clientY - rect.top) / rect.height) * 100;
          el.style.setProperty("--lg-mx", `${px.toFixed(1)}%`);
          el.style.setProperty("--lg-my", `${py.toFixed(1)}%`);
        });
      },
      { passive: true }
    );
  }
}
