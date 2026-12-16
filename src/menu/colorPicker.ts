// One colour at a time: the ready-made palette, a wheel with a brightness bar (iro.js), and a hex field.
import iro from '@jaames/iro';
import { PALETTE, parseHex } from './palette.ts';

// Below this brightness (%) every hue looks black, so a colour picked on the wheel starts at `LIFTED` instead.
const TOO_DARK = 20;
const LIFTED = 60;

export interface ColorPicker {
  /** Shows `hex` without telling anyone; left alone while the user is dragging. */
  set(hex: string): void;
  /** Commits a drag the menu is about to cut off. */
  flush(): void;
}

function addSwatches(host: HTMLElement): void {
  for (const color of PALETTE) {
    const b = document.createElement('button');
    b.type = 'button';
    b.style.background = color;
    b.dataset.color = color;
    b.title = color;
    b.setAttribute('aria-label', color);
    host.appendChild(b);
  }
}

function createWheel(host: HTMLElement, color: string) {
  return iro.ColorPicker(host, {
    width: 112,
    color,
    layoutDirection: 'horizontal',
    handleRadius: 6,
    padding: 2,
    margin: 10,
    borderWidth: 0,
    // A dark colour must not turn the whole wheel black.
    wheelLightness: false,
    layout: [
      { component: iro.ui.Wheel },
      { component: iro.ui.Slider, options: { sliderType: 'value', sliderSize: 16 } },
    ],
  });
}

/** Enter or leaving the field reads it; Escape gives up what was typed. */
function wireHexField(hexField: HTMLInputElement, read: () => void, show: () => void): void {
  hexField.addEventListener('blur', read);
  hexField.addEventListener('keydown', (e) => {
    if (e.isComposing) return;
    if (e.key === 'Enter') {
      e.preventDefault();
      read();
    } else if (e.key === 'Escape') {
      // The menu stays open; the field takes its colour back.
      e.preventDefault();
      e.stopPropagation();
      show();
      hexField.blur();
    }
  });
}

/** `input` runs while the user drags, `commit` once the colour is chosen. */
export function createColorPicker(
  host: HTMLElement,
  on: { input(hex: string): void; commit(hex: string): void },
): ColorPicker {
  const swatches = host.querySelector<HTMLElement>('.cz-swatches')!;
  const hexField = host.querySelector<HTMLInputElement>('.cz-hex')!;
  let current = '#000000';
  let dragging = false;

  addSwatches(swatches);
  const wheel = createWheel(host.querySelector<HTMLElement>('.cz-wheel')!, current);

  const show = () => {
    hexField.value = current;
    swatches.querySelectorAll<HTMLButtonElement>('button').forEach((b) => {
      b.setAttribute('aria-pressed', String(b.dataset.color === current));
    });
  };
  const choose = (hex: string) => {
    dragging = false;
    current = hex;
    wheel.color.hexString = hex;
    show();
    on.commit(hex);
  };

  wheel.on('input:start', () => { dragging = true; });
  wheel.on('input:change', (color: { hexString: string; value: number }, changes: { v: boolean }) => {
    dragging = true;
    // The wheel changes the hue and the saturation, the bar only the brightness.
    if (!changes.v && color.value < TOO_DARK) {
      color.value = LIFTED; // comes back here as a change of `v`
      return;
    }
    current = color.hexString;
    show();
    on.input(current);
  });
  const endDrag = () => {
    if (!dragging) return;
    dragging = false;
    on.commit(current);
  };
  wheel.on('input:end', endDrag);

  swatches.addEventListener('click', (e) => {
    const color = (e.target as HTMLElement).dataset.color;
    if (color) choose(color);
  });

  const readField = () => {
    const hex = parseHex(hexField.value);
    if (hex && hex !== current) choose(hex);
    else show();
  };
  wireHexField(hexField, readField, show);

  show();
  return {
    set(hex) {
      if (dragging || hex === current) return;
      current = hex;
      wheel.color.hexString = hex;
      show();
    },
    flush() {
      // iro follows the mouse until it sees the button go up, which a closing menu never gets.
      if (dragging) document.dispatchEvent(new MouseEvent('mouseup'));
      endDrag();
    },
  };
}
