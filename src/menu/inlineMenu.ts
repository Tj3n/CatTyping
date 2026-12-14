import { activateRenderEngine, adminStatus, syncFpsBadge, applyPetOpacity, bindInlineMenuActionListeners, bindInlineMenuSliderListeners, catList, nameTagComposing, opacitySliderDragging, padUnavailable, resolvedBackendLocale, settings, sliderDragging, syncWindowInteractiveState, volumeSliderDragging } from '../main';
import { scheduleAgentBubbleLayout } from '../agents/agentBubbleLayout';
import { catAudio } from '../audio';
import { MODEL_COATS, coat3dLabelKey } from '../cat3d/modelCoats';
import { NAME_TAG_KEY, migrateNameTags, normalizeCollarColor, normalizeNeckwear, resolveCatNameTagEntry } from '../cat/catNameTag';
import type { CatNameTagEntry } from '../cat/catNameTag';
import type { CatSkinConfig } from '../cat/catSkins';
import { syncDeskOptions } from './deskOptions';
import { applyDomTranslations, isMacPlatform, isWindowsPlatform, localizeBreedName, normalizeLanguageSetting, setActiveLocale, t } from '../i18n';
import type { TailKeyMode } from '../cat/tailKeyTypes';
import { invoke } from '@tauri-apps/api/core';

export let menuEl: HTMLDivElement | null = null;

export let breedPillsEl: HTMLDivElement | null = null;

export let scaleSliderEl: HTMLInputElement | null = null;

export let scaleValueEl: HTMLButtonElement | null = null;

export let opacitySliderEl: HTMLInputElement | null = null;

export let opacityValueEl: HTMLButtonElement | null = null;

export let volumeSliderEl: HTMLInputElement | null = null;

export let volumeValueEl: HTMLButtonElement | null = null;

export let btnVolumeMuteEl: HTMLButtonElement | null = null;

export let tailModeBadgeEl: HTMLSpanElement | null = null;

export let nameTagSwitch: HTMLInputElement | null = null;

export let nameTagRowEl: HTMLDivElement | null = null;

export let nameTagInputEl: HTMLInputElement | null = null;

export let nameTagClearBtnEl: HTMLButtonElement | null = null;

export let nameTagMatRowEl: HTMLDivElement | null = null;

export let inlineMenuListenersBound = false;

export let inlineMenuMountPromise: Promise<HTMLDivElement | null> | null = null;

export async function ensureInlineContextMenuMounted(): Promise<HTMLDivElement | null> {
  if (menuEl) return menuEl;
  if (inlineMenuMountPromise) return inlineMenuMountPromise;
  inlineMenuMountPromise = (async () => {
    const tpl = document.getElementById('context-menu-tpl') as HTMLTemplateElement | null;
    if (!tpl) return null;
    await import('./style.css');
    document.body.appendChild(tpl.content.cloneNode(true));
    menuEl = document.getElementById('context-menu') as HTMLDivElement | null;
    breedPillsEl = document.getElementById('breed-pills') as HTMLDivElement | null;
    scaleSliderEl = document.getElementById('scale-slider') as HTMLInputElement | null;
    scaleValueEl = document.getElementById('scale-value') as HTMLButtonElement | null;
    opacitySliderEl = document.getElementById('opacity-slider') as HTMLInputElement | null;
    opacityValueEl = document.getElementById('opacity-value') as HTMLButtonElement | null;
    volumeSliderEl = document.getElementById('volume-slider') as HTMLInputElement | null;
    volumeValueEl = document.getElementById('volume-value') as HTMLButtonElement | null;
    btnVolumeMuteEl = document.getElementById('btn-volume-mute') as HTMLButtonElement | null;
    tailModeBadgeEl = document.getElementById('tail-mode-badge') as HTMLSpanElement | null;
    nameTagSwitch = document.querySelector<HTMLInputElement>('#nametag-enabled');
    nameTagRowEl = document.getElementById('nametag-row') as HTMLDivElement | null;
    nameTagInputEl = document.getElementById('nametag-input') as HTMLInputElement | null;
    nameTagClearBtnEl = document.getElementById('nametag-clear-btn') as HTMLButtonElement | null;
    nameTagMatRowEl = document.getElementById('nametag-mat-row') as HTMLDivElement | null;
    if (!isWindowsPlatform()) {
      const shortcutBtn = document.getElementById('btn-desktop-shortcut');
      if (shortcutBtn) shortcutBtn.style.display = 'none';
    }
    if (menuEl && !inlineMenuListenersBound) {
      inlineMenuListenersBound = true;
      bindInlineMenuSliderListeners?.();
      bindInlineMenuActionListeners?.();
    }
    syncMenuUI();
    return menuEl;
  })();
  return inlineMenuMountPromise;
}

