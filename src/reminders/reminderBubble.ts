// K57: times the reminders in the cat window and shows their bubble right above the cat's head.
// Rust only stores the list and, through `set_reminder_bubble_rect`, lets the window take clicks on the bubble.
import { invoke } from '@tauri-apps/api/core';
import { t } from '../i18n';
import {
  PRE_ALERT_MS,
  SHOW_MS,
  catchUpFrom,
  firstAfter,
  lastAtOrBefore,
  normalizeGrace,
  reminderLabel,
  type Reminder,
  type ReminderBubbleStyle,
} from './reminders';

interface Showing {
  id: string;
  fireAt: number;
  /** K100 note: a thought cloud with `text` that is no reminder (id ''). */
  phase: 'dots' | 'name' | 'note';
  text?: string;
}

/** The longest the clock sleeps, so a clock change is noticed within a minute. */
const MAX_WAIT_MS = 60_000;
/** pet.css: reminderSwapOut, and the longest exit (reminderTimeoutOut) with a little to spare. */
const SWAP_MS = 160;
const EXIT_MS = 600;

type Exit = 'click' | 'timeout';

// The doodles (pet.css): bodies stretch round their content, the tail and trail keep their size.
const SPEECH_D = 'M16 52 C12 24 44 7 102 7 C158 6 190 22 192 50 C194 78 160 94 100 93 C46 94 14 80 16 52 Z';
const SPEECH_GLOSS = ['M29 38 C31 29 39 21 51 17', 'M23 51 C24 46 25 42 27 38', 'M174 62 C170 71 163 77 152 81', 'M180 53 C180 56 179 59 177 62'];
const TAIL_FILL_D = 'M5 -4 L22 -4 L21 0 C17 9 10 15 1 17 C6 13 8 7 6 0 Z';
const TAIL_LINE_D = 'M6 0 C8 7 6 13 1 17 C10 15 17 9 21 0';
const CLOUD_D =
  'M22 50 C9 51 5 35 17 31 C13 17 30 9 40 17 C45 5 66 4 71 15 C83 8 98 19 91 31 C101 38 95 54 81 51 C76 61 58 62 53 54 C45 62 28 60 22 50 Z';
const CLOUD_GLOSS = ['M19 36 C19 33 21 30 24 29', 'M87 41 C86 44 84 46 81 47'];
// K100 note: in the corner lobes, as the speech bubble's are, clear of a text across the middle.
const NOTE_GLOSS = ['M20 25 C21 21 25 19 31 19', 'M88 44 C87 47 84 49 80 49'];

/** `v` moved by up to `amp`; the same point always moves the same way, so a closed shape stays closed. */
function jitter(v: number, other: number, seed: number, amp: number): number {
  const n = Math.sin(v * 12.9898 + other * 78.233 + seed * 37.719) * 43758.5453;
  return Math.round((v + amp * ((n - Math.floor(n)) * 2 - 1)) * 10) / 10;
}

/** A path of `x y` pairs with every point nudged: one hand-drawn take of the line. */
function wobble(d: string, seed: number, amp: number): string {
  return d.replace(/(-?[\d.]+) (-?[\d.]+)/g, (_, x: string, y: string) => `${jitter(+x, +y, seed, amp)} ${jitter(+y, +x, seed + 0.5, amp)}`);
}

/**
 * The boil (pet.css reminderBoil): three takes of the drawing that take turns, eight a second. Vector, where the
 * old displacement filter resampled the pixels and blurred the lines and the text.
 */
function boil(draw: (seed: number) => string): string {
  return [1, 2, 3].map((seed) => `<g class="rb-f">${draw(seed)}</g>`).join('');
}

function bodySvg(view: string, d: string, gloss: string[], amp: number): string {
  const takes = boil((s) => {
    const body = wobble(d, s, amp);
    return `<path class="rb-fill" d="${body}"/><path class="rb-line" d="${body}"/>` + gloss.map((g) => `<path class="rb-gloss" d="${wobble(g, s, amp * 0.7)}"/>`).join('');
  });
  return `<svg class="rb-body" viewBox="${view}" preserveAspectRatio="none" aria-hidden="true">${takes}</svg>`;
}

