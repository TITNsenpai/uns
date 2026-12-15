/**
 * Tier 3A & Tier 3B Ayah-to-Audio Synchronization:
 * - Tier 3B: Unified Tajweed/Madd phonetic weight estimator + Bismillah intro reservation
 * - Tier 3A: Acoustic 40ms RMS silence-aware VAD alignment with IndexedDB cache
 *
 * Pure functions (`estimatePhoneticWeight`, `buildEstimatedTimings`,
 * `computeVadTimingsFromRmsFrames`) have zero DOM/WebAudio dependencies so they
 * run identically in browser WebViews and Node ESM tests.
 */

const FRAME_MS = 40;
const MIN_VALLEY_MS = 220;
const BISMILLAH_MIN_VALLEY_MS = 280;
const MAX_VAD_BYTES = 8 * 1024 * 1024;
const HARD_VAD_BYTES_CAP = 12 * 1024 * 1024;
const IDB_NAME = "uns_vad_sync_v1";
const IDB_STORE = "timings";
const BISMILLAH_PREFIX = "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ ";

const MADD_LETTERS = new Set(["ا", "آ", "و", "ي", "ى", "\u0670"]);

function stripOpeningBismillah(text, surah, ayahNum) {
  let clean = String(text || "").replace(/^\uFEFF/, "");
  if (surah !== 1 && surah !== 9 && ayahNum === 1 && clean.startsWith(BISMILLAH_PREFIX)) {
    clean = clean.slice(BISMILLAH_PREFIX.length);
  }
  return clean;
}

/**
 * Exact shared Tajweed/Madd phonetic weight formula (SPEC.md §5.3.4):
 * - Base count of Arabic letters (\u0621..\u064A, \u0671): +1.0
 * - Madd letters (ا, آ, و, ي, ى, \u0670): +0.85
 * - Shadda (\u0651): +0.65
 * - Tanween (\u064B..\u064D): +0.45
 * - Madda (\u0653): +1.6
 * - Minimum floor per ayah: 3.5
 */
export function estimatePhoneticWeight(text = "") {
  let weight = 0;
  for (const ch of String(text || "")) {
    const code = ch.codePointAt(0);
    if ((code >= 0x0621 && code <= 0x064a) || code === 0x0671) {
      weight += 1.0;
    }
    if (MADD_LETTERS.has(ch)) {
      weight += 0.85;
    } else if (code === 0x0651) {
      weight += 0.65;
    } else if (code >= 0x064b && code <= 0x064d) {
      weight += 0.45;
    } else if (code === 0x0653) {
      weight += 1.6;
    }
  }
  return Math.max(3.5, weight);
}

/**
 * Builds proportional Tajweed-weighted ayah boundaries across `totalMs`,
 * reserving an Isti'adha/Bismillah intro when `surah !== 1 && surah !== 9 && totalMs > 12000`.
 */
export function buildEstimatedTimings(ayahs, totalMs, surah = 1) {
  if (!Array.isArray(ayahs) || ayahs.length === 0 || !Number.isFinite(totalMs) || totalMs <= 0) {
    return [];
  }
  const hasBismillah = surah !== 1 && surah !== 9 && totalMs > 12000;
  const introMs = hasBismillah ? Math.min(5200, totalMs * 0.14) : 0;
  const availMs = Math.max(0, totalMs - introMs);

  const weights = ayahs.map((a, idx) => {
    const ayahNum = Number(a?.n) || idx + 1;
    const rawText = typeof a === "string" ? a : a?.t || "";
    return estimatePhoneticWeight(stripOpeningBismillah(rawText, surah, ayahNum));
  });
  const totalWeight = weights.reduce((sum, w) => sum + w, 0) || 1;

  const out = [];
  if (hasBismillah) {
    out.push({ ayah: 0, start_time: 0, end_time: introMs });
  }
  let cursor = introMs;
  for (let i = 0; i < ayahs.length; i += 1) {
    const ayahNum = Number(ayahs[i]?.n) || i + 1;
    const span = availMs * (weights[i] / totalWeight);
    const next = i + 1 === ayahs.length ? totalMs : cursor + span;
    out.push({ ayah: ayahNum, start_time: cursor, end_time: next });
    cursor = next;
  }
  return out;
}

