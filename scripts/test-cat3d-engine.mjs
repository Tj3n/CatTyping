import assert from 'node:assert/strict';
import test from 'node:test';
import { Cat3dEngine } from '../src/cat3d/cat3dEngine.ts';
import { DEFAULT_CAT_NAME_TAG } from '../src/cat/catNameTag.ts';

const ACTIONS = [
  'setInput', 'tap', 'setOptions', 'lookAt', 'pointerMoved', 'mouseMoved', 'wheel', 'releasePet', 'setSecure',
  'pause', 'clear', 'stare', 'fastForwardToSleep', 'destroy', 'pet', 'wake', 'playAct', 'mouseChip', 'setPadSource',
  'setMood', 'idleScene',
];

/** Fake model handle: records [method, ...args]; overHead / overPet answer from `head` / `pet`. */
function makeHandle() {
  const h = { calls: [], queries: [], head: false, pet: false, body: false, collar: false, key: null, coats: [] };
  for (const m of ACTIONS) h[m] = (...a) => { h.calls.push([m, ...a]); };
  h.overHead = (x, y) => { h.queries.push(['overHead', x, y]); return h.head; };
  h.overPet = (x, y) => { h.queries.push(['overPet', x, y]); return h.pet; };
  h.overBody = (x, y) => { h.queries.push(['overBody', x, y]); return h.body; };
  h.keyAt = (x, y) => { h.queries.push(['keyAt', x, y]); return h.key; };
  h.overCollar = (x, y) => { h.queries.push(['overCollar', x, y]); return h.collar; };
  h.state = () => 'idle';
  return h;
}

function setup(t, over = {}) {
  t.mock.timers.reset(); // a test may set up several cats; each gets a fresh mock clock
  t.mock.timers.enable({ apis: ['setTimeout'] });
  let now = 0;
  const h = makeHandle();
  const sounds = [];
  const env = {
    now: () => now,
    hour: () => 12,
    stageRect: () => ({ left: 0, top: 0, width: 420, height: 440 }),
    screenWidth: () => 1920,
    screenHeight: () => 1080,
    random: () => 0,
    reducedMotion: () => false,
    sound: (name) => sounds.push(name),
    ...over,
  };
  const host = { style: {} };
  const cat = new Cat3dEngine(h, host, env);
  return { h, host, cat, sounds, tick: (ms) => t.mock.timers.tick(ms), setNow: (v) => { now = v; }, clear: () => { h.calls.length = 0; h.queries.length = 0; } };
}

const scenes = (h) => h.calls.filter(([m]) => m === 'idleScene');
const seq = (...v) => { let i = 0; return () => v[i++ % v.length]; };
/** A small idle act of the rhythm: any playAct but the yawn. */
const isSmall = ([m, act]) => m === 'playAct' && act !== 'yawn';
/** What a timer-only test compares: the scene calls, small acts and the construction-time sleepMs update are not its business. */
const timed = (h) => h.calls.filter((c) => c[0] !== 'idleScene' && c[0] !== 'setOptions' && !isSmall(c));

const SETTINGS = {
  breedId: 'ragdoll', skin: null, keyLabels: true, whiteKeyboard: false, gaze: 'screen', fpsCap: 0, coat3d: '', tailKeyMode: 'smart',
  colors3d: {},
};
const VK_A = 0x41, VK_D = 0x44, VK_Q = 0x51, VK_J = 0x4a, VK_S = 0x53, VK_SPACE = 0x20;

/** The tail set of the last setInput. */
const lastTail = (h) => h.calls.filter((c) => c[0] === 'setInput').at(-1)[3];

test('key down/up drives setInput; repeats are ignored', (t) => {
  const { h, cat } = setup(t);
  cat.onKeyDown(0x41);
  assert.deepEqual(h.calls, [['setInput', new Set(['KeyA']), new Set(), new Set()]]);
  cat.onKeyDown(0x41, true);
  assert.equal(h.calls.length, 1);
  cat.onKeyDown(0x41);
  assert.equal(h.calls.length, 1);
  cat.onKeyUp(0x41);
  assert.deepEqual(h.calls[1], ['setInput', new Set(), new Set(), new Set()]);
  cat.onKeyUp(0x41);
  assert.equal(h.calls.length, 2);
  cat.dispose();
});

test('each setInput gets its own snapshot of the held keys', (t) => {
  const { h, cat } = setup(t);
  cat.onKeyDown(0x41); cat.onKeyDown(0x42);
  assert.deepEqual(h.calls[0], ['setInput', new Set(['KeyA']), new Set(), new Set()]);
  assert.deepEqual(h.calls[1], ['setInput', new Set(['KeyA', 'KeyB']), new Set(), new Set()]);
  cat.dispose();
});

test('unknown vk still animates', (t) => {
  const { h, cat } = setup(t);
  cat.onKeyDown(0x7c);
  assert.deepEqual(h.calls, [['setInput', new Set(['Vk7c']), new Set(), new Set()]]);
  cat.dispose();
});

test('mouse buttons', (t) => {
  const { h, cat, clear } = setup(t);
  cat.applySettings({ ...SETTINGS, keyLabels: false }); // chips are tested apart
  clear();
  cat.onMouseDown('left');
  assert.deepEqual(h.calls, [['setInput', new Set(), new Set(['left']), new Set()]]);
  cat.onMouseDown('back');
  assert.equal(h.calls.length, 1);
  cat.onMouseDown('left');
  assert.equal(h.calls.length, 1);
  cat.onMouseDown('right');
  assert.deepEqual(h.calls[1], ['setInput', new Set(), new Set(['left', 'right']), new Set()]);
  cat.onMouseUp('left');
  assert.deepEqual(h.calls[2], ['setInput', new Set(), new Set(['right']), new Set()]);
  cat.onMouseUp('left');
  assert.equal(h.calls.length, 3);
  cat.dispose();
});

test('wheel, mouse move and privacy typing', (t) => {
  const { h, cat } = setup(t);
  cat.onMouseWheel(-3);
  cat.onMouseWheel();
  assert.deepEqual(h.calls, [['wheel', -3, 0, false], ['wheel', 0, 0, false]]);
  h.calls.length = 0;
  cat.onGlobalMouseMove(0.5, 0.25);
  assert.deepEqual(h.calls, [['pointerMoved', 960, 270], ['mouseMoved']]);
  h.calls.length = 0;
  cat.onGlobalMouseMove(0.5, 0.25, 33, 44);
  assert.deepEqual(h.calls, [['pointerMoved', 33, 44], ['mouseMoved']]);
  h.calls.length = 0;
  cat.onPrivacyTyping();
  assert.deepEqual(h.calls, [['wake']]);
  cat.dispose();
});

test('glass passes through, off while paused or peeking', (t) => {
  const wheels = (h) => h.calls.filter(([m]) => m === 'wheel');
  const { h, cat } = setup(t);
  cat.onMouseWheel(-3, -1, true);
  assert.deepEqual(wheels(h), [['wheel', -3, -1, true]]);
  h.calls.length = 0;
  cat.setPaused(true);
  cat.onMouseWheel(-3, -1);
  assert.deepEqual(wheels(h), [['wheel', -3, 0, false]]);
  cat.dispose();
  const peek = setup(t);
  peek.cat.setPeekEdge('left');
  peek.clear();
  peek.cat.onMouseWheel(-3, -1);
  assert.deepEqual(wheels(peek.h), [['wheel', -3, 0, false]]);
  peek.cat.dispose();
});

