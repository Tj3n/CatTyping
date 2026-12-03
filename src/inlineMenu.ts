import { activateRenderEngine, adminStatus, effectiveTrackpad, applyPetOpacity, bindInlineMenuActionListeners, bindInlineMenuSliderListeners, catList, engine, lastPadPoints, nameTagComposing, setLastPadPoints, opacitySliderDragging, padUnavailable, resolvedBackendLocale, settings, shouldUseGamepadNow, shouldUseTabletNow, shouldWearHeadphonesNow, sliderDragging, syncWindowInteractiveState, volumeSliderDragging } from './main';
import type { CollarColorId, HeadphoneMode } from './main';
import { scheduleAgentBubbleLayout } from './agentBubbleLayout';
import { catAudio } from './audio';
import { MODEL_COATS, coat3dLabelKey } from './cat3d/modelCoats';
import { buildNameTagConfigForCat, resolveCatNameTagEntry } from './catNameTag';
import type { CatNameTagEntry } from './catNameTag';
import type { CatSkinConfig } from './catSkins';
import { syncDeskOptions } from './deskOptions';
import { applyDomTranslations, isMacPlatform, isWindowsPlatform, localizeBreedName, normalizeLanguageSetting, setActiveLocale, t } from './i18n';
import { normalizeKeyboardLayout } from './keyboardLayout';
import type { KeyboardLayoutId } from './keyboardLayout';
import { syncTwoDOnly } from './menu2dOnly';
import { DEFAULT_TAIL_KEY_IDS } from './tailKeyTypes';
import type { KeyboardOrientation, TailKeyMode } from './tailKeyTypes';
import { syncTailPickerSelection, tailPickerOpen } from './tailPicker';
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

export let tailKeysCountEl: HTMLSpanElement | null = null;

export let nameTagSwitch: HTMLInputElement | null = null;

export let nameTagRowEl: HTMLDivElement | null = null;

export let nameTagInputEl: HTMLInputElement | null = null;

export let nameTagClearBtnEl: HTMLButtonElement | null = null;

export let nameTagMatRowEl: HTMLDivElement | null = null;

export let inlineMenuListenersBound = false;

export let inlineMenuMountPromise: Promise<HTMLDivElement | null> | null = null;

export let lastSyncedTagBreed = '';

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
    tailKeysCountEl = document.getElementById('tail-keys-count') as HTMLSpanElement | null;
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

