// K127: the reminder bubble's look: ovals drawn with one brush stroke, and letters that lean each their own way.

/** -1..1, always the same for the same `n`. */
function noise(n: number): number {
  const s = Math.sin(n * 91.7 + 2.3) * 24634.63;
  return (s - Math.floor(s)) * 2 - 1;
}

type Point = [number, number];
const STEPS = 72;
/** The stroke starts at the top left and runs clockwise. */
const START = -2.15;

function closedPath(points: Point[]): string {
  return `M${points.map(([x, y]) => `${x.toFixed(1)} ${y.toFixed(1)}`).join('L')}Z`;
}

/**
 * An oval in pixels: its fill, and a stroke heavy at the top right, whose end runs `past` radians over its start
 * and `gap` pixels outside it. Another `seed` is another take of the same oval.
 */
function oval(cx: number, cy: number, rx: number, ry: number, pen: number, seed: number, past: number, gap: number): string {
  const at = (a: number, k = 1): Point => {
    const r = (1 + 0.018 * Math.sin(2 * a + seed) + 0.012 * Math.sin(3 * a + seed * 2)) * k;
    // Fuller than an ellipse, so the corners leave the text room.
    const full = (v: number) => Math.sign(v) * Math.abs(v) ** 0.84;
    return [cx + full(Math.cos(a)) * rx * r, cy + full(Math.sin(a)) * ry * r];
  };
  const fill = Array.from({ length: STEPS }, (_, i) => at(START + (i / STEPS) * 2 * Math.PI));
  const outer: Point[] = [];
  const inner: Point[] = [];
  for (let i = 0; i <= STEPS; i++) {
    const u = i / STEPS;
    const a = START + u * (2 * Math.PI + past);
    const k = 1 + (gap / ry) * (Math.max(0, (u - 0.8) / 0.2) - 0.6 * Math.max(0, 1 - u / 0.12));
    const [x, y] = at(a, k);
    const [nextX, nextY] = at(a + 0.01, k);
    const len = Math.hypot(nextX - x, nextY - y) || 1;
    const taper = Math.min(1, 0.35 + Math.min(u, 1 - u) * 8);
    const half = (pen / 2) * taper * (1 + 0.38 * Math.sin(-a - 0.75 + 0.2 * Math.sin(seed)) + 0.12 * Math.sin(5 * a + seed));
    const nx = (-(nextY - y) / len) * half;
    const ny = ((nextX - x) / len) * half;
    outer.push([x + nx, y + ny]);
    inner.push([x - nx, y - ny]);
  }
  return `<path class="rb-fill" d="${closedPath(fill)}"/><path class="rb-line" d="${closedPath(outer.concat(inner.reverse()))}"/>`;
}

/** The boil (pet.css reminderBoil): three takes of the drawing that take turns, eight a second. */
function boil(draw: (take: number) => string): string {
  return [1, 2, 3].map((take) => `<g class="rb-f">${draw(take)}</g>`).join('');
}

/** The bubble's body for a box of `w` x `h` pixels. */
export function bodyTakes(w: number, h: number): string {
  return boil((take) => oval(w / 2, h / 2, w / 2 - 3, h / 2 - 3, 5.6, take * 0.45, 0.5, 4.5));
}

/** Two small bubbles down to the head, from the middle of the body's bottom edge. */
export const TRAIL_TAKES = boil(
  (take) =>
    `<g class="rb-blob near">${oval(3, 9, 10, 7, 3.2, take + 4, 0.2, 1)}</g>` +
    `<g class="rb-blob far">${oval(5, 24.5, 6, 5, 2.8, take + 8, 0.2, 1)}</g>`,
);

/**
 * `text` in pieces: letters and digits that may lean one by one (with their accents), and the rest as it is, since
 * joined scripts and emoji fall apart when split.
 */
export function letterPieces(text: string): { text: string; leans: boolean }[] {
  return (text.match(/[\p{Script=Latin}\p{Script=Cyrillic}\p{Script=Greek}\p{N}]\p{M}*|[^\p{Script=Latin}\p{Script=Cyrillic}\p{Script=Greek}\p{N}]+/gu) ?? []).map(
    (piece) => ({ text: piece, leans: /^[\p{Script=Latin}\p{Script=Cyrillic}\p{Script=Greek}\p{N}]/u.test(piece) }),
  );
}

/** A longer word may break anywhere, so it cannot run out of the bubble. */
const KEEP_WHOLE = 14;

export function handLettered(text: string): HTMLSpanElement {
  const out = document.createElement('span');
  out.className = 'reminder-text';
  let n = 0;
  for (const word of text.split(/(\s+)/)) {
    if (!word.trim()) {
      out.append(word);
      continue;
    }
    const wordEl = document.createElement('span');
    if (word.length <= KEEP_WHOLE) wordEl.className = 'rb-word';
    for (const piece of letterPieces(word)) {
      if (!piece.leans) {
        wordEl.append(piece.text);
        continue;
      }
      n++;
      const letter = document.createElement('b');
      letter.textContent = piece.text;
      letter.style.transform = `translateY(${(noise(n + 50) * 1.1).toFixed(1)}px) rotate(${(noise(n) * 7).toFixed(1)}deg)`;
      wordEl.append(letter);
    }
    out.append(wordEl);
  }
  return out;
}
