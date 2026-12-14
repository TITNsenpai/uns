/**
 * Audio playback controller combining:
 * - Quran.com v4 word-by-word & ayah-by-ayah millisecond sync
 * - mp3quran.net ayah timing fallback (for Hifz & 244 reciters)
 * - Offline Rust MP3 cache priority
 * - Speed control, ±10s seek, download management, and sleep timer
 */

import { buildSurahAudioUrl, buildSurahFallbackUrls, resolveQaSurahsForReciter } from "./reciters.js";

const tauriCore = window.__TAURI__?.core;
const tauriEvent = window.__TAURI__?.event;

export class QuranAudioPlayer {
  constructor(callbacks) {
    this.audio = new Audio();
    this.audio.preload = "auto";
    this.callbacks = callbacks;
    if (typeof window !== "undefined") window.__unsPlayer = this;

    this.currentSurah = 1;
    this.currentReciter = null;
    this.cachedSet = new Set();
    this.downloads = new Map();

    // Sync state: wordSegments (Quran.com) or ayahTimings (mp3quran.net)
    this.wordSegments = [];
    this.ayahTimings = [];
    this.isEstimatedSync = false;
    this.activeSyncUrl = null;
    this.usingSyncStreamUrl = false;
    this.syncRafId = null;
    this.syncOffsetMs = 75;
    this.surahAyahsProvider = null;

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
      if (this.isEstimatedSync && Number.isFinite(this.audio.duration) && this.audio.duration > 1.5) {
        this.applyEstimatedFallback(this.currentSurah, this.audio.duration);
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

    // Try next mirror immediately on second retry if alternate mirrors exist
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
    this.usingSyncStreamUrl = nextUrl === this.activeSyncUrl;
    if (!this.usingSyncStreamUrl && this.wordSegments.length > 0) {
      this.wordSegments = [];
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
    if (this.syncRafId) return;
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
    if (this.syncRafId) {
      cancelAnimationFrame(this.syncRafId);
      this.syncRafId = null;
    }
  }

  setSurahAyahsProvider(fn) {
    this.surahAyahsProvider = fn;
  }

  applyEstimatedFallback(surahNumber, durationSecs = 0) {
    const ayahs = this.surahAyahsProvider?.(surahNumber);
    if (!Array.isArray(ayahs) || ayahs.length === 0) return false;
    const totalChars = ayahs.reduce((sum, a) => sum + Math.max(8, String(a.t || "").length), 0);
    const estDur = durationSecs > 2
      ? durationSecs
      : Math.max(18, totalChars * 0.13 + ayahs.length * 0.95);
    const totalMs = estDur * 1000;
    const hasBismillah = surahNumber !== 1 && surahNumber !== 9 && estDur > 12;
    const introMs = hasBismillah ? Math.max(2400, Math.min(4400, totalMs * 0.08)) : 0;
    const availMs = Math.max(1000, totalMs - introMs);
    const weights = ayahs.map((a) => String(a.t || "").replace(/\s+/g, "").length + 10);
    const wSum = weights.reduce((a, b) => a + b, 0) || 1;
    const out = [];
    if (hasBismillah) {
      out.push({ ayah: 0, start_time: 0, end_time: introMs });
    }
    let cursor = introMs;
    ayahs.forEach((a, i) => {
      const span = availMs * (weights[i] / wSum);
      const next = i + 1 === ayahs.length ? totalMs : cursor + span;
      out.push({ ayah: a.n, start_time: cursor, end_time: next });
      cursor = next;
    });
    this.ayahTimings = out;
    this.isEstimatedSync = true;
    return true;
  }

  emitSyncPosition() {
    if (this.wordSegments.length === 0 && this.ayahTimings.length === 0) {
      this.applyEstimatedFallback(this.currentSurah, Number.isFinite(this.audio.duration) ? this.audio.duration : 0);
      if (this.ayahTimings.length === 0) return;
    }
    // Scale timestamps proportionally if active audio master differs noticeably in total duration
    let posSecs = this.audio.currentTime || 0;
    if (!this.isEstimatedSync && Number.isFinite(this.audio.duration) && this.audio.duration > 15) {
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
    // User-calibratable offset (default +75ms lookahead) compensates audio output latency or early/late tracks
    const ms = Math.max(0, posSecs * 1000 + this.syncOffsetMs);
    const hasOpeningBismillah = this.currentSurah !== 1 && this.currentSurah !== 9;
    let activeAyah = null;
    let activeWord = null;
    let segMaxWord = 0;

    if (this.wordSegments.length > 0) {
      let matched = null;
      if (hasOpeningBismillah && this.wordSegments[0].timestamp_from > 1800 && ms < this.wordSegments[0].timestamp_from - 200) {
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
      const explicitZero = this.ayahTimings.find((t) => Number(t.ayah) === 0);
      const positiveTimings = this.ayahTimings.filter((t) => Number(t.ayah) > 0);
      const firstPos = positiveTimings[0];
      if (
        hasOpeningBismillah &&
        ((explicitZero && ms >= Number(explicitZero.start_time) && ms < Number(explicitZero.end_time)) ||
          (firstPos && Number(firstPos.start_time) > 1800 && ms < Number(firstPos.start_time) - 200))
      ) {
        this.callbacks.onSyncUpdate?.(0, null, 0);
        return;
      }
      const hit = positiveTimings.find(
        (t) => ms >= Number(t.start_time) && ms <= Number(t.end_time)
      );
      if (hit) {
        activeAyah = Number(hit.ayah);
      } else if (firstPos && ms < Number(firstPos.start_time)) {
        activeAyah = Number(firstPos.ayah);
      } else {
        for (let i = positiveTimings.length - 1; i >= 0; i -= 1) {
          if (ms >= Number(positiveTimings[i].start_time)) {
            activeAyah = Number(positiveTimings[i].ayah);
            break;
          }
        }
      }
    }

    if (activeAyah !== null && activeAyah >= 0) {
      this.callbacks.onSyncUpdate?.(activeAyah, activeWord, segMaxWord);
    }
  }

  getSyncMode() {
    if (this.wordSegments.length > 0) return "word";
    if (this.ayahTimings.length > 0) return "ayah";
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

  setVolume(volume) {
    const clamped = Math.max(0, Math.min(1, volume));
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
      this.audio.volume = this.lastMutedVolume || 0.85;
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

  async loadSyncMetadata(reciter, surahNumber) {
    this.wordSegments = [];
    this.ayahTimings = [];
    this.isEstimatedSync = false;
    this.activeSyncUrl = null;
    this.usingSyncStreamUrl = false;

    if (reciter.quranComId) {
      try {
        const raw = tauriCore?.invoke
          ? await tauriCore.invoke("fetch_surah_sync_data", {
              quranReciterId: reciter.quranComId,
              reciterId: reciter.id,
              surah: surahNumber,
            })
          : await fetch(`https://api.quran.com/api/v4/chapter_recitations/${reciter.quranComId}/${surahNumber}?segments=true`).then((r) => (r.ok ? r.text() : ""));
        if (raw) {
          const parsed = JSON.parse(raw);
          const audioFile = parsed?.audio_file;
          if (audioFile?.audio_url && Array.isArray(audioFile?.timestamps)) {
            this.activeSyncUrl = String(audioFile.audio_url).startsWith("http")
              ? audioFile.audio_url
              : `https://verses.quran.com/${String(audioFile.audio_url).replace(/^\/+/, "")}`;
            this.wordSegments = audioFile.timestamps
              .map((item, idx) => ({
                ...item,
                ayahNum: Number(String(item.verse_key || "").split(":")[1]) || idx + 1,
                timestamp_from: Number(item.timestamp_from) || 0,
                timestamp_to: Number(item.timestamp_to) || 0,
              }))
              .sort((a, b) => a.timestamp_from - b.timestamp_from);
            this.callbacks.onSyncMetadataLoaded?.("word");
            return;
          }
        }
      } catch (err) {
        console.warn("Word sync fetch failed, checking mp3quran timings:", err);
      }
    }

    if (reciter.timingId) {
      try {
        const data = tauriCore?.invoke
          ? await tauriCore.invoke("fetch_ayah_timings", {
              timingId: reciter.timingId,
              surah: surahNumber,
            })
          : await fetch(`https://www.mp3quran.net/api/v3/ayat_timing?surah=${surahNumber}&read=${reciter.timingId}`).then((r) => (r.ok ? r.json() : null));
        if (Array.isArray(data) && data.length > 0) {
          this.ayahTimings = data
            .filter((t) => Number(t.ayah) >= 0)
            .sort((a, b) => Number(a.start_time) - Number(b.start_time));
          this.callbacks.onSyncMetadataLoaded?.("ayah");
          return;
        }
      } catch (err) {
        console.warn("Could not load ayah timings:", err);
      }
    }

    this.applyEstimatedFallback(surahNumber, Number.isFinite(this.audio.duration) ? this.audio.duration : 0);
    this.callbacks.onSyncMetadataLoaded?.(this.ayahTimings.length > 0 ? "ayah" : "none");
  }

  async loadTrack(reciter, surahNumber, autoplay = false, seekToSecs = 0) {
    const gen = ++this.loadGeneration;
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
        }
      } catch (err) {
        console.warn("Cache lookup failed, falling back to stream:", err);
      }
    }

    const isCachedLocal = sourceUrl.startsWith("asset:") || sourceUrl.includes("asset.localhost");
    this.usingSyncStreamUrl = (sourceUrl === this.activeSyncUrl || isCachedLocal) && this.wordSegments.length > 0;
    if (!this.usingSyncStreamUrl && this.wordSegments.length > 0) {
      this.wordSegments = [];
      if (reciter.timingId && this.ayahTimings.length === 0 && tauriCore?.invoke) {
        try {
          const data = await tauriCore.invoke("fetch_ayah_timings", {
            timingId: reciter.timingId,
            surah: surahNumber,
          });
          if (Array.isArray(data) && data.length > 0) {
            this.ayahTimings = data
              .filter((t) => Number(t.ayah) >= 0)
              .sort((a, b) => Number(a.start_time) - Number(b.start_time));
          }
        } catch {}
      }
      this.callbacks.onSyncMetadataLoaded?.(this.getSyncMode());
    } else if (isCachedLocal && this.wordSegments.length > 0) {
      const expectedEndSec = (this.wordSegments[this.wordSegments.length - 1]?.timestamp_to || 0) / 1000;
      const checkCachedSync = async () => {
        if (gen !== this.loadGeneration || !Number.isFinite(this.audio.duration) || expectedEndSec <= 1) return;
        if (Math.abs(this.audio.duration - expectedEndSec) > 3.0) {
          this.wordSegments = [];
          this.usingSyncStreamUrl = false;
          if (reciter.timingId && this.ayahTimings.length === 0 && tauriCore?.invoke) {
            try {
              const data = await tauriCore.invoke("fetch_ayah_timings", {
                timingId: reciter.timingId,
                surah: surahNumber,
              });
              if (Array.isArray(data) && data.length > 0) {
                this.ayahTimings = data
                  .filter((t) => Number(t.ayah) >= 0)
                  .sort((a, b) => Number(a.start_time) - Number(b.start_time));
              }
            } catch {}
          }
          this.callbacks.onSyncMetadataLoaded?.(this.getSyncMode());
          this.emitSyncPosition();
        }
      };
      this.audio.addEventListener("loadedmetadata", checkCachedSync, { once: true });
    }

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

  setVolume(vol) {
    const clamped = Math.max(0, Math.min(1, Number(vol) || 0));
    this.baseVolume = clamped;
    this.audio.volume = clamped;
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
    const url =
      (this.currentReciter?.id === reciterId && this.currentSurah === surah && this.activeSyncUrl) ||
      buildSurahAudioUrl(reciter, surah);
    const prev = this.downloads.get(key) || { reciterId, surah, progress: 0, downloadedBytes: 0, totalBytes: 0 };
    this.downloads.set(key, { ...prev, status: "downloading" });
    this.callbacks.onDownloadProgress?.(reciterId, surah, prev.progress || 0, {
      downloadedBytes: prev.downloadedBytes || 0,
      totalBytes: prev.totalBytes || 0,
      status: "downloading",
    });

    try {
      await tauriCore.invoke("download_surah_audio", { reciterId, surah, url });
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

export function formatTime(seconds) {
  if (!Number.isFinite(seconds) || seconds < 0) return "0:00";
  const total = Math.floor(seconds);
  const mins = Math.floor(total / 60);
  const secs = total % 60;
  return `${mins}:${String(secs).padStart(2, "0")}`;
}
