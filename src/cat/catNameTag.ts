import type { CatSkinConfig } from './catSkins.ts';

export type NameTagMaterial = 'silver' | 'gold' | 'rose' | 'cobalt' | 'obsidian' | 'cream' | 'crimson';
export type NameTagStrap = 'red' | 'blue' | 'caramel' | 'pink' | 'green' | 'black' | 'grey' | 'steelchain' | 'chain' | `#${string}`;
export type NameTagSize = 'compact' | 'standard' | 'large';
export type NameTagFontStyle = 'rounded' | 'pixel' | 'serif' | 'hand';

export interface CatNameTagConfig {
  enabled: boolean;
  collarEnabled?: boolean;
  /** K62: the knitted scarf instead of the collar (in the strap's colour); the collar and tag stay off. */
  scarf?: boolean;
  /** K116: the short cape, worn the same way. */
  cape?: boolean;
  /** The cape's pattern (Rust's CAPE_PATTERNS); missing means plain. */
  capePattern?: string;
  /** The cut of its lower edge (Rust's CAPE_HEMS); missing means round. */
  capeHem?: string;
  name: string;
  material: NameTagMaterial;
  strap: NameTagStrap;
  withBell: boolean;
  size: NameTagSize;
  fontStyle: NameTagFontStyle;
  showPawIcon: boolean;
}

export interface CatNameTagEntry {
  hidden?: boolean;
  name: string;
  material: NameTagMaterial;
}

export type CatNameTagMap = Record<string, CatNameTagEntry>;

/** The collar and scarf palette (K62 added black and grey, a blue-point Siamese grey); 'none' is not a colour. */
export const COLLAR_COLORS = ['red', 'blue', 'pink', 'green', 'black', 'grey'] as const;
/** K75: or a "#rrggbb" of the user's own. */
export type CollarColor = 'none' | (typeof COLLAR_COLORS)[number] | `#${string}`;

export function isCustomCollar(raw: unknown): raw is `#${string}` {
  return typeof raw === 'string' && /^#[0-9a-f]{6}$/i.test(raw);
}

export function normalizeCollarColor(raw: unknown): CollarColor {
  if (isCustomCollar(raw)) return raw.toLowerCase() as CollarColor;
  return (COLLAR_COLORS as readonly unknown[]).includes(raw) ? (raw as CollarColor) : 'none';
}

/** K62: what the cat wears round its neck in the collar colour. */
export type Neckwear = 'none' | 'collar' | 'scarf' | 'cape';

export function normalizeNeckwear(raw: unknown): Neckwear {
  return raw === 'none' || raw === 'scarf' || raw === 'cape' ? raw : 'collar';
}

export const DEFAULT_CAT_TAG_NAMES: Record<string, string> = {
  black: 'Kuro',
  ragdoll: '朵朵',
  'orange-tabby': '大橘',
  calico: '花卷',
  tuxedo: '奥利奥',
  siamese: '煤球',
};

export const DEFAULT_CAT_TAG_NAMES_EN: Record<string, string> = {
  black: 'Kuro',
  ragdoll: 'Latte',
  'orange-tabby': 'Mango',
  calico: 'Mochi',
  tuxedo: 'Oreo',
  siamese: 'Mocha',
};

export function isChineseTagLocale(locale?: string | null): boolean {
  let raw = (locale || '').trim();
  if (!raw || raw.toLowerCase() === 'auto') {
    if (typeof document !== 'undefined' && document.documentElement?.lang) {
      raw = document.documentElement.lang;
    } else if (typeof navigator !== 'undefined') {
      raw = navigator.languages?.[0] || navigator.language || '';
    }
  }
  const primary = raw.replace(/_/g, '-').toLowerCase().split('-')[0];
  return primary === 'zh';
}

export function sanitizeTagName(raw: string): string {
  const trimmed = (raw || '').trim().replace(/\s+/g, ' ');
  return Array.from(trimmed).slice(0, 8).join('');
}

export function isNameTagMaterial(raw: string | null | undefined): raw is NameTagMaterial {
  return (
    raw === 'gold' ||
    raw === 'silver' ||
    raw === 'rose' ||
    raw === 'cobalt' ||
    raw === 'obsidian' ||
    raw === 'cream' ||
    raw === 'crimson'
  );
}

