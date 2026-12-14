/**
 * Real-Time 2-Pass 4K WebGL2 Living Cinema Backdrop & Optical Watery Liquid Glass Engine
 * - Pass 1 (Scene Pass -> FBO): Renders living 4K procedural cinema scenes (Space Nebula & Stars,
 *   Northern Aurora, Silky Ocean Caustics, Moonlight Clouds) OR live animated 4K Photo/Video
 * - Pass 2 (Optical Glass Pass): Performs fast curved SDF dome refraction with bezel-confined RGB
 *   chromatic dispersion, watery crystal interior luminance, and crisp 1px specular bevel matching reference
 */

const VERT_SRC = `#version 300 es
precision highp float;
in vec2 a_pos;
void main() {
  gl_Position = vec4(a_pos, 0.0, 1.0);
}`;

/* PASS 1: 4K Living Backdrop / Procedural Cinema Shader -> renders into offscreen FBO */
const SCENE_FRAG_SRC = `#version 300 es
precision highp float;

uniform sampler2D u_tex;
uniform vec2 u_res;
uniform vec2 u_imgSize;
uniform float u_dpr;
uniform float u_time;
uniform vec2 u_pointer;
uniform float u_brightness;
uniform int u_sceneMode;

out vec4 outColor;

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

float valueNoise(vec2 p) {
  vec2 i = floor(p);
  vec2 f = fract(p);
  vec2 u = f * f * (3.0 - 2.0 * f);
  float a = hash21(i);
  float b = hash21(i + vec2(1.0, 0.0));
  float c = hash21(i + vec2(0.0, 1.0));
  float d = hash21(i + vec2(1.0, 1.0));
  return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

float fbm(vec2 p) {
  float v = 0.0;
  float a = 0.5;
  mat2 rot = mat2(0.8, 0.6, -0.6, 0.8);
  for (int i = 0; i < 4; i++) {
    v += a * valueNoise(p);
    p = rot * p * 2.04;
    a *= 0.5;
  }
  return v;
}

float starField(vec2 uv, float scale, float drift) {
  vec2 p = uv * scale + vec2(u_time * drift, u_time * drift * 0.35);
  vec2 id = floor(p);
  vec2 f = fract(p) - 0.5;
  float n = hash21(id);
  if (n < 0.84) return 0.0;
  vec2 rnd = vec2(hash21(id + 7.3), hash21(id + 13.7)) - 0.5;
  float d = length(f - rnd * 0.7);
  float twinkle = 0.68 + 0.32 * sin(u_time * (1.2 + n * 2.5) + n * 18.0);
  return smoothstep(0.11, 0.008, d) * twinkle;
}

vec3 renderSpace4K(vec2 uv, vec2 aspectUV) {
  vec2 flow = vec2(u_time * 0.012, -u_time * 0.008);
  float n1 = fbm(aspectUV * 2.2 + flow);
  float n2 = fbm(aspectUV * 3.8 - flow * 1.4 + n1 * 1.2);
  vec3 deep = vec3(0.015, 0.022, 0.065);
  vec3 nebBlue = vec3(0.08, 0.25, 0.60) * smoothstep(0.28, 0.88, n1);
  vec3 nebViolet = vec3(0.32, 0.14, 0.54) * smoothstep(0.38, 0.92, n2);
  vec3 nebWarm = vec3(0.56, 0.43, 0.24) * pow(n1 * n2, 1.8) * 0.9;
  vec3 col = deep + nebBlue * 0.85 + nebViolet * 0.68 + nebWarm;
  float stars = starField(aspectUV, 26.0, 0.008) * 0.9 + starField(aspectUV, 46.0, 0.014) * 0.6;
  return col + vec3(0.92, 0.96, 1.0) * stars;
}

vec3 renderAurora4K(vec2 uv, vec2 aspectUV) {
  float n = fbm(vec2(aspectUV.x * 2.6 + u_time * 0.024, aspectUV.y * 1.3 - u_time * 0.014));
  float curtain = sin(aspectUV.x * 5.2 + n * 4.5 + u_time * 0.16) * 0.5 + 0.5;
  float band = smoothstep(0.12, 0.72, 1.0 - abs(uv.y - 0.38 - n * 0.14)) * curtain;
  vec3 sky = mix(vec3(0.02, 0.05, 0.11), vec3(0.05, 0.11, 0.22), 1.0 - uv.y);
  vec3 aur1 = vec3(0.10, 0.78, 0.62) * band * 0.72;
  vec3 aur2 = vec3(0.36, 0.34, 0.88) * pow(band, 1.6) * 0.54;
  float stars = starField(aspectUV, 34.0, 0.006) * (1.0 - smoothstep(0.5, 0.92, uv.y)) * 0.75;
  float horizon = smoothstep(0.76, 0.94, uv.y + fbm(vec2(aspectUV.x * 4.5, 1.2)) * 0.08);
  vec3 col = sky + aur1 + aur2 + vec3(0.95) * stars;
  return mix(col, vec3(0.02, 0.035, 0.07), horizon);
}

vec3 renderWaterMotion4K(vec2 uv, vec2 aspectUV) {
  float t = u_time * 0.18;
  float w1 = fbm(aspectUV * 2.1 + vec2(t, -t * 0.6));
  float w2 = fbm(aspectUV * 3.2 - vec2(t * 0.8, t * 0.5) + w1 * 1.4);
  float caustic = pow(smoothstep(0.38, 0.88, w1 * 0.55 + w2 * 0.55), 1.4);
  vec3 cDeep = vec3(0.04, 0.22, 0.48);
  vec3 cMid = vec3(0.18, 0.55, 0.86);
  vec3 cSilk = vec3(0.68, 0.89, 0.99);
  vec3 col = mix(cDeep, cMid, smoothstep(0.2, 0.85, w1));
  return mix(col, cSilk, caustic * 0.68);
}

vec3 renderMoonClouds4K(vec2 uv, vec2 aspectUV) {
  float c1 = fbm(aspectUV * 2.4 + vec2(u_time * 0.025, 0.0));
  float c2 = fbm(aspectUV * 4.2 + vec2(u_time * 0.04, -u_time * 0.01));
  vec2 moonPos = vec2(0.28, 0.28) * vec2(u_res.x / max(u_res.y, 1.0), 1.0);
  float dMoon = length(aspectUV - moonPos);
  float moonGlow = exp(-dMoon * 3.0) * 0.55 + smoothstep(0.08, 0.068, dMoon) * 0.65;
  vec3 sky = mix(vec3(0.05, 0.08, 0.16), vec3(0.11, 0.19, 0.30), c1);
  vec3 clouds = vec3(0.45, 0.56, 0.72) * smoothstep(0.42, 0.85, c1 * 0.6 + c2 * 0.4);
  float stars = starField(aspectUV, 36.0, 0.005) * (1.0 - c1) * 0.65;
  return sky + clouds * 0.48 + vec3(0.95, 0.92, 0.82) * moonGlow + vec3(0.95) * stars;
}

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
  for (int i = 0; i < 12; i++) {
    float fi = float(i);
    float speed = 0.022 + 0.014 * hash21(vec2(fi, 1.7));
    float px = fract(hash21(vec2(fi, 3.1)) + u_time * 0.006 * (mod(fi, 2.0) * 2.0 - 1.0) + 0.02 * sin(u_time * 0.5 + fi));
    float py = fract(hash21(vec2(fi, 7.9)) - u_time * speed);
    vec2 d = (screenUV - vec2(px, py)) * vec2(u_res.x / max(u_res.y, 1.0), 1.0);
    float dist = length(d);
    float size = 0.005 + 0.007 * hash21(vec2(fi, 5.3));
    glow += smoothstep(size, 0.0, dist) * (0.04 + 0.03 * sin(u_time * 1.4 + fi));
  }
  return glow;
}

void main() {
  vec2 fragPx = vec2(gl_FragCoord.x / u_dpr, u_res.y - gl_FragCoord.y / u_dpr);
  vec2 screenUV = fragPx / max(u_res, vec2(1.0));
  vec2 motionUV = livingMotionUV(screenUV, fragPx);
  vec2 uv = screenUV + motionUV;

  vec3 col;
  if (u_sceneMode == 0) {
    col = texture(u_tex, coverUV(uv)).rgb;
  } else {
    vec2 aspectUV = uv * vec2(u_res.x / max(u_res.y, 1.0), 1.0);
    if (u_sceneMode == 1) col = renderSpace4K(uv, aspectUV);
    else if (u_sceneMode == 2) col = renderAurora4K(uv, aspectUV);
    else if (u_sceneMode == 3) col = renderWaterMotion4K(uv, aspectUV);
    else col = renderMoonClouds4K(uv, aspectUV);
  }

  col = col * u_brightness + vec3(1.0, 0.96, 0.90) * ambientParticles(screenUV);
  outColor = vec4(clamp(col, 0.0, 1.0), 1.0);
}`;