test('mouse moves over the cat wake it but leave the 3D mouse alone', (t) => {
  const { h, cat, clear } = setup(t);
  cat.onWindowCursor(0.5, 0.3, true);
  clear();
  cat.onGlobalMouseMove(0.5, 0.5, 100, 100);
  assert.deepEqual(h.calls, [['wake']]);
  cat.onWindowCursor(0.9, 0.9, false);
  clear();
  cat.onGlobalMouseMove(0.5, 0.5, 100, 100);
  assert.deepEqual(h.calls, [['pointerMoved', 100, 100], ['mouseMoved']]);
  cat.dispose();
});

test('cursor fractions are of the pet box, whatever the window and stage offset', (t) => {
  const { h, cat, clear } = setup(t, { stageRect: () => ({ left: 10, top: 60, width: 420, height: 440 }) });
  clear();
  cat.onWindowCursor(0.5, 0.5, false);
  assert.deepEqual(h.calls, [['lookAt', 0, 0]]);
  clear();
  cat.onWindowCursor(1, 0, false);
  assert.deepEqual(h.calls, [['lookAt', 1, -1]]);
  cat.dispose();
});

test('privacy clears held keys', (t) => {
  const { h, cat } = setup(t);
  cat.onKeyDown(0x41);
  cat.setPrivacyMode(true);
  assert.deepEqual(h.calls[1], ['setSecure', true]);
  cat.onKeyDown(0x42);
  assert.deepEqual(h.calls[2], ['setInput', new Set(['KeyB']), new Set(), new Set()]);
  cat.setPrivacyMode(false);
  assert.deepEqual(h.calls[3], ['setSecure', false]);
  cat.dispose();
});

test('privacy sync with the same value keeps held keys', (t) => {
  const { h, cat } = setup(t);
  cat.onKeyDown(0x41);
  h.calls.length = 0;
  cat.setPrivacyMode(false);
  assert.deepEqual(h.calls, []);
  cat.onKeyUp(0x41);
  assert.deepEqual(h.calls, [['setInput', new Set(), new Set(), new Set()]]);
  h.calls.length = 0;
  cat.setPrivacyMode(true);
  cat.setPrivacyMode(true);
  assert.deepEqual(h.calls, [['setSecure', true]]);
  cat.dispose();
});

test('privacy also clears held mouse buttons', (t) => {
  const { h, cat, clear } = setup(t);
  cat.applySettings({ ...SETTINGS, keyLabels: false });
  clear();
  cat.onMouseDown('left');
  cat.setPrivacyMode(true);
  cat.onMouseDown('right');
  assert.deepEqual(h.calls[2], ['setInput', new Set(), new Set(['right']), new Set()]);
  cat.dispose();
});

test("third key on the tail's half goes to the tail", (t) => {
  const { h, cat } = setup(t);
  cat.onKeyDown(VK_A); cat.onKeyDown(VK_D); cat.onKeyDown(VK_Q);
  assert.deepEqual(h.calls.at(-1), ['setInput', new Set(['KeyA', 'KeyD', 'KeyQ']), new Set(), new Set(['KeyQ'])]);
  cat.dispose();
});

test('a third key on the other half stays with the paws', (t) => {
  const { h, cat } = setup(t);
  cat.onKeyDown(VK_A); cat.onKeyDown(VK_D); cat.onKeyDown(VK_J);
  assert.deepEqual(lastTail(h), new Set());
  cat.dispose();
});

test('fast Space goes to the tail', (t) => {
  const { h, cat, setNow } = setup(t);
  for (let i = 0; i < 6; i++) {
    setNow(i * 150);
    cat.onKeyDown(VK_J); cat.onKeyUp(VK_J);
  }
  setNow(900);
  cat.onKeyDown(VK_SPACE);
  assert.deepEqual(lastTail(h), new Set(['Space']));
  cat.dispose();
});

test('slow Space stays with the paws', (t) => {
  const { h, cat, setNow } = setup(t);
  for (let i = 0; i < 6; i++) {
    setNow(i * 400);
    cat.onKeyDown(VK_J); cat.onKeyUp(VK_J);
  }
  cat.onKeyDown(VK_SPACE);
  assert.deepEqual(lastTail(h), new Set());
  cat.dispose();
});

test('mousing plus a busy right paw sends a right-half key to the tail', (t) => {
  const { h, cat, setNow } = setup(t);
  cat.onGlobalMouseMove(0.5, 0.5);
  cat.onKeyDown(VK_A); cat.onKeyUp(VK_A);
  setNow(100);
  cat.onKeyDown(VK_S);
  assert.deepEqual(lastTail(h), new Set(['KeyS']));
  cat.dispose();
});

test('mousing with a right paw that tapped 200 ms ago keeps the key on the paw', (t) => {
  const { h, cat, setNow } = setup(t);
  cat.onGlobalMouseMove(0.5, 0.5);
  cat.onKeyDown(VK_A); cat.onKeyUp(VK_A);
  setNow(200);
  cat.onKeyDown(VK_S);
  assert.deepEqual(lastTail(h), new Set());
  cat.dispose();
});

test('tail key released', (t) => {
  const { h, cat } = setup(t);
  cat.onKeyDown(VK_A); cat.onKeyDown(VK_D); cat.onKeyDown(VK_Q);
  cat.onKeyUp(VK_Q);
  assert.deepEqual(h.calls.at(-1), ['setInput', new Set(['KeyA', 'KeyD']), new Set(), new Set()]);
  cat.dispose();
});

test('privacy clears tail keys', (t) => {
  const { h, cat, clear } = setup(t);
  cat.applySettings({ ...SETTINGS, keyLabels: false });
  cat.onKeyDown(VK_A); cat.onKeyDown(VK_D); cat.onKeyDown(VK_Q);
  assert.deepEqual(lastTail(h), new Set(['KeyQ']));
  cat.setPrivacyMode(true);
  clear();
  cat.onMouseDown('left');
  assert.deepEqual(h.calls, [['setInput', new Set(), new Set(['left']), new Set()]]);
  cat.dispose();
});

test('mode off never uses the tail', (t) => {
  const { h, cat } = setup(t);
  cat.applySettings({ ...SETTINGS, tailKeyMode: 'off' });
  cat.onKeyDown(VK_A); cat.onKeyDown(VK_D); cat.onKeyDown(VK_Q);
  assert.deepEqual(h.calls.at(-1), ['setInput', new Set(['KeyA', 'KeyD', 'KeyQ']), new Set(), new Set()]);
  cat.dispose();
});

test('setPaused pauses; drag and resize are no-ops', (t) => {
  const { h, cat } = setup(t);
  cat.setPaused(true);
  assert.deepEqual(h.calls, [['pause', true]]);
  h.calls.length = 0;
  cat.setDragging(true, 3); cat.updateDragVelocity(1, 2); cat.resize();
  assert.deepEqual(h.calls, []);
  cat.dispose();
});

