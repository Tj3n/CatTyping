// Shaking the cat by its window: hard back-and-forth drag reversals make it dizzy. Shared by the 2D engine
// and the 3D adapter so both cats get dizzy from the same shake. Velocities are the drag velocities main.ts
// reports (clamped to ±2.8), one axis at a time.

interface Axis {
  dir: -1 | 0 | 1;
  opp: number;
  times: number[];
}

const restAxis = (): Axis => ({ dir: 0, opp: 0, times: [] });

export class ShakeDetector {
  private x = restAxis();
  private y = restAxis();
  private lastAt = -10000;

  reset(): void {
    this.x = restAxis();
    this.y = restAxis();
    this.lastAt = -10000;
  }

  /** One drag velocity sample; true when this sample completes a shake (three reversals within 2.4 s). */
  record(velX: number, velY: number, now: number): boolean {
    if (now - this.lastAt > 700) {
      this.x.dir = 0;
      this.x.opp = 0;
      this.y.dir = 0;
      this.y.opp = 0;
    }
    this.lastAt = now;
    const rx = checkAxis(velX, this.x, now);
    const ry = checkAxis(velY, this.y, now);
    this.x = rx.axis;
    this.y = ry.axis;
    return rx.triggered || ry.triggered;
  }
}

function checkAxis(vel: number, { dir, opp, times }: Axis, now: number): { axis: Axis; triggered: boolean } {
  const mag = Math.abs(vel);
  if (mag < 0.08) return { axis: { dir, opp, times }, triggered: false };
  const sign: -1 | 1 = vel > 0 ? 1 : -1;
  if (dir === 0) {
    const nextOpp = opp + mag;
    if (nextOpp >= 0.80) return { axis: { dir: sign, opp: 0, times }, triggered: false };
    return { axis: { dir: 0, opp: nextOpp, times }, triggered: false };
  }
  if (sign === dir) {
    return { axis: { dir, opp: Math.max(0, opp - mag * 0.5), times }, triggered: false };
  }
  const nextOpp = opp + mag;
  if (nextOpp >= 1.15) {
    const lastTs = times.length > 0 ? times[times.length - 1] : -10000;
    const recent = times.filter((ts) => now - ts <= 2400);
    if (now - lastTs >= 90) {
      recent.push(now);
    }
    const triggered = recent.length >= 3;
    return { axis: { dir: sign, opp: 0, times: triggered ? recent.slice(-2) : recent }, triggered };
  }
  return { axis: { dir, opp: nextOpp, times }, triggered: false };
}
