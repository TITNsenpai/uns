/**
 * Hifz (Memorization) Trainer Controller:
 * Loops a chosen ayah range using verse timings, with per-ayah repeats,
 * range repeats, pause-to-recite delay, and hide-text self-test mode.
 */

export class HifzTrainer {
  constructor(callbacks) {
    this.callbacks = callbacks;
    this.active = false;
    this.surah = 1;
    this.fromAyah = 1;
    this.toAyah = 7;
    this.ayahRepeat = 3;
    this.pauseSeconds = 2;
    this.hideText = false;

    this.timings = [];
    this.currentAyah = 1;
    this.currentRep = 1;
    this.waitingDelay = false;
    this.delayTimer = null;
  }

  configure(opts) {
    this.surah = opts.surah;
    this.fromAyah = Math.max(1, opts.fromAyah);
    this.toAyah = Math.max(this.fromAyah, opts.toAyah);
    this.ayahRepeat = opts.ayahRepeat;
    this.pauseSeconds = opts.pauseSeconds;
    this.hideText = Boolean(opts.hideText);
  }

  start(timings) {
    this.stop();
    this.timings = Array.isArray(timings) ? timings : [];
    if (this.timings.length === 0) {
      return false;
    }
    this.active = true;
    this.currentAyah = this.fromAyah;
    this.currentRep = 1;
    this.jumpToAyah(this.currentAyah);
    this.emitStatus();
    return true;
  }

  stop() {
    this.active = false;
    this.waitingDelay = false;
    clearTimeout(this.delayTimer);
    this.callbacks.onStatusChange?.(null);
  }

  getTimingForAyah(ayahNum) {
    return this.timings.find((t) => Number(t.ayah) === ayahNum);
  }

  jumpToAyah(ayahNum) {
    const entry = this.getTimingForAyah(ayahNum);
    if (!entry) return;
    this.callbacks.onSeekMs?.(Number(entry.start_time) || 0);
  }

  onPlaybackTimeMs(ms) {
    if (!this.active || this.waitingDelay) return;
    const entry = this.getTimingForAyah(this.currentAyah);
    if (!entry) return;

    const endMs = Number(entry.end_time) || 0;
    if (endMs > 0 && ms >= endMs - 60) {
      this.handleAyahFinished();
    }
  }

  handleAyahFinished() {
    this.waitingDelay = true;
    this.callbacks.onPauseAudio?.();

    const advance = () => {
      if (!this.active) return;
      this.waitingDelay = false;
      if (this.currentRep < this.ayahRepeat) {
        this.currentRep += 1;
      } else {
        this.currentRep = 1;
        this.currentAyah =
          this.currentAyah < this.toAyah ? this.currentAyah + 1 : this.fromAyah;
      }
      this.jumpToAyah(this.currentAyah);
      this.callbacks.onResumeAudio?.();
      this.emitStatus();
    };

    if (this.pauseSeconds > 0) {
      this.delayTimer = setTimeout(advance, this.pauseSeconds * 1000);
    } else {
      advance();
    }
  }

  emitStatus() {
    this.callbacks.onStatusChange?.({
      surah: this.surah,
      currentAyah: this.currentAyah,
      currentRep: this.currentRep,
      ayahRepeat: this.ayahRepeat,
      fromAyah: this.fromAyah,
      toAyah: this.toAyah,
    });
  }
}
