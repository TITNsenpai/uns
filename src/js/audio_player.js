/**
 * Audio playback controller implementing the 4-tier Ayah-to-audio sync pipeline
 * and Master-Audio-to-Timing Pairing Invariant:
 * - Tier 1: Quran.com v4 word-by-word & ayah-by-ayah millisecond sync
 * - Tier 2: mp3quran.net frame-accurate ayah timings
 * - Tier 3A: Acoustic 40ms RMS silence-aware VAD alignment (post-canplaythrough)
 * - Tier 3B: Zero-latency Tajweed/Madd phonetic estimator + Bismillah intro
 * - Offline cache pairing (`uns_audio_master_v1`), speed control, ±10s seek, downloads, sleep timer
 */

import { buildSurahAudioUrl, buildSurahFallbackUrls, resolveQaSurahsForReciter } from "./reciters.js";
import { analyzeAudioUrlVad, buildEstimatedTimings, estimatePhoneticWeight } from "./sync_vad.js";

const tauriCore = typeof window !== "undefined" ? window.__TAURI__?.core : undefined;
const tauriEvent = typeof window !== "undefined" ? window.__TAURI__?.event : undefined;
const AUDIO_MASTER_STORAGE_KEY = "uns_audio_master_v1";

function createStubAudio() {
  return {
    preload: "auto",
    src: "",
    paused: true,
    ended: false,
    currentTime: 0,
    duration: NaN,
    volume: 0.85,
    muted: false,
    playbackRate: 1.0,
    readyState: 0,
    addEventListener() {},
    removeEventListener() {},
    removeAttribute() {},
    load() {},
    pause() {
      this.paused = true;
    },
    play() {
      this.paused = false;
      return Promise.resolve();
    },
  };
}

function normalizeAudioMasterUrl(rawUrl) {
  if (!rawUrl) return null;
  const s = String(rawUrl).trim();
  if (!s) return null;
  return s.startsWith("http") ? s : `https://verses.quran.com/${s.replace(/^\/+/, "")}`;
}

export function parseWordSyncTimestamps(audioFile) {
  if (!audioFile || !Array.isArray(audioFile.timestamps)) return [];
  const items = [];
  for (let idx = 0; idx < audioFile.timestamps.length; idx += 1) {
    const item = audioFile.timestamps[idx];
    if (!item || typeof item !== "object") continue;
    const verseParts = String(item.verse_key || "").split(":");
    const parsedAyah = Number(verseParts[1]);
    const ayahNum = Number.isInteger(parsedAyah) && parsedAyah > 0 ? parsedAyah : idx + 1;
    const rawFrom = Number(item.timestamp_from);
    const rawTo = Number(item.timestamp_to);
    const timestamp_from = Number.isFinite(rawFrom) && rawFrom >= 0 ? rawFrom : 0;
    // Never trust `duration` (live API can emit negative durations); derive span from timestamp_to.
    const timestamp_to = Number.isFinite(rawTo) && rawTo > timestamp_from ? rawTo : timestamp_from + 50;

    const cleanSegments = [];
    if (Array.isArray(item.segments)) {
      for (const seg of item.segments) {
        if (!Array.isArray(seg) || seg.length < 3) continue;
        const wIdx = Number(seg[0]);
        const sMs = Number(seg[1]);
        const eMs = Number(seg[2]);
        if (!Number.isFinite(wIdx) || wIdx <= 0) continue;
        if (!Number.isFinite(sMs) || !Number.isFinite(eMs) || eMs <= sMs) continue;
        cleanSegments.push([wIdx, sMs, eMs]);
      }
      cleanSegments.sort((a, b) => a[1] - b[1]);
    }

    items.push({
      ...item,
      ayahNum,
      timestamp_from,
      timestamp_to,
      segments: cleanSegments,
    });
  }
  items.sort((a, b) => a.timestamp_from - b.timestamp_from);
  return items;
}

export function validateWordSyncMatchesSurah(items, expectedAyahCount = 0) {
  if (!Array.isArray(items) || items.length === 0) return false;
  if (expectedAyahCount > 0 && items.length < Math.max(1, Math.floor(expectedAyahCount / 2))) {
    return false;
  }
  const firstStart = Number(items[0]?.timestamp_from);
  const lastEnd = Number(items[items.length - 1]?.timestamp_to);
  if (!Number.isFinite(firstStart) || !Number.isFinite(lastEnd)) return false;
  if (lastEnd <= firstStart || lastEnd <= 1000) return false;

  let prevStart = -1;
  for (const item of items) {
    const s = Number(item.timestamp_from);
    const e = Number(item.timestamp_to);
    if (!Number.isFinite(s) || !Number.isFinite(e) || e <= s || s < prevStart) {
      return false;
    }
    prevStart = s;
  }
  return true;
}

export function parseMp3QuranTimings(data) {
  if (!Array.isArray(data) || data.length === 0) return [];
  const list = [];
  for (const raw of data) {
    const ayah = Number(raw?.ayah);
    if (!Number.isFinite(ayah) || ayah < 0) continue;
    const start_time = Math.max(0, Number(raw.start_time) || 0);
    const end_time = Number(raw.end_time) || 0;
    list.push({ ayah, start_time, end_time });
  }
  list.sort((a, b) => a.start_time - b.start_time || a.ayah - b.ayah);
  for (let i = 0; i < list.length; i += 1) {
    if (list[i].end_time <= list[i].start_time) {
      const nextStart = i + 1 < list.length ? list[i + 1].start_time : list[i].start_time + 1000;
      list[i].end_time = Math.max(list[i].start_time + 200, nextStart);
    }
  }
  return list;
}

function readAudioMasterMap() {
  if (typeof localStorage === "undefined") return {};
  try {
    const raw = localStorage.getItem(AUDIO_MASTER_STORAGE_KEY);
    const parsed = raw ? JSON.parse(raw) : null;
    return parsed && typeof parsed === "object" ? parsed : {};
  } catch {
    return {};
  }
}

function writeAudioMasterEntry(reciterId, surahNumber, entry) {
  if (typeof localStorage === "undefined" || !reciterId) return;
  try {
    const map = readAudioMasterMap();
    map[`${reciterId}:${surahNumber}`] = {
      ...entry,
      updatedAt: Date.now(),
    };
    localStorage.setItem(AUDIO_MASTER_STORAGE_KEY, JSON.stringify(map));
  } catch {}
}

