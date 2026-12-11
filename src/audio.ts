import { invoke } from '@tauri-apps/api/core';

// K54 P4: the sounds play in Rust (crate cat-audio, commands play_sound and set_audio); this keeps the call sites.
type Sound =
  | { kind: 'keyDown' | 'keyUp'; vk: number; pan: number }
  | { kind: 'mouseDown'; alt: boolean }
  | { kind: 'mouseUp' | 'boop' | 'dizzy' | 'land' }
  | { kind: 'notice'; notice: 'done' | 'waiting' | 'error' };

const play = (sound: Sound) => void invoke('play_sound', { sound }).catch(() => {});
const set = (patch: { volume?: number; muted?: boolean; enabled?: boolean; typing?: boolean }) =>
  void invoke('set_audio', { patch }).catch(() => {});

export const catAudio = {
  /** 0..1; 10..100 is read as a percentage. */
  setMasterVolume: (v: number) =>
    set({ volume: Number.isFinite(v) ? Math.max(0, Math.min(1, v >= 10 && v <= 100 ? v / 100 : v)) : 1 }),
  setMuted: (muted: boolean) => set({ muted: Boolean(muted) }),
  setEnabled: (enabled: boolean) => set({ enabled: Boolean(enabled) }),
  setTypingSoundEnabled: (typing: boolean) => set({ typing: Boolean(typing) }),
  playKeyDown: (vk: number, pan = 0) => play({ kind: 'keyDown', vk, pan }),
  playKeyUp: (vk: number, pan = 0) => play({ kind: 'keyUp', vk, pan }),
  playMouseDown: (button: string) => play({ kind: 'mouseDown', alt: button === 'right' || button === 'middle' }),
  playMouseUp: (_button: string) => play({ kind: 'mouseUp' }),
  playBoopSneeze: () => play({ kind: 'boop' }),
  playDizzy: () => play({ kind: 'dizzy' }),
  playSoftLand: () => play({ kind: 'land' }),
  playAgentNotice: (notice: 'done' | 'waiting' | 'error') => play({ kind: 'notice', notice }),
};