test('emotions map per the spec table', (t) => {
  const { h, cat, clear } = setup(t);
  const run = (fn) => { clear(); fn(); return h.calls.map((c) => c.join(',')); };

  assert.deepEqual(run(() => cat.triggerHappyDemo(2000)), ['wake', 'pet,2000']);
  assert.deepEqual(run(() => cat.triggerHappyDemo()), ['wake', 'pet,2800']);
  assert.deepEqual(run(() => cat.triggerChinScratchDemo()), ['wake', 'pet,2800', 'setMood,chin,2800']);
  assert.deepEqual(run(() => cat.triggerChinScratchDemo(2000)), ['wake', 'pet,2000', 'setMood,chin,2000']);
  assert.deepEqual(run(() => cat.triggerBoopDemo()), ['wake', 'setMood,boop,1650']);
  assert.deepEqual(run(() => cat.triggerDizzyDemo()), ['wake', 'setMood,dizzy,3800']);
  assert.deepEqual(run(() => cat.triggerSleepDemo()), ['fastForwardToSleep']);
  assert.deepEqual(run(() => cat.triggerWakeDemo()), ['wake']);
  assert.deepEqual(run(() => cat.triggerCuriousDemo()), ['wake', 'stare']);
  assert.deepEqual(run(() => cat.callCatByName()), ['wake', 'stare']);
  assert.deepEqual(run(() => cat.triggerTailPatDemo()), ['wake', 'playAct,tail']);

  assert.deepEqual(run(() => cat.applyRemotePet('head', 0.2)), ['pet,1500,-1']);
  assert.deepEqual(run(() => cat.applyRemotePet('chin', 0.8)), ['pet,1500,1']);
  assert.deepEqual(run(() => cat.applyRemoteTap('nose')), ['wake', 'playAct,ear']);
  assert.deepEqual(run(() => cat.applyRemoteTap('body')), ['wake', 'playAct,ear']);
  assert.deepEqual(run(() => cat.applyRemoteTap('head')), ['wake', 'pet,1200']);

  assert.deepEqual(run(() => cat.triggerCrossDemo()), ['wake', 'setMood,cross']);
  cat.dispose();
});

test('hover over the head pets, leaving releases', (t) => {
  const { h, cat, setNow } = setup(t);
  h.head = true;
  setNow(0);
  cat.onWindowCursor(0.5, 0.3, true);
  assert.equal(h.calls.filter((c) => c[0] === 'pet').length, 0);
  setNow(100);
  cat.onWindowCursor(0.52, 0.3, true); // 8.4 px right of the first sample, x on stage = 0.04 > 0
  assert.deepEqual(h.calls.filter((c) => c[0] === 'pet'), [['pet', 1200, -1]]);
  setNow(300);
  cat.onWindowCursor(0.9, 0.9, false);
  assert.deepEqual(h.calls.at(-1), ['releasePet']);
  cat.onWindowCursor(0.95, 0.9, false);
  assert.equal(h.calls.filter((c) => c[0] === 'releasePet').length, 1);
  cat.dispose();
});

test('hover: a side-left cursor pets with side +1', (t) => {
  const { h, cat, setNow } = setup(t);
  h.head = true;
  cat.onWindowCursor(0.4, 0.3, true);
  setNow(50);
  cat.onWindowCursor(0.38, 0.3, true);
  assert.deepEqual(h.calls.filter((c) => c[0] === 'pet'), [['pet', 1200, 1]]);
  cat.dispose();
});

test('hover: small or slow moves do not pet; stage coordinates reach overHead', (t) => {
  const { h, cat, setNow } = setup(t);
  h.head = true;
  cat.onWindowCursor(0.5, 0.5, true);
  assert.deepEqual(h.queries[0], ['overHead', 0, 0]);
  setNow(50);
  cat.onWindowCursor(0.51, 0.5, true); // 4.2 px
  setNow(600);
  cat.onWindowCursor(0.53, 0.5, true); // 8.4 px but 550 ms after the anchor
  assert.equal(h.calls.filter((c) => c[0] === 'pet').length, 0);
  cat.dispose();
});

test('hover: petting the face for 2 s brings the hearts, again when they end while it goes on', (t) => {
  const { h, cat, setNow } = setup(t);
  h.head = true;
  // An 8.4 px stroke every 100 ms keeps the pet going.
  const strokeUntil = (from, to) => { for (let ms = from; ms <= to; ms += 100) { setNow(ms); cat.onWindowCursor(0.5 + (ms / 100 % 2) * 0.02, 0.3, true); } };
  strokeUntil(0, 1000);
  // A moment off the head (the head moves as it is petted) does not restart the count.
  h.head = false;
  setNow(1050);
  cat.onWindowCursor(0.5, 0.3, true);
  h.head = true;
  strokeUntil(1100, 2000);
  assert.deepEqual(moods(h), []);
  strokeUntil(2100, 2100);
  assert.deepEqual(moods(h), [['setMood', 'chin', 2800]]);
  strokeUntil(2200, 4800);
  assert.equal(moods(h).length, 1);
  strokeUntil(4900, 4900);
  assert.equal(moods(h).length, 2);
  // Leaving the head ends the petting: the next one starts the 2 s over.
  h.head = false;
  setNow(6000);
  cat.onWindowCursor(0.5, 0.3, true);
  h.head = true;
  strokeUntil(10000, 11900);
  assert.equal(moods(h).length, 2);
  cat.dispose();
});

test('a boop stops hover petting for its length, as in 2D, so its eyes stay open', (t) => {
  const { h, cat, setNow } = setup(t);
  h.head = true;
  cat.onCatTapAtClientPoint(210, 100);
  assert.deepEqual(moods(h), [['setMood', 'boop', 1650]]);
  const pets = () => h.calls.filter((c) => c[0] === 'pet').length;
  for (let ms = 100; ms <= 1600; ms += 100) { setNow(ms); cat.onWindowCursor(0.5 + (ms / 100 % 2) * 0.02, 0.3, true); }
  assert.equal(pets(), 0);
  for (let ms = 1700; ms <= 1900; ms += 100) { setNow(ms); cat.onWindowCursor(0.5 + (ms / 100 % 2) * 0.02, 0.3, true); }
  assert.ok(pets() > 0, 'petting comes back after the boop');
  cat.dispose();
});

test('no hover petting while the left button is held', (t) => {
  const { h, cat, setNow } = setup(t);
  h.head = true;
  cat.onMouseDown('left');
  for (let ms = 0; ms <= 500; ms += 100) { setNow(ms); cat.onWindowCursor(0.5 + (ms / 100 % 2) * 0.02, 0.3, true); }
  assert.equal(h.calls.filter((c) => c[0] === 'pet').length, 0);
  cat.dispose();
});

test('keyAt turns the model key under a click into its vk', (t) => {
  const { h, cat } = setup(t);
  h.key = 'KeyA';
  assert.equal(cat.keyAt(210, 400), 0x41);
  assert.deepEqual(h.queries.at(-1), ['keyAt', 0, 400 / 440 * 2 - 1]);
  h.key = null;
  assert.equal(cat.keyAt(210, 400), null);
  cat.dispose();
});

test('a double-click peeks only from the body: isBodyAt asks the model in stage coordinates', (t) => {
  const { h, cat } = setup(t);
  h.body = true;
  assert.equal(cat.isBodyAt(210, 330), true);
  assert.deepEqual(h.queries.at(-1), ['overBody', 0, 330 / 440 * 2 - 1]);
  h.body = false;
  assert.equal(cat.isBodyAt(210, 330), false);
  cat.dispose();
});

test('hover: leaving the head after the pet has auto-released does not release again', (t) => {
  const { h, cat, setNow } = setup(t);
  h.head = true;
  cat.onWindowCursor(0.5, 0.3, true);
  setNow(100);
  cat.onWindowCursor(0.52, 0.3, true);
  h.head = false;
  setNow(100 + 1300);
  cat.onWindowCursor(0.52, 0.3, true);
  assert.equal(h.calls.filter((c) => c[0] === 'releasePet').length, 0);
  cat.dispose();
});

