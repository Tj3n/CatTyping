// The tabs: which one is open, the menu window's height, and closing the menu.
import { invoke } from '@tauri-apps/api/core';
import { initCustomize } from '../customize';
import { flushCollarPicker } from './collarPicker';
import { inOrder, takeSettings } from './save';
import type { AppSettings } from './types';

export const MENU_TABS = ['appearance', 'customize', 'interact', 'system', 'reminders'] as const;
type MenuTabId = (typeof MENU_TABS)[number];

export const menuEl = document.getElementById('context-menu') as HTMLDivElement;
export const tabBodyEl = document.getElementById('menu-tab-body') as HTMLDivElement | null;

export let activeTab: MenuTabId = 'appearance';

export const customize = initCustomize<AppSettings>(
  document.querySelector<HTMLElement>('[data-tab-panel="customize"]')!,
  inOrder,
  takeSettings,
);

/** The tab to show first; `switchTab` shows it. */
export function setFirstTab(tab: MenuTabId): void {
  activeTab = tab;
}

export function switchTab(nextTab: MenuTabId): void {
  if (activeTab === 'customize' && nextTab !== 'customize') customize.forget();
  activeTab = nextTab;
  document.querySelectorAll<HTMLButtonElement>('[data-tab]').forEach((btn) => {
    const isActive = btn.dataset.tab === activeTab;
    btn.classList.toggle('active', isActive);
    btn.setAttribute('aria-selected', isActive ? 'true' : 'false');
  });
  document.querySelectorAll<HTMLElement>('[data-tab-panel]').forEach((panel) => {
    panel.classList.toggle('hidden', panel.dataset.tabPanel !== activeTab);
  });
  if (tabBodyEl) {
    tabBodyEl.scrollTop = 0;
  }
  if (nextTab === 'customize') void customize.refresh();
}

// Size the menu window to the open tab: no scrolling, and no empty space under a short tab.
let reportedMenuHeight = 0;
function reportMenuHeight(): void {
  const panel = document.querySelector<HTMLElement>('[data-tab-panel]:not(.hidden)');
  if (!tabBodyEl || !panel) return;
  const bodyStyle = getComputedStyle(tabBodyEl);
  const bodyPad = parseFloat(bodyStyle.paddingTop) + parseFloat(bodyStyle.paddingBottom);
  const height = Math.ceil(menuEl.offsetHeight - tabBodyEl.clientHeight + bodyPad + panel.offsetHeight);
  if (height === reportedMenuHeight) return;
  reportedMenuHeight = height;
  void invoke('set_context_menu_height', { height }).catch(() => {});
}
// Panels resize when a tab is shown or a card opens; the tab body when the status banner comes and goes.
const menuHeightObserver = new ResizeObserver(() => requestAnimationFrame(reportMenuHeight));
document.querySelectorAll<HTMLElement>('[data-tab-panel]').forEach((panel) => menuHeightObserver.observe(panel));
if (tabBodyEl) menuHeightObserver.observe(tabBodyEl);

/** Saves what a colour or opacity drag has reached, before the menu goes away under it. */
export function flushDrags(): void {
  customize.flush();
  flushCollarPicker();
}

export function closeMenu(): void {
  flushDrags();
  void invoke('close_context_menu');
}