function getAudioMasterEntry(reciterId, surahNumber) {
  if (!reciterId) return null;
  const map = readAudioMasterMap();
  return map[`${reciterId}:${surahNumber}`] || null;
}

function deleteAudioMasterEntry(reciterId, surahNumber) {
  if (typeof localStorage === "undefined" || !reciterId) return;
  try {
    const map = readAudioMasterMap();
    delete map[`${reciterId}:${surahNumber}`];
    localStorage.setItem(AUDIO_MASTER_STORAGE_KEY, JSON.stringify(map));
  } catch {}
}

export class QuranAudioPlayer {
  constructor(callbacks = {}) {
    this.audio = typeof Audio !== "undefined" ? new Audio() : createStubAudio();
    this.audio.preload = "auto";
    this.callbacks = callbacks;
    if (typeof window !== "undefined") window.__unsPlayer = this;

    this.currentSurah = 1;
    this.currentReciter = null;
    this.cachedSet = new Set();
    this.downloads = new Map();

    // Sync state
    this.wordSegments = [];
    this.ayahTimings = [];
    this.mp3QuranTimings = [];
    this.qcCandidate = null;
    this.syncMode = "none";
    this.isEstimatedSync = false;
    this.activeSyncUrl = null;
    this.usingSyncStreamUrl = false;
    this.activeMaster = { source: "generic", audioUrl: "", syncMode: "none" };
    this.syncRafId = null;
    this.syncOffsetMs = 75;
    this.surahAyahsProvider = null;

    this.vadAbortController = null;
    this.vadAttemptedForGen = -1;

    this.isSeeking = false;
    this.lastMutedVolume = 0.85;
    this.baseVolume = 0.85;
    this.playbackRate = 1.0;

    // Stream reliability & silent-stall watchdog
    this.candidateUrls = [];
    this.candidateIndex = 0;
    this.watchdogIntervalId = null;
    this.lastProgressPos = 0;
    this.lastProgressAt = 0;
    this.stallRecoveryCount = 0;
    this.loadGeneration = 0;

    this.sleepTimeoutId = null;
    this.sleepIntervalId = null;
    this.sleepFadeIntervalId = null;
    this.sleepEndAt = 0;
    this.stopAfterSurah = false;

    this.bindAudioEvents();
    this.bindTauriEvents();
  }

  bindAudioEvents() {
    if (!this.audio?.addEventListener) return;
    this.audio.addEventListener("loadstart", () => {
      this.callbacks.onLoadingStateChange?.(true);
    });
    this.audio.addEventListener("waiting", () => {
      this.callbacks.onLoadingStateChange?.(true);
    });
    this.audio.addEventListener("stalled", () => {
      this.callbacks.onLoadingStateChange?.(true);
      this.tryRecoverStall("stalled");
    });
    this.audio.addEventListener("canplay", () => {
      this.callbacks.onLoadingStateChange?.(false);
    });
    this.audio.addEventListener("canplaythrough", () => {
      this.maybeTriggerVadAnalysis(this.loadGeneration);
    });
    this.audio.addEventListener("play", () => {
      this.audio.playbackRate = this.playbackRate;
      this.lastProgressPos = this.audio.currentTime || 0;
      this.lastProgressAt = Date.now();
      this.callbacks.onLoadingStateChange?.(false);
      this.callbacks.onPlayStateChange?.(true);
      this.startSyncLoop();
      this.startWatchdog();
    });
    this.audio.addEventListener("pause", () => {
      this.callbacks.onLoadingStateChange?.(false);
      this.callbacks.onPlayStateChange?.(false);
      this.stopSyncLoop();
      this.stopWatchdog();
    });
    this.audio.addEventListener("timeupdate", () => {
      if (this.audio.currentTime > this.lastProgressPos + 0.05) {
        this.lastProgressPos = this.audio.currentTime;
        this.lastProgressAt = Date.now();
        this.stallRecoveriesReset();
      }
      if (!this.isSeeking) {
        this.callbacks.onTimeUpdate?.(this.audio.currentTime, this.audio.duration || 0);
      }
      this.emitSyncPosition();
    });
    this.audio.addEventListener("loadedmetadata", () => {
      this.audio.playbackRate = this.playbackRate;
      this.callbacks.onLoadingStateChange?.(false);
      const dur = this.audio.duration;
      if (Number.isFinite(dur) && dur > 1.5) {
        if (this.syncMode === "ayah" && this.ayahTimings.length > 0) {
          const timingTotalMs = Number(this.ayahTimings[this.ayahTimings.length - 1]?.end_time) || 0;
          const totalDurationMs = dur * 1000;
          if (
            timingTotalMs > 1000 &&
            Math.abs(totalDurationMs - timingTotalMs) > Math.max(4000, timingTotalMs * 0.08)
          ) {
            console.warn(
              `Disqualifying Tier 2 ayah timings due to duration mismatch (audio=${Math.round(totalDurationMs)}ms vs timing=${Math.round(timingTotalMs)}ms)`
            );
            this.ayahTimings = [];
            this.applyEstimatedFallback(this.currentSurah, dur);
            this.callbacks.onSyncMetadataLoaded?.(this.getSyncMode());
            this.maybeTriggerVadAnalysis(this.loadGeneration);
          }
        } else if (this.syncMode === "estimated") {
          this.applyEstimatedFallback(this.currentSurah, dur);
        }
      }
      this.callbacks.onTimeUpdate?.(this.audio.currentTime, this.audio.duration || 0);
      this.emitSyncPosition();
    });
    this.audio.addEventListener("ended", () => {
      this.stopSyncLoop();
      this.stopWatchdog();
      if (this.stopAfterSurah) {
        this.stopAfterSurah = false;
        this.callbacks.onSleepTick?.(0);
        this.callbacks.onSleepExpired?.();
        return;
      }
      this.callbacks.onEnded?.();
    });
    this.audio.addEventListener("error", () => {
      if (this.tryNextFallbackMirror("media error")) {
        return;
      }
      this.callbacks.onLoadingStateChange?.(false);
      this.stopSyncLoop();
      this.stopWatchdog();
      this.callbacks.onError?.("تعذر تشغيل التلاوة من الخادم الحالي. جرّب قارئًا آخر أو تأكد من الإنترنت.");
    });
  }