test('hover: cursor over the window but off the cat never asks the model', (t) => {
  const { h, cat } = setup(t);
  h.head = true;
  cat.onWindowCursor(0.5, 0.5, false);
  assert.deepEqual(h.queries, []);
  cat.dispose();
});

test('click on the cat: the face boops with its sound, elsewhere on the cat twitches an ear', (t) => {
  const { h, cat, clear, sounds } = setup(t);
  h.head = true;
  cat.onCatTapAtClientPoint(300, 100);
  assert.deepEqual(h.calls, [['wake'], ['setMood', 'boop', 1650]]);
  assert.deepEqual(sounds, ['boop']);
  assert.deepEqual(h.queries[0][0], 'overHead');
  assert.ok(Math.abs(h.queries[0][1] - (300 / 420 * 2 - 1)) < 1e-9);
  assert.ok(Math.abs(h.queries[0][2] - (100 / 440 * 2 - 1)) < 1e-9);
  clear();
  h.head = false; h.pet = true;
  cat.onCatTapAtClientPoint(300, 300);
  assert.deepEqual(h.calls, [['wake'], ['playAct', 'ear']]);
  clear();
  h.pet = false;
  cat.onCatTapAtClientPoint(5, 5);
  assert.deepEqual(h.calls, [['wake']]);
  cat.dispose();
});

test('click uses the stage rect, not the window', (t) => {
  const { h, cat } = setup(t, { stageRect: () => ({ left: 100, top: 50, width: 200, height: 200 }) });
  h.head = true;
  cat.onCatTapAtClientPoint(200, 150);
  assert.deepEqual(h.queries[0], ['overHead', 0, 0]);
  cat.dispose();
});

test('applySettings sets coat, labels, board colour and frame cap', (t) => {
  const { h, cat } = setup(t);
  cat.applySettings({ ...SETTINGS, fpsCap: 30 });
  assert.equal(h.calls.length, 2);
  const first = h.calls[0][1];
  assert.equal(first.coat, 'custom'); assert.equal(first.eyeColor, ''); assert.equal(first.customCoat.mask, '#9e8e7f');
  assert.equal(first.keyLabels, true); assert.equal(first.boardColor, ''); assert.equal(first.fpsCap, 30);
  assert.deepEqual(h.calls[1], ['setOptions', { everywhere: true }]);
  h.calls.length = 0;
  cat.applySettings({ ...SETTINGS, breedId: 'black', keyLabels: false, whiteKeyboard: true, gaze: 'window' });
  assert.equal(h.calls.length, 1);
  const o = h.calls[0][1];
  assert.equal(o.customCoat.fur, '#141314');
  assert.equal(o.keyLabels, false); assert.equal(o.boardColor, '#e9e6dc'); assert.equal(o.fpsCap, 0);
  cat.dispose();
});

test('setLeftMouse sends leftMouse only when it changes', (t) => {
  const { h, cat } = setup(t);
  cat.setLeftMouse(false);
  assert.equal(h.calls.length, 0);
  cat.setLeftMouse(true);
  cat.setLeftMouse(true);
  assert.deepEqual(h.calls, [['setOptions', { leftMouse: true }]]);
  cat.setLeftMouse(false);
  assert.deepEqual(h.calls[1], ['setOptions', { leftMouse: false }]);
  cat.dispose();
});

test('applySettings uses the preset coat only while coat3d names one', (t) => {
  const { h, cat } = setup(t);
  cat.applySettings({ ...SETTINGS, coat3d: 'tortie' });
  const preset = h.calls[0][1];
  assert.equal(preset.coat, 'tortie'); assert.equal(preset.eyeColor, ''); assert.equal(preset.customCoat, undefined);
  assert.equal(preset.keyLabels, true);
  for (const coat3d of ['', 'nope']) {
    h.calls.length = 0;
    cat.applySettings({ ...SETTINGS, coat3d });
    const o = h.calls[0][1];
    assert.equal(o.coat, 'custom'); assert.equal(o.eyeColor, ''); assert.equal(o.customCoat.mask, '#9e8e7f');
  }
  cat.dispose();
});

test('tweaks reach the model', (t) => {
  const { h, cat } = setup(t);
  cat.applySettings({ ...SETTINGS, coat3d: 'orange', colors3d: { eyeColor: '#5aa9c9', rightEyeColor: '#e0a63a' } });
  const coats = h.calls.filter((c) => c[0] === 'setOptions' && 'coat' in c[1]);
  assert.equal(coats.length, 1);
  const o = coats[0][1];
  assert.equal(o.coat, 'orange'); assert.equal(o.eyeColor, '#5aa9c9'); assert.equal(o.eyeColorRight, '#e0a63a');
  for (const k of ['earColor', 'innerEarColor', 'armColor', 'pawColor', 'accentColor']) assert.equal(o[k], '', k);
  cat.dispose();
});

test('a skin coat clears preset tweaks', (t) => {
  const { h, cat, clear } = setup(t);
  const colors3d = { eyeColor: '#5aa9c9', rightEyeColor: '#e0a63a', earColor: '#111111', innerEarColor: '#f0a0b0', armColor: '#222222', pawColor: '#333333', accentColor: '#444444' };
  cat.applySettings({ ...SETTINGS, coat3d: 'orange', colors3d });
  clear();
  // Same as 2D ignores the tweaks even when some are passed.
  cat.applySettings({ ...SETTINGS, coat3d: '', colors3d });
  const o = h.calls[0][1];
  assert.equal(o.coat, 'custom'); assert.equal(o.eyeColor, '');
  for (const k of ['eyeColorRight', 'earColor', 'innerEarColor', 'armColor', 'pawColor']) assert.equal(o[k], '', k);
  assert.equal(o.accentColor, '#7ac7ff', "the ragdoll skin's accent");
  cat.dispose();
});

test('chips follow the accent tweak', (t) => {
  const { h, cat, clear } = setup(t);
  cat.applySettings({ ...SETTINGS, breedId: 'black', coat3d: 'orange', colors3d: { accentColor: '#7ac7ff' } });
  clear();
  cat.onMouseDown('left');
  assert.deepEqual(h.calls.at(-1), ['mouseChip', 'left', '#7ac7ff', '#14161a']);
  cat.onMouseUp('left');
  cat.applySettings({ ...SETTINGS, breedId: 'black', coat3d: '', colors3d: { accentColor: '#7ac7ff' } });
  clear();
  cat.onMouseDown('left');
  assert.deepEqual(h.calls.at(-1), ['mouseChip', 'left', '#d4f044', '#14161a'], 'Same as 2D keeps the skin chips');
  cat.dispose();
});

test('a left click floats one LMB chip in the skin colours', (t) => {
  const { h, cat, clear } = setup(t);
  cat.applySettings({ ...SETTINGS, breedId: 'black' });
  clear();
  cat.onMouseDown('left');
  assert.deepEqual(h.calls, [['setInput', new Set(), new Set(['left']), new Set()], ['mouseChip', 'left', '#d4f044', '#14161a']]);
  clear();
  cat.onMouseDown('right');
  assert.deepEqual(h.calls.at(-1), ['mouseChip', 'right', '#ff7b3b', '#ffffff']);
  clear();
  cat.onMouseDown('middle');
  assert.deepEqual(h.calls.at(-1), ['mouseChip', 'middle', '#92ba12', '#14161a']);
  cat.dispose();
});

