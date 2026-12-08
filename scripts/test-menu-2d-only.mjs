import assert from 'node:assert/strict';
import test from 'node:test';
import { THREE_D_ONLY_SELECTOR, TWO_D_ONLY_SELECTOR, syncTwoDOnly } from '../src/menu/menu2dOnly.ts';

function el(tagName, { disabled = false, children = [] } = {}) {
  const classes = new Set();
  return {
    tagName,
    disabled,
    dataset: {},
    children,
    classList: {
      toggle(name, force) { if (force) classes.add(name); else classes.delete(name); },
      contains: (name) => classes.has(name),
    },
    querySelectorAll() { return this.children; },
  };
}

const root = (matches, matches3d = []) => ({
  querySelectorAll(sel) {
    if (sel === THREE_D_ONLY_SELECTOR) return matches3d;
    assert.equal(sel, TWO_D_ONLY_SELECTOR);
    return matches;
  },
});

test('greys and disables matched controls in 3D and restores them in 2D', () => {
  const btn = el('BUTTON');
  const row = el('DIV');
  const r = root([btn, row]);
  syncTwoDOnly(r, true);
  assert.equal(btn.classList.contains('only-2d-off'), true);
  assert.equal(row.classList.contains('only-2d-off'), true);
  assert.equal(btn.disabled, true);
  syncTwoDOnly(r, false);
  assert.equal(btn.classList.contains('only-2d-off'), false);
  assert.equal(row.classList.contains('only-2d-off'), false);
  assert.equal(btn.disabled, false);
  assert.equal(btn.dataset.off3d, undefined);
});

test('only re-enables what it disabled', () => {
  const already = el('BUTTON', { disabled: true });
  const other = el('BUTTON');
  const r = root([already, other]);
  syncTwoDOnly(r, true);
  assert.equal(already.dataset.off3d, undefined);
  assert.equal(other.dataset.off3d, '1');
  syncTwoDOnly(r, true); // repeated sync keeps the marks
  assert.equal(other.dataset.off3d, '1');
  syncTwoDOnly(r, false);
  assert.equal(already.disabled, true);
  assert.equal(other.disabled, false);
});

test('disables the buttons and inputs inside a matched row', () => {
  const kids = [el('BUTTON'), el('INPUT'), el('SELECT', { disabled: true })];
  const row = el('DIV', { children: kids });
  const r = root([row]);
  syncTwoDOnly(r, true);
  assert.deepEqual(kids.map((k) => k.disabled), [true, true, true]);
  assert.equal(row.disabled, false);
  syncTwoDOnly(r, false);
  assert.deepEqual(kids.map((k) => k.disabled), [false, false, true]);
});

test('the tail rule applies to the 3D cat, so its controls are not 2D-only', () => {
  assert.equal(TWO_D_ONLY_SELECTOR.includes('tailmode'), false);
  assert.equal(TWO_D_ONLY_SELECTOR.includes('tail-picker'), false);
});

test('K32: the collar and name tag rows work in 3D', () => {
  for (const id of ['#collar-row', '#nametag-row', '#nametag-mat-row']) assert.ok(!TWO_D_ONLY_SELECTOR.includes(id), id);
});

test('K15: the mouse hand row is greyed out in 2D and usable in 3D', () => {
  const btn = el('BUTTON');
  const row = el('DIV', { children: [btn] });
  const r = root([], [row]);
  syncTwoDOnly(r, false);
  assert.equal(row.classList.contains('only-2d-off'), true);
  assert.equal(btn.disabled, true);
  syncTwoDOnly(r, true);
  assert.equal(row.classList.contains('only-2d-off'), false);
  assert.equal(btn.disabled, false);
});

test('the head-pet sound switch also mutes the 3D sounds, so it is not 2D-only', () => {
  assert.equal(TWO_D_ONLY_SELECTOR.includes('toggle-sound'), false);
  assert.equal(TWO_D_ONLY_SELECTOR.includes('toggle-idle-purr'), true);
});
