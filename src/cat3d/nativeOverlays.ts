// The DOM overlays over the native 3D cat (Zzz, cross vein, dizzy stars, hearts, key chips, peek paws), placed from
// Rust's `kuro-cat-anchors`. Same elements and classes as the removed JS model's, so pet.css styles them.
import { PEEK_HEAD, PEEK_PAW_SVG, PEEK_PAW_Y } from './cat3dMap.ts';

/** `kuro-cat-anchors`: positions are fractions of the stage, y down; sent only when something changed. */
export type NativeAnchors = {
  fontPx: number;
  zzz: [number, number] | null;
  vein: [number, number, number] | null;
  stars: [number, number, number] | null;
  /** Hearts to spawn: x, y, side (-1 or 1). */
  hearts: [number, number, number][];
  clearHearts: boolean;
  chips: { id: number | string; label: string; x: number; y: number; appear: number; fade: number; bg?: string; fg?: string }[];
  peek: { edge: 'left' | 'right'; dx: number; dy: number; rot: number; paw: string; line: string } | null;
  /** K58: the head, only while a reminder bubble shows. */
  head: [number, number] | null;
  /** K61: how far the worn hat rises above the ears, a fraction of the stage height (0 without one). */
  hatLift: number;
};

// The removed JS model's overlay drawings.
const VEIN_SVG = '<svg viewBox="-8.5 -8.5 17 17"><g transform="rotate(-8)" fill="none" stroke-linecap="round"><path stroke="#fbfaf3" stroke-width="5.2" d="M-.86-5.19A5.2 5.2 0 0 1-5.19-.86M5.19-.86A5.2 5.2 0 0 1 .86-5.19M.86 5.19A5.2 5.2 0 0 1 5.19.86M-5.19.86A5.2 5.2 0 0 1-.86 5.19"/><path stroke="#e2483d" stroke-width="2.6" d="M-.86-5.19A5.2 5.2 0 0 1-5.19-.86M5.19-.86A5.2 5.2 0 0 1 .86-5.19M.86 5.19A5.2 5.2 0 0 1 5.19.86M-5.19.86A5.2 5.2 0 0 1-.86 5.19"/></g></svg>';
const STAR_SVG = '<svg viewBox="-11.5 -11.5 23 23"><polygon fill="#ffe14d" stroke="#251d14" stroke-width="1.6" stroke-linejoin="round" points="0,-10 2.59,-3.56 9.51,-3.09 4.19,1.36 5.88,8.09 0,4.4 -5.88,8.09 -4.19,1.36 -9.51,-3.09 -2.59,-3.56"/></svg>';
const HEART_SVG = '<svg viewBox="-11 -9 22 19.5"><path fill="#ffcb52" stroke="#241f1c" stroke-width="1.9" stroke-linejoin="round" d="M0 9C-14.5-1-11-13.5 0-4.5C11-13.5 14.5-1 0 9Z"/></svg>';

function overlay(className: string, html: string): HTMLDivElement {
  const el = document.createElement('div');
  el.className = className;
  el.innerHTML = html;
  el.style.display = 'none';
  return el;
}

export class NativeOverlays {
  private readonly zzz = overlay('cat3d-zzz', '<span>Z</span><span>Z</span><span>Z</span>');
  private readonly vein = overlay('cat3d-vein', VEIN_SVG);
  private readonly stars = overlay('cat3d-stars', `<i>${STAR_SVG}</i>`.repeat(3));
  private readonly hearts = new Set<HTMLElement>();
  private readonly chips = new Map<string, HTMLElement>();
  private peekPaws: HTMLElement[] = [];

  /** `host` is #pet-3d: the overlays live in it, so the peek turn moves them too; the paws go in its parent. */
  constructor(private readonly host: HTMLElement) {
    host.append(this.zzz, this.vein, this.stars);
  }

  apply(a: NativeAnchors): void {
    const w = this.host.clientWidth;
    const h = this.host.clientHeight;
    const font = `${a.fontPx}px`;
    const place = (el: HTMLElement, at: readonly number[] | null) => {
      el.style.display = at ? 'block' : 'none';
      if (!at) return;
      el.style.left = `${at[0] * w}px`;
      el.style.top = `${at[1] * h}px`;
      el.style.fontSize = font;
      if (at.length > 2) el.style.opacity = String(Math.min(1, at[2]));
    };
    place(this.zzz, a.zzz);
    place(this.vein, a.vein);
    place(this.stars, a.stars);

    if (a.clearHearts) this.clearHearts();
    for (const [x, y, side] of a.hearts ?? []) {
      const el = document.createElement('div');
      el.className = 'cat3d-heart';
      el.innerHTML = HEART_SVG;
      el.style.cssText = `left:${x * w}px;top:${y * h}px;font-size:${font};--side:${side}`;
      el.onanimationend = () => {
        el.remove();
        this.hearts.delete(el);
      };
      this.hearts.add(el);
      this.host.appendChild(el);
    }

    const seen = new Set<string>();
    for (const c of a.chips ?? []) {
      const id = String(c.id);
      seen.add(id);
      let el = this.chips.get(id);
      if (!el) {
        el = document.createElement('div');
        el.className = 'cat3d-chip';
        el.textContent = c.label;
        if (c.bg) el.style.background = c.bg;
        if (c.fg) el.style.color = c.fg;
        this.chips.set(id, el);
        this.host.appendChild(el);
      }
      el.style.left = `${c.x * w}px`;
      el.style.top = `${c.y * h - c.fade * 8}px`;
      el.style.opacity = String(c.appear * (1 - c.fade));
    }
    for (const [id, el] of this.chips) {
      if (seen.has(id)) continue;
      el.remove();
      this.chips.delete(id);
    }

    this.placePeek(a.peek);
  }

  dispose(): void {
    this.host.style.transform = '';
    this.clearHearts();
    for (const el of [this.zzz, this.vein, this.stars, ...this.chips.values(), ...this.peekPaws]) el.remove();
    this.chips.clear();
    this.peekPaws = [];
  }

  private clearHearts(): void {
    for (const el of this.hearts) el.remove();
    this.hearts.clear();
  }

  /** Turns the stage (pet.css eases it) and shows the gripping paws on the edge. */
  private placePeek(pose: NativeAnchors['peek']): void {
    const style = this.host.style;
    style.transformOrigin = `${PEEK_HEAD.x * 100}% ${PEEK_HEAD.y * 100}%`;
    style.transform = pose ? `translate(${pose.dx * 100}%, ${pose.dy * 100}%) rotate(${pose.rot}rad)` : '';
    const parent = this.host.parentElement;
    if (!parent) return;
    const fresh = pose !== null && this.peekPaws.length === 0;
    if (fresh) {
      this.peekPaws = PEEK_PAW_Y.map((y) => {
        const paw = document.createElement('div');
        paw.className = 'cat3d-peek-paw';
        paw.innerHTML = PEEK_PAW_SVG;
        paw.style.top = `${y * 100}%`;
        parent.appendChild(paw);
        return paw;
      });
    }
    if (pose) {
      for (const el of this.peekPaws) {
        el.dataset.edge = pose.edge;
        el.style.setProperty('--paw', pose.paw);
        el.style.setProperty('--paw-line', pose.line);
      }
    }
    // A layout pass first, so new paws slide in from their hidden spot.
    if (fresh) void parent.offsetWidth;
    for (const el of this.peekPaws) el.classList.toggle('shown', pose !== null);
  }
}