function percentile(sortedAsc, p) {
  if (!sortedAsc.length) return 0;
  const idx = Math.max(0, Math.min(sortedAsc.length - 1, Math.floor((sortedAsc.length - 1) * p)));
  return sortedAsc[idx];
}

/**
 * Pure acoustic silence-aware alignment over 40ms mono RMS frames.
 * Extracts >=220ms silence valleys below an adaptive noise floor, anchors Bismillah
 * inside 0..14s when applicable, and monotonically snaps ayah boundaries.
 */
export function computeVadTimingsFromRmsFrames(frames40ms, ayahs, totalMs, surah = 1) {
  if (!Array.isArray(ayahs) || ayahs.length === 0 || !Number.isFinite(totalMs) || totalMs <= 0) {
    return [];
  }
  const frameCount = frames40ms?.length || 0;
  if (frameCount < 10) {
    return buildEstimatedTimings(ayahs, totalMs, surah);
  }

  const rms = new Float64Array(frameCount);
  let minVal = Infinity;
  let maxVal = -Infinity;
  const nonZero = [];
  for (let i = 0; i < frameCount; i += 1) {
    const v = Number(frames40ms[i]);
    const clean = Number.isFinite(v) && v > 0 ? v : 0;
    rms[i] = clean;
    if (clean < minVal) minVal = clean;
    if (clean > maxVal) maxVal = clean;
    if (clean > 1e-6) nonZero.push(clean);
  }

  if (nonZero.length === 0 || maxVal - minVal < 1e-6) {
    return buildEstimatedTimings(ayahs, totalMs, surah);
  }

  const sortedAll = Array.from(rms).sort((a, b) => a - b);
  nonZero.sort((a, b) => a - b);

  const zeroFrac = (frameCount - nonZero.length) / frameCount;
  const p20All = percentile(sortedAll, 0.2);
  const p80All = percentile(sortedAll, 0.8);
  const p20NonZero = percentile(nonZero, 0.2);

  const noiseFloor = zeroFrac > 0.05 ? Math.max(1e-5, p20All) : Math.max(1e-5, p20NonZero);
  let threshold;
  if (zeroFrac > 0.05 && noiseFloor <= 1e-4) {
    threshold = Math.max(0.002, p80All * 0.22);
  } else {
    threshold = Math.min(Math.max(0.002, noiseFloor * 2.2), Math.max(0.004, p80All * 0.55));
  }

  const frameMs = totalMs / frameCount;
  const valleys = [];
  let silenceStart = -1;
  for (let i = 0; i <= frameCount; i += 1) {
    const isSilent = i < frameCount && rms[i] <= threshold;
    if (isSilent && silenceStart < 0) {
      silenceStart = i;
    } else if (!isSilent && silenceStart >= 0) {
      const startMs = silenceStart * frameMs;
      const endMs = i * frameMs;
      const durationMs = endMs - startMs;
      if (durationMs >= MIN_VALLEY_MS && startMs > 150 && endMs < totalMs - 150) {
        valleys.push({
          startMs,
          endMs,
          midpointMs: (startMs + endMs) * 0.5,
          durationMs,
        });
      }
      silenceStart = -1;
    }
  }

  if (valleys.length === 0) {
    return buildEstimatedTimings(ayahs, totalMs, surah);
  }

  const weights = ayahs.map((a, idx) => {
    const ayahNum = Number(a?.n) || idx + 1;
    const rawText = typeof a === "string" ? a : a?.t || "";
    return estimatePhoneticWeight(stripOpeningBismillah(rawText, surah, ayahNum));
  });
  const totalWeight = weights.reduce((sum, w) => sum + w, 0) || 1;

  const hasBismillah = surah !== 1 && surah !== 9 && totalMs > 12000;
  let tBismillah = 0;
  let prevValleyIdx = -1;

  if (hasBismillah) {
    const predBismillah = Math.min(5200, totalMs * 0.14);
    const maxBismillahMs = Math.min(14000, totalMs * 0.45);
    let bestBismillahIdx = -1;
    let bestScore = Infinity;
    for (let k = 0; k < valleys.length; k += 1) {
      const v = valleys[k];
      if (v.midpointMs < 1200 || v.midpointMs > maxBismillahMs) continue;
      if (v.durationMs < BISMILLAH_MIN_VALLEY_MS) continue;
      const bonus = Math.min(400, Math.max(0, v.durationMs - BISMILLAH_MIN_VALLEY_MS) * 0.4);
      const score = Math.abs(v.midpointMs - predBismillah) - bonus;
      if (score < bestScore) {
        bestScore = score;
        bestBismillahIdx = k;
      }
    }
    if (bestBismillahIdx >= 0) {
      tBismillah = valleys[bestBismillahIdx].midpointMs;
      prevValleyIdx = bestBismillahIdx;
    } else {
      tBismillah = predBismillah;
    }
  }

  const boundaries = [tBismillah];
  let cumWeight = 0;
  let prevBoundaryMs = tBismillah;
  const remainingSpan = Math.max(0, totalMs - tBismillah);
  const minStepMs = Math.max(1, Math.min(250, ((totalMs - tBismillah) / Math.max(1, ayahs.length)) * 0.25));

  for (let i = 1; i < ayahs.length; i += 1) {
    cumWeight += weights[i - 1];
    const tExp = tBismillah + remainingSpan * (cumWeight / totalWeight);
    const ayahDur = remainingSpan * (weights[i - 1] / totalWeight);
    const windowMs = Math.max(1800, 0.35 * ayahDur);

    const remaining = ayahs.length - i + 1;
    const remBudget = Math.max(0, totalMs - prevBoundaryMs);
    const stepFloor = Math.min(minStepMs, remBudget / remaining);
    const minAllowed = Math.min(totalMs, prevBoundaryMs + stepFloor);
    const maxAllowed = Math.min(totalMs, Math.max(minAllowed, totalMs - (ayahs.length - i) * stepFloor));
    const lo = Math.max(minAllowed, tExp - windowMs);
    const hi = Math.min(maxAllowed, tExp + windowMs);

    let bestIdx = -1;
    let bestScore = Infinity;
    for (let k = prevValleyIdx + 1; k < valleys.length; k += 1) {
      const v = valleys[k];
      if (v.midpointMs < lo) continue;
      if (v.midpointMs > hi) break;
      const bonus = Math.min(450, Math.max(0, v.durationMs - MIN_VALLEY_MS) * 0.6);
      const score = Math.abs(v.midpointMs - tExp) - bonus;
      if (score < bestScore) {
        bestScore = score;
        bestIdx = k;
      }
    }

    let picked;
    if (bestIdx >= 0) {
      picked = valleys[bestIdx].midpointMs;
      prevValleyIdx = bestIdx;
    } else {
      picked = tExp;
    }
    picked = Math.min(totalMs, Math.max(prevBoundaryMs, Math.min(maxAllowed, Math.max(minAllowed, picked))));
    boundaries.push(picked);
    prevBoundaryMs = picked;
  }
  boundaries.push(totalMs);

  const out = [];
  if (hasBismillah) {
    out.push({ ayah: 0, start_time: 0, end_time: tBismillah });
  }
  for (let i = 0; i < ayahs.length; i += 1) {
    const ayahNum = Number(ayahs[i]?.n) || i + 1;
    out.push({
      ayah: ayahNum,
      start_time: boundaries[i],
      end_time: boundaries[i + 1],
    });
  }
  return out;
}

