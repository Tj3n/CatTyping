// The Customize tab: layers on the left, colours on the right, every edit live on the cat and saved as a custom skin.
import './customize.css';
import { invoke } from '@tauri-apps/api/core';
import { coat3dLabelKey, type Coat3dStyle } from '../cat3d/modelCoats';
import { t } from '../i18n';
import { createColorPicker, type ColorPicker } from './colorPicker';
import {
  CHESTS, COLOR_GROUPS, FACES, MARKINGS, randomLook, undoPatch, visibleColors,
  type ColorKey, type CustomizePatch, type CustomizeState,
} from './customizeModel';

export interface CustomizeTab {
  /** Loads the look on screen again and draws the tab. */
  refresh(): Promise<void>;
  /** Saves what a drag has reached; for when the menu closes under it. */
  flush(): void;
}

type ShapeField = 'marking' | 'chest' | 'face';
type OpacityField = 'markingOpacity' | 'patchesOpacity' | 'pointsOpacity';
type SwitchField = 'points' | 'armMarking';

const SHAPES: readonly [ShapeField, readonly string[]][] = [['marking', MARKINGS], ['chest', CHESTS], ['face', FACES]];
const CELL_COUNT = MARKINGS.length + CHESTS.length + FACES.length;

const opacityRow = (field: OpacityField) => `
  <label class="cz-row">
    <span data-i18n="menu.opacity_label"></span>
    <input type="range" class="scale-slider" min="5" max="100" step="1" data-opacity="${field}">
    <output></output>
  </label>`;
const switchRow = (field: SwitchField, key: string) => `
  <button class="toggle-row" type="button" role="switch" data-switch="${field}">
    <span class="toggle-label" data-i18n="${key}"></span>
    <span class="toggle-track" aria-hidden="true"><span class="toggle-thumb"></span></span>
  </button>`;
const shapeGrid = (field: ShapeField, key: string) =>
  `<div class="cz-cells cz-cells-${field}" role="group" data-shapes="${field}" data-i18n-label="${key}"></div>`;

const PAGE = `
  <div class="cz-head">
    <span class="cz-editing"><span data-i18n="menu.customize_editing"></span> <b id="cz-name"></b> <span id="cz-from"></span></span>
    <button class="cz-btn" type="button" id="cz-undo" data-i18n="menu.customize_undo" hidden></button>
    <button class="cz-btn" type="button" id="cz-random" data-i18n="menu.customize_random" data-i18n-title="menu.customize_random_title"></button>
  </div>
  <div class="menu-col">
    <section class="menu-card">
      <span class="card-title" data-i18n="menu.customize_markings"></span>
      ${shapeGrid('marking', 'menu.customize_markings')}
      ${opacityRow('markingOpacity')}
      ${switchRow('armMarking', 'menu.customize_arm_marking')}
    </section>
    <section class="menu-card">
      <span class="card-title" data-i18n="menu.customize_patches"></span>
      <span class="cz-group" data-i18n="menu.customize_chest"></span>
      ${shapeGrid('chest', 'menu.customize_chest')}
      <span class="cz-group" data-i18n="menu.customize_face"></span>
      ${shapeGrid('face', 'menu.customize_face')}
      ${opacityRow('patchesOpacity')}
    </section>
    <section class="menu-card">
      ${switchRow('points', 'menu.customize_points')}
      ${opacityRow('pointsOpacity')}
    </section>
  </div>
  <div class="menu-col">
    <section class="menu-card">
      <span class="card-title" data-i18n="menu.customize_colors"></span>
      <div class="cz-parts" id="cz-parts"></div>
    </section>
    <section class="menu-card" id="cz-picker">
      <span class="card-title" id="cz-part-name"></span>
      <div class="cz-swatches"></div>
      <div class="cz-wheel-row">
        <div class="cz-wheel"></div>
        <div class="cz-side">
          <input class="cz-hex" type="text" maxlength="7" autocomplete="off" spellcheck="false">
          <button class="cz-btn" type="button" id="cz-reset" data-i18n="menu.customize_reset"></button>
        </div>
      </div>
      <p class="cz-error" id="cz-error" role="alert" data-i18n="menu.customize_failed" hidden></p>
    </section>
  </div>`;

/**
 * `host` is the tab's empty panel. `inOrder` runs the menu's saves one after another, and `onSettings` gets the
 * settings each edit leaves, before the next save starts.
 */
