// Controls that only one renderer uses: dimmed and disabled in the menus while the other one runs. The layout
// buttons stay on in 3D (65% / TKL / 108, deskOptions.ts hides the 2D-only ones).
export const TWO_D_ONLY_SELECTOR =
  '#headphone-row, #tablet-row, #gamepad-row, [data-kborient], [data-action="toggle-idle-purr"]';
// K15: the mouse hand only moves the 3D cat's mouse.
export const THREE_D_ONLY_SELECTOR = '#mousehand-row';

const CONTROLS = 'button, input, select';

function setOff(el: HTMLElement, off: boolean): void {
  el.classList.toggle('only-2d-off', off);
  const controls: HTMLButtonElement[] =
    el.tagName === 'BUTTON' || el.tagName === 'INPUT' || el.tagName === 'SELECT'
      ? [el as HTMLButtonElement]
      : Array.from(el.querySelectorAll<HTMLButtonElement>(CONTROLS));
  for (const c of controls) {
    if (off) {
      // Only take over controls nobody else disabled, so switching back restores exactly what this changed.
      if (!c.disabled) {
        c.disabled = true;
        c.dataset.off3d = '1';
      }
    } else if (c.dataset.off3d === '1') {
      c.disabled = false;
      delete c.dataset.off3d;
    }
  }
}

export function syncTwoDOnly(root: ParentNode, is3d: boolean): void {
  root.querySelectorAll<HTMLElement>(TWO_D_ONLY_SELECTOR).forEach((el) => setOff(el, is3d));
  root.querySelectorAll<HTMLElement>(THREE_D_ONLY_SELECTOR).forEach((el) => setOff(el, !is3d));
}
