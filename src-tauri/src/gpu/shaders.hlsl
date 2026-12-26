cbuffer SceneCB : register(b0) {
    float2 u_res_dip;
    float2 u_img_size;
    float u_dpr;
    float u_time;
    float2 u_pointer_dip;
    float u_brightness;
    int u_scene_mode;
    int u_low_ram;
    float _pad_scene;
    float4 u_ripples[8];
};

cbuffer BlurCB : register(b0) {
    float2 u_texel_step;
    float2 _pad_blur;
};

cbuffer GlassCB : register(b0) {
    float4 u_rects[64];
    float4 u_styles[64]; // x=radius, y=bezel, z=tint_amt, w=opacity
    float4 u_clips[64];  // left, top, right, bottom in DIPs
    float2 u_pixel_res;
    float u_dpr_glass;
    float u_glass_intensity;
    float2 u_pointer_glass;
    float u_blur_scale;
    int u_lens_count;
    float4 u_theme_tint; // rgb = tint color, a = base opacity factor
    float4 u_theme_rim;  // rgb = rim highlight color, a = chromatic disp strength
};

Texture2D u_tex : register(t0);
Texture2D u_blur_tex : register(t1);
SamplerState u_sampler : register(s0);

struct VSOut {
    float4 pos : SV_POSITION;
    float2 uv  : TEXCOORD0;
};

VSOut FullscreenVS(uint vid : SV_VertexID) {
    VSOut o;
    float2 p = float2((vid << 1) & 2, vid & 2);
    o.uv = p;
    o.pos = float4(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0);
    return o;
}

float2 coverUV(float2 screenUV) {
    float canvasAspect = u_res_dip.x / max(u_res_dip.y, 1.0);
    float imgAspect = u_img_size.x / max(u_img_size.y, 1.0);
    float2 uv = screenUV;
    if (canvasAspect > imgAspect) {
        float scale = imgAspect / canvasAspect;
        uv.y = (uv.y - 0.5) * scale + 0.5;
    } else {
        float scale = canvasAspect / imgAspect;
        uv.x = (uv.x - 0.5) * scale + 0.5;
    }
    return clamp(uv, 0.002, 0.998);
}