test('a right click on a warm accent uses the blue chip with dark text', (t) => {
  const { h, cat, clear } = setup(t);
  cat.applySettings({ ...SETTINGS, breedId: 'x', skin: { id: 'x', name: 'x', furColor: '#808080', eyeColorTop: '#112233', accentColor: '#ffb347', accentSideColor: '#cc7a16' } });
  clear();
  cat.onMouseDown('right');
  assert.deepEqual(h.calls.at(-1), ['mouseChip', 'right', '#58c7ff', '#14161a']);
  cat.dispose();
});

test('a held button sends one chip', (t) => {
  const { h, cat } = setup(t);
  cat.onMouseDown('left');
  cat.onMouseDown('left');
  assert.equal(h.calls.filter((c) => c[0] === 'mouseChip').length, 1);
  cat.onMouseUp('left');
  cat.onMouseDown('left');
  assert.equal(h.calls.filter((c) => c[0] === 'mouseChip').length, 2);
  cat.dispose();
});

test('no chip with key labels off, none for unknown buttons', (t) => {
  const { h, cat } = setup(t);
  cat.applySettings({ ...SETTINGS, keyLabels: false });
  cat.onMouseDown('left');
  cat.onMouseDown('back');
  assert.equal(h.calls.filter((c) => c[0] === 'mouseChip').length, 0);
  cat.dispose();
});

test('no chip in trackpad mode, but the button still reaches the model', (t) => {
  const { h, cat } = setup(t);
  cat.setTrackpad(true);
  cat.onMouseDown('left', { id: 1, x: 0.5, y: 0.5 });
  assert.equal(h.calls.filter((c) => c[0] === 'mouseChip').length, 0);
  assert.deepEqual(h.calls.at(-1), ['setInput', new Set(), new Set(['left']), new Set()]);
  cat.dispose();
});

test('setTrackpad installs a pad source that follows contacts and clicks', (t) => {
  const { h, cat, clear } = setup(t);
  cat.setTrackpad(true);
  assert.equal(h.calls.length, 1);
  assert.equal(h.calls[0][0], 'setPadSource');
  const source = h.calls[0][1];
  assert.equal(typeof source, 'function');
  assert.equal(source(), null);
  cat.onTrackpad([{ id: 1, x: 0.25, y: 0.75 }]);
  let f = source();
  assert.equal(f.x, 0.25); assert.equal(f.y, 0.75); assert.equal(f.pressed, false); assert.equal(f.click, null);
  assert.deepEqual(f.contacts, [{ x: 0.25, y: 0.75 }]);
  cat.onMouseDown('left', { id: 1, x: 0.25, y: 0.75 });
  f = source();
  assert.equal(f.pressed, true);
  assert.equal(f.click.x, 0.25); assert.equal(f.click.y, 0.75);
  assert.ok(f.click.scale >= 1 && f.click.opacity > 0);
  clear();
  cat.setTrackpad(true);
  assert.deepEqual(h.calls, []);
  cat.setTrackpad(false);
  assert.deepEqual(h.calls, [['setPadSource', null]]);
  cat.setTrackpad(false);
  assert.equal(h.calls.length, 1);
  cat.dispose();
});

test('trackpad contacts over the cat only wake', (t) => {
  const { h, cat, clear } = setup(t);
  cat.setTrackpad(true);
  cat.onWindowCursor(0.5, 0.3, true);
  clear();
  cat.onTrackpad([{ id: 1, x: 0.5, y: 0.5 }]);
  assert.deepEqual(h.calls, [['wake']]);
  cat.onWindowCursor(0.9, 0.9, false);
  clear();
  cat.onTrackpad([{ id: 1, x: 0.5, y: 0.5 }]);
  assert.deepEqual(h.calls, [['mouseMoved']]);
  clear();
  cat.onTrackpad([]);
  assert.deepEqual(h.calls, []);
  cat.dispose();
});

test('trackpad contacts are ignored while the pad is off', (t) => {
  const { h, cat, clear } = setup(t);
  clear();
  cat.onTrackpad([{ id: 1, x: 0.5, y: 0.5 }]);
  assert.deepEqual(h.calls, []);
  cat.dispose();
});

test('pointer moves and scrolls feed the pad fallback', (t) => {
  const { h, cat } = setup(t);
  cat.setTrackpad(true);
  const source = h.calls[0][1];
  cat.onGlobalMouseMove(0.4, 0.6);
  const f = source();
  assert.ok(Math.abs(f.x - 0.4) < 1e-9 && Math.abs(f.y - 0.6) < 1e-9);
  assert.deepEqual(f.contacts, []);
  cat.onMouseWheel(24);
  assert.ok(source().y > 0.6);
  cat.dispose();
});

test('gaze screen mode follows the cursor everywhere', (t) => {
  const { h, cat, clear } = setup(t);
  cat.applySettings(SETTINGS);
  clear();
  cat.onWindowCursor(0.75, 0.5, false);
  cat.onWindowCursor(1.5, 0.5, false);
  assert.deepEqual(h.calls, [['lookAt', 0.5, 0], ['lookAt', 2, 0]]);
  cat.dispose();
});

test('gaze window mode clears outside the window', (t) => {
  const { h, cat, clear } = setup(t);
  cat.applySettings({ ...SETTINGS, gaze: 'window' });
  clear();
  cat.onWindowCursor(1.5, 0.5, false);
  assert.deepEqual(h.calls, [['setOptions', { everywhere: false }]]);
  cat.onWindowCursor(1.6, 0.5, false); // still outside: nothing new
  assert.equal(h.calls.length, 1);
  cat.onWindowCursor(0.5, 0.5, false);
  assert.deepEqual(h.calls.slice(1), [['setOptions', { everywhere: true }], ['lookAt', 0, 0]]);
  cat.onWindowCursor(0.75, 0.5, false); // still inside: lookAt only
  assert.deepEqual(h.calls.slice(3), [['lookAt', 0.5, 0]]);
  cat.dispose();
});

test('switching gaze back to screen turns everywhere on again', (t) => {
  const { h, cat, clear } = setup(t);
  cat.applySettings({ ...SETTINGS, gaze: 'window' });
  cat.onWindowCursor(1.5, 0.5, false);
  cat.applySettings(SETTINGS);
  clear();
  cat.onWindowCursor(1.5, 0.5, false);
  assert.deepEqual(h.calls, [['lookAt', 2, 0]]);
  cat.dispose();
});

test('yawn fires after two minutes and not after dispose', (t) => {
  const { h, cat, tick } = setup(t);
  tick(119_999);
  assert.deepEqual(timed(h), []);
  tick(1);
  assert.deepEqual(timed(h), [['playAct', 'yawn']]);
  cat.dispose();
  assert.deepEqual(h.calls.at(-1), ['destroy']);
  const n = h.calls.length;
  tick(30_000);
  assert.equal(h.calls.length, n);
});

test('yawn uses the late-night delay at 23:00', (t) => {
  const { h, cat, tick } = setup(t, { hour: () => 23 });
  tick(94_999);
  assert.deepEqual(timed(h), []);
  tick(1);
  assert.deepEqual(timed(h), [['playAct', 'yawn']]);
  cat.dispose();
});

test('input and emotions re-arm the yawn timer', (t) => {
  const { h, cat, tick, clear } = setup(t);
  tick(10_000);
  cat.onMouseWheel(1);
  clear();
  tick(119_999);
  assert.deepEqual(timed(h), []);
  tick(1);
  assert.deepEqual(timed(h), [['playAct', 'yawn']]);
  clear();
  cat.triggerBoopDemo();
  clear();
  tick(120_000);
  assert.deepEqual(timed(h), [['playAct', 'yawn']]);
  cat.dispose();
});

