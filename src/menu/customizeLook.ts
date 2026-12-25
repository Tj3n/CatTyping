// The look being edited: what the Rust side has, previews while the user drags, saves and the way back.
import { invoke } from '@tauri-apps/api/core';
import { undoPatch, type CustomizePatch, type CustomizeState } from './customizeModel';

export interface Look {
  /** Null until the first load. */
  readonly state: CustomizeState | null;
  /** There is a change of this visit to take back. */
  readonly canGoBack: boolean;
  /** A save is on its way. */
  readonly saving: boolean;
  /** The last save failed. */
  readonly failed: boolean;
  /** Shows an edit on the pet without saving it, at most once a frame. */
  preview(patch: CustomizePatch): void;
  commit(patch: CustomizePatch): Promise<void>;
  /** Takes the last change back. */
  back(): Promise<void>;
  /** Starts a new visit: the changes so far can no longer be taken back. */
  forget(): void;
  /** Adds the look of a shared code as a new skin; false when that is no code. */
  useCode(code: string): Promise<boolean>;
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
  /** The looks before each change of this visit, the newest last. */
  let steps: CustomizeState[] = [];
  let visit = 0;
  let saving = 0;
  let failed = false;
  let loads = 0;

  type Saved = { state: CustomizeState; settings: S };

  /** Runs `job` after the saves before it; false when it failed. */
  async function save(what: string, job: () => Promise<void>): Promise<boolean> {
    saving++;
    let worked = true;
    try {
      await inOrder(job);
    } catch (err) {
      console.error(`Failed to ${what}:`, err);
      worked = false;
    }
    saving--;
    failed = !worked;
    return worked;
  }

  function take(result: Saved): void {
    state = result.state;
    onSettings(result.settings);
  }

  /** Takes a change, and keeps the look before it while its visit lasts. */
  function takeChange(result: Saved, during: number): void {
    const changed = state && JSON.stringify(state) !== JSON.stringify(result.state);
    if (state && changed && during === visit) steps.push(state);
    take(result);
  }

  async function commit(patch: CustomizePatch): Promise<void> {
    previews.drop();
    const during = visit;
    const worked = await save('customize the cat', async () => {
      takeChange(await invoke<Saved>('customize_cat', { patch }), during);
    });
    // The pet still shows the preview: draw the saved look again.
    if (!worked) previews.send({});
    onChange();
  }

  async function useCode(code: string): Promise<boolean> {
    const during = visit;
    let known = false;
    const worked = await save('add the look', async () => {
      const result = await invoke<Saved | null>('use_look_code', { code });
      if (!result) return;
      known = true;
      takeChange(result, during);
    });
    onChange();
    return known && worked;
  }

  async function back(): Promise<void> {
    const to = steps.at(-1);
    if (!to || !state || saving) return;
    const added = state.skinId;
    await save('go back', async () => {
      // The change made a skin: it goes, and what was on screen before comes back.
      const result = to.skinId === added
        ? await invoke<Saved>('customize_cat', { patch: undoPatch(to) })
        : await invoke<Saved>('drop_added_look', { added, skinId: to.skinId, coat: to.baseCoat });
      steps = steps.filter((s) => s !== to);
      take(result);
    });
    onChange();
  }

  function forget(): void {
    visit++;
    steps = [];
    failed = false;
    onChange();
  }

  async function rename(name: string): Promise<void> {
    const id = state?.skinId;
    if (!id) return;
    await save('rename the skin', async () => {
      const saved = await invoke<{ name: string }>('rename_custom_skin', { id, name });
      if (state?.skinId === id) state = { ...state, name: saved.name };
      // A skin with a name is there to stay: going back no longer removes it.
      steps = steps.filter((s) => s.skinId === id);
    });
    onChange();
  }

  async function refresh(): Promise<void> {
    const load = ++loads;
    try {
      const next = await invoke<CustomizeState>('customize_state');
      // An edit in between brings a newer state of its own.
      if (load !== loads || saving) return;
      if (next.skinId !== state?.skinId) steps = [];
      state = next;
    } catch (err) {
      console.error('Failed to read the look:', err);
    }
    onChange();
  }

  return {
    get state() { return state; },
    get canGoBack() { return steps.length > 0; },
    get saving() { return saving > 0; },
    get failed() { return failed; },
    preview: previews.send,
    commit,
    useCode,
    back,
    forget,
    rename,
    refresh,
  };
}