function openVadDb() {
  if (typeof indexedDB === "undefined") return Promise.resolve(null);
  return new Promise((resolve) => {
    try {
      const req = indexedDB.open(IDB_NAME, 1);
      req.onupgradeneeded = () => {
        const db = req.result;
        if (!db.objectStoreNames.contains(IDB_STORE)) {
          db.createObjectStore(IDB_STORE);
        }
      };
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => resolve(null);
    } catch {
      resolve(null);
    }
  });
}

async function readCachedVad(cacheKey) {
  const db = await openVadDb();
  if (!db) return null;
  return new Promise((resolve) => {
    try {
      const tx = db.transaction(IDB_STORE, "readonly");
      const req = tx.objectStore(IDB_STORE).get(cacheKey);
      req.onsuccess = () => resolve(req.result || null);
      req.onerror = () => resolve(null);
    } catch {
      resolve(null);
    }
  });
}

async function writeCachedVad(cacheKey, record) {
  const db = await openVadDb();
  if (!db) return;
  return new Promise((resolve) => {
    try {
      const tx = db.transaction(IDB_STORE, "readwrite");
      tx.objectStore(IDB_STORE).put(record, cacheKey);
      tx.oncomplete = () => resolve();
      tx.onerror = () => resolve();
    } catch {
      resolve();
    }
  });
}

