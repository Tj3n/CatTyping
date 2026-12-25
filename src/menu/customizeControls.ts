// Two controls of the Customize tab: the three opacity sliders and the list of parts to colour.
import { t } from '../i18n';
import type { Look } from './customizeLook';
import { COLOR_GROUPS, type ColorKey, type CustomizePatch, type CustomizeState } from './customizeModel';
import type { OpacityField } from './customizePage';

export interface OpacitySliders {
  draw(style: CustomizeState['style'], on: Record<OpacityField, boolean>): void;
  /** Saves what a drag has reached. */
  flush(): void;
}

export function createOpacitySliders(host: HTMLElement, look: Look): OpacitySliders {
  const sliders = [...host.querySelectorAll<HTMLInputElement>('[data-opacity]')];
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
    if (slider) void look.commit(opacityPatch(slider));
  };
  for (const slider of sliders) {
    slider.addEventListener('input', () => {
      sliding = slider;
      showOpacity(slider);
      look.preview(opacityPatch(slider));
    });
    slider.addEventListener('change', endSlide);
  }

  return {
    draw(style, on) {
      for (const slider of sliders) {
        const field = slider.dataset.opacity as OpacityField;
        slider.disabled = !on[field];
        slider.setAttribute('aria-label', `${t(slider.dataset.i18nLabel!)}: ${t('menu.opacity_label')}`);
        // An older save must not pull back a slider the arrow keys have moved on.
        if (slider === sliding || look.saving) continue;
        slider.value = String(Math.round(style[field] * 100));
        showOpacity(slider);
      }
    },
    flush: endSlide,
  };
}

export const colorLabel = (key: ColorKey) => t(`menu.customize_${key}`);

/** Gives the function that draws the list with the parts shown. */
export function createPartList(host: HTMLElement, onPick: (key: ColorKey) => void): (shown: ColorKey[]) => void {
  // A list drawn again in the middle of a click would swallow it, so only a new set of parts (or language) does that.
  let listed = '';
  return (shown: ColorKey[]) => {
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
          onPick(key);
        });
        nodes.push(b);
      }
    }
    host.querySelector('#cz-parts')!.replaceChildren(...nodes);
    // Drawing the list again must not take the keyboard user's place away.
    if (focused) host.querySelector<HTMLElement>(`[data-part="${focused}"]`)?.focus();
  };
}