  stallRecoveriesReset() {
    this.stallRecoveryCount = 0;
  }

  abortVad() {
    if (this.vadAbortController) {
      try {
        this.vadAbortController.abort();
      } catch {}
      this.vadAbortController = null;
    }
  }

  stop() {
    this.loadGeneration += 1;
    this.abortVad();
    this.stopSyncLoop();
    this.stopWatchdog();
    this.audio.pause();
  }

  startWatchdog() {
    this.stopWatchdog();
    this.lastProgressPos = this.audio.currentTime || 0;
    this.lastProgressAt = Date.now();
    this.watchdogIntervalId = setInterval(() => {
      if (this.audio.paused || this.audio.ended || this.isSeeking || !this.audio.src) return;
      const now = Date.now();
      const ct = this.audio.currentTime || 0;
      if (ct > this.lastProgressPos + 0.05) {
        this.lastProgressPos = ct;
        this.lastProgressAt = now;
        this.stallRecoveryCount = 0;
        return;
      }
      if (now - this.lastProgressAt > 5500) {
        this.tryRecoverStall("watchdog");
      }
    }, 1500);
  }

  stopWatchdog() {
    if (this.watchdogIntervalId) {
      clearInterval(this.watchdogIntervalId);
      this.watchdogIntervalId = null;
    }
  }

  tryRecoverStall(reason) {
    if (this.audio.paused || !this.audio.src) return;
    if (this.stallRecoveryCount >= 3) {
      this.tryNextFallbackMirror(reason);
      return;
    }
    this.stallRecoveryCount += 1;
    const resumeAt = this.audio.currentTime || 0;
    this.lastProgressAt = Date.now();

    if (this.stallRecoveryCount >= 2 && this.candidateIndex + 1 < this.candidateUrls.length) {
      this.tryNextFallbackMirror(`stall:${reason}`, resumeAt);
      return;
    }

    const baseSrc = this.candidateUrls[this.candidateIndex] || this.audio.src;
    if (!baseSrc || baseSrc.startsWith("asset:") || baseSrc.includes("asset.localhost")) return;
    const sep = baseSrc.includes("?") ? "&" : "?";
    const reconnectUrl = `${baseSrc.split(/[?&]reconn=/)[0]}${sep}reconn=${Date.now()}`;
    this.audio.src = reconnectUrl;
    this.audio.load();
    this.audio.addEventListener(
      "loadedmetadata",
      () => {
        if (resumeAt > 0 && Number.isFinite(this.audio.duration) && resumeAt < this.audio.duration) {
          this.audio.currentTime = resumeAt;
        }
      },
      { once: true }
    );
    this.audio.play().catch(() => {});
  }

  tryNextFallbackMirror(reason, resumeAt = null) {
    if (this.candidateIndex + 1 >= this.candidateUrls.length) {
      return false;
    }
    this.candidateIndex += 1;
    const nextUrl = this.candidateUrls[this.candidateIndex];
    const seekSec = resumeAt !== null ? resumeAt : this.audio.currentTime || 0;
    this.stallRecoveryCount = 0;
    this.lastProgressAt = Date.now();
    this.callbacks.onLoadingStateChange?.(true);
    this.audio.removeAttribute("crossOrigin");
    this.abortVad();
    this.vadAttemptedForGen = -1;

    // Master-Audio-to-Timing Pairing Invariant on mirror fallback
    const matchesQcMaster = Boolean(this.activeSyncUrl && nextUrl === this.activeSyncUrl && this.wordSegments.length > 0);
    this.usingSyncStreamUrl = matchesQcMaster;
    if (!matchesQcMaster) {
      if (this.wordSegments.length > 0) {
        this.wordSegments = [];
      }
      if (this.mp3QuranTimings.length > 0) {
        this.ayahTimings = this.mp3QuranTimings;
        this.isEstimatedSync = false;
        this.syncMode = "ayah";
        this.activeMaster = { source: "mp3quran", audioUrl: nextUrl, syncMode: "ayah" };
      } else {
        this.applyEstimatedFallback(this.currentSurah, Number.isFinite(this.audio.duration) ? this.audio.duration : 0);
        this.activeMaster = { source: "generic", audioUrl: nextUrl, syncMode: this.syncMode };
      }
      this.callbacks.onSyncMetadataLoaded?.(this.getSyncMode());
    }

    this.audio.src = nextUrl;
    this.audio.load();
    if (seekSec > 0.5) {
      this.audio.addEventListener(
        "loadedmetadata",
        () => {
          if (Number.isFinite(this.audio.duration) && seekSec < this.audio.duration) {
            this.audio.currentTime = seekSec;
          }
        },
        { once: true }
      );
    }
    this.audio.play().catch((err) => console.warn("Fallback mirror play skipped:", reason, err));
    return true;
  }

  bindTauriEvents() {
    if (!tauriEvent?.listen) return;
    tauriEvent.listen("download-progress", (event) => {
      const { reciterId, surah, progress, downloadedBytes = 0, totalBytes = 0, status = "downloading" } = event.payload || {};
      const key = `${reciterId}:${surah}`;
      if (status === "completed") {
        this.downloads.delete(key);
        if (this.currentReciter?.id === reciterId) this.cachedSet.add(surah);
      } else if (status === "cancelled") {
        this.downloads.delete(key);
      } else {
        this.downloads.set(key, { reciterId, surah, progress, downloadedBytes, totalBytes, status });
      }
      this.callbacks.onDownloadProgress?.(reciterId, surah, progress, { downloadedBytes, totalBytes, status });
    });
  }

  setSyncOffsetMs(offsetMs) {
    const clamped = Math.max(-1500, Math.min(1500, Math.round(Number(offsetMs) || 0)));
    this.syncOffsetMs = clamped;
    this.emitSyncPosition();
    return clamped;
  }

