// The colours a custom skin shows in the menus: its swatch, its highlight, and text that stays readable on them.
import type { CatSkinConfig } from '../cat/catSkins.ts';
import { MODEL_COATS } from './modelCoats.ts';

const DARK_TEXT = '#111214';
const LIGHT_TEXT = '#f5f6f8';

const baseCoat = (skin: CatSkinConfig) => MODEL_COATS.find((c) => c.id === skin.coat3d);

/** The highlight of the skin's cell: the user's accent, else its coat's eye colour or the drawn skin's accent. */
export function skinAccent(skin: CatSkinConfig): string {
  return skin.coat3dColors?.accentColor || baseCoat(skin)?.eye || skin.accentColor || '#ffb03b';
}

/** The round swatch: the user's body colour, else the fur of its coat or drawing. */
export function skinFur(skin: CatSkinConfig): string {
  return skin.coat3dColors?.bodyColor || baseCoat(skin)?.fur || skin.furColor;
}

/** Relative luminance (WCAG) of "#rrggbb"; null for any other CSS colour. */
function luminance(hex: string): number | null {
  if (!/^#[0-9a-f]{6}$/i.test(hex)) return null;
  const [r, g, b] = [1, 3, 5].map((i) => {
    const v = parseInt(hex.slice(i, i + 2), 16) / 255;
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function textOn(color: string): string {
  const l = luminance(color);
  // Where dark and light text contrast the same.
  return l !== null && l < 0.183 ? LIGHT_TEXT : DARK_TEXT;
}

/** `color` for text on the dark menu: mixed with white until it reads (4.5:1 on the menu's background). */
export function onDark(color: string): string {
  let out = color;
  for (let white = 0; (luminance(out) ?? 1) < 0.235 && white < 1; white += 0.1) {
    out = '#' + [1, 3, 5].map((i) => {
      const v = parseInt(color.slice(i, i + 2), 16);
      return Math.round(v + (255 - v) * white).toString(16).padStart(2, '0');
    }).join('');
  }
  return out;
}
