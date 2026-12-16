// The look as a short code (K89): it follows every edit, and another code pasted over it adds that look as a new skin.
import type { Look } from './customizeLook';
import { t } from '../i18n';
import { copyAndTell } from './side/controls';

export interface CodeField {
  draw(): void;
}

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

export function createCodeField(look: Look): CodeField {
  const field = $<HTMLInputElement>('cz-code');
  const copy = $<HTMLButtonElement>('cz-code-copy');
  const back = $<HTMLButtonElement>('cz-back');
  let shown = '';

  const reset = () => {
    field.value = shown;
  };
  // Text that is no code does nothing; leaving the field brings the look's own code back.
  const apply = async () => {
    const text = field.value.trim();
    if (text && text !== shown && (await look.useCode(text))) reset();
  };

  field.addEventListener('click', () => {
    if (field.value === shown) field.select();
  });
  field.addEventListener('input', (e) => {
    // Typed text waits for Enter: a half-typed code can be the code of another cat.
    const how = (e as InputEvent).inputType;
    if (how === 'insertFromPaste' || how === 'insertFromDrop') void apply();
  });
  field.addEventListener('blur', reset);
  field.addEventListener('keydown', (e) => {
    if (e.isComposing) return;
    if (e.key === 'Enter') void apply();
    if (e.key !== 'Escape' || field.value === shown) return;
    // Escape brings the code back; the menu stays open.
    e.preventDefault();
    e.stopPropagation();
    reset();
  });
  copy.addEventListener('click', () => void copyAndTell($('cz-code-label'), 'menu.customize_code', async () => shown));
  back.addEventListener('click', () => void look.back());

  return {
    draw() {
      const code = look.state?.code ?? '';
      field.placeholder = code ? '' : t('menu.customize_code_none');
      copy.disabled = !code;
      if (!look.canGoBack && document.activeElement === back) field.focus();
      back.hidden = !look.canGoBack;
      if (code === shown) return;
      const typing = document.activeElement === field && field.value !== shown;
      shown = code;
      if (!typing) reset();
    },
  };
}