  startSyncLoop() {
    if (this.syncRafId || typeof requestAnimationFrame === "undefined") return;
    let lastFrameNotify = 0;
    const tick = (now) => {
      this.emitSyncPosition();
      if (now - lastFrameNotify >= 45) {
        lastFrameNotify = now;
        const shiftedSec = Math.max(0, (this.audio.currentTime || 0) + (this.syncOffsetMs - 75) / 1000);
        this.callbacks.onSyncFrame?.(shiftedSec, this.audio.duration || 0);
      }
      if (!this.audio.paused) {
        this.syncRafId = requestAnimationFrame(tick);
      } else {
        this.syncRafId = null;
      }
    };
    this.syncRafId = requestAnimationFrame(tick);
  }

  stopSyncLoop() {
    if (this.syncRafId && typeof cancelAnimationFrame !== "undefined") {
      cancelAnimationFrame(this.syncRafId);
      this.syncRafId = null;
    }
  }

  setSurahAyahsProvider(fn) {
    this.surahAyahsProvider = fn;
  }

  estimateTotalDurationMs(ayahs) {
    if (!Array.isArray(ayahs) || ayahs.length === 0) return 0;
    let totalWeight = 0;
    for (const a of ayahs) {
      totalWeight += estimatePhoneticWeight(a?.t || "");
    }
    return Math.max(18000, totalWeight * 165 + ayahs.length * 650);
  }

  applyEstimatedFallback(surahNumber, durationSecs = 0) {
    const ayahs = this.surahAyahsProvider?.(surahNumber);
    if (!Array.isArray(ayahs) || ayahs.length === 0) {
      this.ayahTimings = [];
      this.isEstimatedSync = false;
      this.syncMode = this.wordSegments.length > 0 ? "word" : "none";
      return false;
    }
    const totalMs =
      Number.isFinite(durationSecs) && durationSecs > 1.5
        ? durationSecs * 1000
        : this.estimateTotalDurationMs(ayahs);
    const out = buildEstimatedTimings(ayahs, totalMs, surahNumber);
    this.ayahTimings = out;
    this.isEstimatedSync = out.length > 0;
    this.syncMode = out.length > 0 ? "estimated" : "none";
    return out.length > 0;
  }

  /**
   * Frozen B<->D contract helper for UI/Zen/Mini-player fallback estimation.
   */
  getEstimatedPosition(ayahs, posSecs = 0, surah = this.currentSurah) {
    if (!Array.isArray(ayahs) || ayahs.length === 0) return null;
    const durSecs = Number.isFinite(this.audio?.duration) && this.audio.duration > 1.5 ? this.audio.duration : 0;
    const totalMs = durSecs > 0 ? durSecs * 1000 : this.estimateTotalDurationMs(ayahs);
    const timings =
      this.syncMode === "estimated" && this.ayahTimings.length >= ayahs.length
        ? this.ayahTimings
        : buildEstimatedTimings(ayahs, totalMs, surah);
    if (!timings.length) return null;

    const ms = Math.max(0, (Number(posSecs) || 0) * 1000 + this.syncOffsetMs);
    const hit = findTimingAtMs(timings, ms, surah);
    if (!hit) return null;
    return {
      ayahNum: Number(hit.ayah),
      startMs: Number(hit.start_time) || 0,
      endMs: Number(hit.end_time) || 0,
    };
  }

  async maybeTriggerVadAnalysis(gen) {
    if (gen !== this.loadGeneration) return;
    if (this.vadAttemptedForGen === gen) return;
    if (this.syncMode !== "estimated" && this.syncMode !== "none") return;

    const ayahs = this.surahAyahsProvider?.(this.currentSurah);
    if (!Array.isArray(ayahs) || ayahs.length === 0) return;

    const audioUrl = this.audio?.src;
    if (!audioUrl || !audioUrl.startsWith("http")) return;

    this.vadAttemptedForGen = gen;
    this.abortVad();
    const controller = new AbortController();
    this.vadAbortController = controller;

    const cacheKey = `${this.currentReciter?.id || "rec"}:${this.currentSurah}:${audioUrl}`;
    const result = await analyzeAudioUrlVad({
      url: audioUrl,
      cacheKey,
      ayahs,
      surah: this.currentSurah,
      signal: controller.signal,
    });

    if (!result || controller.signal.aborted || gen !== this.loadGeneration) return;
    if (this.syncMode !== "estimated" && this.syncMode !== "none") return;

    this.ayahTimings = result.timings;
    this.isEstimatedSync = false;
    this.syncMode = "vad";
    this.activeMaster = { ...this.activeMaster, syncMode: "vad" };
    this.callbacks.onSyncMetadataLoaded?.("vad");
    this.emitSyncPosition();
  }

