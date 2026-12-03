// Types for src/cat3d/butterfly3d.js; keep in step with its JSDoc.
export interface Vec3 { x: number; y: number; z: number }
export interface Box { x0: number; x1: number; y0: number; y1: number; z0: number; z1: number }
export interface Flight {
  pos: Vec3;
  /** Units per second, without the flutter bob. Zero while perched. */
  vel: Vec3;
  mode: 'enter' | 'wander' | 'land' | 'perch' | 'exit';
  /** Perch point in `land` and `perch`; the model updates it each frame while perched. */
  target: Vec3 | null;
  /** True once an exiting butterfly is out of the frame. */
  done: boolean;
  /** Internal: where it wanders. */
  box: Box;
  /** Internal: |x| of the frame edge plus a margin. */
  outsideX: number;
  /** Internal: the waypoint it steers to. */
  wp: Vec3;
  /** Internal: cruise speed toward `wp`. */
  speed: number;
  /** Internal: seconds until the next waypoint. */
  wait: number;
  /** Internal: seconds flown, drives the flutter. */
  t: number;
  /** Internal: flutter phase offset. */
  phase: number;
}

/** A butterfly just outside the frame on `side`, high in the box, flying in. `rand` is uniform [0, 1). */
export function createFlight(rand: () => number, box: Box, side: -1 | 1, outsideX: number): Flight;
/** Advance the flight by `dt` seconds. */
export function stepFlight(f: Flight, dt: number, rand: () => number): void;
/** Dart up and away from `awayX` (the cat's paw), then go back to wandering. Also leaves a perch. */
export function dodgeFlight(f: Flight, awayX: number, rand: () => number): void;
/** Fly to `point` and perch there. */
export function landFlight(f: Flight, point: Vec3): void;
/** Fly out of the frame on the nearer side; `f.done` turns true once it is out. */
export function leaveFlight(f: Flight): void;
/** Butterfly mesh: thin dark body and two pairs of flat wings, nose along +z. `THREE` is the three.js module. */
export function createButterflyMesh(THREE: unknown, color: string): { group: any; flap(nowMs: number, perched: boolean): void };