export function formatHeaderCatName(cat: CatSkinConfig): string {
  const emoji = cat.emoji || '🐱';
  const displayName = localizeBreedName(cat.id, cat.name, cat.builtin);
  const bareName =
    cat.emoji && displayName.startsWith(cat.emoji)
      ? displayName.slice(cat.emoji.length).trimStart()
      : displayName;
  return `${emoji} CatTyping ${bareName}`;
}

// The custom skin showing (coat3d "skin" and catBreed a custom skin), if any.
function activeCustomSkin(): CatSkinConfig | undefined {
  if (settings.coat3d !== 'skin') return undefined;
  return catList.find((c) => c.id === settings.catBreed && c.builtin === false);
}

// The model's own coat chosen in the menu; "skin" without a custom skin to show draws the tuxedo.
function activeModelCoat() {
  if (activeCustomSkin()) return undefined;
  return MODEL_COATS.find((c) => c.id === (settings.coat3d && settings.coat3d !== 'skin' ? settings.coat3d : 'tuxedo'));
}

function appendPill(label: string, fur: string, accent: string, active: boolean): HTMLButtonElement {
  const btn = document.createElement('button');
  btn.className = 'breed-pill';
  // These pills are not flex boxes, so the swatch is laid out inline.
  const swatch = document.createElement('span');
  swatch.className = 'breed-swatch';
  swatch.style.background = fur;
  swatch.style.display = 'inline-block';
  swatch.style.verticalAlign = 'middle';
  swatch.style.marginRight = '5px';
  btn.append(swatch, label);
  btn.title = label;
  btn.style.setProperty('--pill-accent', accent);
  btn.classList.toggle('active', active);
  breedPillsEl?.appendChild(btn);
  return btn;
}

export function renderBreedPills(): void {
  if (!breedPillsEl) return;
  breedPillsEl.innerHTML = '';
  const activeCoat = activeModelCoat();
  for (const coat of MODEL_COATS) {
    appendPill(t(coat3dLabelKey(coat.id)), coat.fur, coat.eye, coat.id === activeCoat?.id).dataset.coat3d = coat.id;
  }
  // Custom skins, for picking only (rename and delete live in the settings window).
  const activeSkin = activeCustomSkin();
  for (const skin of catList) {
    if (skin.builtin !== false) continue;
    const base = MODEL_COATS.find((c) => c.id === (skin as CatSkinConfig & { coat3d?: string }).coat3d);
    const btn = appendPill(skin.name, base?.fur ?? skin.furColor, base?.eye ?? skin.accentColor ?? '#ffb03b', skin.id === activeSkin?.id);
    btn.dataset.skin = skin.id;
  }
}

export function updateScaleSliderVisual(scaleVal: number): void {
  const pctNum = Math.round(Math.max(20, Math.min(150, scaleVal * 100)));
  if (scaleSliderEl) {
    scaleSliderEl.value = String(pctNum);
    const fillPct = ((pctNum - 20) / (150 - 20)) * 100;
    scaleSliderEl.style.setProperty('--pct', `${fillPct.toFixed(1)}%`);
  }
  if (scaleValueEl) {
    scaleValueEl.textContent = `${pctNum}%`;
  }
}

export function normalizeOpacity(opacityVal: number | undefined): number {
  if (typeof opacityVal !== 'number' || !Number.isFinite(opacityVal)) return 1;
  const normalized = opacityVal >= 10 && opacityVal <= 100 ? opacityVal / 100 : opacityVal;
  return Math.max(0.2, Math.min(1, normalized));
}

export function updateOpacitySliderVisual(opacityVal: number | undefined): void {
  const pctNum = Math.round(normalizeOpacity(opacityVal) * 100);
  if (opacitySliderEl) {
    opacitySliderEl.value = String(pctNum);
    const fillPct = ((pctNum - 20) / (100 - 20)) * 100;
    opacitySliderEl.style.setProperty('--pct', `${fillPct.toFixed(1)}%`);
  }
  if (opacityValueEl) {
    opacityValueEl.textContent = `${pctNum}%`;
  }
}

export function normalizeVolume(volumeVal: number | undefined): number {
  if (typeof volumeVal !== 'number' || !Number.isFinite(volumeVal)) return 1;
  const normalized = volumeVal >= 10 && volumeVal <= 100 ? volumeVal / 100 : volumeVal;
  return Math.max(0, Math.min(1, normalized));
}