  emitSyncPosition() {
    if (this.wordSegments.length === 0 && this.ayahTimings.length === 0) {
      const prevMode = this.syncMode;
      this.applyEstimatedFallback(this.currentSurah, Number.isFinite(this.audio.duration) ? this.audio.duration : 0);
      if (this.ayahTimings.length === 0) return;
      if (prevMode === "none" && this.syncMode !== "none") {
        this.callbacks.onSyncMetadataLoaded?.(this.getSyncMode());
      }
    }

    // Scale timestamps proportionally ONLY for Tier 1 (word) & Tier 2 (ayah); never scale VAD/Estimated!
    let posSecs = this.audio.currentTime || 0;
    if (
      (this.syncMode === "word" || this.syncMode === "ayah") &&
      Number.isFinite(this.audio.duration) &&
      this.audio.duration > 15
    ) {
      const refMs = this.wordSegments.length > 0
        ? (this.wordSegments[this.wordSegments.length - 1]?.timestamp_to || 0)
        : (this.ayahTimings[this.ayahTimings.length - 1]?.end_time || 0);
      const refSecs = refMs / 1000;
      if (refSecs > 15) {
        const ratio = refSecs / this.audio.duration;
        if (Math.abs(ratio - 1) > 0.035 && ratio > 0.45 && ratio < 2.2) {
          posSecs *= ratio;
        }
      }
    }

    // Exact additive user-calibratable offset (clamped -1500..1500, default +75ms)
    const ms = Math.max(0, posSecs * 1000 + this.syncOffsetMs);
    const hasOpeningBismillah = this.currentSurah !== 1 && this.currentSurah !== 9;
    let activeAyah = null;
    let activeWord = null;
    let segMaxWord = 0;

    if (this.wordSegments.length > 0) {
      let matched = null;
      if (
        hasOpeningBismillah &&
        this.wordSegments[0].timestamp_from > 1800 &&
        ms < this.wordSegments[0].timestamp_from - 200
      ) {
        this.callbacks.onSyncUpdate?.(0, null, 0);
        return;
      }
      if (ms < this.wordSegments[0].timestamp_from) {
        matched = this.wordSegments[0];
      } else {
        let lo = 0;
        let hi = this.wordSegments.length - 1;
        while (lo <= hi) {
          const mid = (lo + hi) >> 1;
          const item = this.wordSegments[mid];
          if (ms < item.timestamp_from) {
            hi = mid - 1;
          } else if (ms > item.timestamp_to) {
            lo = mid + 1;
          } else {
            matched = item;
            break;
          }
        }
        if (!matched && hi >= 0) {
          matched = this.wordSegments[hi];
        }
      }
      if (matched) {
        activeAyah = matched.ayahNum;
        if (Array.isArray(matched.segments) && matched.segments.length > 0 && ms >= matched.timestamp_from) {
          let lastStartedWord = null;
          for (const seg of matched.segments) {
            if (Number(seg[0]) > segMaxWord) segMaxWord = Number(seg[0]);
            if (ms >= seg[1] && ms <= seg[2]) {
              activeWord = Number(seg[0]);
            } else if (ms >= seg[1]) {
              lastStartedWord = Number(seg[0]);
            }
          }
          if (activeWord === null && ms <= matched.timestamp_to) {
            activeWord = lastStartedWord;
          }
        }
      }
    } else if (this.ayahTimings.length > 0) {
      const hit = findTimingAtMs(this.ayahTimings, ms, this.currentSurah);
      if (hit) {
        if (Number(hit.ayah) === 0) {
          this.callbacks.onSyncUpdate?.(0, null, 0);
          return;
        }
        activeAyah = Number(hit.ayah);
      }
    }

    if (activeAyah !== null && activeAyah >= 0) {
      this.callbacks.onSyncUpdate?.(activeAyah, activeWord, segMaxWord);
    }
  }

  getSyncMode() {
    if (this.wordSegments.length > 0) return "word";
    if (this.syncMode === "vad" || this.syncMode === "estimated" || this.syncMode === "ayah") {
      return this.syncMode;
    }
    if (this.ayahTimings.length > 0) {
      return this.isEstimatedSync ? "estimated" : "ayah";
    }
    return "none";
  }

  getNormalizedAyahTimings() {
    if (this.wordSegments.length > 0) {
      return this.wordSegments.map((item, idx) => ({
        ayah: item.ayahNum || idx + 1,
        start_time: item.timestamp_from,
        end_time: item.timestamp_to,
      }));
    }
    return this.ayahTimings;
  }

  getAyahTimingWindow(ayahNumber) {
    if (this.wordSegments.length > 0) {
      const entry = this.wordSegments.find((item) => item.ayahNum === ayahNumber);
      if (entry) {
        return {
          startMs: Number(entry.timestamp_from) || 0,
          endMs: Number(entry.timestamp_to) || 0,
          hasWordSegments: Array.isArray(entry.segments) && entry.segments.length > 0,
        };
      }
    }
    if (this.ayahTimings.length > 0) {
      const entry = this.ayahTimings.find((t) => Number(t.ayah) === ayahNumber);
      if (entry) {
        return {
          startMs: Number(entry.start_time) || 0,
          endMs: Number(entry.end_time) || 0,
          hasWordSegments: false,
        };
      }
    }
    return null;
  }

  getAyahStartMs(ayahNumber) {
    const win = this.getAyahTimingWindow(ayahNumber);
    return win ? win.startMs : null;
  }

  setVolume(vol) {
    const clamped = Math.max(0, Math.min(1, Number(vol) || 0));
    this.baseVolume = clamped;
    this.audio.volume = clamped;
    if (clamped > 0) this.lastMutedVolume = clamped;
  }

  setSpeed(speed) {
    this.playbackRate = speed;
    this.audio.playbackRate = speed;
  }

  toggleMute() {
    if (this.audio.volume > 0) {
      this.lastMutedVolume = this.audio.volume;
      this.audio.volume = 0;
    } else {
      const next = this.lastMutedVolume || 0.85;
      this.baseVolume = next;
      this.audio.volume = next;
    }
    return this.audio.volume;
  }

  async refreshCachedSurahs(reciterId) {
    if (!tauriCore?.invoke) {
      this.cachedSet = new Set();
      return this.cachedSet;
    }
    try {
      const list = await tauriCore.invoke("list_cached_surahs", { reciterId });
      this.cachedSet = new Set(list);
    } catch {
      this.cachedSet = new Set();
    }
    return this.cachedSet;
  }

  isSurahCached(surahNumber) {
    return this.cachedSet.has(surahNumber);
  }

  async fetchQuranComSync(reciter, surahNumber) {
    if (!reciter?.quranComId) return null;
    try {
      let raw = "";
      if (tauriCore?.invoke) {
        raw = await tauriCore.invoke("fetch_surah_sync_data", {
          quranReciterId: reciter.quranComId,
          reciterId: reciter.id,
          surah: surahNumber,
        });
      } else if (typeof fetch === "function") {
        const resp = await fetch(
          `https://api.quran.com/api/v4/chapter_recitations/${reciter.quranComId}/${surahNumber}?segments=true`
        );
        raw = resp.ok ? await resp.text() : "";
      }
      if (!raw) return null;
      const parsed = JSON.parse(raw);
      const audioFile = parsed?.audio_file;
      const audioUrl = normalizeAudioMasterUrl(audioFile?.audio_url);
      if (!audioUrl) return null;

      const wordSegments = parseWordSyncTimestamps(audioFile);
      const expectedCount = this.surahAyahsProvider?.(surahNumber)?.length || 0;
      if (!validateWordSyncMatchesSurah(wordSegments, expectedCount)) {
        return null;
      }
      return { audioUrl, wordSegments };
    } catch (err) {
      console.warn("Word sync fetch failed:", err);
      return null;
    }
  }