test('a sleeping cat does not yawn later', (t) => {
  const { h, cat, tick, clear } = setup(t);
  cat.triggerSleepDemo();
  assert.deepEqual(h.calls, [['fastForwardToSleep']]);
  clear();
  tick(60_000);
  assert.deepEqual(h.calls, []);
  cat.dispose();
});

test('cursor polling alone does not keep the cat awake', (t) => {
  const { h, cat, tick, clear } = setup(t);
  tick(10_000);
  cat.onWindowCursor(0.9, 0.9, false);
  clear();
  tick(110_000);
  assert.deepEqual(timed(h), [['playAct', 'yawn']]);
  cat.dispose();
});

test('dispose stops the annoyance timer and destroys once', (t) => {
  const { h, cat, tick, clear } = setup(t);
  cat.triggerCrossDemo();
  clear();
  cat.dispose();
  cat.dispose();
  tick(60_000);
  assert.deepEqual(h.calls, [['destroy']]);
});

const moods = (h) => h.calls.filter((c) => c[0] === 'setMood');

/** Ten taps 20 ms apart (the last at 180 ms). */
function mash(cat, setNow) {
  for (let i = 0; i < 10; i++) {
    setNow(i * 20);
    cat.onKeyDown(VK_J); cat.onKeyUp(VK_J);
  }
}

/** Runs the mocked clock and the mocked timers on together, 100 ms at a time, from `fromMs` to `toMs`. */
function wait(tick, setNow, fromMs, toMs) {
  for (let now = fromMs + 100; now <= toMs; now += 100) {
    setNow(now);
    tick(100);
  }
}

test('mash makes the 3D cat cross and it calms', (t) => {
  const { h, cat, tick, setNow } = setup(t);
  mash(cat, setNow);
  assert.deepEqual(moods(h), [['setMood', 'cross']]);
  wait(tick, setNow, 180, 180 + 8000);
  assert.deepEqual(moods(h), [['setMood', 'cross'], ['setMood', null]]);
  // Once the level is back at 0 the step timer stops (each step asks the model for its state).
  let steps = 0;
  h.state = () => { steps++; return 'idle'; };
  wait(tick, setNow, 180 + 8000, 180 + 12_000);
  assert.ok(steps > 0);
  const stoppedAt = steps;
  wait(tick, setNow, 180 + 12_000, 180 + 20_000);
  assert.equal(steps, stoppedAt);
  cat.dispose();
});

test('cross demo and a happy demo', (t) => {
  const { h, cat, tick, setNow, clear } = setup(t);
  cat.triggerCrossDemo();
  assert.deepEqual(moods(h), [['setMood', 'cross']]);
  clear();
  cat.triggerHappyDemo();
  assert.deepEqual(moods(h), [['setMood', null]]);
  clear();
  cat.triggerHappyDemo();
  assert.deepEqual(moods(h), []);
  // Left alone, the demo cools down like typed annoyance (2.2 s + 0.74 / 0.15 s).
  cat.triggerCrossDemo();
  clear();
  wait(tick, setNow, 0, 8000);
  assert.deepEqual(moods(h), [['setMood', null]]);
  cat.dispose();
});

test('curious demo, remote pet and a remote boop end a cross mood, as in 2D', (t) => {
  const { h, cat, clear } = setup(t);
  for (const act of [() => cat.triggerCuriousDemo(), () => cat.applyRemotePet('chin'), () => cat.applyRemoteTap('nose')]) {
    cat.triggerCrossDemo();
    clear();
    act();
    assert.deepEqual(moods(h), [['setMood', null]]);
  }
  // A body tap and call-by-name leave it, as in 2D.
  for (const act of [() => cat.applyRemoteTap('body'), () => cat.callCatByName()]) {
    cat.triggerCrossDemo();
    clear();
    act();
    assert.deepEqual(moods(h), []);
  }
  cat.dispose();
});

test('boop, dizzy and chin end a cross mood for good', (t) => {
  const { h, cat, tick, setNow, clear } = setup(t);
  const acts = [
    [() => cat.triggerBoopDemo(), ['setMood', 'boop', 1650]],
    [() => cat.triggerDizzyDemo(), ['setMood', 'dizzy', 3800]],
    [() => cat.triggerChinScratchDemo(2800), ['setMood', 'chin', 2800]],
  ];
  let now = 0;
  for (const [act, mood] of acts) {
    cat.triggerCrossDemo();
    clear();
    act();
    assert.deepEqual(moods(h), [['setMood', null], mood]);
    // The annoyance is reset, so the step timer never sends cross (or a null that would end the new mood).
    wait(tick, setNow, now, now + 4000);
    now += 4000;
    assert.deepEqual(moods(h), [['setMood', null], mood]);
  }
  cat.dispose();
});

test('privacy blocks boop, dizzy and chin', (t) => {
  const { h, cat, clear } = setup(t);
  cat.setPrivacyMode(true);
  clear();
  cat.triggerBoopDemo();
  cat.triggerDizzyDemo();
  cat.triggerChinScratchDemo(2800);
  assert.deepEqual(h.calls.filter((c) => c[0] === 'setMood' || c[0] === 'pet'), []);
  cat.dispose();
});

test('paused cat never turns cross', (t) => {
  const { h, cat, tick, setNow } = setup(t);
  cat.setPaused(true);
  mash(cat, setNow);
  wait(tick, setNow, 180, 2000);
  assert.deepEqual(moods(h), []);
  cat.dispose();
});

test('create resolves null when the factory returns null', async (t) => {
  t.mock.timers.enable({ apis: ['setTimeout'] });
  assert.equal(await Cat3dEngine.create({}, () => null, { now: () => 0 }), null);
});

test('create passes the host and the initial options and returns an engine', async (t) => {
  t.mock.timers.enable({ apis: ['setTimeout'] });
  const host = {};
  const h = makeHandle();
  let seen;
  const env = { now: () => 0, hour: () => 12 };
  const cat = await Cat3dEngine.create(host, (stage, o) => { seen = { stage, o }; return h; }, env);
  assert.ok(cat instanceof Cat3dEngine);
  assert.equal(seen.stage, host);
  assert.deepEqual(seen.o, {
    showKeyboard: true, showMouse: true, followKeys: true, holdKeys: true,
    keyLabels: true, everywhere: true, outline: true, sleepMs: 150000, autoActs: false,
  });
  cat.dispose();
});

// Idle scenes (K36). Mock timers do not move env.now(), so the adapter counts idle time from its timer delays.

test('first scene starts after 10 s idle', (t) => {
  const { h, cat, tick } = setup(t);
  tick(9_999);
  assert.deepEqual(scenes(h), []);
  tick(1);
  assert.deepEqual(scenes(h), [['idleScene', 'butterfly', 15_000]]);
  cat.dispose();
});

test('input restarts the 10 s wait', (t) => {
  const { h, cat, tick } = setup(t);
  tick(9_000);
  cat.onMouseWheel(1);
  tick(9_999);
  assert.deepEqual(scenes(h), []);
  tick(1);
  assert.deepEqual(scenes(h), [['idleScene', 'butterfly', 15_000]]);
  cat.dispose();
});

test('input during a scene ends it before the key is posed', (t) => {
  const { h, cat, tick, clear } = setup(t);
  tick(10_000);
  clear();
  cat.onKeyDown(0x41);
  assert.deepEqual(h.calls[0], ['idleScene', null]);
  assert.equal(h.calls.findIndex((c) => c[0] === 'setInput'), 1);
  cat.dispose();
});

