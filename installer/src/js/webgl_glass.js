/**
 * Real-Time WebGL2 Living Ocean Backdrop & Chromatic SDF Liquid Glass Engine for Uns Setup
 */

const VERT_SRC = `#version 300 es
precision highp float;
in vec2 a_pos;
void main() {
  gl_Position = vec4(a_pos, 0.0, 1.0);
}`;

const FRAG_SRC = `#version 300 es
precision highp float;

uniform sampler2D u_tex;
uniform vec2 u_res;
uniform vec2 u_imgSize;
uniform float u_dpr;
uniform float u_time;
uniform vec2 u_pointer;
uniform int u_lensCount;
uniform vec4 u_rects[16];
uniform vec4 u_styles[16];

out vec4 outColor;

float sdRoundedBox(vec2 p, vec2 b, float r) {
  vec2 q = abs(p) - b + r;
  return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

vec2 sdGrad(vec2 p, vec2 b, float r) {
  float e = 1.5;
  float dx = sdRoundedBox(p + vec2(e, 0.0), b, r) - sdRoundedBox(p - vec2(e, 0.0), b, r);
  float dy = sdRoundedBox(p + vec2(0.0, e), b, r) - sdRoundedBox(p - vec2(0.0, e), b, r);
  vec2 g = vec2(dx, dy);
  float l = length(g);
  return l > 0.0001 ? g / l : vec2(0.0, -1.0);
}

vec2 coverUV(vec2 screenUV) {
  float canvasAspect = u_res.x / max(u_res.y, 1.0);
  float imgAspect = u_imgSize.x / max(u_imgSize.y, 1.0);
  vec2 uv = screenUV;
  if (canvasAspect > imgAspect) {
    float scale = imgAspect / canvasAspect;
    uv.y = (uv.y - 0.5) * scale + 0.5;
  } else {
    float scale = canvasAspect / imgAspect;
    uv.x = (uv.x - 0.5) * scale + 0.5;
  }
  return clamp(uv, 0.002, 0.998);
}

float hash21(vec2 p) {
  p = fract(p * vec2(123.34, 456.21));
  p += dot(p, p + 45.32);
  return fract(p.x * p.y);
}

/* Clearly alive nature motion: breathing zoom, pointer depth parallax, continuous waves, and fluid ripple wake */
vec2 livingMotionUV(vec2 screenUV, vec2 fragPx) {
  vec2 centered = screenUV - 0.5;
  float zoom = 1.045 + 0.018 * sin(u_time * 0.28);
  vec2 ptrNorm = (u_pointer / max(u_res, vec2(1.0))) - 0.5;
  vec2 parallax = -ptrNorm * 0.022;
  vec2 warpedUV = centered / zoom + 0.5 + parallax;

  float s1 = sin(screenUV.x * 7.5 + u_time * 0.95 + screenUV.y * 4.0);
  float s2 = cos(screenUV.y * 10.5 - u_time * 0.72 + screenUV.x * 5.5);
  float horizonBoost = 0.45 + 0.55 * smoothstep(0.2, 0.85, screenUV.y);
  vec2 flow = vec2(s1 * 0.0042 + s2 * 0.0024, s2 * 0.0046) * horizonBoost;

  vec2 dPtr = fragPx - u_pointer;
  float distPtr = length(dPtr);
  if (distPtr < 220.0 && distPtr > 1.0) {
    float falloff = pow(1.0 - distPtr / 220.0, 2.0);
    float ripple = sin(distPtr * 0.075 - u_time * 4.2) * falloff;
    flow += (dPtr / distPtr) * (ripple * 0.0048);
  }
  return (warpedUV - screenUV) + flow;
}

float ambientParticles(vec2 screenUV) {
  float glow = 0.0;
  for (int i = 0; i < 14; i++) {
    float fi = float(i);
    float speed = 0.022 + 0.014 * hash21(vec2(fi, 1.7));
    float px = fract(hash21(vec2(fi, 3.1)) + u_time * 0.006 * (mod(fi, 2.0) * 2.0 - 1.0) + 0.02 * sin(u_time * 0.5 + fi));
    float py = fract(hash21(vec2(fi, 7.9)) - u_time * speed);
    vec2 d = (screenUV - vec2(px, py)) * vec2(u_res.x / max(u_res.y, 1.0), 1.0);
    float dist = length(d);
    float size = 0.006 + 0.008 * hash21(vec2(fi, 5.3));
    float fade = smoothstep(size, 0.0, dist);
    glow += fade * (0.045 + 0.035 * sin(u_time * 1.4 + fi));
  }
  return glow;
}

vec3 sampleBlurredTex(vec2 uv, float radiusUv) {
  vec3 acc = texture(u_tex, coverUV(uv)).rgb * 0.24;
  acc += texture(u_tex, coverUV(uv + vec2(radiusUv, 0.0))).rgb * 0.11;
  acc += texture(u_tex, coverUV(uv - vec2(radiusUv, 0.0))).rgb * 0.11;
  acc += texture(u_tex, coverUV(uv + vec2(0.0, radiusUv))).rgb * 0.11;
  acc += texture(u_tex, coverUV(uv - vec2(0.0, radiusUv))).rgb * 0.11;
  acc += texture(u_tex, coverUV(uv + vec2(radiusUv * 0.72, radiusUv * 0.72))).rgb * 0.08;
  acc += texture(u_tex, coverUV(uv + vec2(-radiusUv * 0.72, radiusUv * 0.72))).rgb * 0.08;
  acc += texture(u_tex, coverUV(uv + vec2(radiusUv * 0.72, -radiusUv * 0.72))).rgb * 0.08;
  acc += texture(u_tex, coverUV(uv + vec2(-radiusUv * 0.72, -radiusUv * 0.72))).rgb * 0.08;
  return acc;
}

void main() {
  vec2 fragPx = vec2(gl_FragCoord.x / u_dpr, u_res.y - gl_FragCoord.y / u_dpr);
  vec2 screenUV = fragPx / max(u_res, vec2(1.0));
  vec2 motionUV = livingMotionUV(screenUV, fragPx);

  vec3 col = texture(u_tex, coverUV(screenUV + motionUV)).rgb * 1.02;
  col += vec3(1.0, 0.96, 0.88) * ambientParticles(screenUV);

  for (int i = 0; i < 16; i++) {
    if (i >= u_lensCount) break;
    vec4 rct = u_rects[i];
    vec4 sty = u_styles[i];
    vec2 halfB = rct.zw * 0.5;
    vec2 p = fragPx - (rct.xy + halfB);
    float rad = min(sty.x, min(halfB.x, halfB.y));
    float d = sdRoundedBox(p, halfB, rad);

    if (d < 0.5) {
      float mask = smoothstep(0.5, -1.2, d);
      float bezel = max(sty.y, 16.0);
      float rimT = clamp(1.0 - max(0.0, -d) / bezel, 0.0, 1.0);
      float dome = smoothstep(0.0, 1.0, rimT);
      vec2 normal = sdGrad(p, halfB, rad);

      float refractAmp = 0.042 * pow(dome, 1.25);
      vec2 baseUV = screenUV + motionUV * 1.15;
      float blurAmp = 0.0042;

      float disp = 0.28 * pow(rimT, 1.65);
      float red = sampleBlurredTex(baseUV - normal * refractAmp * (1.0 + disp), blurAmp).r;
      float grn = sampleBlurredTex(baseUV - normal * refractAmp, blurAmp).g;
      float blu = sampleBlurredTex(baseUV - normal * refractAmp * (1.0 - disp), blurAmp).b;
      vec3 glassCol = vec3(red, grn, blu) * 1.06;

      glassCol = mix(glassCol, vec3(0.05, 0.09, 0.16), sty.z * 0.42);

      vec2 keyDir = normalize(vec2(-0.58, -0.82));
      float topSheen = smoothstep(0.9, -0.5, p.y / max(halfB.y, 1.0)) * 0.085;
      vec2 ptrVec = normalize(u_pointer - fragPx + vec2(0.001));
      float fresnelKey = pow(max(0.0, dot(normal, keyDir)), 2.2);
      float ptrDist = length(u_pointer - fragPx);
      float ptrEdge = exp(-ptrDist / 150.0) * max(0.0, dot(normal, normalize(u_pointer - fragPx + vec2(0.001))));
      float sharpEdge = pow(rimT, 8.2);
      glassCol += vec3(1.0) * (topSheen + sharpEdge * (0.28 + 0.36 * fresnelKey + 0.24 * ptrEdge));

      col = mix(col, glassCol, mask);
    }
  }

  outColor = vec4(col, 1.0);
}`;