/* PASS 2: Fast Watery Crystal Liquid Glass Refraction over FBO Scene Texture */
const GLASS_FRAG_SRC = `#version 300 es
precision highp float;

uniform sampler2D u_sceneTex;
uniform vec2 u_res;
uniform float u_dpr;
uniform vec2 u_pointer;
uniform float u_glassIntensity;
uniform float u_blurScale;
uniform float u_sceneAlpha;
uniform int u_lensCount;
uniform vec4 u_rects[40];
uniform vec4 u_styles[40];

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

vec3 sampleBlurredTex(vec2 texUV, float radiusUv) {
  vec2 c0 = clamp(texUV, 0.002, 0.998);
  if (radiusUv <= 0.0004) return texture(u_sceneTex, c0).rgb;
  vec3 acc = texture(u_sceneTex, c0).rgb * 0.28;
  acc += texture(u_sceneTex, clamp(texUV + vec2(radiusUv, 0.0), 0.002, 0.998)).rgb * 0.12;
  acc += texture(u_sceneTex, clamp(texUV - vec2(radiusUv, 0.0), 0.002, 0.998)).rgb * 0.12;
  acc += texture(u_sceneTex, clamp(texUV + vec2(0.0, radiusUv), 0.002, 0.998)).rgb * 0.12;
  acc += texture(u_sceneTex, clamp(texUV - vec2(0.0, radiusUv), 0.002, 0.998)).rgb * 0.12;
  acc += texture(u_sceneTex, clamp(texUV + vec2(radiusUv * 0.72, radiusUv * 0.72), 0.002, 0.998)).rgb * 0.06;
  acc += texture(u_sceneTex, clamp(texUV + vec2(-radiusUv * 0.72, radiusUv * 0.72), 0.002, 0.998)).rgb * 0.06;
  acc += texture(u_sceneTex, clamp(texUV + vec2(radiusUv * 0.72, -radiusUv * 0.72), 0.002, 0.998)).rgb * 0.06;
  acc += texture(u_sceneTex, clamp(texUV + vec2(-radiusUv * 0.72, -radiusUv * 0.72), 0.002, 0.998)).rgb * 0.06;
  return acc;
}

void main() {
  vec2 fragPx = vec2(gl_FragCoord.x / u_dpr, u_res.y - gl_FragCoord.y / u_dpr);
  vec2 texUV = (gl_FragCoord.xy / max(u_res * u_dpr, vec2(1.0)));

  vec3 col = texture(u_sceneTex, clamp(texUV, 0.001, 0.999)).rgb;

  for (int i = 0; i < 40; i++) {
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
      // Convert top-left screen normal to WebGL bottom-left FBO texture coords
      vec2 glNorm = vec2(normal.x, -normal.y);

      float refractAmp = (0.002 + 0.052 * u_glassIntensity) * pow(dome, 1.25);
      float blurAmp = (u_glassIntensity * u_glassIntensity) * 0.0075 * u_blurScale;

      // Chromatic RGB split only runs inside the curved bevel (rimT > 0.02), avoiding 18 wasted taps in flat interiors
      vec2 baseUv = texUV - glNorm * refractAmp;
      vec3 glassCol = sampleBlurredTex(baseUv, blurAmp);
      if (rimT > 0.02 && u_glassIntensity > 0.02) {
        float disp = (0.04 + 0.30 * u_glassIntensity) * pow(rimT, 1.65);
        glassCol.r = texture(u_sceneTex, clamp(texUV - glNorm * refractAmp * (1.0 + disp), 0.002, 0.998)).r;
        glassCol.b = texture(u_sceneTex, clamp(texUV - glNorm * refractAmp * (1.0 - disp), 0.002, 0.998)).b;
      }
      glassCol *= (1.0 + 0.08 * u_glassIntensity);

      float tintAmt = sty.z * (0.06 + 1.45 * u_glassIntensity);
      glassCol = mix(glassCol, vec3(0.04, 0.07, 0.12), clamp(tintAmt, 0.0, 0.45));

      vec2 keyDir = normalize(vec2(-0.58, -0.82));
      float topSheen = smoothstep(0.9, -0.5, p.y / max(halfB.y, 1.0)) * (0.085 * u_glassIntensity);
      float fresnelKey = pow(max(0.0, dot(normal, keyDir)), 2.2);
      float ptrDist = length(u_pointer - fragPx);
      float ptrEdge = exp(-ptrDist / 150.0) * max(0.0, dot(normal, normalize(u_pointer - fragPx + vec2(0.001))));
      float sharpEdge = pow(rimT, 8.2);
      float rimScale = 0.25 + 1.05 * u_glassIntensity;
      glassCol += vec3(1.0) * (topSheen + sharpEdge * rimScale * (0.22 + 0.30 * fresnelKey + 0.20 * ptrEdge));

      col = mix(col, glassCol, mask * clamp(sty.w, 0.0, 1.0));
    }
  }

  outColor = vec4(col, clamp(u_sceneAlpha, 0.99, 1.0));
}`;