test('scenes repeat after the gap, at most twice, and stop before the yawn', (t) => {
  const { h, cat, tick } = setup(t, { random: () => 0 });
  const starts = [];
  let yawnAt;
  for (let at = 1_000; at <= 150_000; at += 1_000) {
    const before = scenes(h).length;
    tick(1_000);
    if (scenes(h).length > before) starts.push(at);
    if (yawnAt === undefined && h.calls.some((c) => c[0] === 'playAct' && c[1] === 'yawn')) yawnAt = at;
  }
  assert.deepEqual(starts, [10_000, 45_000]);
  assert.deepEqual(scenes(h), Array(2).fill(['idleScene', 'butterfly', 15_000]));
  assert.equal(yawnAt, 120_000);
  cat.dispose();
});

/** Ticks the mocked clock to each idle time in `marks` (ascending) and logs each playAct and idleScene with the mark it
 *  came by. Pass `x - 1, x` to pin a call to exactly x. A timer set inside a tick counts from the tick's end, so every
 *  scene timer's time (where the next timers are set) must be a mark too. */
function idleLog(s, marks) {
  const log = [];
  let at = 0;
  for (const m of marks) {
    const n = s.h.calls.length;
    s.tick(m - at);
    at = m;
    for (const c of s.h.calls.slice(n)) if (c[0] === 'playAct' || c[0] === 'idleScene') log.push([m, ...c]);
  }
  return log;
}
const around = (...ts) => ts.flatMap((x) => [x - 1, x]);

test('after an input: two small acts, then the first scene; the rotation goes on after the next input', (t) => {
  const s = setup(t);
  assert.deepEqual(idleLog(s, around(3_000, 6_500, 10_000)), [
    [3_000, 'playAct', 'tilt'], [6_500, 'playAct', 'ear'], [10_000, 'idleScene', 'butterfly', 15_000],
  ]);
  s.cat.onMouseWheel(1);
  s.clear();
  s.tick(6_500);
  assert.deepEqual(s.h.calls.filter(isSmall), [['playAct', 'lick'], ['playAct', 'lookL']]);
  s.cat.dispose();
});

test('two small acts in the gap after scene 1, two between scene 2 and the yawn, and no third scene', (t) => {
  // Scene 1 at 10 s: 22.5 s long, 30 s gap. Scene 2 at 62.5 s: 22.5 s long, ends at 85 s; the yawn is at 120 s.
  const s = setup(t, { random: seq(0, 0.5, 0.5) });
  const marks = [...around(3_000, 6_500, 10_000, 42_500, 52_500, 62_500, 96_667, 108_333, 120_000), 200_000];
  assert.deepEqual(idleLog(s, marks), [
    [3_000, 'playAct', 'tilt'], [6_500, 'playAct', 'ear'],
    [10_000, 'idleScene', 'butterfly', 22_500],
    [42_500, 'playAct', 'lick'], [52_500, 'playAct', 'lookL'],
    [62_500, 'idleScene', 'butterfly', 22_500],
    [96_667, 'playAct', 'stretch'], [108_333, 'playAct', 'tail'],
    [120_000, 'playAct', 'yawn'],
  ]);
  s.cat.dispose();
});

test('no room for scene 2 before a late-night yawn: the last two small acts come before the yawn', (t) => {
  // Scene 1 at 10 s: 30 s long, 40 s gap. At 80 s only 10 s are left before the 90 s margin, so no scene 2.
  const s = setup(t, { hour: () => 23, random: seq(0, 1, 1) });
  const marks = [...around(3_000, 6_500, 10_000, 53_333, 66_667, 80_000, 85_000, 90_000, 95_000), 200_000];
  assert.deepEqual(idleLog(s, marks), [
    [3_000, 'playAct', 'tilt'], [6_500, 'playAct', 'ear'],
    [10_000, 'idleScene', 'butterfly', 30_000],
    [53_333, 'playAct', 'lick'], [66_667, 'playAct', 'lookL'],
    [85_000, 'playAct', 'stretch'], [90_000, 'playAct', 'tail'],
    [95_000, 'playAct', 'yawn'],
  ]);
  s.cat.dispose();
});

test('the keyboard scene does not repeat while the keyboard is away', (t) => {
  const { h, cat, tick } = setup(t, { random: () => 0.99 });
  tick(10_000);
  assert.deepEqual(scenes(h), [['idleScene', 'keyboard', 29_850]]);
  tick(79_650 - 10_000);
  assert.deepEqual(scenes(h).at(-1), ['idleScene', 'butterfly', 29_850]);
  assert.equal(scenes(h).length, 2);
  cat.dispose();
});

test('a scene shortens to fit before a late-night yawn', (t) => {
  const { h, cat, tick } = setup(t, { hour: () => 23, random: seq(0, 0, 1, 0, 1, 0) });
  tick(10_000);
  assert.deepEqual(scenes(h), [['idleScene', 'butterfly', 15_000]]);
  tick(55_000);
  assert.deepEqual(scenes(h), [['idleScene', 'butterfly', 15_000], ['idleScene', 'butterfly', 25_000]]);
  tick(95_000 - 65_000);
  assert.deepEqual(timed(h), [['playAct', 'yawn']]);
  tick(60_000);
  assert.equal(scenes(h).length, 2);
  cat.dispose();
});

test('no scenes or small acts while private, paused, asleep or with reduced motion', (t) => {
  const cases = [
    (s) => s.cat.setPrivacyMode(true),
    (s) => s.cat.setPaused(true),
    (s) => s.cat.triggerSleepDemo(),
    (s) => { s.h.state = () => 'sleeping'; },
  ];
  for (const arrange of cases) {
    const s = setup(t);
    arrange(s);
    s.tick(60_000);
    assert.deepEqual(scenes(s.h).filter((c) => c[1] !== null), []);
    assert.deepEqual(s.h.calls.filter(isSmall), []);
    s.cat.dispose();
  }
  const s = setup(t, { reducedMotion: () => true });
  s.tick(60_000);
  assert.deepEqual(scenes(s.h).filter((c) => c[1] !== null), []);
  assert.deepEqual(s.h.calls.filter(isSmall), []);
  s.cat.dispose();
});

test('privacy, pause and the sleep demo end a running scene', (t) => {
  for (const act of [(c) => c.setPrivacyMode(true), (c) => c.setPaused(true), (c) => c.triggerSleepDemo()]) {
    const { h, cat, tick, clear } = setup(t);
    tick(10_000);
    clear();
    act(cat);
    assert.deepEqual(scenes(h), [['idleScene', null]]);
    cat.dispose();
  }
});

test('turning privacy or pause off re-arms the wait', (t) => {
  const arms = [
    [(c) => c.setPrivacyMode(true), (c) => c.setPrivacyMode(false)],
    [(c) => c.setPaused(true), (c) => c.setPaused(false)],
  ];
  for (const [on, off] of arms) {
    const { h, cat, tick } = setup(t);
    on(cat);
    tick(30_000);
    off(cat);
    tick(9_999);
    assert.deepEqual(scenes(h), []);
    tick(1);
    assert.deepEqual(scenes(h), [['idleScene', 'butterfly', 15_000]]);
    cat.dispose();
  }
});

test('a body tap wakes the model clock', (t) => {
  const { h, cat } = setup(t);
  h.pet = true;
  cat.onCatTapAtClientPoint(300, 300);
  assert.ok(h.calls.some((c) => c[0] === 'wake'));
  assert.deepEqual(h.calls.at(-1), ['playAct', 'ear']);
  cat.dispose();
});

