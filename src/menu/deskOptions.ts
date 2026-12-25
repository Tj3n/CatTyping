interface DeskOptions {
  keyboardLayout: string;
  whiteKeyboard?: boolean;
  keyboardColorAuto?: boolean;
  trackpadEnabled?: boolean;
  pointerAuto?: boolean;
}

export function syncDeskOptions(settings: DeskOptions, mac: boolean, unavailable: boolean): void {
  // The native keyboard is a 65%, TKL or 108 board in black, white or the cat's fur.
  const raw = settings.keyboardLayout;
  const layout = raw === 'tkl' || raw === '108' ? raw : '65';
  const finish = settings.keyboardColorAuto !== false ? 'auto' : settings.whiteKeyboard === true ? 'white' : 'black';
  const trackpad = settings.trackpadEnabled === true;
  const auto = mac && settings.pointerAuto !== false;
  const pointer = auto ? 'auto' : trackpad ? 'trackpad' : 'mouse';
  // Always shown; the inline menu's markup may start some of them hidden.
  document.querySelectorAll('[data-mac-finish], [data-kblayout], [data-finish]').forEach((el) => el.classList.remove('hidden'));
  document.querySelectorAll<HTMLButtonElement>('[data-kblayout]').forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.kblayout === layout);
  });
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
