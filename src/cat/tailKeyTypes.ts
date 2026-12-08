export type KeyboardOrientation = 'cat' | 'viewer';
export type TailKeyMode = 'smart' | 'off';

// K30: one tail rule for the 2D and the 3D cat.
export const TAIL_SPACE_MIN_KEYS_PER_S = 6; // presses in the last 1000 ms, this one included
export const PAW_BUSY_MS = 135;

export interface TailKeyContext {
  isSpace: boolean;
  onTailHalf: boolean;    // a key the screen-right paw would type
  pawKeysHeld: number;    // keys held by the paws (not by the tail)
  tailPawBusy: boolean;   // screen-right paw holds a key or tapped < PAW_BUSY_MS ago
  mousing: boolean;       // a mouse button down, or the pointer moved < 320 ms ago
  keysLastSecond: number;
}

export function tailTakesKey(mode: TailKeyMode, c: TailKeyContext): boolean {
  if (mode === 'off') return false;
  if (c.isSpace && c.keysLastSecond >= TAIL_SPACE_MIN_KEYS_PER_S) return true;
  const pawsBusy = c.pawKeysHeld >= 2 || (c.mousing && c.tailPawBusy);
  return pawsBusy && (c.onTailHalf || c.isSpace);
}
