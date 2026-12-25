// The neckwear's own colour (K75): the last swatch of the colour row and the picker it opens.
import { invoke } from '@tauri-apps/api/core';
import { isCustomCollar, type CollarColor } from '../../cat/catNameTag';
import { t } from '../../i18n';
import { createColorPicker } from '../colorPicker';
import { PALETTE } from '../palette';
import { applySettingsPatch } from './save';
import { settings } from './state';

const swatchEl = document.querySelector<HTMLButtonElement>('[data-collar="custom"]')!;
const panelEl = document.getElementById('collar-picker')!;

/** What the swatch puts on: the last colour picked, until the menu window is made again. */
let own = PALETTE[3] as CollarColor;
let open = false;
let frame = 0;

/** At most one a frame; a save takes its place. */
function preview(color: string): void {
  cancelAnimationFrame(frame);
  frame = requestAnimationFrame(() => void invoke('preview_collar_color', { color }).catch(() => {}));
}

const picker = createColorPicker(panelEl, {
  input: (hex) => {
    swatchEl.style.background = hex;
    preview(hex);
  },
  commit: (hex) => {
    cancelAnimationFrame(frame);
    void applySettingsPatch({ collarColor: hex as CollarColor });
  },
});

/** The first click puts the colour on and opens the picker; the next ones close and open it. */
export function onCustomCollar(): void {
  const worn = isCustomCollar(settings.collarColor);
  open = !worn || !open;
  if (worn) syncCollarPicker(own, true);
  else void applySettingsPatch({ collarColor: own });
}

/** Another swatch closes the picker, and so does the lock of CatTyping+. */
export function syncCollarPicker(color: CollarColor, unlocked: boolean): void {
  const worn = isCustomCollar(color);
  if (worn) {
    own = color;
    picker.set(color);
  }
  open &&= worn && unlocked;
  swatchEl.style.background = worn ? color : '';
  swatchEl.setAttribute('aria-expanded', String(open));
  swatchEl.setAttribute('aria-label', t('menu.collar_custom'));
  panelEl.hidden = !open;
  panelEl.querySelector('.cz-hex')!.setAttribute('aria-label', t('menu.customize_hex'));
}

/** Saves what a drag has reached; for when the menu closes under it. */
export const flushCollarPicker = picker.flush;