  async fetchMp3QuranTimings(reciter, surahNumber) {
    if (!reciter?.timingId) return [];
    try {
      let data = null;
      if (tauriCore?.invoke) {
        data = await tauriCore.invoke("fetch_ayah_timings", {
          timingId: reciter.timingId,
          surah: surahNumber,
        });
      } else if (typeof fetch === "function") {
        const resp = await fetch(
          `https://www.mp3quran.net/api/v3/ayat_timing?surah=${surahNumber}&read=${reciter.timingId}`
        );
        data = resp.ok ? await resp.json() : null;
      }
      return parseMp3QuranTimings(data);
    } catch (err) {
      console.warn("Could not load ayah timings:", err);
      return [];
    }
  }

  async loadSyncMetadata(reciter, surahNumber) {
    this.wordSegments = [];
    this.ayahTimings = [];
    this.mp3QuranTimings = [];
    this.qcCandidate = null;
    this.syncMode = "none";
    this.isEstimatedSync = false;
    this.activeSyncUrl = null;
    this.usingSyncStreamUrl = false;

    // Fetch Tier 1 (Quran.com) AND Tier 2 (MP3Quran ayat_timing) concurrently whenever available.
    const [qcResult, mp3Timings] = await Promise.all([
      this.fetchQuranComSync(reciter, surahNumber),
      this.fetchMp3QuranTimings(reciter, surahNumber),
    ]);

    this.qcCandidate = qcResult;
    this.mp3QuranTimings = mp3Timings;

    if (qcResult) {
      this.activeSyncUrl = qcResult.audioUrl;
      this.wordSegments = qcResult.wordSegments;
      this.syncMode = "word";
      return;
    }
    if (mp3Timings.length > 0) {
      this.ayahTimings = mp3Timings;
      this.syncMode = "ayah";
      return;
    }
    this.applyEstimatedFallback(surahNumber, Number.isFinite(this.audio.duration) ? this.audio.duration : 0);
  }

  async loadTrack(reciter, surahNumber, autoplay = false, seekToSecs = 0) {
    const gen = ++this.loadGeneration;
    this.abortVad();
    this.vadAttemptedForGen = -1;

    const reciterChanged = this.currentReciter?.id !== reciter.id;
    this.currentReciter = reciter;
    this.currentSurah = surahNumber;

    if (reciterChanged) {
      await this.refreshCachedSurahs(reciter.id);
      if (gen !== this.loadGeneration) return;
    }

    if (reciter.qaQariId) {
      await resolveQaSurahsForReciter(reciter);
      if (gen !== this.loadGeneration) return;
      if (Array.isArray(reciter.surahs) && reciter.surahs.length > 0 && !reciter.surahs.includes(surahNumber)) {
        surahNumber = reciter.surahs[0];
        this.currentSurah = surahNumber;
        this.callbacks.onSurahAdjusted?.(surahNumber);
      }
    }

    await this.loadSyncMetadata(reciter, surahNumber);
    if (gen !== this.loadGeneration) return;

    const baseStreamUrl = this.activeSyncUrl || buildSurahAudioUrl(reciter, surahNumber);
    this.candidateUrls = buildSurahFallbackUrls(reciter, surahNumber, baseStreamUrl);
    this.candidateIndex = 0;

    let sourceUrl = this.candidateUrls[0];
    let cachedMaster = null;
    if (tauriCore?.invoke && tauriCore?.convertFileSrc) {
      try {
        const cachedPath = await tauriCore.invoke("get_cached_audio_path", {
          reciterId: reciter.id,
          surah: surahNumber,
        });
        if (gen !== this.loadGeneration) return;
        if (cachedPath) {
          sourceUrl = tauriCore.convertFileSrc(cachedPath);
          this.candidateUrls.unshift(sourceUrl);
          cachedMaster = getAudioMasterEntry(reciter.id, surahNumber);
          try {
            const rustMaster = await tauriCore.invoke("get_cached_audio_master", {
              reciterId: reciter.id,
              surah: surahNumber,
            });
            if (rustMaster && typeof rustMaster === "object") {
              cachedMaster = rustMaster;
            }
          } catch {}
          if (gen !== this.loadGeneration) return;
        }
      } catch (err) {
        console.warn("Cache lookup failed, falling back to stream:", err);
      }
    }

    const isCachedLocal = sourceUrl.startsWith("asset:") || sourceUrl.includes("asset.localhost");

    // Enforce Master-Audio-to-Timing Pairing Invariant
    let allowWordSync = false;
    if (isCachedLocal) {
      if (cachedMaster?.source === "mp3quran") {
        allowWordSync = false;
      } else if (cachedMaster?.source === "quran_com") {
        allowWordSync = this.wordSegments.length > 0;
      } else {
        // Legacy cache without master metadata: allow word segments only tentatively and verify duration.
        allowWordSync = this.wordSegments.length > 0;
      }
    } else {
      allowWordSync = Boolean(this.activeSyncUrl && sourceUrl === this.activeSyncUrl && this.wordSegments.length > 0);
    }

    this.usingSyncStreamUrl = allowWordSync;
    if (!allowWordSync) {
      this.wordSegments = [];
      if (this.mp3QuranTimings.length > 0) {
        this.ayahTimings = this.mp3QuranTimings;
        this.isEstimatedSync = false;
        this.syncMode = "ayah";
        this.activeMaster = { source: "mp3quran", audioUrl: sourceUrl, syncMode: "ayah" };
      } else {
        const knownDur =
          this.audio.src === sourceUrl && Number.isFinite(this.audio.duration) && this.audio.duration > 1.5
            ? this.audio.duration
            : 0;
        this.applyEstimatedFallback(surahNumber, knownDur);
        this.activeMaster = { source: "generic", audioUrl: sourceUrl, syncMode: this.getSyncMode() };
      }
    } else {
      this.syncMode = "word";
      this.activeMaster = { source: "quran_com", audioUrl: sourceUrl, syncMode: "word" };
      if (isCachedLocal && !cachedMaster?.source) {
        const expectedEndSec = (this.wordSegments[this.wordSegments.length - 1]?.timestamp_to || 0) / 1000;
        const checkCachedSync = () => {
          if (gen !== this.loadGeneration || !Number.isFinite(this.audio.duration) || expectedEndSec <= 1) return;
          if (Math.abs(this.audio.duration - expectedEndSec) > 3.0) {
            this.wordSegments = [];
            this.usingSyncStreamUrl = false;
            if (this.mp3QuranTimings.length > 0) {
              this.ayahTimings = this.mp3QuranTimings;
              this.isEstimatedSync = false;
              this.syncMode = "ayah";
              this.activeMaster = { source: "mp3quran", audioUrl: sourceUrl, syncMode: "ayah" };
            } else {
              this.applyEstimatedFallback(surahNumber, this.audio.duration);
              this.activeMaster = { source: "generic", audioUrl: sourceUrl, syncMode: this.getSyncMode() };
            }
            this.callbacks.onSyncMetadataLoaded?.(this.getSyncMode());
            this.emitSyncPosition();
          }
        };
        this.audio.addEventListener("loadedmetadata", checkCachedSync, { once: true });
      }
    }

    this.callbacks.onSyncMetadataLoaded?.(this.getSyncMode());

    if (this.sleepFadeIntervalId) {
      clearInterval(this.sleepFadeIntervalId);
      this.sleepFadeIntervalId = null;
    }
    const targetVol = this.baseVolume > 0 ? this.baseVolume : 0.85;
    this.audio.muted = false;
    this.audio.volume = targetVol;

    if (this.audio.src !== sourceUrl) {
      this.audio.pause();
      this.audio.removeAttribute("crossOrigin");
      this.audio.muted = false;
      this.audio.volume = targetVol;
      this.stallRecoveryCount = 0;
      this.lastProgressPos = 0;
      this.lastProgressAt = Date.now();
      this.audio.src = sourceUrl;
      this.audio.load();
    } else if (this.audio.readyState >= 4) {
      this.maybeTriggerVadAnalysis(gen);
    }

    if (seekToSecs > 0) {
      const applySeek = () => {
        if (Number.isFinite(this.audio.duration) && seekToSecs < this.audio.duration) {
          this.audio.currentTime = seekToSecs;
          this.emitSyncPosition();
        }
      };
      if (this.audio.readyState >= 1) {
        applySeek();
      } else {
        this.audio.addEventListener("loadedmetadata", applySeek, { once: true });
      }
    }

    if (autoplay) {
      this.audio.play().catch((err) => {
        console.warn("Play deferred until canplay:", err);
        this.audio.addEventListener(
          "canplay",
          () => {
            if (gen === this.loadGeneration && this.audio.paused) {
              this.audio.muted = false;
              this.audio.volume = this.baseVolume > 0 ? this.baseVolume : 0.85;
              this.audio.play().catch(() => {});
            }
          },
          { once: true }
        );
      });
    } else {
      this.callbacks.onPlayStateChange?.(!this.audio.paused);
    }
  }