float hash21(float2 p) {
    p = frac(p * float2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return frac(p.x * p.y);
}

float valueNoise(float2 p) {
    float2 i = floor(p);
    float2 f = frac(p);
    float2 u = f * f * (3.0 - 2.0 * f);
    float a = hash21(i);
    float b = hash21(i + float2(1.0, 0.0));
    float c = hash21(i + float2(0.0, 1.0));
    float d = hash21(i + float2(1.0, 1.0));
    return lerp(lerp(a, b, u.x), lerp(c, d, u.x), u.y);
}

float fbm(float2 p) {
    float v = 0.0;
    float a = 0.5;
    float2x2 rot = float2x2(0.8, 0.6, -0.6, 0.8);
    for (int i = 0; i < 4; i++) {
        v += a * valueNoise(p);
        p = mul(p, rot) * 2.04;
        a *= 0.5;
    }
    return v;
}

float starField(float2 uv, float scale, float drift) {
    float2 p = uv * scale + float2(u_time * drift, u_time * drift * 0.35);
    float2 id = floor(p);
    float2 f = frac(p) - 0.5;
    float n = hash21(id);
    if (n < 0.84) return 0.0;
    float2 rnd = float2(hash21(id + 7.3), hash21(id + 13.7)) - 0.5;
    float d = length(f - rnd * 0.7);
    float twinkle = 0.68 + 0.32 * sin(u_time * (1.2 + n * 2.5) + n * 18.0);
    return smoothstep(0.11, 0.008, d) * twinkle;
}

float3 renderSpace4K(float2 aspectUV) {
    float2 flow = float2(u_time * 0.012, -u_time * 0.008);
    float n1 = fbm(aspectUV * 2.2 + flow);
    float n2 = fbm(aspectUV * 3.8 - flow * 1.4 + n1 * 1.2);
    float3 deep = float3(0.015, 0.022, 0.065);
    float3 nebBlue = float3(0.08, 0.25, 0.60) * smoothstep(0.28, 0.88, n1);
    float3 nebViolet = float3(0.32, 0.14, 0.54) * smoothstep(0.38, 0.92, n2);
    float3 nebWarm = float3(0.56, 0.43, 0.24) * pow(n1 * n2, 1.8) * 0.9;
    float3 col = deep + nebBlue * 0.85 + nebViolet * 0.68 + nebWarm;
    float stars = starField(aspectUV, 26.0, 0.008) * 0.9 + starField(aspectUV, 46.0, 0.014) * 0.6;
    return col + float3(0.92, 0.96, 1.0) * stars;
}

float3 renderAurora4K(float2 uv, float2 aspectUV) {
    float n = fbm(float2(aspectUV.x * 2.6 + u_time * 0.024, aspectUV.y * 1.3 - u_time * 0.014));
    float curtain = sin(aspectUV.x * 5.2 + n * 4.5 + u_time * 0.16) * 0.5 + 0.5;
    float band = smoothstep(0.12, 0.72, 1.0 - abs(uv.y - 0.38 - n * 0.14)) * curtain;
    float3 sky = lerp(float3(0.02, 0.05, 0.11), float3(0.05, 0.11, 0.22), 1.0 - uv.y);
    float3 aur1 = float3(0.10, 0.78, 0.62) * band * 0.72;
    float3 aur2 = float3(0.36, 0.34, 0.88) * pow(band, 1.6) * 0.54;
    float stars = starField(aspectUV, 34.0, 0.006) * (1.0 - smoothstep(0.5, 0.92, uv.y)) * 0.75;
    float horizon = smoothstep(0.76, 0.94, uv.y + fbm(float2(aspectUV.x * 4.5, 1.2)) * 0.08);
    float3 col = sky + aur1 + aur2 + float3(0.95, 0.95, 0.95) * stars;
    return lerp(col, float3(0.02, 0.035, 0.07), horizon);
}

float3 renderWaterMotion4K(float2 aspectUV) {
    float t = u_time * 0.18;
    float w1 = fbm(aspectUV * 2.1 + float2(t, -t * 0.6));
    float w2 = fbm(aspectUV * 3.2 - float2(t * 0.8, t * 0.5) + w1 * 1.4);
    float caustic = pow(smoothstep(0.38, 0.88, w1 * 0.55 + w2 * 0.55), 1.4);
    float3 cDeep = float3(0.04, 0.22, 0.48);
    float3 cMid = float3(0.18, 0.55, 0.86);
    float3 cSilk = float3(0.68, 0.89, 0.99);
    float3 col = lerp(cDeep, cMid, smoothstep(0.2, 0.85, w1));
    return lerp(col, cSilk, caustic * 0.68);
}

float3 renderMoonClouds4K(float2 aspectUV) {
    float c1 = fbm(aspectUV * 2.4 + float2(u_time * 0.025, 0.0));
    float c2 = fbm(aspectUV * 4.2 + float2(u_time * 0.04, -u_time * 0.01));
    float2 moonPos = float2(0.28, 0.28) * float2(u_res_dip.x / max(u_res_dip.y, 1.0), 1.0);
    float dMoon = length(aspectUV - moonPos);
    float moonGlow = exp(-dMoon * 3.0) * 0.55 + smoothstep(0.08, 0.068, dMoon) * 0.65;
    float3 sky = lerp(float3(0.05, 0.08, 0.16), float3(0.11, 0.19, 0.30), c1);
    float3 clouds = float3(0.45, 0.56, 0.72) * smoothstep(0.42, 0.85, c1 * 0.6 + c2 * 0.4);
    float stars = starField(aspectUV, 36.0, 0.005) * (1.0 - c1) * 0.65;
    return sky + clouds * 0.48 + float3(0.95, 0.92, 0.82) * moonGlow + float3(0.95, 0.95, 0.95) * stars;
}

float3 computeWaterWavefield(float2 fragDip) {
    if (u_low_ram != 0) return float3(0.0, 0.0, 0.0);
    float2 grad = float2(0.0, 0.0);
    float caustic = 0.0;

    [unroll]
    for (int i = 0; i < 8; i++) {
        float4 rip = u_ripples[i];
        float age = u_time - rip.z;
        if (rip.w > 0.01 && age >= 0.0 && age < 1.85) {
            float2 d = fragDip - rip.xy;
            float dist = length(d);
            float radius = age * 195.0 + 10.0;
            float delta = dist - radius;
            float env = exp(-abs(delta) * 0.030) * exp(-age * 1.90) * smoothstep(0.0, 6.0, dist);
            float wave = sin(delta * 0.130 - age * 3.8) * env * rip.w;
            float2 dir = dist > 0.5 ? (d / dist) : float2(0.0, 0.0);
            grad += dir * wave;
            caustic += max(0.0, wave) * 0.55;
        }
    }

    float2 dCur = fragDip - u_pointer_dip;
    float cDist = length(dCur);
    if (cDist > 1.0 && cDist < 125.0) {
        float cFall = pow(1.0 - cDist / 125.0, 2.0);
        float wake = sin(cDist * 0.10 - u_time * 3.6) * cFall;
        grad += (dCur / cDist) * (wake * 0.42);
        caustic += exp(-cDist / 52.0) * 0.14;
    }

    return float3(grad, caustic);
}

float2 livingMotionUV(float2 screenUV, float2 fragDip, float2 waterGrad) {
    if (u_low_ram != 0) {
        return float2(0.0, 0.0);
    }
    float2 centered = screenUV - 0.5;
    float zoom = 1.032 + 0.014 * sin(u_time * 0.28);
    float2 ptrNorm = (u_pointer_dip / max(u_res_dip, float2(1.0, 1.0))) - 0.5;
    float2 parallax = -ptrNorm * 0.018;
    float2 warpedUV = centered / zoom + 0.5 + parallax;

    float s1 = sin(screenUV.x * 7.2 + u_time * 0.85 + screenUV.y * 3.8);
    float s2 = cos(screenUV.y * 9.8 - u_time * 0.65 + screenUV.x * 5.2);
    float horizonBoost = 0.40 + 0.55 * smoothstep(0.2, 0.85, screenUV.y);
    float2 flow = float2(s1 * 0.0032 + s2 * 0.0018, s2 * 0.0035) * horizonBoost;

    float2 dPtr = fragDip - u_pointer_dip;
    float distPtr = length(dPtr);
    if (distPtr < 210.0 && distPtr > 1.0) {
        float falloff = pow(1.0 - distPtr / 210.0, 2.0);
        float ripple = sin(distPtr * 0.075 - u_time * 4.2) * falloff;
        flow += (dPtr / distPtr) * (ripple * 0.0040);
    }
    return (warpedUV - screenUV) + flow + waterGrad * 0.0145;
}

float ambientParticles(float2 screenUV) {
    if (u_low_ram != 0) return 0.0;
    float glow = 0.0;
    float aspect = u_res_dip.x / max(u_res_dip.y, 1.0);
    [loop]
    for (int i = 0; i < 10; i++) {
        float fi = (float)i;
        float speed = 0.020 + 0.012 * hash21(float2(fi, 1.7));
        float px = frac(hash21(float2(fi, 3.1)) + u_time * 0.005 * (fmod(fi, 2.0) * 2.0 - 1.0) + 0.018 * sin(u_time * 0.5 + fi));
        float py = frac(hash21(float2(fi, 7.9)) - u_time * speed);
        float2 d = (screenUV - float2(px, py)) * float2(aspect, 1.0);
        float dist = length(d);
        float size = 0.005 + 0.006 * hash21(float2(fi, 5.3));
        glow += smoothstep(size, 0.0, dist) * (0.036 + 0.026 * sin(u_time * 1.4 + fi));
    }
    return glow;
}

float4 ScenePS(VSOut inp) : SV_TARGET {
    float2 fragDip = inp.pos.xy / max(u_dpr, 0.5);
    float2 screenUV = inp.uv;
    float3 water = computeWaterWavefield(fragDip);
    float2 uv = screenUV + livingMotionUV(screenUV, fragDip, water.xy);

    float3 col;
    [branch]
    if (u_scene_mode == 0) {
        col = u_tex.SampleLevel(u_sampler, coverUV(uv), 0.0).rgb;
    } else {
        float2 aspectUV = uv * float2(u_res_dip.x / max(u_res_dip.y, 1.0), 1.0);
        if (u_scene_mode == 1) col = renderSpace4K(aspectUV);
        else if (u_scene_mode == 2) col = renderAurora4K(uv, aspectUV);
        else if (u_scene_mode == 3) col = renderWaterMotion4K(aspectUV);
        else col = renderMoonClouds4K(aspectUV);
    }

    // Subtle cinema atmospheric vignette scrim for high legibility like WebView bg-stage-scrim
    float vig = lerp(0.86, 0.70, length(screenUV - 0.5) * 1.18);
    col = col * u_brightness * vig + float3(1.0, 0.96, 0.90) * ambientParticles(screenUV) + float3(0.76, 0.91, 1.0) * (water.z * 0.15);
    return float4(saturate(col), 1.0);
}

static const float BLUR_W[5] = { 0.227027, 0.1945946, 0.1216216, 0.054054, 0.016216 };

float4 BlurH_PS(VSOut inp) : SV_TARGET {
    float3 acc = u_tex.Sample(u_sampler, inp.uv).rgb * BLUR_W[0];
    [unroll]
    for (int i = 1; i < 5; i++) {
        float2 off = float2(u_texel_step.x * (float)i * 1.6, 0.0);
        acc += u_tex.Sample(u_sampler, clamp(inp.uv + off, 0.002, 0.998)).rgb * BLUR_W[i];
        acc += u_tex.Sample(u_sampler, clamp(inp.uv - off, 0.002, 0.998)).rgb * BLUR_W[i];
    }
    return float4(acc, 1.0);
}

float4 BlurV_PS(VSOut inp) : SV_TARGET {
    float3 acc = u_tex.Sample(u_sampler, inp.uv).rgb * BLUR_W[0];
    [unroll]
    for (int i = 1; i < 5; i++) {
        float2 off = float2(0.0, u_texel_step.y * (float)i * 1.6);
        acc += u_tex.Sample(u_sampler, clamp(inp.uv + off, 0.002, 0.998)).rgb * BLUR_W[i];
        acc += u_tex.Sample(u_sampler, clamp(inp.uv - off, 0.002, 0.998)).rgb * BLUR_W[i];
    }
    return float4(acc, 1.0);
}

float sdRoundedBox(float2 p, float2 b, float r) {
    float2 q = abs(p) - b + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

float2 sdGrad(float2 p, float2 b, float r) {
    float2 q = abs(p) - b + r;
    float2 sgn = float2(p.x >= 0.0 ? 1.0 : -1.0, p.y >= 0.0 ? 1.0 : -1.0);
    float2 g = (q.x > 0.0 && q.y > 0.0)
        ? normalize(q)
        : (q.x > q.y ? float2(1.0, 0.0) : float2(0.0, 1.0));
    return g * sgn;
}

float3 boostSat(float3 c, float s) {
    float l = dot(c, float3(0.2126, 0.7152, 0.0722));
    return saturate(lerp(float3(l, l, l), c, s));
}

float4 GlassPS(VSOut inp) : SV_TARGET {
    float2 fragDip = inp.pos.xy / max(u_dpr_glass, 0.5);
    float2 texUV = inp.uv;
    float3 col = u_tex.SampleLevel(u_sampler, texUV, 0.0).rgb;

    float2 keyDir = normalize(float2(-0.56, -0.83));
    float2 invResDip = max(u_dpr_glass, 0.5) / max(u_pixel_res, float2(1.0, 1.0));
    float gi = saturate(u_glass_intensity);

    [loop]
    for (int i = 0; i < u_lens_count; i++) {
        float4 clip = u_clips[i];
        if (fragDip.x < clip.x || fragDip.y < clip.y || fragDip.x > clip.z || fragDip.y > clip.w) {
            continue;
        }

        float4 rct = u_rects[i];
        if (fragDip.x < rct.x - 36.0 || fragDip.y < rct.y - 36.0 ||
            fragDip.x > rct.x + rct.z + 36.0 || fragDip.y > rct.y + rct.w + 36.0) {
            continue;
        }
        float4 sty = u_styles[i];
        float op = saturate(sty.w);
        float2 halfB = rct.zw * 0.5;
        float2 p = fragDip - (rct.xy + halfB);
        float rad = min(sty.x, min(halfB.x, halfB.y));
        float d = sdRoundedBox(p, halfB, rad);

        // Delicate Tahoe 26 floating drop shadow
        if (d > 0.0) {
            float dSh = sdRoundedBox(p - float2(0.5, 5.0), halfB, rad);
            if (dSh < 30.0) {
                col *= 1.0 - exp(-max(0.0, dSh) * 0.115) * 0.14 * op;
            }
            continue;
        }

        if (d < 0.75) {
            float mask = smoothstep(0.65, -0.65, d) * op;
            float depth = max(0.0, -d);
            float2 outward = sdGrad(p, halfB, rad);

            if (u_blur_scale <= 0.05) {
                // Non-glass / matte themes & low-RAM fallback
                float bevelF = max(sty.y, 14.0);
                float rimT = saturate(1.0 - depth / bevelF);
                float3 solidCol = u_tex.SampleLevel(u_sampler, texUV, 0.0).rgb;
                float tintAmt = saturate(sty.z * u_theme_tint.a * (0.45 + 0.85 * gi));
                solidCol = lerp(solidCol, u_theme_tint.rgb, tintAmt);
                float rimLine = exp(-pow((depth - 0.75) / 0.85, 2.0));
                solidCol = lerp(solidCol, saturate(u_theme_rim.rgb), rimLine * 0.24 * rimT);
                col = lerp(col, solidCol, mask);
                continue;
            }

            // 1. Broad C2-smooth monotonic pillow meniscus (0 value & 0 slope at edgeT = 0)
            float bevelW = min(max(sty.y, 14.0), min(halfB.x, halfB.y) * 0.72);
            float edgeT = saturate(1.0 - depth / bevelW);
            float curve = pow(edgeT, 2.2);
            float slope = clamp(curve * (0.58 + 0.44 * gi), 0.0, 0.90);
            float3 N = normalize(float3(outward * slope, sqrt(max(0.04, 1.0 - slope * slope))));

            // 2. Deeper 3-ray Snell slab refraction (IOR = 1.47 / 1.50 / 1.53) + thick-lens magnification
            float thickDip = bevelW * (0.95 + 0.85 * gi);
            float magAmt = (min(rct.z, rct.w) > 220.0 ? 0.022 : 0.040) * (0.45 + 0.75 * gi);
            float2 magOffUv = -p * magAmt * invResDip;
            float3 rayR = refract(float3(0.0, 0.0, -1.0), N, 1.0 / 1.47);
            float3 rayG = refract(float3(0.0, 0.0, -1.0), N, 1.0 / 1.50);
            float3 rayB = refract(float3(0.0, 0.0, -1.0), N, 1.0 / 1.53);
            float2 uvR = clamp(texUV + magOffUv + (thickDip * rayR.xy / max(-rayR.z, 0.34)) * invResDip, 0.002, 0.998);
            float2 uvG = clamp(texUV + magOffUv + (thickDip * rayG.xy / max(-rayG.z, 0.34)) * invResDip, 0.002, 0.998);
            float2 uvB = clamp(texUV + magOffUv + (thickDip * rayB.xy / max(-rayB.z, 0.34)) * invResDip, 0.002, 0.998);

            // Creamy optical diffusion mixing crisp scene & separable Gaussian blur
            float isPill = smoothstep(0.74, 0.98, rad / max(min(halfB.x, halfB.y), 1.0));
            float lipScale = 0.45 + 0.55 * smoothstep(10.0, 28.0, min(halfB.x, halfB.y));
            float bodyFrost = saturate(0.28 + 0.50 * sty.z);
            float localFrost = lerp(bodyFrost, max(0.18, bodyFrost * 0.48), curve);
            float3 cG = lerp(
                u_tex.SampleLevel(u_sampler, uvG, 0.0).rgb,
                u_blur_tex.SampleLevel(u_sampler, uvG, 0.0).rgb,
                localFrost
            );
            float3 glassCol = cG;
            if (curve > 0.01 && u_theme_rim.a > 0.05) {
                float chFrost = max(0.20, localFrost * 0.85);
                float rCh = lerp(
                    u_tex.SampleLevel(u_sampler, uvR, 0.0).r,
                    u_blur_tex.SampleLevel(u_sampler, uvR, 0.0).r,
                    chFrost
                );
                float bCh = lerp(
                    u_tex.SampleLevel(u_sampler, uvB, 0.0).b,
                    u_blur_tex.SampleLevel(u_sampler, uvB, 0.0).b,
                    chFrost
                );
                glassCol = float3(rCh, cG.g, bCh);
            }

            // 3. 100% uniform seamless optical body + volumetric wall depth scaled for pills (NO wallTrough)
            float wallSat = 1.12 + 0.16 * pow(edgeT, 2.2);
            glassCol = boostSat(glassCol, wallSat);
            float darkTint = saturate(sty.z * (0.55 + 0.70 * u_theme_tint.a));
            glassCol = lerp(glassCol, u_theme_tint.rgb, darkTint);
            float topGrad = smoothstep(1.0, -1.0, p.y / max(halfB.y, 1.0));
            glassCol = saturate(glassCol + float3(0.030, 0.032, 0.035) * topGrad);

            float lipLift = pow(edgeT, 2.4) * (0.16 + 0.14 * gi) * lipScale;
            float bottomLip = pow(edgeT, 3.6) * smoothstep(0.15, 0.95, outward.y) * 0.15 * lipScale;
            glassCol = saturate(glassCol * (1.0 + lipLift + bottomLip) + float3(0.016, 0.018, 0.020) * (lipLift + bottomLip));

            // 4. Scene-luminance-gated corner-only iridescence (zero fake purple neon on dark skies or pills)
            float dKey = dot(outward, keyDir);
            float keyArc = pow(max(0.0, dKey), 2.0);
            float oppArc = pow(max(0.0, -dKey), 2.4);
            float cornerFactor = smoothstep(0.16, 0.80, min(abs(outward.x), abs(outward.y)) * 1.414);
            float theta = atan2(outward.y, outward.x);
            float3 cCyan = float3(0.28, 0.86, 0.98);
            float3 cViolet = float3(0.68, 0.38, 0.96);
            float3 cMagenta = float3(0.92, 0.38, 0.74);
            float tSpec = 0.5 + 0.5 * sin(theta * 1.6 + edgeT * 2.0 + 0.6);
            float3 prism = (tSpec < 0.5)
                ? lerp(cCyan, cViolet, tSpec * 2.0)
                : lerp(cViolet, cMagenta, (tSpec - 0.5) * 2.0);
            float sceneLuma = dot(glassCol, float3(0.2126, 0.7152, 0.0722));
            float prismGate = smoothstep(0.18, 0.65, sceneLuma) * (1.0 - 0.84 * isPill);
            float prismMask = pow(edgeT, 2.5) * (0.04 + 0.96 * cornerFactor) * (1.0 - 0.76 * keyArc) * u_theme_rim.a * prismGate;
            glassCol = lerp(glassCol, saturate(glassCol * 0.72 + prism * 0.50), prismMask * 0.20);

            // 5. Rounded ~2px physical crystal edge bevel via lerp() + subtle live pointer catchlight
            float ptrDist = length(u_pointer_glass - fragDip);
            float2 toPtr = normalize(u_pointer_glass - fragDip + float2(0.001, 0.001));
            float ptrEdge = exp(-ptrDist / 160.0) * max(0.0, dot(outward, toPtr)) * 0.14;
            float outerRim = exp(-pow((depth - 0.85) / 1.15, 2.0));
            float3 baseRim = lerp(
                glassCol * 1.30 + float3(0.05, 0.05, 0.055),
                prism,
                (0.10 + 0.72 * cornerFactor) * (1.0 - keyArc) * u_theme_rim.a * prismGate
            );
            float3 rimColor = lerp(baseRim, float3(0.94, 0.97, 1.0), saturate(keyArc * 0.52 + oppArc * 0.28 + ptrEdge));
            float rimAlpha = outerRim * (0.11 + 0.22 * keyArc + 0.12 * oppArc + ptrEdge + 0.20 * cornerFactor * (1.0 - keyArc) * u_theme_rim.a * prismGate);
            glassCol = lerp(glassCol, saturate(rimColor), saturate(rimAlpha * (0.70 + 0.45 * gi)) * 0.40);

            col = lerp(col, glassCol, mask);
        }
    }

    return float4(saturate(col), 1.0);
}
