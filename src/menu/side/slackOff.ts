/** K133: the minutes under "Allow Slacking Off", shown while it is on. */
import { plusState } from './plus';
import { applySettingsPatch } from './save';
import { settings } from './state';

const rowEl = document.getElementById('slack-off-row');
const inputEl = document.getElementById('slack-off-minutes') as HTMLInputElement | null;

/** Left alone while the user types there. */
export function syncSlackOff(): void {
  rowEl?.classList.toggle('hidden', !(settings.slackOff === true && plusState.unlocked));
  if (inputEl && document.activeElement !== inputEl) inputEl.value = String(settings.slackOffMinutes ?? 3);
}

/** An empty or unreadable number goes back to the saved one. */
export function wireSlackOff(): void {
  inputEl?.addEventListener('change', () => {
    const raw = inputEl.valueAsNumber;
    const slackOffMinutes = Number.isFinite(raw) ? Math.min(120, Math.max(1, Math.round(raw))) : settings.slackOffMinutes ?? 3;
    inputEl.value = String(slackOffMinutes);
    void applySettingsPatch({ slackOffMinutes });
  });
}
