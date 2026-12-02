import { ARROW_KEY_IDS, activateRenderEngine, setSettings, btnTailCancelEl, btnTailDoneEl, canvas, engine, ensureEngine2D, petStageEl, settings, tailPickerBarEl, tailPickerTitleEl, tailPresetButtons } from './main';
import { closeContextMenu, syncMenuUI } from './inlineMenu';
import type { AppSettings } from './main';
import { t } from './i18n';
import { getKeyboardLayout } from './keyboardLayout';
import type { KeySpec, KeyboardLayoutDef } from './keyboardLayout';
import { DEFAULT_TAIL_KEY_IDS } from './tailKeyTypes';
import { invoke } from '@tauri-apps/api/core';

export let tailPickerOpen = false;

export let tailPickerLoading = false;

export let tailPickerSaving = false;

export let tailPickerSelection = new Set<string>();

export let tailPickerStatusOverride: string | null = null;

export function syncTailPickerBounds(): void {
  if (!tailPickerOpen) {
    void invoke('set_tail_picker_bounds', { bounds: null });
    return;
  }

  const stageRect = petStageEl?.getBoundingClientRect();
  const baseLeft = stageRect && stageRect.width >= 4 ? stageRect.left : 0;
  const baseTop = stageRect && stageRect.height >= 4 ? stageRect.top : 0;
  const baseW = stageRect && stageRect.width >= 4 ? stageRect.width : window.innerWidth;
  const baseH = stageRect && stageRect.height >= 4 ? stageRect.height : window.innerHeight;
  const normalized = (rect: DOMRect) => [
    (rect.left - baseLeft) / baseW,
    (rect.top - baseTop) / baseH,
    (rect.right - baseLeft) / baseW,
    (rect.bottom - baseTop) / baseH,
  ];
  if (!engine) return;
  void invoke('set_tail_picker_bounds', {
    bounds: {
      toolbar: normalized(tailPickerBarEl.getBoundingClientRect()),
      keyboard: normalized(engine.getKeyboardClientBounds()),
      closeButton: normalized(btnTailCancelEl.getBoundingClientRect()),
    },
  });
}

export function syncTailPickerSelection(): void {
  const layout = getKeyboardLayout(settings.keyboardLayout);
  const visibleCount = layout.keys.filter(({ id }) => tailPickerSelection.has(id)).length;
  tailPickerTitleEl.textContent =
    tailPickerStatusOverride ?? t('toast.tail_picker_hint', { count: visibleCount });
  for (const button of tailPresetButtons) {
    const presetKeys = getTailPresetKeys(button.dataset.tailpreset ?? '', layout);
    button.setAttribute('aria-pressed', String(isTailPresetSelected(presetKeys)));
  }
  engine?.setTailPickerActive(true, tailPickerSelection);
  syncTailPickerBounds();
}

export async function openTailPicker(): Promise<void> {
  // The 3D trial has no tail keys.
  if (settings.trialRenderer === '3d') return;
  if (tailPickerOpen || tailPickerLoading) return;
  tailPickerLoading = true;
  try {
    setSettings(await invoke<AppSettings>('get_settings'));
    tailPickerSelection = new Set(settings.tailKeyIds ?? DEFAULT_TAIL_KEY_IDS);
    tailPickerStatusOverride = null;
    tailPickerOpen = true;
    closeContextMenu();
    tailPickerBarEl.classList.remove('hidden');
    await ensureEngine2D();
    syncMenuUI();
  } catch (error) {
    console.error('加载自定义尾巴按键失败', error);
  } finally {
    tailPickerLoading = false;
  }
}

export function closeTailPicker(): void {
  if (!tailPickerOpen || tailPickerSaving) return;
  tailPickerOpen = false;
  tailPickerStatusOverride = null;
  tailPickerSelection.clear();
  tailPickerBarEl.classList.add('hidden');
  canvas.classList.remove('tail-key-hover');
  engine?.setTailPickerActive(false);
  syncTailPickerBounds();
  activateRenderEngine();
}

export function toggleTailKeyId(specId: string): void {
  if (tailPickerSaving) return;
  if (!tailPickerSelection.delete(specId)) tailPickerSelection.add(specId);
  tailPickerStatusOverride = null;
  syncTailPickerSelection();
}

export function getTailPresetKeys(presetKey: string, { keys, totalUnits, totalRows }: KeyboardLayoutDef): KeySpec[] {
  return keys.filter((key) => {
    switch (presetKey) {
      case 'office':
        return key.id === 'enter' || key.id === 'space';
      case 'rightFn':
        return ARROW_KEY_IDS.has(key.id) || key.id === 'numlk' || key.id.startsWith('np_');
      case 'edgeMods': {
        const top = key.rowY ?? key.row;
        const bottom = top + (key.rowSpan ?? 1);
        return key.uStart === 0 || key.uStart + key.uWidth >= totalUnits - 0.001 ||
          top === 0 || bottom >= totalRows - 0.001;
      }
      default:
        return false;
    }
  });
}

export function isTailPresetSelected(keys: KeySpec[]): boolean {
  return keys.length > 0 && keys.every(({ id }) => tailPickerSelection.has(id));
}

export function applyTailPreset(presetKey: string): void {
  if (tailPickerSaving) return;
  if (presetKey === 'clear') {
    tailPickerSelection.clear();
  } else {
    const presetKeys = getTailPresetKeys(presetKey, getKeyboardLayout(settings.keyboardLayout));
    if (isTailPresetSelected(presetKeys)) {
      for (const { id } of presetKeys) tailPickerSelection.delete(id);
    } else {
      for (const { id } of presetKeys) tailPickerSelection.add(id);
    }
  }
  tailPickerStatusOverride = null;
  syncTailPickerSelection();
}

export async function confirmTailPicker(): Promise<void> {
  if (!tailPickerOpen || tailPickerSaving) return;
  tailPickerSaving = true;
  btnTailDoneEl.disabled = true;
  btnTailCancelEl.disabled = true;
  try {
    setSettings(await invoke<AppSettings>('save_tail_picker_selection', {
      keyIds: [...tailPickerSelection],
    }));
  } catch (error) {
    console.error('保存自定义尾巴按键失败', error);
    tailPickerStatusOverride = '保存失败，请重试';
    syncTailPickerSelection();
    return;
  } finally {
    tailPickerSaving = false;
    btnTailDoneEl.disabled = false;
    btnTailCancelEl.disabled = false;
  }
  closeTailPicker();
  syncMenuUI();
}
