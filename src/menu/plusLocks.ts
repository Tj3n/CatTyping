// What the menu shows for the CatTyping+ items while they are locked (K112). The locks themselves are in Rust
// (plus.rs), and the saved settings are left alone: the items come back with the key.
import type { Neckwear } from '../cat/catNameTag';

/** `plus_state` of plus.rs. */
export interface PlusState {
  /** This build has CatTyping+ in it. */
  available: boolean;
  unlocked: boolean;
  status: 'none' | 'on' | 'refused' | 'stale';
}

export function shownHat(hat: string | undefined, unlocked: boolean, free: readonly string[]): string {
  return hat && (unlocked || free.includes(hat)) ? hat : 'none';
}

export function shownNeckwear(neckwear: Neckwear, unlocked: boolean): Neckwear {
  return (neckwear === 'scarf' || neckwear === 'cape') && !unlocked ? 'none' : neckwear;
}