const SPEECH_SVG =
  bodySvg('0 0 200 100', SPEECH_D, SPEECH_GLOSS, 1.3) +
  `<svg class="rb-tail" viewBox="0 -4 26 22" aria-hidden="true">` +
  boil((s) => `<path class="rb-fill" d="${wobble(TAIL_FILL_D, s, 0.6)}"/><path class="rb-line" d="${wobble(TAIL_LINE_D, s, 0.6)}"/>`) +
  `</svg>`;
const CLOUD_TRAIL =
  `<svg class="rb-trail" viewBox="0 0 30 26" aria-hidden="true">` +
  boil((s) => {
    const blob = (cls: string, x: number, y: number, r: number) =>
      `<circle class="rb-blob ${cls}" cx="${jitter(x, y, s, 0.4)}" cy="${jitter(y, x, s, 0.4)}" r="${jitter(r, x, s, 0.25)}"/>`;
    return blob('near', 13, 7, 4.6) + blob('far', 17, 19, 2.9);
  }) +
  `</svg>`;
const CLOUD_SVG = bodySvg('0 0 100 64', CLOUD_D, CLOUD_GLOSS, 1) + CLOUD_TRAIL;
const NOTE_SVG = bodySvg('0 0 100 64', CLOUD_D, NOTE_GLOSS, 1) + CLOUD_TRAIL;
const BURST_LINES = [
  [-46, -8, -58, -12],
  [-38, -26, -47, -35],
  [-14, -34, -16, -44],
  [14, -34, 16, -44],
  [38, -26, 47, -35],
  [46, -8, 58, -12],
  [42, 10, 53, 16],
];

export interface ReminderBubbleOptions {
  el: HTMLDivElement | null;
  /** The bubble was clicked: make the cat happy. */
  onClick: () => void;
  /** The bubble appeared, changed or went away: lay out the bubbles above the head again (it calls syncRect). */
  onLayoutChange: () => void;
  /** K59: a reminder's name phase began, once per firing: the cat may meow. */
  onDue: () => void;
  isTauri: boolean;
}

export class ReminderBubble {
  private list: Reminder[] = [];
  /** Per reminder: its times up to this one are done (shown, skipped, too late at launch, or before it was edited). */
  private readonly handled = new Map<string, number>();
  /** Per reminder: its schedule as last seen, to notice edits from the menu. */
  private readonly schedules = new Map<string, string>();
  /** One-time reminders already asked to switch off. */
  private readonly switchedOff = new Set<string>();
  private showing: Showing | null = null;
  private graceMinutes = normalizeGrace(undefined);
  private privacy = false;
  private asleep = false;
  private timer: number | null = null;
  private hideTimer: number | null = null;
  private lastRect = '';
  /** What the bubble shows on screen; it lags `showing` while the cloud swaps out or the bubble pops away. */
  private shown: Showing['phase'] | null = null;
  private swapTimer: number | null = null;
  private exitTimer: number | null = null;
  private readonly burst: SVGSVGElement | null = null;
  /** The cat's head in window CSS pixels, from the native cat while the bubble shows. */
  private head: [number, number] | null = null;

  constructor(private readonly opts: ReminderBubbleOptions) {
    const el = opts.el;
    el?.addEventListener('click', () => this.click());
    // The pop-in scales the bubble; report its rectangle again at full size.
    el?.addEventListener('animationend', (e) => {
      if (e.target === el) this.syncRect();
    });
    window.addEventListener('resize', () => this.syncRect());
    if (el) {
      const ns = 'http://www.w3.org/2000/svg';
      const burst = document.createElementNS(ns, 'svg');
      burst.classList.add('reminder-burst');
      burst.setAttribute('viewBox', '-64 -42 128 84');
      burst.setAttribute('aria-hidden', 'true');
      for (const [x1, y1, x2, y2] of BURST_LINES) {
        const line = document.createElementNS(ns, 'line');
        line.setAttribute('x1', String(x1));
        line.setAttribute('y1', String(y1));
        line.setAttribute('x2', String(x2));
        line.setAttribute('y2', String(y2));
        burst.append(line);
      }
      el.after(burst);
      this.burst = burst;
    }
  }

  /** The look from settings; `accent` is the cat's accent colour, which the 'auto' line takes. */
  setStyle(style: ReminderBubbleStyle, accent: string): void {
    for (const node of [this.opts.el, this.burst]) {
      if (!node) continue;
      node.dataset.ink = style;
      node.style.setProperty('--rb-accent', accent);
    }
  }

