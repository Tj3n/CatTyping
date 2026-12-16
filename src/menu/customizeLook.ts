// The look being edited: what the Rust side has, previews while the user drags, saves and undo.
import { invoke } from '@tauri-apps/api/core';
import type { CustomizePatch, CustomizeState } from './customizeModel';

export interface Look {
  /** Null until the first load. */
  readonly state: CustomizeState | null;
  /** What "Undo" goes back to. */
  readonly before: CustomizeState | null;
  /** A save is on its way. */
  readonly saving: boolean;
  /** The last save failed. */
  readonly failed: boolean;
  /** Shows an edit on the pet without saving it, at most once a frame. */
  preview(patch: CustomizePatch): void;
  commit(patch: CustomizePatch, undoTo?: CustomizeState | null): Promise<void>;
  /** Names the skin on screen; the app adds a number to a name another skin has. */
  rename(name: string): Promise<void>;
  /** Loads the look on screen again. */
  refresh(): Promise<void>;
}

/** The newest preview not sent yet: at most one a frame goes to the pet. */
function createPreviews() {
  let waiting: CustomizePatch | null = null;
  let frame = 0;
  const send = (patch: CustomizePatch) => {
    waiting = patch;
    if (frame) return;
    frame = requestAnimationFrame(() => {
      frame = 0;
      if (waiting) void invoke('preview_customize', { patch: waiting }).catch(() => {});
      waiting = null;
    });
  };
  const drop = () => {
    if (frame) cancelAnimationFrame(frame);
    frame = 0;
    waiting = null;
  };
  return { send, drop };
}

/** `onChange` runs after every load and save, whether it worked or not. */
export function createLook<S>(
  inOrder: <T>(save: () => Promise<T>) => Promise<T>,
  onSettings: (s: S) => void,
  onChange: () => void,
): Look {
  const previews = createPreviews();
  let state: CustomizeState | null = null;
  let before: CustomizeState | null = null;
  let saving = 0;
  let failed = false;
  let loads = 0;

  async function commit(patch: CustomizePatch, undoTo: CustomizeState | null = null): Promise<void> {
    previews.drop();
    saving++;
    const undoable = before;
    before = undoTo;
    let wrong = false;
    try {
      await inOrder(async () => {
        const result = await invoke<{ state: CustomizeState; settings: S }>('customize_cat', { patch });
        state = result.state;
        onSettings(result.settings);
      });
    } catch (err) {
      console.error('Failed to customize the cat:', err);
      wrong = true;
      before = undoable;
      // The pet still shows the preview: draw the saved look again.
      previews.send({});
    }
    saving--;
    failed = wrong;
    onChange();
  }

  async function rename(name: string): Promise<void> {
    const id = state?.skinId;
    if (!id) return;
    saving++;
    let wrong = false;
    try {
      await inOrder(async () => {
        const saved = await invoke<{ name: string }>('rename_custom_skin', { id, name });
        if (state?.skinId === id) state = { ...state, name: saved.name };
      });
    } catch (err) {
      console.error('Failed to rename the skin:', err);
      wrong = true;
    }
    saving--;
    failed = wrong;
    onChange();
  }

  async function refresh(): Promise<void> {
    const load = ++loads;
    try {
      const next = await invoke<CustomizeState>('customize_state');
      // An edit in between brings a newer state of its own.
      if (load !== loads || saving) return;
      if (before && next.skinId !== state?.skinId) before = null;
      state = next;
    } catch (err) {
      console.error('Failed to read the look:', err);
    }
    onChange();
  }

  return {
    get state() { return state; },
    get before() { return before; },
    get saving() { return saving > 0; },
    get failed() { return failed; },
    preview: previews.send,
    commit,
    rename,
    refresh,
  };
}
