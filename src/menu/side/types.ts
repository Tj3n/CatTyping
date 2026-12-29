// What the side menu keeps of the settings and the pet, as the Rust side sends it.
import type { RemoteAgentHost } from '../../agents/remoteAgents';
import type { CatNameTagMap, CollarColor, Neckwear } from '../../cat/catNameTag';
import type { TailKeyMode } from '../../cat/tailKeyTypes';
import type { Coat3dColors } from '../../cat3d/modelCoats';
import type { KeyboardLayoutSetting } from '../../devices/keyboardLayout';
import type { MouseHand } from '../../devices/mouseHand';
import type { Reminder, ReminderBubbleStyle } from '../../reminders/reminders';

export interface AppSettings {
  x: number | null;
  y: number | null;
  displayId?: string | null;
  windowsDisplayId?: string | null;
  scale: number;
  opacity?: number;
  alwaysOnTop: boolean;
  yieldOnFullscreen?: boolean;
  clickThroughLocked: boolean;
  showKeyBubbles: boolean;
  soundEnabled: boolean;
  reverseGlassSwipe?: boolean;
  typingSoundEnabled?: boolean;
  soundVolume?: number;
  soundMuted?: boolean;
  expressionHotkeys?: boolean;
  pauseHotkey?: string;
  autostart: boolean;
  autostartAdmin?: boolean;
  catBreed: string;
  mcpEnabled: boolean;
  mcpPort: number;
  keyboardLayout: KeyboardLayoutSetting;
  trackpadEnabled?: boolean;
  pointerAuto?: boolean;
  catUsesMouse?: boolean;
  hideInCalls?: boolean;
  /** K133: after a minute of work the cat plays an idle scene over the input. */
  slackOff?: boolean;
  slackOffMinutes?: number;
  remoteAgents?: RemoteAgentHost[];
  reminders?: Reminder[];
  reminderBubbleStyle?: ReminderBubbleStyle;
  reminderMeow?: boolean;
  agentDoneMeow?: boolean;
  agentDetails?: boolean;
  reminderGraceMinutes?: number;
  whiteKeyboard?: boolean;
  keyboardColorAuto?: boolean;
  privacyPasswordGuard: boolean;
  accessibilityAccess?: boolean;
  tailKeyMode: TailKeyMode;
  mouseHand?: MouseHand;
  hat?: string;
  randomHatDaily?: boolean;
  /** K99: the neckwear takes each new hat's colour (Rust does it). */
  neckwearFollowHat?: boolean;
  /** K111: the ribbon with a bow on the tail. */
  tailRibbon?: boolean;
  /** The switch for everything that reacts to music: the sway (K131) and the box. */
  reactToMusic?: boolean;
  /** K132: which music box stands there while music plays. */
  musicBoxType?: string;
  collarColor?: CollarColor;
  /** K62; missing means the collar. */
  neckwear?: Neckwear;
  /** K116: the cape's pattern; missing means plain. */
  capePattern?: string;
  capeHem?: string;
  catNameTags?: CatNameTagMap;
  eyeGazeMode?: 'screen' | 'window';
  coat3d?: string;
  /** K35 colour tweaks per model coat id. Never edited here, but every save sends it back. */
  coat3dColors?: Record<string, Coat3dColors>;
  fpsCap?: number;
  showFps?: boolean;
  language?: string;
}

export interface AdminStatus {
  supported: boolean;
  elevated: boolean;
  macInputDiag?: boolean;
}

export interface PetRuntimeStatus {
  visible: boolean;
  pausedGuard: boolean;
}

export interface DisplayOption {
  id: string;
  name: string;
  index: number;
  primary: boolean;
}

export interface DisplaySelectorState {
  supported: boolean;
  selectedId: string | null;
  displays: DisplayOption[];
}