  /** The list from settings, at start and on every change (the menu's edits and the marks this class sends). */
  setReminders(list: Reminder[] | undefined, graceMinutes: number | undefined): void {
    const now = Date.now();
    this.graceMinutes = normalizeGrace(graceMinutes);
    this.list = Array.isArray(list) ? list : [];
    const seen = new Set<string>();
    for (const r of this.list) {
      seen.add(r.id);
      const schedule = `${r.enabled}|${r.at}|${r.repeat?.every ?? ''}|${r.repeat?.unit ?? ''}`;
      const before = this.schedules.get(r.id);
      if (before === schedule) continue;
      // First seen (the app started): one just missed still shows. Edited: nothing before now fires, and a bubble
      // it shows closes unmarked.
      this.schedules.set(r.id, schedule);
      this.handled.set(r.id, before === undefined ? catchUpFrom(r.doneAt, now, this.graceMinutes) : now);
      this.switchedOff.delete(r.id);
      if (this.showing?.id === r.id) this.close();
    }
    for (const id of [...this.schedules.keys()]) {
      if (seen.has(id)) continue;
      this.schedules.delete(id);
      this.handled.delete(id);
      this.switchedOff.delete(id);
      if (this.showing?.id === id) this.close();
    }
    this.tick();
  }

  setPrivacyMode(on: boolean): void {
    if (this.privacy === on) return;
    this.privacy = on;
    this.render();
  }

  /** The computer sleeps: the clock stops (macOS runs apps now and then while asleep) and the bubble goes, unmarked. */
  setAsleep(on: boolean): void {
    if (this.asleep === on) return;
    this.asleep = on;
    if (on) {
      this.close();
    } else {
      const now = Date.now();
      for (const r of this.list) this.handled.set(r.id, catchUpFrom(this.handled.get(r.id) ?? now, now, this.graceMinutes));
    }
    this.tick();
  }

  /** K100: the cat thinks `text` for `ms`, unless a reminder shows. A click makes the cat happy, as on a reminder. */
  note(text: string, ms: number): void {
    if (this.showing) return;
    this.showing = { id: '', fireAt: Date.now(), phase: 'note', text };
    if (this.hideTimer !== null) window.clearTimeout(this.hideTimer);
    this.hideTimer = window.setTimeout(() => this.finish(false), ms);
    this.render();
  }

  isVisible(): boolean {
    return this.showing !== null && !this.privacy;
  }

  /** The bubble is on screen, popping away included: the agent stack keeps clear of it until it is gone. */
  occupiesSpace(): boolean {
    return this.shown !== null || this.exitTimer !== null;
  }

  /** Windows' tap fallback for an unfocused window: a tap inside the bubble counts as a click on it. */
  hitTest(clientX: number, clientY: number): boolean {
    const el = this.opts.el;
    if (!el || !this.isVisible()) return false;
    const b = el.getBoundingClientRect();
    if (clientX < b.left || clientX > b.right || clientY < b.top || clientY > b.bottom) return false;
    this.click();
    return true;
  }

  /** The head moved (window CSS pixels): the tail or the trail turns to it, the bubble stays put. */
  pointAt(x: number, y: number): void {
    this.head = [x, y];
    this.aim();
  }

  /** Sets --rb-slope (px across per px down, from the bubble's bottom to the head) and the tail's matching skew. */
  private aim(): void {
    const el = this.opts.el;
    const doodle = el?.querySelector<HTMLElement>('.reminder-doodle');
    if (!el || !doodle) return;
    let slope = 0;
    // Peeking from an edge the bubble hugs the edge and the head is turned: the tail points straight down.
    if (this.head && (el.dataset.peek ?? 'none') === 'none') {
      // offset* leave out the pops' transforms; with `left: 50%` and `translate: -50%`, offsetLeft is the middle.
      const dx = this.head[0] - el.offsetLeft;
      const dy = this.head[1] - (el.offsetTop + doodle.offsetTop + doodle.offsetHeight);
      slope = Math.max(-1, Math.min(1, dx / Math.max(dy, 24)));
    }
    el.style.setProperty('--rb-slope', slope.toFixed(3));
    el.style.setProperty('--rb-skew', `${((Math.atan(slope) * 180) / Math.PI).toFixed(1)}deg`);
  }

