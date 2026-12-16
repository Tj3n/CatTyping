// The Customize tab's data and choices, without the page: src-tauri/src/customize.rs is the other side.
import type { Coat3dColors, Coat3dStyle } from '../cat3d/modelCoats.ts';
import { PALETTE } from './palette.ts';

// In the order of cat-core's CoatLayers, which is also the order of the cells in customize-cells.webp.
export const MARKINGS = ['none', 'tabby', 'mackerel', 'classic', 'spotted', 'rosette', 'ticked', 'tortie', 'calico'] as const;
export const CHESTS = ['none', 'locket', 'light', 'tuxedo', 'cow', 'van'] as const;
export const FACES = ['none', 'muzzle', 'blaze'] as const;

export type ColorKey = keyof Coat3dColors;

/** One edit: "" gives a colour back to the coat, null a layer field. */
export interface CustomizePatch {
  colors?: Partial<Record<ColorKey, string>>;
  style?: { [K in keyof Coat3dStyle]?: Coat3dStyle[K] | null };
}

export interface CustomizeState {
  /** The custom skin on screen; null on a built-in coat. */
  skinId: string | null;
  name: string;
  /** The model coat under it; null for a drawn skin. */
  baseCoat: string | null;
  /** The layers on show, every field set. */
  style: Required<Coat3dStyle>;
  /** Only what the user set. */
  ownStyle: Coat3dStyle;
  colors: Partial<Record<ColorKey, { value: string; own: boolean }>>;
  /** The look to share (K89); null for a drawn skin. */
  code: string | null;
}

const STYLE_FIELDS: readonly (keyof Coat3dStyle)[] = [
  'marking', 'chest', 'face', 'points', 'armMarking', 'markingOpacity', 'patchesOpacity', 'pointsOpacity',
];

/** The colours by group, in the order the tab lists them. */
export const COLOR_GROUPS: readonly { id: string; keys: readonly ColorKey[] }[] = [
  { id: 'coat', keys: ['bodyColor', 'markingColor', 'patchAColor', 'patchBColor', 'patchesColor', 'pointsColor'] },
  { id: 'head', keys: ['earColor', 'innerEarColor', 'leftEyeColor', 'rightEyeColor'] },
  { id: 'limbs', keys: ['upperArmColor', 'armColor', 'pawColor', 'tailColor'] },
  { id: 'accent', keys: ['accentColor'] },
];

const twoPatches = (marking: string) => marking === 'tortie' || marking === 'calico';

/** The colours that show on the cat with these layers. */
export function visibleColors(style: Coat3dStyle): ColorKey[] {
  const { marking = 'none', chest = 'none', face = 'none' } = style;
  const shows: Partial<Record<ColorKey, boolean>> = {
    markingColor: marking !== 'none' && !twoPatches(marking),
    patchAColor: twoPatches(marking) || marking === 'rosette',
    patchBColor: twoPatches(marking),
    patchesColor: chest !== 'none' || face !== 'none',
    pointsColor: Boolean(style.points),
  };
  return COLOR_GROUPS.flatMap((g) => g.keys).filter((key) => shows[key] ?? true);
}

/** The colour a layer is drawn in: the part the picker turns to once the layer is chosen. */
export const LAYER_COLOR = { marking: 'markingColor', chest: 'patchesColor', face: 'patchesColor', points: 'pointsColor' } as const;

/** A whole new look: every layer and colour, colours from the palette alone ("" where a part follows the coat). */
export function randomLook(random: () => number): Required<CustomizePatch> {
  const one = <T>(from: readonly T[]): T => from[Math.floor(random() * from.length)];
  const other = (...taken: string[]) => one(PALETTE.filter((c) => !taken.includes(c)));
  const sometimes = (chance: number, color: () => string) => (random() < chance ? color() : '');
  const body = one(PALETTE);
  const patchA = other(body);
  const eye = other(body);
  return {
    style: {
      marking: one(MARKINGS),
      chest: one(CHESTS),
      face: one(FACES),
      points: random() < 0.25,
      armMarking: random() < 0.75,
      markingOpacity: one([0.7, 0.8, 0.9, 1]),
      patchesOpacity: one([0.7, 0.8, 0.9, 1]),
      pointsOpacity: one([0.7, 0.8, 0.9, 1]),
    },
    colors: {
      bodyColor: body,
      markingColor: other(body),
      patchAColor: patchA,
      patchBColor: other(body, patchA),
      patchesColor: other(body),
      pointsColor: other(body),
      eyeColor: '',
      leftEyeColor: eye,
      rightEyeColor: random() < 0.15 ? other(body, eye) : eye,
      earColor: sometimes(0.25, () => other(body)),
      innerEarColor: sometimes(0.5, () => other(body)),
      upperArmColor: sometimes(0.25, () => other(body)),
      armColor: sometimes(0.25, () => other(body)),
      pawColor: sometimes(0.5, () => other(body)),
      tailColor: sometimes(0.25, () => other(body)),
      accentColor: one(PALETTE),
    },
  };
}

/** The edit that brings `state` back after another one. */
export function undoPatch(state: Pick<CustomizeState, 'ownStyle' | 'colors'>): Required<CustomizePatch> {
  const colors: CustomizePatch['colors'] = {};
  for (const [key, c] of Object.entries(state.colors)) colors[key as ColorKey] = c.own ? c.value : '';
  const style = Object.fromEntries(STYLE_FIELDS.map((f) => [f, state.ownStyle[f] ?? null])) as Required<CustomizePatch>['style'];
  return { colors, style };
}
