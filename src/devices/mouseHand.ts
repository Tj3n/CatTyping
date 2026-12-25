/** Which paw the 3D cat holds the toy mouse with. `right` keeps the mouse on the screen's left (the cat faces the user). */
export type MouseHand = 'right' | 'left' | 'auto';

export function normalizeMouseHand(v: unknown): MouseHand {
  return v === 'left' || v === 'auto' ? v : 'right';
}

/** Auto puts the mouse on the side facing the middle of the screen; `onLeftHalf` is null until the window has been measured. */
export function wantsLeftMouse(hand: MouseHand, onLeftHalf: boolean | null): boolean {
  return hand === 'left' || (hand === 'auto' && onLeftHalf === true);
}

export function screenHalfIsLeft(winX: number, winW: number, monX: number, monW: number): boolean {
  return winX + winW / 2 < monX + monW / 2;
}