export function updateVolumeSliderVisual(volumeVal: number | undefined, mutedFlag: boolean | undefined): void {
  const norm = normalizeVolume(volumeVal);
  const pctNum = Math.round(norm * 100);
  const effectivelyMuted = Boolean(mutedFlag) || pctNum === 0;
  if (volumeSliderEl) {
    volumeSliderEl.value = String(pctNum);
    volumeSliderEl.style.setProperty('--pct', `${pctNum}%`);
    volumeSliderEl.classList.toggle('is-muted', effectivelyMuted);
  }
  if (volumeValueEl) {
    volumeValueEl.textContent = effectivelyMuted ? t('menu.muted_short') : `${pctNum}%`;
    volumeValueEl.classList.toggle('is-muted', effectivelyMuted);
  }
  if (btnVolumeMuteEl) {
    btnVolumeMuteEl.classList.toggle('is-muted', effectivelyMuted);
    btnVolumeMuteEl.setAttribute('aria-pressed', effectivelyMuted ? 'true' : 'false');
  }
}

export function syncMenuUI(): void {
  setActiveLocale(settings.language, resolvedBackendLocale);
  applyDomTranslations();
  syncFpsBadge();

  if (!opacitySliderDragging) {
    applyPetOpacity(settings.opacity);
  }

  const tailMode: TailKeyMode = settings.tailKeyMode === 'off' ? 'off' : 'smart';
  const activeCat = catList.find((c) => c.id === settings.catBreed) ?? catList[0];
  const collarColor = normalizeCollarColor(settings.collarColor);
  // K62: the scarf has no name tag, so the tag rows hide while it is chosen.
  const scarf = normalizeNeckwear(settings.neckwear) === 'scarf';
  const eyeGazeMode: 'screen' | 'window' = settings.eyeGazeMode === 'window' ? 'window' : 'screen';

  if (menuEl) {
    const btnRestartAdmin = document.getElementById('btn-restart-admin') as HTMLButtonElement | null;
    const adminRestartLabel = document.getElementById('admin-restart-label');
    const adminText = t(adminStatus.elevated ? 'menu.admin_ready' : 'menu.admin_restart');
    if (btnRestartAdmin) {
      btnRestartAdmin.classList.toggle('hidden', !adminStatus.supported);
      btnRestartAdmin.disabled = adminStatus.elevated;
    }
    if (adminRestartLabel) {
      adminRestartLabel.textContent = adminText;
    }

    const setCheck = (id: string, on: boolean) => {
      const el = document.getElementById(id);
      if (el) el.textContent = on ? '✓' : '';
    };
    setCheck('chk-privacy', settings.privacyPasswordGuard !== false);
    setCheck('chk-privacy-plus', Boolean(settings.accessibilityAccess));
    const privacyPlusBlock = document.getElementById('privacy-plus-block-inline');
    if (privacyPlusBlock) privacyPlusBlock.hidden = !isMacPlatform();
    setCheck('chk-bubbles', settings.showKeyBubbles);
    setCheck('chk-lock', settings.clickThroughLocked);
    setCheck('chk-sound', settings.soundEnabled);
    setCheck('chk-typing-sound', Boolean(settings.typingSoundEnabled));
    setCheck('chk-mute', Boolean(settings.soundMuted) || normalizeVolume(settings.soundVolume) <= 0.001);
    setCheck('chk-top', settings.alwaysOnTop);
    setCheck('chk-yield-fullscreen', Boolean(settings.yieldOnFullscreen));
    setCheck('chk-autostart', settings.autostart);
    setCheck('chk-autostart-admin', Boolean(settings.autostart && settings.autostartAdmin));
    const btnAutostartAdmin = document.getElementById('btn-autostart-admin') as HTMLButtonElement | null;
    if (btnAutostartAdmin) {
      btnAutostartAdmin.classList.toggle('hidden', !adminStatus.supported);
    }
    setCheck('chk-mcp', settings.mcpEnabled);

    if (!sliderDragging) {
      updateScaleSliderVisual(settings.scale);
    }
    if (!opacitySliderDragging) {
      updateOpacitySliderVisual(settings.opacity);
    }
    if (!volumeSliderDragging) {
      updateVolumeSliderVisual(settings.soundVolume, settings.soundMuted);
    }

    syncDeskOptions(settings, isMacPlatform(), padUnavailable);
    menuEl.querySelectorAll<HTMLButtonElement>('[data-tailmode]').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.tailmode === tailMode);
    });
    const fpsCapStr = settings.fpsCap === 30 || settings.fpsCap === 0 ? String(settings.fpsCap) : '60';
    menuEl.querySelectorAll<HTMLButtonElement>('[data-fpscap]').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.fpscap === fpsCapStr);
    });
    const langSetting = normalizeLanguageSetting(settings.language);
    menuEl.querySelectorAll<HTMLButtonElement>('[data-lang]').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.lang === langSetting);
    });
    if (tailModeBadgeEl) {
      tailModeBadgeEl.textContent = t(`menu.tail_badge_${tailMode}`);
    }
    renderBreedPills();

    menuEl.querySelectorAll<HTMLButtonElement>('[data-collar]').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.collar === collarColor);
    });
    menuEl.querySelectorAll<HTMLButtonElement>('[data-neckwear]').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.neckwear === (scarf ? 'scarf' : 'collar'));
    });
    const activeTagEntry: CatNameTagEntry = resolveCatNameTagEntry(
      NAME_TAG_KEY,
      migrateNameTags(settings.catNameTags, settings.catBreed || 'black', activeCat),
    );
    const collarRowEl = document.getElementById('collar-row');
    if (collarRowEl) {
      collarRowEl.classList.remove('hidden');
    }
    if (nameTagSwitch) nameTagSwitch.checked = !activeTagEntry.hidden;
    if (nameTagInputEl?.parentElement) nameTagInputEl.parentElement.hidden = !!activeTagEntry.hidden;
    if (nameTagRowEl) {
      nameTagRowEl.classList.toggle('hidden', scarf);
    }
    if (
      nameTagInputEl &&
      !nameTagComposing &&
      document.activeElement !== nameTagInputEl
    ) {
      nameTagInputEl.value = activeTagEntry.name;
    }
    if (nameTagClearBtnEl) {
      const displayedVal = nameTagInputEl ? nameTagInputEl.value.trim() : activeTagEntry.name;
      nameTagClearBtnEl.classList.toggle('hidden', displayedVal.length === 0);
    }
    if (nameTagMatRowEl) {
      nameTagMatRowEl.classList.toggle(
        'hidden',
        !!activeTagEntry.hidden || activeTagEntry.name.length === 0 || collarColor === 'none' || scarf,
      );
    }
    menuEl.querySelectorAll<HTMLButtonElement>('[data-tagmat]').forEach((btn) => {
      const isActive = btn.dataset.tagmat === activeTagEntry.material;
      btn.classList.toggle('active', isActive);
      btn.setAttribute('aria-checked', isActive ? 'true' : 'false');
    });

    menuEl.querySelectorAll<HTMLButtonElement>('[data-eyegazemode]').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.eyegazemode === eyeGazeMode);
    });
    const eyeGazeRowEl = document.getElementById('eye-gaze-row');
    if (eyeGazeRowEl) {
      eyeGazeRowEl.classList.remove('hidden');
    }
    const headerEl = document.getElementById('menu-header');
    const headerCoat = activeModelCoat();
    const headerSkin = activeCustomSkin();
    if (headerEl && headerSkin) {
      headerEl.textContent = `🐱 CatTyping ${headerSkin.name}`;
      headerEl.style.color = headerSkin.accentColor || '#c8f538';
    } else if (headerEl && headerCoat) {
      headerEl.textContent = `🐱 CatTyping ${t(coat3dLabelKey(headerCoat.id))}`;
      headerEl.style.color = headerCoat.eye;
    } else if (headerEl && activeCat) {
      headerEl.textContent = formatHeaderCatName(activeCat);
      headerEl.style.color = activeCat.accentColor || '#c8f538';
    }
  }

  catAudio.setMasterVolume(normalizeVolume(settings.soundVolume));
  catAudio.setMuted(Boolean(settings.soundMuted));
  catAudio.setEnabled(settings.soundEnabled);
  catAudio.setTypingSoundEnabled(Boolean(settings.typingSoundEnabled));
  activateRenderEngine();
  scheduleAgentBubbleLayout();
}

export function closeContextMenu(): void {
  if (menuEl && !menuEl.classList.contains('hidden')) {
    menuEl.classList.add('hidden');
    syncWindowInteractiveState();
  }
  void invoke('close_context_menu');
}

export function openContextMenu(clientX: number, clientY: number): void {
  // Always pop the dedicated non-overlapping side menu window beside the cat so it NEVER blocks the pet!
  if (menuEl && !menuEl.classList.contains('hidden')) {
    menuEl.classList.add('hidden');
    syncWindowInteractiveState();
  }
  void invoke('open_context_menu').catch(() => {
    // Defensive fallback to inline menu if side-window creation ever fails on an unsupported WM
    void ensureInlineContextMenuMounted().then((el) => {
      if (!el) return;
      el.classList.remove('hidden');
      const mw = el.offsetWidth || 236;
      const mh = el.offsetHeight || 360;
      const left = Math.max(8, Math.min(window.innerWidth - mw - 8, clientX));
      const top = Math.max(8, Math.min(window.innerHeight - mh - 8, clientY));
      el.style.left = `${left}px`;
      el.style.top = `${top}px`;
      syncWindowInteractiveState();
    });
  });
}
