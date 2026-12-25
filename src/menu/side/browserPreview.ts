// The menu page opened in a plain browser, to check its layout: ?lang=en-US&tab=system&tail=off and so on.
import { NAME_TAG_KEY, isNameTagMaterial, normalizeCollarColor, sanitizeTagName } from '../../cat/catNameTag';
import { DEFAULT_BUILTIN_CATS, type CatSkinConfig } from '../../cat/catSkins';
import { setActiveLocale } from '../../i18n';
import { activeNameTagEntry } from './nameTag';
import { setPlusState } from './plus';
import { setBreedCollapsed } from './skinList';
import { normalizeVolume } from './sliders';
import { setAdminStatus } from './startup';
import { resolvedBackendLocale, setCatList, settings } from './state';
import { MENU_TABS, activeTab, setFirstTab } from './tabs';

export function useQuerySettings(): void {
  const params = new URLSearchParams(window.location.search);
  const qLang = params.get('lang');
  if (qLang) {
    settings.language = qLang;
    setActiveLocale(settings.language, resolvedBackendLocale);
  }
  if (params.get('mcp') === '0') settings.mcpEnabled = false;
  const qTail = params.get('tail');
  if (qTail === 'smart' || qTail === 'off') {
    settings.tailKeyMode = qTail;
  }
  const qBreed = params.get('breed');
  if (qBreed) settings.catBreed = qBreed;
  const qCollar = params.get('collar');
  if (normalizeCollarColor(qCollar) !== 'none') {
    settings.collarColor = normalizeCollarColor(qCollar);
    settings.neckwear = 'collar';
  }
  const qNameTag = params.get('nametag');
  const qTagMat = params.get('tagmat');
  if (qNameTag !== null || isNameTagMaterial(qTagMat)) {
    const baseEntry = activeNameTagEntry();
    const nextName = qNameTag !== null ? sanitizeTagName(qNameTag) : baseEntry.name;
    const nextMat = isNameTagMaterial(qTagMat) ? qTagMat : baseEntry.material;
    settings.catNameTags = {
      ...(settings.catNameTags ?? {}),
      [NAME_TAG_KEY]: { name: nextName, material: nextMat },
    };
    if (nextName && settings.neckwear === 'none') {
      settings.neckwear = 'collar';
    }
  }
  setFirstTab(MENU_TABS.find((id) => id === params.get('tab')) ?? activeTab);
  if (params.get('muted') === '1') settings.soundMuted = true;
  const qVol = params.get('vol');
  if (qVol !== null && Number.isFinite(Number(qVol))) {
    settings.soundVolume = normalizeVolume(Number(qVol));
  }
  const qPlus = params.get('plus');
  if (qPlus === 'none' || qPlus === 'on' || qPlus === 'refused' || qPlus === 'stale') setPlusState({ available: true, unlocked: qPlus === 'on', status: qPlus });
  if (params.get('collapsed') === '1') setBreedCollapsed(true);
  if (params.get('admin') === '1') setAdminStatus({ supported: true, elevated: false });
  setCatList(sampleCats(params));
}

function sampleCats(params: URLSearchParams): CatSkinConfig[] {
  // Populate all built-in characters (+ optional ?custom=N for multi-skin layout verification outside Tauri)
  const cats: CatSkinConfig[] = [
    ...DEFAULT_BUILTIN_CATS.slice(0, 2),
    { ...DEFAULT_BUILTIN_CATS[0], id: 'orange-tabby', name: 'Orange Tabby', emoji: '🍊', furColor: '#e89844', accentColor: '#ff9f43', builtin: true },
    { ...DEFAULT_BUILTIN_CATS[0], id: 'calico', name: 'Calico', emoji: '🌸', furColor: '#fbf7f0', accentColor: '#ff7eb3', builtin: true },
    { ...DEFAULT_BUILTIN_CATS[0], id: 'tuxedo', name: 'Tuxedo', emoji: '🐄', furColor: '#1a1b1f', accentColor: '#d0d7de', builtin: true },
    { ...DEFAULT_BUILTIN_CATS[0], id: 'siamese', name: 'Siamese', emoji: '☕', furColor: '#eee5d8', accentColor: '#c9a679', builtin: true },
  ];
  const customN = Math.max(0, Math.min(24, Number(params.get('custom') || '0') || 0));
  for (let i = 1; i <= customN; i++) {
    cats.push({
      ...DEFAULT_BUILTIN_CATS[0],
      id: `custom-pet-${i}`,
      name: `Custom pet ${i}`,
      emoji: i % 2 === 0 ? '🦊' : '🐯',
      furColor: i % 3 === 0 ? '#7ec8e3' : i % 3 === 1 ? '#f4a261' : '#e76f51',
      accentColor: '#c8f538',
      builtin: false,
    });
  }
  return cats;
}