export function initCustomize<S>(
  host: HTMLElement,
  inOrder: <T>(save: () => Promise<T>) => Promise<T>,
  onSettings: (s: S) => void,
): CustomizeTab {
  host.innerHTML = PAGE;
  const $ = (id: string) => document.getElementById(id)!;
  const all = <T extends HTMLElement>(sel: string) => [...host.querySelectorAll<T>(sel)];

  let state: CustomizeState | null = null;
  let part: ColorKey = 'bodyColor';
  let before: CustomizeState | null = null;
  let saving = 0;
  let loads = 0;

  // The newest preview not sent yet: at most one a frame goes to the pet.
  let waiting: CustomizePatch | null = null;
  let frame = 0;
  const preview = (patch: CustomizePatch) => {
    waiting = patch;
    if (frame) return;
    frame = requestAnimationFrame(() => {
      frame = 0;
      if (waiting) void invoke('preview_customize', { patch: waiting }).catch(() => {});
      waiting = null;
    });
  };
  const dropPreview = () => {
    if (frame) cancelAnimationFrame(frame);
    frame = 0;
    waiting = null;
  };

  async function commit(patch: CustomizePatch, undoTo: CustomizeState | null = null): Promise<void> {
    dropPreview();
    saving++;
    const undoable = before;
    before = undoTo;
    let failed = false;
    try {
      await inOrder(async () => {
        const result = await invoke<{ state: CustomizeState; settings: S }>('customize_cat', { patch });
        state = result.state;
        onSettings(result.settings);
      });
    } catch (err) {
      console.error('Failed to customize the cat:', err);
      failed = true;
      before = undoable;
      // The pet still shows the preview: draw the saved look again.
      preview({});
    }
    saving--;
    $('cz-error').hidden = !failed;
    render();
  }

  async function refresh(): Promise<void> {
    const load = ++loads;
    try {
      const next = await invoke<CustomizeState>('customize_state');
      // An edit in between brings a newer state of its own.
      if (load !== loads || saving) return;
      if (before && next.skinId !== state?.skinId) before = null;
      state = next;
    } catch (err) {
      console.error('Failed to read the look:', err);
    }
    render();
  }

  const cells = SHAPES.flatMap(([field, shapes]) => shapes.map((shape) => ({ field, shape })));
  cells.forEach(({ field, shape }, i) => {
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'cz-cell';
    b.dataset.shape = shape;
    const picture = document.createElement('i');
    picture.style.backgroundPosition = `${(i / (CELL_COUNT - 1)) * 100}% 0`;
    b.append(picture, document.createElement('span'));
    b.addEventListener('click', () => void commit({ style: { [field]: shape } }));
    host.querySelector(`[data-shapes="${field}"]`)!.appendChild(b);
  });

  const picker: ColorPicker = createColorPicker($('cz-picker'), {
    input: (hex) => {
      host.querySelector<HTMLElement>(`[data-part="${part}"] i`)!.style.background = hex;
      preview({ colors: { [part]: hex } });
    },
    commit: (hex) => void commit({ colors: { [part]: hex } }),
  });

  const sliders = all<HTMLInputElement>('[data-opacity]');
  let sliding: HTMLInputElement | null = null;
  const showOpacity = (slider: HTMLInputElement) => {
    slider.style.setProperty('--pct', `${((Number(slider.value) - 5) / 95) * 100}%`);
    (slider.nextElementSibling as HTMLOutputElement).value = `${slider.value}%`;
  };
  const opacityPatch = (slider: HTMLInputElement): CustomizePatch => ({
    style: { [slider.dataset.opacity as OpacityField]: Number(slider.value) / 100 },
  });
  const endSlide = () => {
    const slider = sliding;
    sliding = null;
    if (slider) void commit(opacityPatch(slider));
  };
  for (const slider of sliders) {
    slider.addEventListener('input', () => {
      sliding = slider;
      showOpacity(slider);
      preview(opacityPatch(slider));
    });
    slider.addEventListener('change', endSlide);
  }

  for (const b of all<HTMLButtonElement>('[data-switch]')) {
    b.addEventListener('click', () => {
      const field = b.dataset.switch as SwitchField;
      void commit({ style: { [field]: !state?.style[field] } });
    });
  }
  $('cz-reset').addEventListener('click', () => void commit({ colors: { [part]: '' } }));
  $('cz-random').addEventListener('click', () => {
    if (state) void commit(randomLook(Math.random), state);
  });
  $('cz-undo').addEventListener('click', () => {
    if (before) void commit(undoPatch(before));
  });

  const colorLabel = (key: ColorKey) => t(`menu.customize_${key}`);

  // A list drawn again in the middle of a click would swallow it, so only a new set of parts (or language) does that.
  let listed = '';
  function renderParts(shown: ColorKey[]): void {
    const labels = shown.map(colorLabel).join();
    if (labels === listed) return;
    listed = labels;
    const focused = (document.activeElement as HTMLElement | null)?.dataset.part;
    const nodes: HTMLElement[] = [];
    for (const group of COLOR_GROUPS) {
      const title = document.createElement('span');
      title.className = 'cz-group';
      title.textContent = t(`menu.customize_group_${group.id}`);
      nodes.push(title);
      for (const key of group.keys.filter((k) => shown.includes(k))) {
        const b = document.createElement('button');
        b.type = 'button';
        b.className = 'cz-part';
        b.dataset.part = key;
        b.classList.toggle('is-wide', group.keys.length === 1);
        const dot = document.createElement('i');
        const label = document.createElement('span');
        label.textContent = b.title = colorLabel(key);
        b.append(dot, label);
        b.addEventListener('click', () => {
          part = key;
          render();
        });
        nodes.push(b);
      }
    }
    $('cz-parts').replaceChildren(...nodes);
    // Drawing the list again must not take the keyboard user's place away.
    if (focused) host.querySelector<HTMLElement>(`[data-part="${focused}"]`)?.focus();
  }

  function render(): void {
    if (!state) return;
    const { style, colors } = state;
    const shown = visibleColors(style);
    if (!shown.includes(part)) part = 'bodyColor';

    const coat = state.baseCoat ? t(coat3dLabelKey(state.baseCoat)) : '';
    $('cz-name').textContent = state.skinId ? state.name : coat;
    $('cz-from').textContent = !state.skinId ? `· ${t('menu.customize_new')}` : coat && t('menu.customize_from', { coat });
    const undo = $('cz-undo');
    if (!before && document.activeElement === undo) $('cz-random').focus();
    undo.hidden = !before;

    for (const grid of all('[data-shapes]')) {
      grid.setAttribute('aria-label', t(grid.dataset.i18nLabel!));
      const field = grid.dataset.shapes as ShapeField;
      for (const b of grid.querySelectorAll<HTMLButtonElement>('.cz-cell')) {
        b.setAttribute('aria-pressed', String(style[field] === b.dataset.shape));
        b.title = b.lastElementChild!.textContent = t(`menu.customize_shape_${b.dataset.shape}`);
      }
    }
    const marked = style.marking !== 'none';
    const on: Record<OpacityField | 'armMarking', boolean> = {
      markingOpacity: marked,
      patchesOpacity: style.chest !== 'none' || style.face !== 'none',
      pointsOpacity: style.points,
      armMarking: marked,
    };
    for (const slider of sliders) {
      const field = slider.dataset.opacity as OpacityField;
      slider.disabled = !on[field];
      // An older save must not pull back a slider the arrow keys have moved on.
      if (slider === sliding || saving) continue;
      slider.value = String(Math.round(style[field] * 100));
      showOpacity(slider);
    }
    for (const b of all<HTMLButtonElement>('[data-switch]')) {
      const field = b.dataset.switch as keyof Pick<Coat3dStyle, SwitchField>;
      b.classList.toggle('is-on', style[field]);
      b.setAttribute('aria-checked', String(style[field]));
      b.disabled = field === 'armMarking' && !on.armMarking;
    }

    renderParts(shown);
    for (const b of all('[data-part]')) {
      const key = b.dataset.part as ColorKey;
      b.setAttribute('aria-pressed', String(key === part));
      (b.firstElementChild as HTMLElement).style.background = colors[key]?.value ?? 'none';
    }
    $('cz-part-name').textContent = colorLabel(part);
    host.querySelector('.cz-hex')!.setAttribute('aria-label', t('menu.customize_hex'));
    const reset = $('cz-reset') as HTMLButtonElement;
    if (!colors[part]?.own && document.activeElement === reset) host.querySelector<HTMLElement>(`[data-part="${part}"]`)?.focus();
    reset.disabled = !colors[part]?.own;
    const value = colors[part]?.value;
    if (value) picker.set(value);
  }

  return {
    refresh,
    flush() {
      picker.flush();
      endSlide();
    },
  };
}