function compileShader(gl, type, source) {
  const sh = gl.createShader(type);
  gl.shaderSource(sh, source);
  gl.compileShader(sh);
  if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
    gl.deleteShader(sh);
    return null;
  }
  return sh;
}

export function initInstallerWebGLGlass() {
  const canvas = document.getElementById("webgl-glass-canvas");
  const imgEl = document.getElementById("app-bg-img");
  if (!canvas || !imgEl) return;

  const gl = canvas.getContext("webgl2", { alpha: false, antialias: false, powerPreference: "high-performance" });
  if (!gl) return;

  const vs = compileShader(gl, gl.VERTEX_SHADER, VERT_SRC);
  const fs = compileShader(gl, gl.FRAGMENT_SHADER, FRAG_SRC);
  if (!vs || !fs) return;

  const program = gl.createProgram();
  gl.attachShader(program, vs);
  gl.attachShader(program, fs);
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return;

  const vao = gl.createVertexArray();
  gl.bindVertexArray(vao);
  const vbo = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, -1, 1, 1, -1, 1, 1]), gl.STATIC_DRAW);
  const posLoc = gl.getAttribLocation(program, "a_pos");
  gl.enableVertexAttribArray(posLoc);
  gl.vertexAttribPointer(posLoc, 2, gl.FLOAT, false, 0, 0);

  const texture = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, texture);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);

  let texReady = false;
  let imgSize = { w: 1920, h: 1080 };
  const uploadTex = () => {
    if (!imgEl.complete || imgEl.naturalWidth <= 0) return;
    imgSize = { w: imgEl.naturalWidth, h: imgEl.naturalHeight };
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, imgEl);
    gl.generateMipmap(gl.TEXTURE_2D);
    texReady = true;
  };
  imgEl.addEventListener("load", uploadTex);
  if (imgEl.complete && imgEl.naturalWidth > 0) uploadTex();

  const locs = {
    u_tex: gl.getUniformLocation(program, "u_tex"),
    u_res: gl.getUniformLocation(program, "u_res"),
    u_imgSize: gl.getUniformLocation(program, "u_imgSize"),
    u_dpr: gl.getUniformLocation(program, "u_dpr"),
    u_time: gl.getUniformLocation(program, "u_time"),
    u_pointer: gl.getUniformLocation(program, "u_pointer"),
    u_lensCount: gl.getUniformLocation(program, "u_lensCount"),
    u_rects: gl.getUniformLocation(program, "u_rects"),
    u_styles: gl.getUniformLocation(program, "u_styles"),
  };

  const pointer = { x: window.innerWidth * 0.4, y: window.innerHeight * 0.35 };
  const target = { ...pointer };
  const cardSpring = { rx: 0, ry: 0, tx: 0, ty: 0, sx: 1, sy: 1, vrx: 0, vry: 0, vtx: 0, vty: 0, vsx: 0, vsy: 0, trx: 0, try: 0, ttx: 0, tty: 0, tsx: 1, tsy: 1 };
  const btnSprings = new WeakMap();
  const BTN_SEL = ".glass-btn-primary, .glass-btn-ghost, .glass-btn-danger, .mindful-check-pill, .info-chip, .step-item, .path-change-btn, .scene-pill-btn";
  const LENS_SEL = "[data-liquid-lens]";
  const getBtnSpring = (el) => {
    let s = btnSprings.get(el);
    if (!s) {
      s = { tx: 0, ty: 0, sx: 1, sy: 1, vtx: 0, vty: 0, vsx: 0, vsy: 0, ttx: 0, tty: 0, tsx: 1, tsy: 1 };
      btnSprings.set(el, s);
    }
    return s;
  };
  let pressedBtn = null;

  let installerCard = document.getElementById("installer-card");
  let glassPanels = [];
  let btnNodes = [];
  let lensNodes = [];
  let domDirty = true;

  const refreshDomCache = () => {
    installerCard = document.getElementById("installer-card");
    glassPanels = Array.from(document.querySelectorAll(".glass-panel"));
    btnNodes = Array.from(document.querySelectorAll(BTN_SEL));
    lensNodes = Array.from(document.querySelectorAll(LENS_SEL));
    domDirty = false;
  };
  refreshDomCache();

  if (typeof MutationObserver === "function") {
    const mo = new MutationObserver(() => {
      domDirty = true;
    });
    mo.observe(document.body, {
      childList: true,
      subtree: true,
      attributes: true,
      attributeFilter: ["class", "data-liquid-lens"],
    });
  }

  window.addEventListener("pointermove", (e) => {
    if (domDirty) refreshDomCache();
    target.x = e.clientX;
    target.y = e.clientY;
    for (const node of glassPanels) {
      const r = node.getBoundingClientRect();
      if (r.width <= 0) continue;
      node.style.setProperty("--lg-mx", `${(((e.clientX - r.left) / r.width) * 100).toFixed(1)}%`);
      node.style.setProperty("--lg-my", `${(((e.clientY - r.top) / r.height) * 100).toFixed(1)}%`);
    }
    if (installerCard && !installerCard.classList.contains("is-dissolving")) {
      const r = installerCard.getBoundingClientRect();
      const nx = Math.max(-1, Math.min(1, (e.clientX - (r.left + r.width * 0.5)) / (r.width * 0.5)));
      const ny = Math.max(-1, Math.min(1, (e.clientY - (r.top + r.height * 0.5)) / (r.height * 0.5)));
      cardSpring.trx = -ny * 3.8;
      cardSpring.try = nx * 3.8;
      cardSpring.ttx = nx * 6.0;
      cardSpring.tty = ny * 5.0;
      const pull = Math.min(1, Math.hypot(nx, ny));
      cardSpring.tsx = 1 + 0.008 * Math.abs(nx) * pull;
      cardSpring.tsy = 1 + 0.008 * Math.abs(ny) * pull;
    }
    for (const btn of btnNodes) {
      const s = getBtnSpring(btn);
      const r = btn.getBoundingClientRect();
      if (r.width <= 2) continue;
      const cx = r.left + r.width * 0.5;
      const cy = r.top + r.height * 0.5;
      const dx = e.clientX - cx;
      const dy = e.clientY - cy;
      const reach = Math.max(r.width * 0.72, r.height * 0.9, 64);
      const dist = Math.hypot(dx, dy);
      if (dist < reach) {
        const pull = Math.pow(1 - dist / reach, 1.35);
        const nx = dx / Math.max(r.width * 0.5, 18);
        const ny = dy / Math.max(r.height * 0.5, 18);
        s.ttx = nx * 4.5 * pull;
        s.tty = ny * 3.5 * pull;
        s.tsx = pressedBtn === btn ? 0.955 : 1 + 0.032 * pull;
        s.tsy = pressedBtn === btn ? 1.032 : 1 + 0.018 * pull;
      } else if (pressedBtn !== btn) {
        s.ttx = 0; s.tty = 0; s.tsx = 1; s.tsy = 1;
      }
    }
  }, { passive: true });

  window.addEventListener("pointerdown", (e) => {
    const btn = e.target.closest?.(BTN_SEL);
    if (!btn) return;
    pressedBtn = btn;
    const s = getBtnSpring(btn);
    s.tsx = 0.945;
    s.tsy = 1.04;
  }, { passive: true });
  const releaseBtn = () => {
    if (!pressedBtn) return;
    const s = getBtnSpring(pressedBtn);
    s.tsx = 1.035;
    s.tsy = 0.975;
    pressedBtn = null;
  };
  window.addEventListener("pointerup", releaseBtn, { passive: true });
  window.addEventListener("pointercancel", releaseBtn, { passive: true });

  document.documentElement.classList.add("webgl2-glass-active");

  const rects = new Float32Array(16 * 4);
  const styles = new Float32Array(16 * 4);
  const start = performance.now();

  const frame = () => {
    if (domDirty) refreshDomCache();
    const dpr = Math.min(window.devicePixelRatio || 1, 1.5);
    const wCss = window.innerWidth || 940;
    const hCss = window.innerHeight || 640;
    const wPx = Math.max(1, Math.round(wCss * dpr));
    const hPx = Math.max(1, Math.round(hCss * dpr));
    if (canvas.width !== wPx || canvas.height !== hPx) {
      canvas.width = wPx;
      canvas.height = hPx;
    }

    pointer.x += (target.x - pointer.x) * 0.14;
    pointer.y += (target.y - pointer.y) * 0.14;

    if (installerCard && !installerCard.classList.contains("is-dissolving")) {
      cardSpring.vrx = (cardSpring.vrx + (cardSpring.trx - cardSpring.rx) * 0.14) * 0.72;
      cardSpring.rx += cardSpring.vrx;
      cardSpring.vry = (cardSpring.vry + (cardSpring.try - cardSpring.ry) * 0.14) * 0.72;
      cardSpring.ry += cardSpring.vry;
      cardSpring.vtx = (cardSpring.vtx + (cardSpring.ttx - cardSpring.tx) * 0.13) * 0.74;
      cardSpring.tx += cardSpring.vtx;
      cardSpring.vty = (cardSpring.vty + (cardSpring.tty - cardSpring.ty) * 0.13) * 0.74;
      cardSpring.ty += cardSpring.vty;
      cardSpring.vsx = (cardSpring.vsx + (cardSpring.tsx - cardSpring.sx) * 0.16) * 0.70;
      cardSpring.sx += cardSpring.vsx;
      cardSpring.vsy = (cardSpring.vsy + (cardSpring.tsy - cardSpring.sy) * 0.16) * 0.70;
      cardSpring.sy += cardSpring.vsy;
      installerCard.style.transform = `perspective(960px) translate3d(${cardSpring.tx.toFixed(2)}px, ${cardSpring.ty.toFixed(2)}px, 0) rotateX(${cardSpring.rx.toFixed(2)}deg) rotateY(${cardSpring.ry.toFixed(2)}deg) scale3d(${cardSpring.sx.toFixed(3)}, ${cardSpring.sy.toFixed(3)}, 1)`;
    }

    for (const btn of btnNodes) {
      const s = getBtnSpring(btn);
      s.vtx = (s.vtx + (s.ttx - s.tx) * 0.15) * 0.72; s.tx += s.vtx;
      s.vty = (s.vty + (s.tty - s.ty) * 0.15) * 0.72; s.ty += s.vty;
      s.vsx = (s.vsx + (s.tsx - s.sx) * 0.17) * 0.70; s.sx += s.vsx;
      s.vsy = (s.vsy + (s.tsy - s.sy) * 0.17) * 0.70; s.sy += s.vsy;
      if (Math.abs(s.tx) > 0.04 || Math.abs(s.ty) > 0.04 || Math.abs(s.sx - 1) > 0.002 || Math.abs(s.sy - 1) > 0.002) {
        btn.style.transform = `translate3d(${s.tx.toFixed(2)}px, ${s.ty.toFixed(2)}px, 0) scale3d(${s.sx.toFixed(3)}, ${s.sy.toFixed(3)}, 1)`;
      } else if (btn.style.transform) {
        btn.style.transform = "";
      }
    }

    if (texReady) {
      let count = 0;
      for (const el of lensNodes) {
        if (count >= 16) break;
        const r = el.getBoundingClientRect();
        if (r.width <= 4 || r.height <= 4) continue;
        const cs = getComputedStyle(el);
        if (cs.display === "none" || parseFloat(cs.opacity) < 0.05) continue;
        const i4 = count * 4;
        rects[i4] = r.left;
        rects[i4 + 1] = r.top;
        rects[i4 + 2] = r.width;
        rects[i4 + 3] = r.height;
        styles[i4] = parseFloat(cs.borderTopLeftRadius) || 24;
        styles[i4 + 1] = Number(el.dataset.lensBezel) || 20;
        styles[i4 + 2] = el.id === "installer-card" ? 0.20 : 0.12;
        styles[i4 + 3] = 0;
        count += 1;
      }

      gl.viewport(0, 0, wPx, hPx);
      gl.useProgram(program);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, texture);
      gl.uniform1i(locs.u_tex, 0);
      gl.uniform2f(locs.u_res, wCss, hCss);
      gl.uniform2f(locs.u_imgSize, imgSize.w, imgSize.h);
      gl.uniform1f(locs.u_dpr, dpr);
      gl.uniform1f(locs.u_time, (performance.now() - start) * 0.001);
      gl.uniform2f(locs.u_pointer, pointer.x, pointer.y);
      gl.uniform1i(locs.u_lensCount, count);
      gl.uniform4fv(locs.u_rects, rects);
      gl.uniform4fv(locs.u_styles, styles);
      gl.drawArrays(gl.TRIANGLES, 0, 6);
    }

    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
}
