// The canvas parity cases (entry.mjs runs one per page load). Each writes
// crates/cat-scene3d/tests/fixtures/canvas/<name>.json.
const COATS = ['tuxedo', 'black-green', 'black-blue', 'black-gold', 'orange', 'tabby', 'calico', 'white', 'blue',
  'gray-white', 'orange-white', 'tortie', 'cream', 'silver', 'siamese', 'flame-point'];
// Custom coats that reach every paintCoat branch: tabby + points + bib, calico, rings (thin and wide), a blaze.
const CUSTOM = {
  'custom-tabby-points-bib': { fur: '#a08a6c', pattern: 'tabby', mask: '#3a2a20', bib: true, blaze: 0.4, ring: '#4a3a2a' },
  'custom-calico-rings': { fur: '#f8f6ef', pattern: 'calico', spotA: '#e9973f', spotB: '#1d1c1a', ring: '#1d1c1a', ringWide: true },
  'custom-solid-bib': { fur: '#24201d', pattern: 'solid', bib: true, white: '#f8f6ef', blaze: 0 },
  'custom-points': { fur: '#efe6d6', pattern: 'solid', mask: '#5a4232' },
};
const LABEL_FONTS = ["700 62px ui-rounded, 'SF Pro Rounded', system-ui, sans-serif", '700 40px ui-rounded, system-ui, sans-serif',
  '700 30px ui-rounded, system-ui, sans-serif'];
const TAG_FONTS = ['700 12px "PingFang SC", "Microsoft YaHei UI", "Hiragino Sans GB", "Segoe UI", system-ui, sans-serif',
  '700 12px "Consolas", "JetBrains Mono", "Courier New", "Microsoft YaHei UI", monospace',
  '700 12px "Noto Serif SC", "Songti SC", "SimSun", Georgia, serif',
  '700 12px "YouYuan", "PingFang SC", "KaiTi", "Microsoft YaHei UI", sans-serif'];

export const CASES = [
  { name: 'labels', kind: 'model', options: { coat: 'tuxedo' }, roles: ['label'] },
  { name: 'spiral', kind: 'model', options: { coat: 'tuxedo' }, roles: ['spiral'] },
  ...COATS.map((coat) => ({ name: `coat-${coat}`, kind: 'model', options: { coat }, roles: ['body', 'head', 'tail'] })),
  ...Object.entries(CUSTOM).map(([name, customCoat]) => ({
    name: `coat-${name}`, kind: 'model', options: {}, set: { coat: 'custom', customCoat }, roles: ['body', 'head', 'tail'],
  })),
  { name: 'coat-tabby-collar', kind: 'model', options: { coat: 'tabby' }, set: { collarBand: { color: '#c9382e', edge: '#8d1f18' } },
    roles: ['body', 'head', 'tail'] },
  { name: 'glass-paw-tuxedo', kind: 'glassPaw', fill: '#f8f6ef', line: '#f1eee2' },
  { name: 'glass-paw-pale', kind: 'glassPaw', fill: '#e9973f', line: '#b5b1a2' },
  { name: 'name-tag', kind: 'nameTag', configs: [
    { enabled: true },
    { enabled: true, name: '奥利奥', material: 'gold', strap: 'blue' },
    { enabled: true, name: 'Sir Whiskerton the Third', material: 'obsidian', strap: 'chain', size: 'large' },
    { enabled: true, name: 'Momo', fontStyle: 'pixel', material: 'rose', strap: 'steelchain', withBell: false },
    { enabled: true, name: 'Mochi', fontStyle: 'serif', material: 'cobalt', size: 'compact', showPawIcon: true },
    { enabled: true, name: 'Latte', fontStyle: 'hand', material: 'cream', strap: 'pink' },
    { enabled: true, name: '', material: 'crimson', strap: 'green' },
  ] },
  { name: 'metrics', kind: 'metrics', fonts: [...LABEL_FONTS, ...TAG_FONTS],
    texts: ['A', 'W', 'Esc', 'space', '⌫', '⇥', '⇪', '⏎', '⇧', '⌃', '⌥', '⌘', 'Kuro', 'AVATAR To', '奥利奥', 'Sir Whiskerton the Third'] },
];
