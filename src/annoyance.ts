// The cat's annoyance and cross mood, shared by the 2D engine and the 3D adapter so both cats get
// cross from the same typing. Key mashing and very fast typing raise the level, quiet time lowers it,
// and two thresholds with a gap between them turn the cross mood on and off.

// Key-mash annoyance: MASH_MIN_KEYS presses within MASH_WINDOW_MS, or a sustained rate above
// ANNOY_TYPING_CPS (about 83 ms a key, ~145 wpm). Measured fast typing peaks around 6 keys in
// that window.
export const MASH_WINDOW_MS = 200;
export const MASH_MIN_KEYS = 8;
export const ANNOY_TYPING_CPS = 12;

export class Annoyance {
  // Public: the 2D engine sets them directly for its grumpy wake and its demos.
  level = 0;
  cross = false;
  crossSince = -10000;
  lastPokeAt = -10000;

  poke(amount: number, now: number): void {
    this.level = Math.max(0, Math.min(1, this.level + amount));
    this.lastPokeAt = now;
  }

  /** On every key press; `keyTimes` are press times, newest last, this press included. */
  onKeyDown(now: number, keyTimes: readonly number[]): void {
    // Fast typing rolls over 4-6 keys within ~180 ms, so only a palm-slap sized burst counts.
    let burstCount = 0;
    for (let i = keyTimes.length - 1; i >= 0; i--) {
      if (now - keyTimes[i] <= MASH_WINDOW_MS) burstCount++;
      else break;
    }
    if (burstCount >= MASH_MIN_KEYS) this.poke(0.32, now);
  }

  /**
   * Advances `dt` seconds. `suppressed` (asleep, privacy, paused, scruffed) leaves the cross mood
   * and cools faster. Returns 'cross' or 'calm' when the mood flips, else null.
   */
  step(now: number, dt: number, keyTimes: readonly number[], msSinceKey: number, suppressed: boolean): 'cross' | 'calm' | null {
    if (suppressed) {
      const wasCross = this.cross;
      this.cross = false;
      this.level = Math.max(0, this.level - 0.35 * dt);
      return wasCross ? 'calm' : null;
    }
    let keys = 0;
    for (let i = keyTimes.length - 1; i >= 0 && now - keyTimes[i] <= 950; i--) keys++;
    const cps = keys / 0.95;
    if (cps > ANNOY_TYPING_CPS) {
      this.poke((cps - ANNOY_TYPING_CPS) * 0.055 * dt, now);
    } else if (this.cross && msSinceKey < 900 && keys >= 4) {
      // Keep grumpy mood alive while user continues typing continuously
      this.lastPokeAt = now;
    }
    if (now - this.lastPokeAt > 2200) {
      this.level = Math.max(0, this.level - 0.15 * dt);
    }
    if (!this.cross && this.level >= 0.62) {
      this.cross = true;
      this.crossSince = now;
      return 'cross';
    }
    if (this.cross && this.level < 0.26 && now - this.crossSince > 3200) {
      this.cross = false;
      return 'calm';
    }
    return null;
  }

  /** The cross demo: level 1, cross now. */
  force(now: number): void {
    this.level = 1;
    this.cross = true;
    this.crossSince = now;
    this.lastPokeAt = now;
  }

  reset(): void {
    this.level = 0;
    this.cross = false;
  }
}