  fadeOutAndStop(onDone) {
    clearInterval(this.sleepFadeIntervalId);
    const startVol = this.audio.volume;
    const steps = 24;
    let step = 0;
    this.sleepFadeIntervalId = setInterval(() => {
      step += 1;
      const ratio = Math.max(0, 1 - step / steps);
      this.audio.volume = Math.max(0, startVol * ratio);
      this.callbacks.onSleepFade?.(ratio);
      if (step >= steps) {
        clearInterval(this.sleepFadeIntervalId);
        this.sleepFadeIntervalId = null;
        this.audio.pause();
        this.audio.volume = this.baseVolume;
        this.callbacks.onSleepFade?.(1);
        onDone?.();
      }
    }, 380);
  }

  setStopAfterSurah(enabled) {
    this.stopAfterSurah = Boolean(enabled);
    if (this.stopAfterSurah) {
      clearTimeout(this.sleepTimeoutId);
      clearInterval(this.sleepIntervalId);
      this.sleepTimeoutId = null;
      this.sleepIntervalId = null;
      this.sleepEndAt = 0;
      this.callbacks.onSleepTick?.("end");
    } else if (!this.sleepEndAt) {
      this.callbacks.onSleepTick?.(0);
    }
  }

  async togglePlayPause() {
    if (!this.audio.src && this.currentReciter) {
      await this.loadTrack(this.currentReciter, this.currentSurah, true);
      return;
    }
    if (this.audio.paused) {
      await this.audio.play();
    } else {
      this.audio.pause();
    }
  }

  seekToPercent(percent) {
    if (!Number.isFinite(this.audio.duration) || this.audio.duration <= 0) return;
    this.audio.currentTime = (percent / 100) * this.audio.duration;
    this.emitSyncPosition();
  }

  seekBy(deltaSeconds) {
    if (!Number.isFinite(this.audio.duration)) return;
    this.audio.currentTime = Math.max(
      0,
      Math.min(this.audio.duration, this.audio.currentTime + deltaSeconds)
    );
    this.emitSyncPosition();
  }

  seekToMs(ms) {
    if (!Number.isFinite(ms)) return;
    const secs = Math.max(0, ms / 1000);
    if (this.audio.readyState >= 1) {
      this.audio.currentTime = secs;
      this.emitSyncPosition();
    } else {
      this.audio.addEventListener(
        "loadedmetadata",
        () => {
          this.audio.currentTime = secs;
          this.emitSyncPosition();
        },
        { once: true }
      );
    }
  }

  getDownloadInfo(reciterId, surah) {
    return this.downloads.get(`${reciterId}:${surah}`) || null;
  }

  async startOrResumeDownload(reciter, surah) {
    if (!tauriCore?.invoke || !reciter) {
      throw new Error("التحميل المحلي متاح فقط داخل تطبيق سطح المكتب");
    }
    const reciterId = reciter.id;
    const key = `${reciterId}:${surah}`;

    let masterSource = reciter.timingId ? "mp3quran" : "generic";
    let url = buildSurahAudioUrl(reciter, surah);
    if (this.currentReciter?.id === reciterId && this.currentSurah === surah && this.activeSyncUrl) {
      url = this.activeSyncUrl;
      masterSource = "quran_com";
    } else if (reciter.quranComId) {
      const qc = await this.fetchQuranComSync(reciter, surah);
      if (qc?.audioUrl) {
        url = qc.audioUrl;
        masterSource = "quran_com";
      }
    }

    const prev = this.downloads.get(key) || { reciterId, surah, progress: 0, downloadedBytes: 0, totalBytes: 0 };
    this.downloads.set(key, { ...prev, status: "downloading" });
    this.callbacks.onDownloadProgress?.(reciterId, surah, prev.progress || 0, {
      downloadedBytes: prev.downloadedBytes || 0,
      totalBytes: prev.totalBytes || 0,
      status: "downloading",
    });

    try {
      await tauriCore.invoke("download_surah_audio", { reciterId, surah, url });
      writeAudioMasterEntry(reciterId, surah, { source: masterSource, audio_url: url });
      this.downloads.delete(key);
      if (this.currentReciter?.id === reciterId) this.cachedSet.add(surah);
      return { status: "completed" };
    } catch (err) {
      const msg = String(err || "");
      if (msg.includes("paused")) {
        const cur = this.downloads.get(key);
        if (cur) this.downloads.set(key, { ...cur, status: "paused" });
        return { status: "paused" };
      }
      if (msg.includes("cancelled")) {
        this.downloads.delete(key);
        return { status: "cancelled" };
      }
      this.downloads.delete(key);
      throw err;
    }
  }

