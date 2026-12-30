// A test build's button in the top right corner over the cat: each click plays the next idle scene, the newest first. Rust names no
// scenes in any other build, and then there is no button.
import { invoke } from '@tauri-apps/api/core';

/** A click the window took itself and Windows' tap fallback for an unfocused one are the same click within this. */
const SAME_CLICK_MS = 380;
/** How long the button names the scene it just started. */
const NAME_MS = 2500;

let button: HTMLButtonElement | null = null;
let clickedAt = -Infinity;
let lastRect = '';

export async function initSceneButton(stage: HTMLElement | null, play: (scene: string) => void): Promise<void> {
  const scenes = await invoke<string[]>('test_scenes');
  if (!scenes.length) return;
  let next = 0;
  let hide = 0;
  const el = document.createElement('button');
  const name = document.createElement('span');
  el.type = 'button';
  el.className = 'scene-button';
  el.append(name, '\u25B6\uFE0E');
  el.addEventListener('click', () => {
    clickedAt = performance.now();
    play(scenes[next]);
    name.textContent = scenes[next];
    next = (next + 1) % scenes.length;
    window.clearTimeout(hide);
    hide = window.setTimeout(() => {
      name.textContent = '';
      syncSceneButton();
    }, NAME_MS);
  });
  stage?.append(el);
  button = el;
  syncSceneButton();
}

/** Windows' tap fallback: whether the tap was the button's. */
export function tapSceneButton(x: number, y: number): boolean {
  if (!button) return false;
  const b = button.getBoundingClientRect();
  if (x < b.left || x > b.right || y < b.top || y > b.bottom) return false;
  if (performance.now() - clickedAt > SAME_CLICK_MS) button.click();
  return true;
}

/** Tells Rust where the click-through window takes clicks for it; the stage moves in the window as bubbles come and go. */
export function syncSceneButton(): void {
  if (!button) return;
  const b = button.getBoundingClientRect();
  const rect = [b.left, b.top, b.width, b.height];
  if (rect.join() === lastRect) return;
  lastRect = rect.join();
  void invoke('set_scene_button_rect', { rect }).catch(() => {});
}
