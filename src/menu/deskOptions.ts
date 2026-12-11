import { normalizeKeyboardLayout } from '../devices/keyboardLayout';

interface DeskOptions {
  keyboardLayout: string;
  renderer?: string;
  whiteKeyboard?: boolean;
  keyboardColorAuto?: boolean;
  trackpadEnabled?: boolean;
  pointerAuto?: boolean;
}

export function syncDeskOptions(settings: DeskOptions, mac: boolean, unavailable: boolean): void {
  const is3d = settings.renderer === '3d';
  // 3D (native) draws a 60%, TKL or 108 board in black, white or the cat's fur; 2D as before.
  const raw = settings.keyboardLayout;
  const layout = !is3d ? normalizeKeyboardLayout(raw) : raw === 'tkl' || raw === '108' ? raw : '65';
  const finish = is3d && settings.keyboardColorAuto !== false ? 'auto' : settings.whiteKeyboard === true ? 'white' : 'black';
  const trackpad = settings.trackpadEnabled === true;
  const auto = mac && settings.pointerAuto !== false;
  const pointer = auto ? 'auto' : trackpad ? 'trackpad' : 'mouse';
  document.querySelectorAll('[data-mac-finish]').forEach((el) => {
    el.classList.toggle('hidden', !is3d && settings.keyboardLayout !== 'macbook');
  });
  document.querySelectorAll<HTMLButtonElement>('[data-kblayout]').forEach((btn) => {
    const id = btn.dataset.kblayout;
    btn.classList.toggle('hidden', is3d ? id === '98' || id === 'macbook' : id === 'tkl');
    btn.classList.toggle('active', id === layout);
  });
  document.querySelectorAll('[data-finish="auto"]').forEach((el) => el.classList.toggle('hidden', !is3d));
  document.querySelectorAll('[data-pad-options]').forEach((el) => {
    el.classList.toggle('hidden', !mac);
  });
  document.querySelectorAll('[data-pad-error]').forEach((el) => {
    el.classList.toggle('hidden', !mac || auto || !trackpad || !unavailable);
  });
  for (const button of document.querySelectorAll<HTMLButtonElement>('[data-finish], [data-pointer]')) {
    const active =
      button.dataset.finish !== undefined
        ? button.dataset.finish === finish
        : button.dataset.pointer === pointer;
    button.classList.toggle('active', active);
    button.setAttribute('aria-pressed', String(active));
  }
}
