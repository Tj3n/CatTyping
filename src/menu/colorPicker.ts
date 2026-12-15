// One colour at a time: the ready-made palette, a wheel with a brightness bar (iro.js), and a hex field.
import iro from '@jaames/iro';
import { PALETTE, parseHex } from './palette.ts';

export interface ColorPicker {
  /** Shows `hex` without telling anyone; left alone while the user is dragging. */
  set(hex: string): void;
  /** Commits a drag the menu is about to cut off. */
  flush(): void;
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

  for (const color of PALETTE) {
    const b = document.createElement('button');
    b.type = 'button';
    b.style.background = color;
    b.dataset.color = color;
    b.title = color;
    b.setAttribute('aria-label', color);
    swatches.appendChild(b);
  }

  const wheel = iro.ColorPicker(host.querySelector<HTMLElement>('.cz-wheel')!, {
    width: 112,
    color: current,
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
  wheel.on('input:change', (color: { hexString: string }) => {
    dragging = true;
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
  hexField.addEventListener('blur', readField);
  hexField.addEventListener('keydown', (e) => {
    if (e.isComposing) return;
    if (e.key === 'Enter') {
      e.preventDefault();
      readField();
    } else if (e.key === 'Escape') {
      // The menu stays open; the field takes its colour back.
      e.preventDefault();
      e.stopPropagation();
      show();
      hexField.blur();
    }
  });

  show();
  return {
    set(hex) {
      if (dragging || hex === current) return;
      current = hex;
      wheel.color.hexString = hex;
      show();
    },
    flush: endDrag,
  };
}