test('night sends the night sleep delay once', (t) => {
  const { h, cat } = setup(t, { hour: () => 23 });
  const sleeps = () => h.calls.filter((c) => c[0] === 'setOptions' && 'sleepMs' in c[1]);
  assert.deepEqual(sleeps(), [['setOptions', { sleepMs: 120_000 }]]);
  cat.onKeyDown(0x41);
  assert.equal(sleeps().length, 1);
  cat.dispose();
});

test('no scene after dispose', (t) => {
  const { h, cat, tick } = setup(t);
  tick(5_000);
  cat.dispose();
  tick(60_000);
  assert.deepEqual(scenes(h), []);
});

test('shaking the window while dragging makes the cat dizzy, as in 2D', (t) => {
  const { h, cat, setNow } = setup(t);
  const shake = (vels, start = 0) => vels.forEach((v, i) => { setNow(start + (i + 1) * 120); cat.updateDragVelocity(v, 0); });
  // Not dragging: velocity alone does nothing.
  shake([1.5, -1.5, 1.5, -1.5]);
  assert.deepEqual(moods(h), []);
  cat.setDragging(true);
  // A slow drag one way never trips it.
  shake([0.5, 0.5, 0.5, 0.5, 0.5, 0.5], 1000);
  assert.deepEqual(moods(h), []);
  cat.setDragging(false);
  cat.setDragging(true);
  // Three hard reversals within 2.4 s do.
  shake([1.5, -1.5, 1.5], 3000);
  assert.deepEqual(moods(h), []);
  shake([-1.5], 3360);
  assert.deepEqual(moods(h), [['setMood', 'dizzy', 3800]]);
  cat.dispose();
});

test('the dizzy sound plays at most every 2.4 s, as in 2D', (t) => {
  const { cat, setNow, sounds } = setup(t);
  setNow(1000);
  cat.triggerDizzyDemo();
  setNow(3000);
  cat.triggerDizzyDemo();
  assert.deepEqual(sounds, ['dizzy']);
  setNow(3500);
  cat.triggerDizzyDemo();
  assert.deepEqual(sounds, ['dizzy', 'dizzy']);
  cat.dispose();
});

test('no dizzy from shaking in privacy mode', (t) => {
  const { h, cat, setNow } = setup(t);
  cat.setPrivacyMode(true);
  cat.setDragging(true);
  [1.5, -1.5, 1.5, -1.5, 1.5].forEach((v, i) => { setNow((i + 1) * 120); cat.updateDragVelocity(v, 0); });
  assert.deepEqual(moods(h), []);
  cat.dispose();
});

test('edge peek turns the stage, hides the desk and stops idle play; leaving undoes it', (t) => {
  const { h, host, cat, tick, clear } = setup(t);
  clear();
  cat.setPeekPreview('left');
  assert.ok(h.calls.some(([m, a]) => m === 'playAct' && a === 'ear'), 'ears perk at the preview');
  assert.match(host.style.transform, /rotate\(1\.152\d*rad\)/); // 90 % of the 2D tilt
  cat.setPeekEdge('left');
  assert.match(host.style.transform, /rotate\(1\.28rad\)/);
  assert.deepEqual(
    h.calls.filter(([m, o]) => m === 'setOptions' && 'showKeyboard' in o).at(-1),
    ['setOptions', { showKeyboard: false, showMouse: false, showTail: false, keyLabels: false }],
  );
  clear();
  tick(130000);
  assert.deepEqual(h.calls.filter(([m]) => m === 'idleScene' || m === 'playAct'), [], 'no scene, small act or yawn');
  cat.setPeekEdge('right');
  assert.match(host.style.transform, /rotate\(-1\.28rad\)/);
  cat.setPeekEdge('none');
  assert.equal(host.style.transform, '');
  assert.deepEqual(
    h.calls.filter(([m, o]) => m === 'setOptions' && 'showKeyboard' in o).at(-1),
    ['setOptions', { showKeyboard: true, showMouse: true, showTail: true, keyLabels: true }],
  );
  clear();
  tick(130000);
  assert.ok(scenes(h).length > 0, 'idle scenes come back');
  cat.dispose();
});

test('a docked peek maps taps on the turned head back onto the model', (t) => {
  const { h, cat } = setup(t);
  cat.setPeekEdge('left');
  h.queries.length = 0;
  // The docked head sits at 16 % across, half way down the 420 x 440 box; the model sees its resting head.
  cat.onCatTapAtClientPoint(0.16 * 420, 0.5 * 440);
  const [, x, y] = h.queries.find(([q]) => q === 'overHead');
  assert.ok(Math.abs(x) < 1e-9 && Math.abs(y - (0.356 * 2 - 1)) < 1e-9, `${x}, ${y}`);
  cat.dispose();
});

test('peeking ends a cross mood, as in 2D', (t) => {
  const { h, cat } = setup(t);
  cat.triggerCrossDemo();
  cat.setPeekEdge('right');
  assert.deepEqual(moods(h).at(-1), ['setMood', null]);
  cat.dispose();
});

const collarPaints = (h) => h.calls.filter((c) => c[0] === 'setOptions' && 'collarPaint' in c[1]).map((c) => c[1].collarPaint);

test('K32: setNameTag hands the model a collar painter, null when collar and tag are both off', (t) => {
  const { h, cat } = setup(t);
  cat.setNameTag({ ...DEFAULT_CAT_NAME_TAG, enabled: false, collarEnabled: false });
  assert.equal(collarPaints(h).at(-1), null);
  cat.setNameTag({ ...DEFAULT_CAT_NAME_TAG, enabled: false, collarEnabled: true });
  assert.equal(typeof collarPaints(h).at(-1), 'function');
  // An older config without collarEnabled: the tag's switch decides, as in 2D.
  cat.setNameTag({ ...DEFAULT_CAT_NAME_TAG, enabled: true, collarEnabled: undefined, name: 'Mochi' });
  assert.equal(typeof collarPaints(h).at(-1), 'function');
  cat.dispose();
});

test('K32: setNameTag sends the strap colours for the body, null with the collar off', (t) => {
  const { h, cat } = setup(t);
  const bands = () => h.calls.filter((c) => c[0] === 'setOptions' && 'collarBand' in c[1]).map((c) => c[1].collarBand);
  cat.setNameTag({ ...DEFAULT_CAT_NAME_TAG, enabled: false, collarEnabled: true, strap: 'blue' });
  assert.deepEqual(bands().at(-1), { color: '#477cc0', edge: '#2b548a' });
  cat.setNameTag({ ...DEFAULT_CAT_NAME_TAG, enabled: false, collarEnabled: false });
  assert.equal(bands().at(-1), null);
  cat.dispose();
});

test('K32: a tap on the name tag calls the cat (ear, no boop); with no tag the same spot is the body', (t) => {
  const { h, cat, clear, sounds } = setup(t);
  h.collar = true;
  cat.setNameTag({ ...DEFAULT_CAT_NAME_TAG, enabled: true, name: 'Mochi' });
  clear();
  cat.onCatTapAtClientPoint(210, 260);
  assert.deepEqual(h.calls, [['wake'], ['playAct', 'ear']]);
  assert.deepEqual(sounds, []);
  cat.setNameTag({ ...DEFAULT_CAT_NAME_TAG, enabled: false, collarEnabled: false });
  clear();
  cat.onCatTapAtClientPoint(210, 260);
  assert.ok(!h.queries.some(([q]) => q === 'overCollar'), 'no tag, no tag hit test');
  cat.dispose();
});