export function formatBreedPillLabel(cat: CatSkinConfig): string {
  const displayName = localizeBreedName(cat.id, cat.name, cat.builtin);
  if (cat.emoji) {
    return displayName.startsWith(cat.emoji) ? displayName : `${cat.emoji} ${displayName}`;
  }
  return `🐱 ${displayName}`;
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

// The model's own coat chosen in the menu; only meaningful (and only shown) while the renderer is 3D.
function activeModelCoat() {
  return settings.renderer === '3d' ? MODEL_COATS.find((c) => c.id === settings.coat3d) : undefined;
}

export function renderBreedPills(): void {
  if (!breedPillsEl) return;
  breedPillsEl.innerHTML = '';
  const activeCoat = activeModelCoat();
  // 2D lists the skins, 3D lists the model's coats; each mode keeps its own pick.
  const is3d = settings.renderer === '3d';
  for (const cat of is3d ? [] : catList) {
    const btn = document.createElement('button');
    btn.className = 'breed-pill';
    btn.dataset.breed = cat.id;
    const label = formatBreedPillLabel(cat);
    btn.textContent = label;
    btn.title = label;
    const accent = cat.accentColor || (cat.id === 'ragdoll' ? '#7ac7ff' : '#c8f538');
    btn.style.setProperty('--pill-accent', accent);
    btn.classList.toggle('active', cat.id === settings.catBreed);
    breedPillsEl.appendChild(btn);
  }
  if (!is3d) return;
  // The empty coat id draws the 2D skin (custom skins included) on the model.
  const activeCat = catList.find((c) => c.id === settings.catBreed);
  const sameAs2d = { id: '', fur: activeCat?.furColor || '#3a3a3a', eye: activeCat?.accentColor || '#ffb03b' };
  for (const coat of [sameAs2d, ...MODEL_COATS]) {
    const btn = document.createElement('button');
    btn.className = 'breed-pill';
    btn.dataset.coat3d = coat.id;
    const label = coat.id ? t(coat3dLabelKey(coat.id)) : t('menu.coat3d_same_as_2d');
    // These pills are not flex boxes, so the swatch is laid out inline.
    const swatch = document.createElement('span');
    swatch.className = 'breed-swatch';
    swatch.style.background = coat.fur;
    swatch.style.display = 'inline-block';
    swatch.style.verticalAlign = 'middle';
    swatch.style.marginRight = '5px';
    btn.append(swatch, label);
    btn.title = label;
    btn.style.setProperty('--pill-accent', coat.eye);
    btn.classList.toggle('active', coat.id === (activeCoat?.id ?? ''));
    breedPillsEl.appendChild(btn);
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
  engine?.syncPrivacyLabel();

  if (!opacitySliderDragging) {
    applyPetOpacity(settings.opacity);
  }

  const kbLayout: KeyboardLayoutId = normalizeKeyboardLayout(settings.keyboardLayout);
  const kbOrient: KeyboardOrientation = settings.keyboardOrientation === 'viewer' ? 'viewer' : 'cat';
  const tailMode: TailKeyMode =
    settings.tailKeyMode === 'custom' ||
    settings.tailKeyMode === 'edge' ||
    settings.tailKeyMode === 'off'
      ? settings.tailKeyMode
      : 'smart';
  const tailIds = Array.isArray(settings.tailKeyIds) ? settings.tailKeyIds : [...DEFAULT_TAIL_KEY_IDS];
  const activeCat = catList.find((c) => c.id === settings.catBreed) ?? catList[0];
  const collarColor: CollarColorId =
    settings.collarColor === 'red' ||
    settings.collarColor === 'blue' ||
    settings.collarColor === 'pink' ||
    settings.collarColor === 'green'
      ? settings.collarColor
      : 'none';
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
    setCheck('chk-idle-purr', Boolean(settings.idlePurrEnabled));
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
    menuEl.querySelectorAll<HTMLButtonElement>('[data-kblayout]').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.kblayout === kbLayout);
    });
    menuEl.querySelectorAll<HTMLButtonElement>('[data-kborient]').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.kborient === kbOrient);
    });
    menuEl.querySelectorAll<HTMLButtonElement>('[data-tailmode]').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.tailmode === tailMode);
    });
    const fpsCapStr = settings.fpsCap === 30 ? '30' : '0';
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
    if (tailKeysCountEl) {
      tailKeysCountEl.textContent = t('menu.tail_keys_count', { count: tailIds.length });
    }
    renderBreedPills();

    menuEl.querySelectorAll<HTMLButtonElement>('[data-collar]').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.collar === collarColor);
    });
    const curBreedId = (settings.catBreed || 'black').trim();
    const activeTagEntry: CatNameTagEntry = resolveCatNameTagEntry(
      curBreedId,
      settings.catNameTags,
      activeCat?.name,
      activeCat?.builtin !== false,
    );
    const breedSwitched = lastSyncedTagBreed !== curBreedId;
    lastSyncedTagBreed = curBreedId;
    const collarRowEl = document.getElementById('collar-row');
    if (collarRowEl) {
      collarRowEl.classList.remove('hidden');
    }
    if (nameTagSwitch) nameTagSwitch.checked = !activeTagEntry.hidden;
    if (nameTagInputEl?.parentElement) nameTagInputEl.parentElement.hidden = !!activeTagEntry.hidden;
    if (nameTagRowEl) {
      nameTagRowEl.classList.remove('hidden');
    }
    if (
      nameTagInputEl &&
      (breedSwitched || (!nameTagComposing && document.activeElement !== nameTagInputEl))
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
        !!activeTagEntry.hidden || activeTagEntry.name.length === 0 || collarColor === 'none',
      );
    }
    menuEl.querySelectorAll<HTMLButtonElement>('[data-tagmat]').forEach((btn) => {
      const isActive = btn.dataset.tagmat === activeTagEntry.material;
      btn.classList.toggle('active', isActive);
      btn.setAttribute('aria-checked', isActive ? 'true' : 'false');
    });

    const headphoneMode: HeadphoneMode =
      settings.headphoneMode === 'auto' || settings.headphoneMode === 'on'
        ? settings.headphoneMode
        : 'off';
    menuEl.querySelectorAll<HTMLButtonElement>('[data-headphonemode]').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.headphonemode === headphoneMode);
    });
    const headphoneRowEl = document.getElementById('headphone-row');
    if (headphoneRowEl) {
      headphoneRowEl.classList.remove('hidden');
    }

    const tabletMode =
      settings.tabletMode === 'mouse' || settings.tabletMode === 'tablet'
        ? settings.tabletMode
        : 'auto';
    menuEl.querySelectorAll<HTMLButtonElement>('[data-tabletmode]').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.tabletmode === tabletMode);
    });
    const tabletRowEl = document.getElementById('tablet-row');
    if (tabletRowEl) {
      tabletRowEl.classList.remove('hidden');
    }

    const gamepadMode =
      settings.gamepadMode === 'off' || settings.gamepadMode === 'on'
        ? settings.gamepadMode
        : 'auto';
    menuEl.querySelectorAll<HTMLButtonElement>('[data-gamepadmode]').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.gamepadmode === gamepadMode);
    });

    menuEl.querySelectorAll<HTMLButtonElement>('[data-eyegazemode]').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.eyegazemode === eyeGazeMode);
    });
    const eyeGazeRowEl = document.getElementById('eye-gaze-row');
    if (eyeGazeRowEl) {
      eyeGazeRowEl.classList.remove('hidden');
    }
    const renderer = settings.renderer === '3d' ? '3d' : '2d';
    menuEl.querySelectorAll<HTMLButtonElement>('[data-renderer]').forEach((btn) => {
      btn.classList.toggle('active', btn.dataset.renderer === renderer);
    });
    const rendererNoteEl = document.getElementById('renderer-note');
    if (rendererNoteEl) rendererNoteEl.hidden = renderer !== '3d';
    const gamepadRowEl = document.getElementById('gamepad-row');
    if (gamepadRowEl) {
      gamepadRowEl.classList.remove('hidden');
    }

    const headerEl = document.getElementById('menu-header');
    const headerCoat = activeModelCoat();
    if (headerEl && headerCoat) {
      headerEl.textContent = `🐱 CatTyping ${t(coat3dLabelKey(headerCoat.id))}`;
      headerEl.style.color = headerCoat.eye;
    } else if (headerEl && activeCat) {
      headerEl.textContent = formatHeaderCatName(activeCat);
      headerEl.style.color = activeCat.accentColor || '#c8f538';
    }
    syncTwoDOnly(document, renderer === '3d');
  }

  const fpsCapNum = settings.fpsCap === 30 ? 30 : settings.fpsCap === 60 ? 60 : 0;
  if (engine) {
    engine.showKeyBubbles = settings.showKeyBubbles;
  }
  const nextCatId = activeCat?.id || 'black';
  engine?.setCatAppearance(nextCatId, activeCat);

  engine?.setHeadphones(shouldWearHeadphonesNow());
  engine?.setNameTag(
    buildNameTagConfigForCat({
      catId: activeCat?.id ?? settings.catBreed,
      customCatName: activeCat?.name,
      builtin: activeCat?.builtin !== false,
      collarColor,
      catNameTags: settings.catNameTags,
    }),
  );
  engine?.setTabletActive(shouldUseTabletNow());
  engine?.setGamepadActive(shouldUseGamepadNow());
  if (!effectiveTrackpad()) setLastPadPoints([]);
  engine?.setTrackpad(effectiveTrackpad());
  engine?.onTrackpad(lastPadPoints);
  engine?.setKeyboardConfig(kbLayout, kbOrient, settings.whiteKeyboard === true);
  engine?.setTailKeyConfig(tailMode, tailIds);
  engine?.setEyeGazeMode(eyeGazeMode);
  engine?.setFpsCap(fpsCapNum);
  if (!sliderDragging) {
    engine?.setRenderScale(settings.scale);
  }
  catAudio.setMasterVolume(normalizeVolume(settings.soundVolume));
  catAudio.setMuted(Boolean(settings.soundMuted));
  catAudio.setEnabled(settings.soundEnabled);
  catAudio.setIdlePurrEnabled(Boolean(settings.idlePurrEnabled));
  catAudio.setTypingSoundEnabled(Boolean(settings.typingSoundEnabled));
  activateRenderEngine();
  if (tailPickerOpen) syncTailPickerSelection();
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