  async pauseDownload(reciterId, surah) {
    if (!tauriCore?.invoke) return;
    const key = `${reciterId}:${surah}`;
    const cur = this.downloads.get(key);
    if (cur) this.downloads.set(key, { ...cur, status: "paused" });
    await tauriCore.invoke("pause_surah_download", { reciterId, surah });
    this.callbacks.onDownloadProgress?.(reciterId, surah, cur?.progress || 0, {
      downloadedBytes: cur?.downloadedBytes || 0,
      totalBytes: cur?.totalBytes || 0,
      status: "paused",
    });
  }

  async cancelDownload(reciterId, surah) {
    if (!tauriCore?.invoke) return;
    this.downloads.delete(`${reciterId}:${surah}`);
    await tauriCore.invoke("cancel_surah_download", { reciterId, surah });
    this.callbacks.onDownloadProgress?.(reciterId, surah, 0, { downloadedBytes: 0, totalBytes: 0, status: "cancelled" });
  }

  async deleteCachedSurah(reciterId, surah) {
    if (!tauriCore?.invoke) return;
    await tauriCore.invoke("delete_cached_surah", { reciterId, surah });
    deleteAudioMasterEntry(reciterId, surah);
    if (this.currentReciter?.id === reciterId) this.cachedSet.delete(surah);
  }

  async getDownloadDirectory() {
    if (!tauriCore?.invoke) return { path: "التخزين التلقائي للنظام (AppData\\Uns\\audio_cache)", isCustom: false };
    return await tauriCore.invoke("get_download_directory");
  }

  async pickDownloadFolder() {
    if (!tauriCore?.invoke) throw new Error("اختيار المجلد متاح فقط في تطبيق سطح المكتب");
    return await tauriCore.invoke("pick_download_folder");
  }

  async resetDownloadDirectory() {
    if (!tauriCore?.invoke) return { path: "التخزين التلقائي للنظام", isCustom: false };
    return await tauriCore.invoke("set_download_directory", { dirPath: null });
  }

  async toggleCacheForCurrent() {
    if (!tauriCore?.invoke || !this.currentReciter) {
      throw new Error("التخزين المحلي متاح فقط داخل تطبيق سطح المكتب");
    }
    const reciterId = this.currentReciter.id;
    const surah = this.currentSurah;

    if (this.cachedSet.has(surah)) {
      await this.deleteCachedSurah(reciterId, surah);
      return { cached: false };
    }

    const res = await this.startOrResumeDownload(this.currentReciter, surah);
    return { cached: res.status === "completed", status: res.status };
  }

  setSleepTimer(minutes) {
    clearTimeout(this.sleepTimeoutId);
    clearInterval(this.sleepIntervalId);
    clearInterval(this.sleepFadeIntervalId);
    this.sleepTimeoutId = null;
    this.sleepIntervalId = null;
    this.sleepFadeIntervalId = null;
    this.sleepEndAt = 0;
    this.audio.volume = this.baseVolume;

    if (!minutes || minutes <= 0) {
      if (!this.stopAfterSurah) {
        this.callbacks.onSleepTick?.(0);
      }
      return;
    }

    this.stopAfterSurah = false;
    this.sleepEndAt = Date.now() + minutes * 60 * 1000;
    this.callbacks.onSleepTick?.(minutes);

    this.sleepIntervalId = setInterval(() => {
      const remainingMins = Math.ceil((this.sleepEndAt - Date.now()) / 60000);
      this.callbacks.onSleepTick?.(Math.max(0, remainingMins));
    }, 15000);

    this.sleepTimeoutId = setTimeout(() => {
      this.fadeOutAndStop(() => {
        this.setSleepTimer(0);
        this.callbacks.onSleepExpired?.();
      });
    }, minutes * 60 * 1000);
  }
}

function findTimingAtMs(timings, ms, surah) {
  if (!Array.isArray(timings) || timings.length === 0) return null;
  const hasOpeningBismillah = surah !== 1 && surah !== 9;
  const explicitZero = timings.find((t) => Number(t.ayah) === 0);
  const positiveTimings = timings.filter((t) => Number(t.ayah) > 0);
  const firstPos = positiveTimings[0];

  if (hasOpeningBismillah) {
    if (explicitZero && ms >= Number(explicitZero.start_time) && ms < Number(explicitZero.end_time)) {
      return explicitZero;
    }
    if (firstPos && Number(firstPos.start_time) > 1800 && ms < Number(firstPos.start_time) - 200) {
      return { ayah: 0, start_time: 0, end_time: Number(firstPos.start_time) };
    }
  }

  if (!positiveTimings.length) return explicitZero || null;
  if (ms < Number(positiveTimings[0].start_time)) return positiveTimings[0];

  let lo = 0;
  let hi = positiveTimings.length - 1;
  while (lo <= hi) {
    const mid = (lo + hi) >> 1;
    const item = positiveTimings[mid];
    const s = Number(item.start_time);
    const e = Number(item.end_time);
    if (ms < s) {
      hi = mid - 1;
    } else if (ms > e) {
      lo = mid + 1;
    } else {
      return item;
    }
  }
  return hi >= 0 ? positiveTimings[hi] : positiveTimings[0];
}

export function formatTime(seconds) {
  if (!Number.isFinite(seconds) || seconds < 0) return "0:00";
  const total = Math.floor(seconds);
  const mins = Math.floor(total / 60);
  const secs = total % 60;
  return `${mins}:${String(secs).padStart(2, "0")}`;
}