function compileShader(gl, type, source) {
  const sh = gl.createShader(type);
  gl.shaderSource(sh, source);
  gl.compileShader(sh);
  if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
    console.warn("WebGL2 Liquid Glass shader error:", gl.getShaderInfoLog(sh));
    gl.deleteShader(sh);
    return null;
  }
  return sh;
}

function buildProgram(gl, vsSrc, fsSrc) {
  const vs = compileShader(gl, gl.VERTEX_SHADER, vsSrc);
  const fs = compileShader(gl, gl.FRAGMENT_SHADER, fsSrc);
  if (!vs || !fs) return null;
  const prog = gl.createProgram();
  gl.attachShader(prog, vs);
  gl.attachShader(prog, fs);
  gl.linkProgram(prog);
  if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
    console.warn("WebGL2 program link failed:", gl.getProgramInfoLog(prog));
    return null;
  }
  return prog;
}

class WebGL2LiquidGlassRenderer {
  constructor(canvas, imgEl) {
    this.canvas = canvas;
    this.imgEl = imgEl;
    this.videoEl = null;
    this.sceneMode = 0;
    this.gl = canvas?.getContext("webgl2", {
      alpha: true,
      antialias: false,
      powerPreference: "low-power",
    });
    if (!this.gl) return;

    const gl = this.gl;
    this.sceneProg = buildProgram(gl, VERT_SRC, SCENE_FRAG_SRC);
    this.glassProg = buildProgram(gl, VERT_SRC, GLASS_FRAG_SRC);
    if (!this.sceneProg || !this.glassProg) {
      this.gl = null;
      return;
    }

    const vao = gl.createVertexArray();
    gl.bindVertexArray(vao);
    const vbo = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
    gl.bufferData(
      gl.ARRAY_BUFFER,
      new Float32Array([-1, -1, 1, -1, -1, 1, -1, 1, 1, -1, 1, 1]),
      gl.STATIC_DRAW
    );
    const locScene = gl.getAttribLocation(this.sceneProg, "a_pos");
    gl.enableVertexAttribArray(locScene);
    gl.vertexAttribPointer(locScene, 2, gl.FLOAT, false, 0, 0);

    this.texture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, this.texture);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);

    this.fbo = gl.createFramebuffer();
    this.sceneTex = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, this.sceneTex);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
    this.fboSize = { w: 0, h: 0 };

    this.sceneLocs = {
      u_tex: gl.getUniformLocation(this.sceneProg, "u_tex"),
      u_res: gl.getUniformLocation(this.sceneProg, "u_res"),
      u_imgSize: gl.getUniformLocation(this.sceneProg, "u_imgSize"),
      u_dpr: gl.getUniformLocation(this.sceneProg, "u_dpr"),
      u_time: gl.getUniformLocation(this.sceneProg, "u_time"),
      u_pointer: gl.getUniformLocation(this.sceneProg, "u_pointer"),
      u_brightness: gl.getUniformLocation(this.sceneProg, "u_brightness"),
      u_sceneMode: gl.getUniformLocation(this.sceneProg, "u_sceneMode"),
    };

    this.glassLocs = {
      u_sceneTex: gl.getUniformLocation(this.glassProg, "u_sceneTex"),
      u_res: gl.getUniformLocation(this.glassProg, "u_res"),
      u_dpr: gl.getUniformLocation(this.glassProg, "u_dpr"),
      u_pointer: gl.getUniformLocation(this.glassProg, "u_pointer"),
      u_glassIntensity: gl.getUniformLocation(this.glassProg, "u_glassIntensity"),
      u_blurScale: gl.getUniformLocation(this.glassProg, "u_blurScale"),
      u_sceneAlpha: gl.getUniformLocation(this.glassProg, "u_sceneAlpha"),
      u_lensCount: gl.getUniformLocation(this.glassProg, "u_lensCount"),
      u_rects: gl.getUniformLocation(this.glassProg, "u_rects"),
      u_styles: gl.getUniformLocation(this.glassProg, "u_styles"),
    };

    this.pointer = { x: window.innerWidth * 0.45, y: window.innerHeight * 0.4 };
    this.targetPointer = { ...this.pointer };
    this.brightness = 0.92;
    this.glassIntensity = 0.55;
    this.imgSize = { w: 1920, h: 1080 };
    this.texReady = false;
    this.startTime = performance.now();
    this.lensRects = new Float32Array(40 * 4);
    this.lensStyles = new Float32Array(40 * 4);
    this.lensCount = 0;
    this.lensesDirty = true;
    this.radiusCache = new WeakMap();
    this.lastLensCollectAt = 0;
    this.liveLensesUntil = 0;
    this.lastVideoUploadAt = 0;
    this.lastVideoTime = -1;
    this.pendingVideoFrame = true;
    this.lowRamMode = false;
    this.activeUntil = performance.now() + 900;
    this.rafRunning = false;

    document.documentElement.classList.add("webgl2-glass-active");

    window.addEventListener("resize", () => { this.radiusCache = new WeakMap(); this.invalidateLenses(); this.bumpActivity(600); }, { passive: true });
    window.addEventListener("scroll", () => { this.invalidateLenses(); this.bumpActivity(500); }, { capture: true, passive: true });
    window.addEventListener("click", () => { this.lensesDirty = true; this.bumpActivity(600); }, { passive: true });
    document.addEventListener("visibilitychange", () => { if (!document.hidden) this.bumpActivity(500); });

    window.addEventListener(
      "pointermove",
      (e) => {
        this.targetPointer.x = e.clientX;
        this.targetPointer.y = e.clientY;
        if (!this.lowRamMode) {
          this.bumpActivity(480);
        }
      },
      { passive: true }
    );

    if (imgEl) {
      imgEl.addEventListener("load", () => this.syncTextureFromImage(imgEl));
      if (imgEl.complete && imgEl.naturalWidth > 0) {
        this.syncTextureFromImage(imgEl);
      }
    }

    this.renderLoop();
  }

  ensureFboSize(wPx, hPx) {
    if (this.fboSize.w === wPx && this.fboSize.h === hPx) return;
    const gl = this.gl;
    gl.bindTexture(gl.TEXTURE_2D, this.sceneTex);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, wPx, hPx, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, this.sceneTex, 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    this.fboSize = { w: wPx, h: hPx };
  }

  setSceneMode(mode) {
    this.sceneMode = Number(mode) || 0;
  }

  setVideoSource(videoEl) {
    this.videoEl = videoEl || null;
    this.lastVideoTime = -1;
    this.lastVideoUploadAt = 0;
    this.pendingVideoFrame = true;
    if (videoEl) {
      this.bumpActivity(900);
      if (!videoEl.dataset.webglSyncBound) {
        videoEl.dataset.webglSyncBound = "1";
        const kick = () => {
          this.pendingVideoFrame = true;
          this.bumpActivity(400);
        };
        videoEl.addEventListener("canplay", kick, { passive: true });
        videoEl.addEventListener("playing", kick, { passive: true });
        videoEl.addEventListener("timeupdate", kick, { passive: true });
      }
      if (typeof videoEl.requestVideoFrameCallback === "function" && !videoEl.dataset.rvfcBound) {
        videoEl.dataset.rvfcBound = "1";
        const onFrame = () => {
          this.pendingVideoFrame = true;
          this.bumpActivity(250);
          if (this.videoEl === videoEl) {
            videoEl.requestVideoFrameCallback(onFrame);
          } else {
            delete videoEl.dataset.rvfcBound;
          }
        };
        videoEl.requestVideoFrameCallback(onFrame);
      }
    }
  }

  syncTextureFromImage(imgEl) {
    if (!this.gl || !imgEl || !imgEl.complete || imgEl.naturalWidth <= 0) return;
    const gl = this.gl;
    this.imgSize = { w: imgEl.naturalWidth, h: imgEl.naturalHeight };
    gl.bindTexture(gl.TEXTURE_2D, this.texture);
    try {
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, imgEl);
      gl.generateMipmap(gl.TEXTURE_2D);
      this.texReady = true;
    } catch (err) {
      console.warn("Could not upload backdrop texture to WebGL2:", err);
    }
  }

  syncTextureFromVideo() {
    if (!this.gl || !this.videoEl || this.videoEl.readyState < 2) return;
    const now = performance.now();
    const curTime = this.videoEl.currentTime;
    const uploadGapMs = this.lowRamMode ? 42 : 33;
    if (curTime === this.lastVideoTime && this.texReady) return;
    if (now - this.lastVideoUploadAt < uploadGapMs && this.texReady) return;
    this.lastVideoTime = curTime;
    this.lastVideoUploadAt = now;

    const gl = this.gl;
    this.imgSize = {
      w: this.videoEl.videoWidth || 1920,
      h: this.videoEl.videoHeight || 1080,
    };
    gl.bindTexture(gl.TEXTURE_2D, this.texture);
    try {
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, this.videoEl);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
      this.texReady = true;
    } catch {
      /* ignore transient frame upload errors */
    }
  }

  setPreferences({ glassIntensity, bgBrightness, lowRamMode } = {}) {
    if (glassIntensity !== undefined) this.glassIntensity = glassIntensity;
    if (bgBrightness !== undefined) this.brightness = bgBrightness;
    if (lowRamMode !== undefined) {
      this.lowRamMode = Boolean(lowRamMode);
      this.bumpActivity(400);
    }
  }

  invalidateLenses(clearRadii = false) {
    if (clearRadii) {
      this.radiusCache = new WeakMap();
    }
    this.lensesDirty = true;
    this.bumpActivity(450);
  }

  trackLensesFor(ms = 520) {
    const until = performance.now() + ms;
    if (until > this.liveLensesUntil) this.liveLensesUntil = until;
    this.lensesDirty = true;
    this.bumpActivity(ms);
  }

  bumpActivity(ms = 500) {
    this.activeUntil = Math.max(this.activeUntil, performance.now() + ms);
    if (!this.rafRunning && this.gl && !document.hidden) {
      this.rafRunning = true;
      requestAnimationFrame(() => this.renderLoop());
    }
  }

  collectLenses() {
    if (document.documentElement.hasAttribute("data-ui-theme")) {
      this.lensCount = 0;
      return;
    }
    const now = performance.now();
    // Sample every animation frame during active morphs/glides/hover-springs, throttle at idle
    if (!this.lensesDirty && now >= this.liveLensesUntil && now - this.lastLensCollectAt < 180) {
      return;
    }
    this.lensesDirty = false;
    this.lastLensCollectAt = now;
    const nodes = document.querySelectorAll("[data-liquid-lens]");
    let count = 0;
    for (const el of nodes) {
      if (count >= 40) break;
      if (el.offsetWidth <= 4 || el.offsetHeight <= 4) continue;
      const raw = el.getBoundingClientRect();
      if (raw.width <= 4 || raw.height <= 4) continue;
      const op = parseFloat(getComputedStyle(el).opacity);
      if (op < 0.03) continue;

      let left = raw.left;
      let top = raw.top;
      let right = raw.right;
      let bottom = raw.bottom;

      // Clip against scrollable container ancestor so scrolled items never bleed behind fixed headers
      const scrollAncestor = el.closest(".settings-scroll, .sidebar-panel, .modal-sheet, .reader-body, .tafsir-body, .playlist-grid");
      if (scrollAncestor && scrollAncestor !== el) {
        const pr = scrollAncestor.getBoundingClientRect();
        left = Math.max(left, pr.left);
        top = Math.max(top, pr.top);
        right = Math.min(right, pr.right);
        bottom = Math.min(bottom, pr.bottom);
      }

      const w = right - left;
      const h = bottom - top;
      if (w <= 6 || h <= 6) continue;

      const idx = count * 4;
      this.lensRects[idx] = left;
      this.lensRects[idx + 1] = top;
      this.lensRects[idx + 2] = w;
      this.lensRects[idx + 3] = h;

      let rad = this.radiusCache.get(el);
      if (rad === undefined) {
        rad = parseFloat(getComputedStyle(el).borderTopLeftRadius) || 24;
        this.radiusCache.set(el, rad);
      }
      const bezel = Number(el.dataset.lensBezel) || 18;
      let tint = 0.07;
      if (el.classList.contains("modal-sheet") || el.classList.contains("sidebar-panel")) tint = 0.24;
      else if (el.classList.contains("reader-panel") || el.classList.contains("feature-panel")) tint = 0.20;
      else if (el.id === "fullscreen-ayah-card") tint = 0.04;
      else if (el.id === "player-card") tint = 0.12;
      this.lensStyles[idx] = rad;
      this.lensStyles[idx + 1] = bezel;
      this.lensStyles[idx + 2] = tint;
      this.lensStyles[idx + 3] = Math.min(1, Math.max(0, op));
      count += 1;
    }
    this.lensCount = count;
  }

  renderLoop() {
    if (!this.gl) {
      this.rafRunning = false;
      return;
    }
    if (document.hidden) {
      this.rafRunning = false;
      return;
    }
    this.rafRunning = true;
    const gl = this.gl;
    const rawDpr = window.devicePixelRatio || 1;
    const dpr = Math.min(rawDpr, this.lowRamMode ? 0.85 : 1.25);
    const wCss = window.innerWidth || 1280;
    const hCss = window.innerHeight || 720;
    const wPx = Math.max(1, Math.round(wCss * dpr));
    const hPx = Math.max(1, Math.round(hCss * dpr));

    if (this.canvas.width !== wPx || this.canvas.height !== hPx) {
      this.canvas.width = wPx;
      this.canvas.height = hPx;
    }

    this.pointer.x += (this.targetPointer.x - this.pointer.x) * 0.12;
    this.pointer.y += (this.targetPointer.y - this.pointer.y) * 0.12;

    if (this.sceneMode === 0 && this.videoEl) {
      this.syncTextureFromVideo();
    }

    if (this.texReady || this.sceneMode > 0) {
      this.ensureFboSize(wPx, hPx);
      this.collectLenses();
      const tSec = (performance.now() - this.startTime) * 0.001;

      // Pass 1: Render 4K scene into offscreen FBO
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.fbo);
      gl.viewport(0, 0, wPx, hPx);
      gl.useProgram(this.sceneProg);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, this.texture);
      gl.uniform1i(this.sceneLocs.u_tex, 0);
      gl.uniform2f(this.sceneLocs.u_res, wCss, hCss);
      gl.uniform2f(this.sceneLocs.u_imgSize, this.imgSize.w, this.imgSize.h);
      gl.uniform1f(this.sceneLocs.u_dpr, dpr);
      gl.uniform1f(this.sceneLocs.u_time, tSec);
      gl.uniform2f(this.sceneLocs.u_pointer, this.pointer.x, this.pointer.y);
      gl.uniform1f(this.sceneLocs.u_brightness, this.brightness);
      gl.uniform1i(this.sceneLocs.u_sceneMode, this.sceneMode);
      gl.drawArrays(gl.TRIANGLES, 0, 6);

      // Pass 2: Optical Liquid Glass curved dispersion onto default framebuffer
      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      gl.viewport(0, 0, wPx, hPx);
      gl.useProgram(this.glassProg);
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, this.sceneTex);
      gl.uniform1i(this.glassLocs.u_sceneTex, 0);
      gl.uniform2f(this.glassLocs.u_res, wCss, hCss);
      gl.uniform1f(this.glassLocs.u_dpr, dpr);
      gl.uniform2f(this.glassLocs.u_pointer, this.pointer.x, this.pointer.y);
      gl.uniform1f(this.glassLocs.u_glassIntensity, this.glassIntensity);
      gl.uniform1f(this.glassLocs.u_blurScale, this.lowRamMode ? 0.0 : 1.0);
      // Slight <1.0 alpha while a background <video> plays prevents Win11 WebView2 occlusion throttling
      gl.uniform1f(this.glassLocs.u_sceneAlpha, this.videoEl ? 0.994 : 1.0);
      gl.uniform1i(this.glassLocs.u_lensCount, this.lensCount);
      gl.uniform4fv(this.glassLocs.u_rects, this.lensRects);
      gl.uniform4fv(this.glassLocs.u_styles, this.lensStyles);
      gl.drawArrays(gl.TRIANGLES, 0, 6);
    }

    const nowMs = performance.now();
    const pointerSettled =
      Math.abs(this.targetPointer.x - this.pointer.x) < 0.25 &&
      Math.abs(this.targetPointer.y - this.pointer.y) < 0.25;
    const continuous = Boolean(this.videoEl) || this.sceneMode > 0 || !this.texReady || !pointerSettled || nowMs < this.activeUntil || nowMs < this.liveLensesUntil;
    if (continuous) {
      requestAnimationFrame(() => this.renderLoop());
    } else {
      this.rafRunning = false;
    }
  }
}

let instance = null;

export function getWebGLGlassEngine() {
  if (instance) return instance;
  const canvas = document.getElementById("webgl-glass-canvas");
  const imgEl = document.getElementById("app-bg-img");
  if (!canvas || !imgEl) return null;
  instance = new WebGL2LiquidGlassRenderer(canvas, imgEl);
  return instance;
}
