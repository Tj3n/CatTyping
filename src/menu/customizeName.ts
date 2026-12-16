// The skin's name in the Customize tab's head: a click turns it into a field (K76).
import { t } from '../i18n';
import type { Look } from './customizeLook';

export interface SkinName {
  /** `label` is what shows: a skin's name, or the coat's, which cannot be changed. */
  draw(label: string): void;
  /** Saves a name being typed. */
  flush(): void;
}

export function createSkinName(button: HTMLButtonElement, field: HTMLInputElement, look: Look): SkinName {
  let editing: string | null = null;

  const close = () => {
    editing = null;
    field.hidden = true;
    button.hidden = false;
  };
  // Closing the field takes its focus away, which comes back here: by then nothing is being edited.
  const save = () => {
    if (!editing) return;
    const name = field.value.trim();
    close();
    if (name && name !== look.state?.name) void look.rename(name);
  };

  button.addEventListener('click', () => {
    if (!look.state?.skinId) return;
    editing = look.state.skinId;
    field.value = look.state.name;
    button.hidden = true;
    field.hidden = false;
    field.focus();
    field.select();
  });
  field.addEventListener('blur', save);
  field.addEventListener('keydown', (e) => {
    if (e.isComposing || (e.key !== 'Enter' && e.key !== 'Escape')) return;
    // Escape closes the field, not the menu.
    e.preventDefault();
    e.stopPropagation();
    if (e.key === 'Enter') save();
    else close();
    button.focus();
  });

  return {
    draw(label) {
      const { skinId } = look.state!;
      if (editing && editing !== skinId) close();
      button.textContent = label;
      button.disabled = !skinId;
      button.title = skinId ? t('menu.skin_rename') : '';
      field.setAttribute('aria-label', `${t('menu.skin_rename')} ${label}`);
    },
    flush: save,
  };
}