function extractRmsFramesFromAudioBuffer(audioBuffer) {
  const sampleRate = audioBuffer.sampleRate || 44100;
  const totalSamples = audioBuffer.length || 0;
  const channels = Math.max(1, audioBuffer.numberOfChannels || 1);
  const samplesPerFrame = Math.max(1, Math.round((sampleRate * FRAME_MS) / 1000));
  const frameCount = Math.floor(totalSamples / samplesPerFrame);
  if (frameCount <= 0) return [];

  const chData = [];
  for (let c = 0; c < channels; c += 1) {
    chData.push(audioBuffer.getChannelData(c));
  }

  const frames = new Float32Array(frameCount);
  for (let f = 0; f < frameCount; f += 1) {
    const start = f * samplesPerFrame;
    const end = Math.min(totalSamples, start + samplesPerFrame);
    let sumSq = 0;
    for (let i = start; i < end; i += 1) {
      let mono = 0;
      for (let c = 0; c < channels; c += 1) {
        mono += chData[c][i];
      }
      mono /= channels;
      sumSq += mono * mono;
    }
    frames[f] = Math.sqrt(sumSq / Math.max(1, end - start));
  }
  return Array.from(frames);
}

/**
 * Browser Tier 3A VAD analyzer:
 * - Checks IndexedDB (`uns_vad_sync_v1`) first
 * - Runs CORS `HEAD` check enforcing <= 8 MB compressed MP3 (or `surah >= 36` up to 12 MB)
 * - Uses `AbortController` `signal` so track switches cancel cleanly
 * - Decodes in `AudioContext` inside `try/catch` without crashing WebView
 */
export async function analyzeAudioUrlVad({ url, cacheKey, ayahs, surah = 1, signal } = {}) {
  if (!url || !Array.isArray(ayahs) || ayahs.length === 0) return null;
  if (signal?.aborted) return null;

  const key = cacheKey || url;
  try {
    const cached = await readCachedVad(key);
    if (
      cached &&
      Array.isArray(cached.timings) &&
      cached.timings.length >= ayahs.length &&
      Number.isFinite(cached.totalMs) &&
      cached.totalMs > 0
    ) {
      return { timings: cached.timings, totalMs: cached.totalMs, fromCache: true };
    }
  } catch {}

  if (signal?.aborted) return null;
  if (typeof fetch !== "function") return null;
  const AudioCtx = globalThis.AudioContext || globalThis.webkitAudioContext;
  if (!AudioCtx) return null;

  let ctx = null;
  try {
    const headResp = await fetch(url, { method: "HEAD", mode: "cors", signal });
    if (!headResp.ok || signal?.aborted) return null;
    const lenHdr = headResp.headers.get("content-length");
    const contentLength = lenHdr ? Number(lenHdr) : 0;
    if (contentLength > HARD_VAD_BYTES_CAP) return null;
    if (surah < 36 && (!contentLength || contentLength > MAX_VAD_BYTES)) return null;

    const getResp = await fetch(url, { mode: "cors", signal });
    if (!getResp.ok || signal?.aborted) return null;
    const arrayBuf = await getResp.arrayBuffer();
    if (signal?.aborted) return null;
    if (arrayBuf.byteLength > HARD_VAD_BYTES_CAP) return null;
    if (surah < 36 && arrayBuf.byteLength > MAX_VAD_BYTES) return null;

    ctx = new AudioCtx();
    const audioBuffer = await ctx.decodeAudioData(arrayBuf);
    if (signal?.aborted) return null;

    const totalMs = (audioBuffer.duration || 0) * 1000;
    if (!Number.isFinite(totalMs) || totalMs <= 1000) return null;

    const frames = extractRmsFramesFromAudioBuffer(audioBuffer);
    const timings = computeVadTimingsFromRmsFrames(frames, ayahs, totalMs, surah);
    if (!timings.length) return null;

    writeCachedVad(key, {
      cacheKey: key,
      totalMs,
      ayahCount: ayahs.length,
      timings,
      updatedAt: Date.now(),
    }).catch(() => {});

    return { timings, totalMs, fromCache: false };
  } catch {
    return null;
  } finally {
    if (ctx) {
      try {
        await ctx.close();
      } catch {}
    }
  }
}
