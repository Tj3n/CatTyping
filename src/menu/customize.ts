// The Customize tab: every edit shows live on the cat and is saved as a custom skin.
import './customize.css';
import { coat3dLabelKey } from '../cat3d/modelCoats';
import { t } from '../i18n';
import { createColorPicker, type ColorPicker } from './colorPicker';
import { colorLabel, createOpacitySliders, createPartList } from './customizeControls';
import { createLook, type Look } from './customizeLook';
import { createSkinName, type SkinName } from './customizeName';
import { LAYER_COLOR, randomLook, undoPatch, visibleColors, type ColorKey, type CustomizeState } from './customizeModel';
import { PAGE, addCells, type ShapeField, type SwitchField } from './customizePage';

export interface CustomizeTab {
  /** Loads the look on screen again and draws the tab. */
  refresh(): Promise<void>;
  /** Saves what a drag has reached; for when the menu closes under it. */
  flush(): void;
}

const $ = (id: string) => document.getElementById(id)!;

function drawHead({ state, before }: Look, name: SkinName): void {
  if (!state) return;
  const coat = state.baseCoat ? t(coat3dLabelKey(state.baseCoat)) : '';
  name.draw(state.skinId ? state.name : coat);
  $('cz-from').textContent = !state.skinId ? `· ${t('menu.customize_new')}` : coat && t('menu.customize_from', { coat });
  const undo = $('cz-undo');
  if (!before && document.activeElement === undo) $('cz-random').focus();
  undo.hidden = !before;
}

function drawShapes(host: HTMLElement, style: CustomizeState['style']): void {
  for (const grid of host.querySelectorAll<HTMLElement>('[data-shapes]')) {
    grid.setAttribute('aria-label', t(grid.dataset.i18nLabel!));
    const field = grid.dataset.shapes as ShapeField;
    for (const b of grid.querySelectorAll<HTMLButtonElement>('.cz-cell')) {
      b.setAttribute('aria-pressed', String(style[field] === b.dataset.shape));
      b.title = b.lastElementChild!.textContent = t(`menu.customize_shape_${b.dataset.shape}`);
    }
  }
}

function drawSwitches(host: HTMLElement, style: CustomizeState['style'], marked: boolean): void {
  for (const b of host.querySelectorAll<HTMLButtonElement>('[data-switch]')) {
    const field = b.dataset.switch as SwitchField;
    b.classList.toggle('is-on', style[field]);
    b.setAttribute('aria-checked', String(style[field]));
    b.disabled = field === 'armMarking' && !marked;
  }
}

function drawColors(host: HTMLElement, colors: CustomizeState['colors'], part: ColorKey, picker: ColorPicker): void {
  for (const b of host.querySelectorAll<HTMLElement>('[data-part]')) {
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
  const look = createLook(inOrder, onSettings, render);
  const name = createSkinName($('cz-name') as HTMLButtonElement, $('cz-rename') as HTMLInputElement, look);
  let part: ColorKey = 'bodyColor';

  /** Saves a layer, then turns the picker to its colour; render() goes to the body when that colour does not show. */
  async function choose(field: keyof typeof LAYER_COLOR, value: string | boolean): Promise<void> {
    await look.commit({ style: { [field]: value } });
    if (look.failed) return;
    part = LAYER_COLOR[field];
    render();
  }

  addCells(host, (field, shape) => void choose(field, shape));
  const sliders = createOpacitySliders(host, look);
  const drawPartList = createPartList(host, (key) => {
    part = key;
    render();
  });
  const picker = createColorPicker($('cz-picker'), {
    input: (hex) => {
      host.querySelector<HTMLElement>(`[data-part="${part}"] i`)!.style.background = hex;
      look.preview({ colors: { [part]: hex } });
    },
    commit: (hex) => void look.commit({ colors: { [part]: hex } }),
  });

  for (const b of host.querySelectorAll<HTMLButtonElement>('[data-switch]')) {
    b.addEventListener('click', () => {
      const field = b.dataset.switch as SwitchField;
      const on = !look.state?.style[field];
      void (field === 'points' ? choose(field, on) : look.commit({ style: { [field]: on } }));
    });
  }
  $('cz-reset').addEventListener('click', () => void look.commit({ colors: { [part]: '' } }));
  $('cz-random').addEventListener('click', () => {
    if (look.state) void look.commit(randomLook(Math.random), look.state);
  });
  $('cz-undo').addEventListener('click', () => {
    if (look.before) void look.commit(undoPatch(look.before));
  });

  function render(): void {
    $('cz-error').hidden = !look.failed;
    if (!look.state) return;
    const { style, colors } = look.state;
    const shown = visibleColors(style);
    if (!shown.includes(part)) part = 'bodyColor';

    const marked = style.marking !== 'none';
    drawHead(look, name);
    drawShapes(host, style);
    sliders.draw(style, {
      markingOpacity: marked,
      patchesOpacity: style.chest !== 'none' || style.face !== 'none',
      pointsOpacity: style.points,
    });
    drawSwitches(host, style, marked);
    drawPartList(shown);
    drawColors(host, colors, part, picker);
  }

  return {
    refresh: look.refresh,
    flush() {
      name.flush();
      picker.flush();
      sliders.flush();
    },
  };
}
