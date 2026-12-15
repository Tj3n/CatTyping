// The Customize tab's ready-made colours: ten muted ones that work on the model's matte materials.
export const PALETTE: readonly string[] = [
  '#efe6d6', '#cdb393', '#b9824f', '#b8694a', '#6b4f3f', '#3a3735', '#7f8b99', '#8fa08a', '#c99a98', '#9a8aa5',
];

/** "#abc", "aabbcc" and the like as "#aabbcc"; null for anything else. */
export function parseHex(text: string): string | null {
  const digits = text.trim().replace(/^#/, '').toLowerCase();
  if (/^[0-9a-f]{6}$/.test(digits)) return `#${digits}`;
  if (/^[0-9a-f]{3}$/.test(digits)) return `#${[...digits].map((d) => d + d).join('')}`;
  return null;
}