  /** Tells Rust where the bubble is, in window CSS pixels, so the click-through window takes clicks there. */
  syncRect(): void {
    this.aim();
    if (!this.opts.isTauri) return;
    const el = this.opts.el;
    let rect: number[] | null = null;
    if (el && this.isVisible()) {
      const b = el.getBoundingClientRect();
      if (b.width > 0 && b.height > 0) {
        rect = [Math.floor(b.left), Math.floor(b.top), Math.ceil(b.width), Math.ceil(b.height)];
      }
    }
    const key = rect ? rect.join(',') : '';
    if (key === this.lastRect) return;
    this.lastRect = key;
    void invoke('set_reminder_bubble_rect', { rect }).catch(() => {});
  }

  private tick(): void {
    if (this.timer !== null) {
      window.clearTimeout(this.timer);
      this.timer = null;
    }
    if (this.asleep) return;
    const now = Date.now();
    let wait = MAX_WAIT_MS;
    const cur = this.showing;
    if (cur) {
      // The name phase ends on hideTimer; the others wait for this bubble to close.
      if (cur.phase === 'dots') {
        if (now >= cur.fireAt) this.toName(cur);
        else wait = cur.fireAt - now;
      }
    } else {
      let due: Showing | null = null;
      let soon: Showing | null = null;
      for (const r of this.list) {
        if (!r.enabled) continue;
        const done = this.handled.get(r.id) ?? now;
        if (!r.repeat && r.at <= done) {
          // A one-time reminder that has fired, or is too late to show (the app was closed, the computer slept).
          this.switchOff(r.id);
          continue;
        }
        // Behind (another bubble was up, or see catchUpFrom) only the latest time shows.
        const last = lastAtOrBefore(r, now);
        if (last !== null && last > done) {
          if (!due || last < due.fireAt) due = { id: r.id, fireAt: last, phase: 'name' };
          continue;
        }
        const next = firstAfter(r, Math.max(now, done));
        if (next === null) continue;
        const lead = next - PRE_ALERT_MS - now;
        if (lead > 0) wait = Math.min(wait, lead);
        else if (!soon || next < soon.fireAt) soon = { id: r.id, fireAt: next, phase: 'dots' };
      }
      const pick = due ?? soon;
      if (pick) {
        this.showing = pick;
        if (pick.phase === 'name') this.startHideTimer();
        else wait = Math.min(wait, pick.fireAt - now);
        this.render();
        if (pick.phase === 'name') this.opts.onDue();
      }
    }
    if (this.showing || this.list.some((r) => r.enabled)) {
      this.timer = window.setTimeout(() => this.tick(), Math.max(250, wait));
    }
  }

  private toName(cur: Showing): void {
    cur.phase = 'name';
    this.startHideTimer();
    this.render();
    this.opts.onDue();
  }

  private startHideTimer(): void {
    if (this.hideTimer !== null) window.clearTimeout(this.hideTimer);
    this.hideTimer = window.setTimeout(() => this.finish(false), SHOW_MS);
  }

  private click(): void {
    if (!this.isVisible()) return;
    this.opts.onClick();
    this.finish(true);
  }

  /** Clicked (dots or name) or left alone for SHOW_MS: this time is done; save missed and switch a one-time one off. */
  private finish(clicked: boolean): void {
    const cur = this.showing;
    if (!cur) return;
    if (cur.phase === 'note') {
      this.close(clicked ? 'click' : 'timeout');
      this.tick();
      return;
    }
    this.handled.set(cur.id, cur.fireAt);
    const r = this.list.find((x) => x.id === cur.id);
    if (r) {
      const oneTime = r.repeat === null;
      if (oneTime) this.switchedOff.add(r.id);
      this.mark(r.id, oneTime ? false : null, !clicked, cur.fireAt);
    }
    this.close(clicked ? 'click' : 'timeout');
    this.tick();
  }

  /** Without `exit` (an edit, a delete) the bubble goes at once; with one it pops away first. */
  private close(exit?: Exit): void {
    if (this.hideTimer !== null) {
      window.clearTimeout(this.hideTimer);
      this.hideTimer = null;
    }
    if (!this.showing) return;
    this.showing = null;
    this.render(exit);
  }

