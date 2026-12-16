// The folding cards of the Interact tab, and what a folded card says about its setting.
import type { TailKeyMode } from '../../cat/tailKeyTypes';
import { t } from '../../i18n';
import { settings } from './state';

type InteractSectionId = 'keyboard' | 'peripherals' | 'emotions' | 'companion';

const INTERACT_COLLAPSED_STORAGE_KEY = 'kurocat_interact_collapsed_v2';

const DEFAULT_INTERACT_COLLAPSED: Record<InteractSectionId, boolean> = {
  keyboard: true,
  peripherals: true,
  emotions: true,
  companion: false,
};

const kbSummaryPillEl = document.getElementById('kb-summary-pill') as HTMLSpanElement | null;
const peripheralsSummaryPillEl = document.getElementById('peripherals-summary-pill') as HTMLSpanElement | null;
const emotionsSummaryPillEl = document.getElementById('emotions-summary-pill') as HTMLSpanElement | null;

function loadInteractCollapsed(): Record<InteractSectionId, boolean> {
  const out: Record<InteractSectionId, boolean> = { ...DEFAULT_INTERACT_COLLAPSED };
  try {
    const raw = window.localStorage.getItem(INTERACT_COLLAPSED_STORAGE_KEY);
    if (!raw) return out;
    const parsed = JSON.parse(raw) as Partial<Record<InteractSectionId, unknown>>;
    (Object.keys(out) as InteractSectionId[]).forEach((k) => {
      if (typeof parsed[k] === 'boolean') {
        out[k] = parsed[k] as boolean;
      }
    });
  } catch {
    // ignore storage errors
  }
  return out;
}

function saveInteractCollapsed(state: Record<InteractSectionId, boolean>): void {
  try {
    window.localStorage.setItem(INTERACT_COLLAPSED_STORAGE_KEY, JSON.stringify(state));
  } catch {
    // ignore storage errors
  }
}

const interactCollapsed: Record<InteractSectionId, boolean> = loadInteractCollapsed();

export function syncInteractCollapseUI(): void {
  // The keyboard is 65%, TKL or 108 (anything else as 65%).
  const kbLayout = settings.keyboardLayout;
  const kbLabelKey = kbLayout === 'tkl' ? 'menu.kb_tkl_short' : kbLayout === '108' ? 'menu.kb_108_short' : 'menu.kb_65_short';
  if (kbSummaryPillEl) {
    kbSummaryPillEl.textContent = t(kbLabelKey);
    kbSummaryPillEl.classList.toggle('hidden', !interactCollapsed.keyboard);
  }

  const tailMode: TailKeyMode = settings.tailKeyMode === 'off' ? 'off' : 'smart';
  if (peripheralsSummaryPillEl) {
    peripheralsSummaryPillEl.textContent = t(`menu.tail_badge_${tailMode}`);
    peripheralsSummaryPillEl.classList.toggle('hidden', !interactCollapsed.peripherals);
  }

  if (emotionsSummaryPillEl) {
    emotionsSummaryPillEl.classList.toggle('hidden', !interactCollapsed.emotions);
  }

  (Object.keys(interactCollapsed) as InteractSectionId[]).forEach((sectionId) => {
    const collapsed = interactCollapsed[sectionId];
    const card = document.querySelector<HTMLElement>(`[data-collapse-card="${sectionId}"]`);
    const btn = document.querySelector<HTMLButtonElement>(`[data-collapse-toggle="${sectionId}"]`);
    if (card) card.classList.toggle('is-collapsed', collapsed);
    if (btn) btn.setAttribute('aria-expanded', collapsed ? 'false' : 'true');
  });
}

export function toggleInteractCard(section: string | undefined): void {
  if (!section || !(section in interactCollapsed)) return;
  const id = section as InteractSectionId;
  interactCollapsed[id] = !interactCollapsed[id];
  saveInteractCollapsed(interactCollapsed);
  syncInteractCollapseUI();
}
