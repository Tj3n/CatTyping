// Controls that only the 2D cat uses: dimmed and disabled in the menus while the renderer is 3D.
export const TWO_D_ONLY_SELECTOR =
  '#collar-row, #nametag-row, #nametag-mat-row, #headphone-row, #tablet-row, #gamepad-row, [data-kblayout], [data-kborient], [data-tailmode], [data-action="open-tail-picker"], [data-action="toggle-sound"], [data-action="toggle-idle-purr"]';

const CONTROLS = 'button, input, select';

export function syncTwoDOnly(root: ParentNode, is3d: boolean): void {
  root.querySelectorAll<HTMLElement>(TWO_D_ONLY_SELECTOR).forEach((el) => {
    el.classList.toggle('only-2d-off', is3d);
    const controls: HTMLButtonElement[] =
      el.tagName === 'BUTTON' || el.tagName === 'INPUT' || el.tagName === 'SELECT'
        ? [el as HTMLButtonElement]
        : Array.from(el.querySelectorAll<HTMLButtonElement>(CONTROLS));
    for (const c of controls) {
      if (is3d) {
        // Only take over controls nobody else disabled, so 2D restores exactly what 3D changed.
        if (!c.disabled) {
          c.disabled = true;
          c.dataset.off3d = '1';
        }
      } else if (c.dataset.off3d === '1') {
        c.disabled = false;
        delete c.dataset.off3d;
      }
    }
  });
}