  private switchOff(id: string): void {
    if (this.switchedOff.has(id)) return;
    this.switchedOff.add(id);
    this.mark(id, false, null, null);
  }

  private mark(id: string, enabled: boolean | null, missed: boolean | null, doneAt: number | null): void {
    if (!this.opts.isTauri) return;
    void invoke('mark_reminder', { id, enabled, missed, doneAt }).catch(() => {});
  }

  private render(exit?: Exit): void {
    const el = this.opts.el;
    if (!el) return;
    const cur = this.isVisible() ? this.showing : null;
    if (cur) {
      this.clearExit();
      if (this.shown !== cur.phase) {
        if (this.shown === 'dots' && cur.phase === 'name') {
          // The cloud shrinks away, then the speech bubble pops in.
          this.play('pop-swap');
          this.swapTimer = window.setTimeout(() => {
            this.swapTimer = null;
            if (this.showing !== cur || !this.isVisible()) return;
            this.build(cur);
            this.play('pop-in');
            this.opts.onLayoutChange();
          }, SWAP_MS);
        } else {
          this.clearSwap();
          this.build(cur);
          this.play('pop-in');
        }
        this.shown = cur.phase;
      }
      el.classList.remove('hidden');
    } else if (this.shown !== null) {
      this.clearSwap();
      this.shown = null;
      if (exit && !this.privacy) {
        // Clicks pass through at once (isVisible is false); the space stays taken until the pop ends.
        this.play(exit === 'click' ? 'pop-click' : 'pop-timeout');
        if (exit === 'click') this.playBurst();
        this.exitTimer = window.setTimeout(() => {
          this.exitTimer = null;
          this.hide();
          this.opts.onLayoutChange();
        }, EXIT_MS);
      } else {
        this.hide();
      }
    } else if (this.privacy) {
      // Privacy cuts a popping-away bubble short too.
      this.clearExit();
    }
    this.opts.onLayoutChange();
    this.syncRect();
  }

  private build(cur: Showing): void {
    const el = this.opts.el;
    if (!el) return;
    const r = this.list.find((x) => x.id === cur.id);
    const label = cur.text ?? (r ? reminderLabel(r, t) : '');
    el.dataset.phase = cur.phase;
    el.setAttribute('aria-label', label);
    const doodle = document.createElement('div');
    doodle.className = 'reminder-doodle';
    if (cur.phase === 'dots') {
      doodle.innerHTML = CLOUD_SVG + '<span class="reminder-dots" aria-hidden="true"><i></i><i></i><i></i></span>';
    } else {
      doodle.innerHTML = cur.phase === 'note' ? NOTE_SVG : SPEECH_SVG;
      const text = document.createElement('span');
      text.className = 'reminder-text';
      text.textContent = label;
      doodle.append(text);
    }
    el.replaceChildren(doodle);
  }

  /** Restarts one of the pop animations (pet.css) on the bubble. */
  private play(cls: string | null): void {
    const el = this.opts.el;
    if (!el) return;
    el.classList.remove('pop-in', 'pop-swap', 'pop-click', 'pop-timeout');
    if (!cls) return;
    void el.offsetWidth;
    el.classList.add(cls);
  }

  /** Lines burst out of the clicked doodle's centre. */
  private playBurst(): void {
    const burst = this.burst;
    const doodle = this.opts.el?.querySelector('.reminder-doodle');
    if (!burst || !doodle) return;
    const b = doodle.getBoundingClientRect();
    burst.style.left = `${Math.round(b.left + b.width / 2 - 84)}px`;
    burst.style.top = `${Math.round(b.top + b.height / 2 - 55)}px`;
    burst.classList.remove('go');
    void burst.getBoundingClientRect();
    burst.classList.add('go');
  }

  private hide(): void {
    const el = this.opts.el;
    if (!el) return;
    this.play(null);
    el.classList.add('hidden');
    el.replaceChildren();
    delete el.dataset.phase;
  }

  private clearSwap(): void {
    if (this.swapTimer === null) return;
    window.clearTimeout(this.swapTimer);
    this.swapTimer = null;
  }

  private clearExit(): void {
    if (this.exitTimer === null) return;
    window.clearTimeout(this.exitTimer);
    this.exitTimer = null;
    this.hide();
  }
}