export function normalizeNameTagMaterial(raw: string | null | undefined): NameTagMaterial {
  const norm = raw?.trim().toLowerCase();
  return isNameTagMaterial(norm) ? norm : 'silver';
}

export function getDefaultCatTagName(
  catId: string | undefined,
  customCatName?: string,
  builtin = true,
  locale?: string | null,
): string {
  const id = (catId || 'black').trim();
  const table = isChineseTagLocale(locale) ? DEFAULT_CAT_TAG_NAMES : DEFAULT_CAT_TAG_NAMES_EN;
  if (Object.prototype.hasOwnProperty.call(table, id)) {
    return table[id];
  }
  if (!builtin && customCatName) {
    return sanitizeTagName(customCatName);
  }
  return '';
}

export function resolveCatNameTagEntry(
  catId: string | undefined,
  catNameTags: CatNameTagMap | undefined,
  customCatName?: string,
  builtin = true,
  locale?: string | null,
): CatNameTagEntry {
  const id = (catId || 'black').trim();
  const saved =
    catNameTags && Object.prototype.hasOwnProperty.call(catNameTags, id)
      ? catNameTags[id]
      : undefined;
  if (saved) {
    return {
      hidden: saved.hidden === true,
      name: sanitizeTagName(saved.name ?? ''),
      material: normalizeNameTagMaterial(saved.material),
    };
  }
  return {
    name: getDefaultCatTagName(id, customCatName, builtin, locale),
    material: 'silver',
  };
}

/** The one name tag's key in catNameTags: the tag belongs to the cat, not to the coat or skin showing. */
export const NAME_TAG_KEY = 'cat';

/**
 * Old settings kept a tag per catBreed. Returns `tags` unchanged when it already has NAME_TAG_KEY, else a map with
 * only that key, holding what the active cat showed (a built-in's default name included).
 */
export function migrateNameTags(
  tags: CatNameTagMap | undefined,
  catBreed: string,
  cat?: CatSkinConfig,
): CatNameTagMap {
  if (tags && Object.prototype.hasOwnProperty.call(tags, NAME_TAG_KEY)) return tags;
  return { [NAME_TAG_KEY]: resolveCatNameTagEntry(catBreed, tags, cat?.name, cat?.builtin !== false) };
}

export function buildNameTagConfigForCat(opts: {
  catId: string | undefined;
  customCatName?: string;
  builtin?: boolean;
  collarColor: string | undefined;
  neckwear?: string;
  capePattern?: string;
  capeHem?: string;
  catNameTags: CatNameTagMap | undefined;
  overrideName?: string | null;
  overrideMaterial?: NameTagMaterial | null;
  locale?: string | null;
}): CatNameTagConfig {
  const id = (opts.catId || 'black').trim();
  const entry = resolveCatNameTagEntry(
    id,
    opts.catNameTags,
    opts.customCatName,
    opts.builtin !== false,
    opts.locale,
  );
  const resolvedName =
    opts.overrideName !== undefined && opts.overrideName !== null
      ? sanitizeTagName(opts.overrideName)
      : entry.name;
  const resolvedMat = opts.overrideMaterial ?? entry.material;
  const collar = normalizeCollarColor(opts.collarColor);
  const worn = collar === 'none' ? 'none' : normalizeNeckwear(opts.neckwear);
  const scarf = worn === 'scarf';
  const collarEnabled = worn === 'collar';
  // A cleared name still shows the fish (a plain one, with its eye); only the tag switch hides it.
  const enabled = collarEnabled && !entry.hidden;
  return {
    enabled,
    collarEnabled,
    scarf,
    cape: worn === 'cape',
    capePattern: opts.capePattern ?? 'plain',
    capeHem: opts.capeHem ?? 'round',
    name: resolvedName,
    material: resolvedMat,
    strap: collar !== 'none' ? collar : 'red',
    withBell: true,
    size: 'standard',
    fontStyle: 'rounded',
    showPawIcon: false,
  };
}
