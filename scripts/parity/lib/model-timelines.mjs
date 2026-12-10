// The model parity timelines: the handle calls the adapter makes (cat3dEngine.ts), at ms from the model's creation.
// setInput args are arrays (sets in the model).
import { Rng } from './env.mjs';

export const STAGE = { w: 420, h: 440 };
/** cat3dEngine.ts INITIAL_OPTIONS. */
export const INITIAL_OPTIONS = {
  showKeyboard: true, showMouse: true, followKeys: true, holdKeys: true, keyLabels: true, everywhere: true,
  outline: true, sleepMs: 150000, autoActs: false,
};

function timeline(name, o, fill) {
  const calls = [];
  const held = { keys: [], buttons: [], tail: [] };
  const at = (t, call, ...args) => calls.push({ t: Math.round(t), call, args });
  const input = (t) => at(t, 'setInput', [...held.keys], [...held.buttons], [...held.tail]);
  const api = {
    at,
    down(t, code, tail = false) {
      held.keys.push(code);
      if (tail) held.tail.push(code);
      input(t);
    },
    up(t, code) {
      held.keys = held.keys.filter((k) => k !== code);
      held.tail = held.tail.filter((k) => k !== code);
      input(t);
    },
    tap(t, code, ms = 80, tail = false) {
      api.down(t, code, tail);
      api.up(t + ms, code);
    },
    press(t, button) {
      held.buttons.push(button);
      input(t);
    },
    release(t, button) {
      held.buttons = held.buttons.filter((b) => b !== button);
      input(t);
    },
    move(t, x, y) {
      at(t, 'pointerMoved', x, y);
      at(t, 'mouseMoved');
    },
  };
  fill(api, new Rng(o.seed + 2000));
  calls.sort((a, b) => a.t - b.t);
  return { name, seed: o.seed, reducedMotion: o.reducedMotion ?? false, stage: STAGE, options: o.options ?? {}, end: o.end, calls,
    probes: o.probes ?? [] };
}

const LEFT = ['KeyA', 'KeyS', 'KeyD', 'KeyF', 'KeyE', 'KeyR', 'KeyW', 'KeyG'];
const RIGHT = ['KeyJ', 'KeyK', 'KeyL', 'KeyI', 'KeyO', 'KeyU', 'KeyP', 'Semicolon'];

export const TIMELINES = [
  // Awake: typing on both halves, held keys, the pointer (screen moves and the window gaze), buttons and the wheel.
  // It ends before the cursor near the head sets off a pounce (14.2 s; the acts timeline has it).
  timeline('awake', { seed: 21, end: 14000, probes: [6900, 9050] }, (a, r) => {
    for (let i = 0; i < 40; i++) a.tap(400 + i * 150 + r.range(0, 40), i % 2 ? LEFT[i % 8] : RIGHT[i % 8], 50 + r.range(0, 50));
    a.down(6600, 'KeyJ');
    a.down(6650, 'KeyK');
    a.tap(6800, 'KeyF', 120);
    a.up(7300, 'KeyJ');
    a.up(7320, 'KeyK');
    a.tap(7600, 'Space', 90);
    for (let i = 0; i < 60; i++) {
      const g = i / 9;
      a.move(8000 + i * 33, 960 + 260 * Math.cos(g), 540 + 200 * Math.sin(g));
      a.at(8000 + i * 33, 'lookAt', 0.6 * Math.cos(g), -0.4 + 0.5 * Math.sin(g));
    }
    a.press(8500, 'left');
    // The adapter's mouseChip on a press; a third mouse chip drops the oldest.
    a.at(8500, 'mouseChip', 'left', '#e2483d', '#ffffff');
    a.at(8520, 'mouseChip', 'right', '#3d8be2', '#000000');
    a.at(8540, 'mouseChip', 'middle', '#222222', '#fbfbf3');
    a.release(8700, 'left');
    a.press(9000, 'right');
    a.release(9150, 'right');
    a.press(9400, 'middle');
    a.release(9500, 'middle');
    for (let i = 0; i < 6; i++) a.at(10200 + i * 120, 'wheel', i % 3 ? 120 : -120, 0, false);
    a.tap(11000, 'Space', 70);
    a.tap(11200, 'KeyQ', 70);
    for (let i = 0; i < 20; i++) a.at(12000 + i * 40, 'lookAt', -0.8 + i * 0.08, 0.2);
  }),
  // Sleep: a yawn, falling asleep (loaf, tail curl, lids), the pointer while asleep, waking (bounce, shake, the
  // stretch at the first idle moment), fast-forward to sleep and wake().
  timeline('sleep', { seed: 22, end: 22000, probes: [18500] }, (a) => {
    a.at(10, 'setOptions', { sleepMs: 5000 });
    for (let i = 0; i < 6; i++) a.tap(300 + i * 160, i % 2 ? 'KeyD' : 'KeyK', 70);
    a.at(3000, 'playAct', 'yawn');
    for (let i = 0; i < 10; i++) a.at(9000 + i * 50, 'lookAt', 0.1 + i * 0.03, 0.3);
    a.move(11000, 900, 500);
    a.move(11030, 910, 505);
    a.at(16500, 'fastForwardToSleep');
    a.at(17500, 'idleScene', 'butterfly', 18000); // refused: asleep
    a.at(19000, 'wake');
  }),
  // Acts the adapter plays (looks, tilt, ear, tail, lick, stretch, stare), the automatic stare, and the pounce a
  // cursor near the head sets off.
  timeline('acts', { seed: 23, end: 23000 }, (a) => {
    a.at(100, 'lookAt', 0.9, 0.9);
    a.at(500, 'playAct', 'lookL');
    a.at(2500, 'playAct', 'lookR');
    a.at(4500, 'playAct', 'tilt');
    a.at(6500, 'playAct', 'ear');
    a.at(7500, 'playAct', 'tail');
    a.at(9500, 'playAct', 'lick');
    a.at(13000, 'playAct', 'stretch');
    a.at(15000, 'stare');
    for (let i = 0; i < 12; i++) a.at(20000 + i * 40, 'lookAt', 0.5 - i * 0.04, -0.2);
  }),
  // Glass runs (scrolling behind the cat): the paw away from the mouse presses the glass and slides, with the pointer
  // moving and at rest (upright, the mouse let go), a key typed mid-run, and the paw settling after a run.
  timeline('glass', { seed: 25, end: 10000, probes: [2000] }, (a) => {
    a.at(50, 'lookAt', 0.2, 0.1);
    a.move(300, 800, 500);
    for (let t = 1000; t < 3000; t += 60) {
      a.at(t, 'wheel', -120, -1, false);
      if (t % 240 === 40) a.move(t, 800 + (t - 1000) / 10, 500);
    }
    for (let t = 5000; t < 7400; t += 60) a.at(t, 'wheel', 120, 1, true);
    a.tap(6000, 'KeyJ', 80);
  }),
  // Keys the adapter gives the tail: the tip reaches over the board's front edge, taps, holds, moves between keys,
  // lingers after a release and swings back; paws typing alongside.
  timeline('tail', { seed: 26, end: 7000 }, (a) => {
    a.tap(300, 'KeyF', 80);
    a.tap(600, 'Enter', 120, true);
    a.tap(1000, 'Backslash', 90, true);
    a.tap(1150, 'Enter', 90, true);
    a.tap(1500, 'KeyJ', 80);
    a.down(2000, 'Space', true);
    a.tap(2300, 'KeyD', 80);
    a.up(2900, 'Space');
    a.tap(4000, 'Quote', 100, true);
  }),
  // Moods (cross while typing, boop and its sneeze, dizzy, chin), petting with and without a side, privacy, pause.
  timeline('moods', { seed: 24, end: 23000 }, (a) => {
    a.at(50, 'lookAt', -0.5, 0.1);
    a.at(500, 'setMood', 'cross', 2000);
    for (let i = 0; i < 5; i++) a.tap(700 + i * 160, i % 2 ? 'KeyS' : 'KeyL', 70);
    a.at(3000, 'setMood', 'boop', 1500);
    a.at(5000, 'setMood', 'dizzy', 2500);
    a.at(8000, 'setMood', 'chin', 3000);
    a.at(12000, 'pet', 2000, -1);
    a.at(13000, 'releasePet');
    a.at(15000, 'pet', 1500);
    a.at(18000, 'setMood', 'cross');
    a.at(20000, 'setMood', null);
    a.down(20200, 'KeyF');
    a.at(20500, 'setSecure', true);
    a.at(21500, 'setSecure', false);
    a.at(22000, 'pause', true);
    a.at(22600, 'pause', false);
  }),
  // Every option the behaviour core sends: everywhere (off clears the pointer and lookAt is ignored), leftMouse
  // (board offset, mouse side, the mouse paw), showMouse (gates the mouse paw), showKeyboard, showTail, boardColor,
  // fpsCap, keyLabels.
  timeline('options', { seed: 27, end: 14000 }, (a) => {
    for (let i = 0; i < 10; i++) a.at(200 + i * 50, 'lookAt', 0.6 - i * 0.02, -0.4);
    a.at(1500, 'setOptions', { everywhere: false });
    for (let i = 0; i < 10; i++) a.at(2000 + i * 50, 'lookAt', -0.7, 0.5);
    a.at(3200, 'setOptions', { everywhere: true });
    for (let i = 0; i < 10; i++) a.at(3500 + i * 50, 'lookAt', -0.7 + i * 0.03, 0.5);
    for (let i = 0; i < 8; i++) a.tap(5200 + i * 110, i % 2 ? 'KeyF' : 'KeyJ', 60);
    a.at(6000, 'setOptions', { leftMouse: true, keyLabels: false });
    for (let i = 0; i < 20; i++) a.move(6100 + i * 70, 600 + i * 9, 400 - i * 5);
    a.tap(6900, 'Space', 70);
    a.tap(7100, 'KeyA', 60);
    a.tap(7250, 'KeyL', 60);
    a.at(8000, 'setOptions', { showMouse: false });
    for (let i = 0; i < 10; i++) a.move(8100 + i * 70, 700 - i * 9, 420);
    a.tap(8500, 'Space', 70);
    a.at(9000, 'setOptions', { showKeyboard: false });
    for (let i = 0; i < 4; i++) a.tap(9200 + i * 120, i % 2 ? 'KeyD' : 'KeyK', 60);
    a.at(9800, 'setOptions', { showTail: false, boardColor: '#335577' });
    a.at(10500, 'setOptions', { showKeyboard: true, showMouse: true, showTail: true, leftMouse: false, boardColor: '', keyLabels: true });
    a.at(11000, 'setOptions', { fpsCap: 30 });
    for (let i = 0; i < 10; i++) a.tap(11200 + i * 130, i % 2 ? 'KeyS' : 'KeyU', 60);
    for (let i = 0; i < 10; i++) a.move(12800 + i * 60, 500 + i * 7, 380);
  }),
  // Privacy (setSecure): held keys and holds released, lids shut, no glass run, no pounce or stretch, no chin hearts;
  // then off again: the pounce and the glass come back.
  timeline('privacy', { seed: 28, end: 16000 }, (a) => {
    for (let i = 0; i < 6; i++) a.tap(300 + i * 140, i % 2 ? 'KeyH' : 'KeyE', 60);
    a.down(1500, 'KeyJ');
    a.down(1550, 'KeyF');
    a.at(3000, 'setSecure', true);
    a.at(5000, 'idleScene', 'keyboard', 18000); // refused: secure
    a.up(3400, 'KeyJ');
    a.up(3450, 'KeyF');
    for (let t = 4000; t < 5200; t += 60) a.at(t, 'wheel', -120, -1, false);
    for (let i = 0; i < 12; i++) a.at(6000 + i * 40, 'lookAt', 0.5 - i * 0.04, -0.2);
    a.at(7000, 'setMood', 'chin', 1500);
    a.at(9000, 'setSecure', false);
    for (let i = 0; i < 12; i++) a.at(12500 + i * 40, 'lookAt', 0.5 - i * 0.04, -0.2);
    for (let t = 14000; t < 15000; t += 60) a.at(t, 'wheel', -120, -1, false);
  }),
  // prefers-reduced-motion: no loaf, breath, sneeze, wobble, spiral, ear twitch, pounce or stretch; glass paws
  // without the swing.
  timeline('reduced', { seed: 29, end: 24000, reducedMotion: true }, (a) => {
    a.at(10, 'setOptions', { sleepMs: 5000 });
    for (let i = 0; i < 6; i++) a.tap(300 + i * 160, i % 2 ? 'KeyD' : 'KeyK', 70);
    a.at(4000, 'idleScene', 'butterfly', 18000); // refused: reduced motion
    a.at(9000, 'wake');
    a.at(9500, 'setMood', 'boop', 1200);
    a.at(11000, 'setMood', 'dizzy', 2000);
    for (let i = 0; i < 12; i++) a.at(14000 + i * 40, 'lookAt', 0.5 - i * 0.04, -0.2);
    for (let t = 16000; t < 18000; t += 60) a.at(t, 'wheel', -120, -1, false);
    a.at(19000, 'setMood', 'cross', 1500);
    for (let i = 0; i < 6; i++) a.tap(21000 + i * 160, i % 2 ? 'KeyS' : 'KeyL', 70);
  }),
  // The collar plane (collarPaint on and off): at the strap's front, following the body's lean, the loaf of a short
  // sleep and the wake bounce.
  timeline('collar', { seed: 31, end: 12000, probes: [1000, 3200, 8500] }, (a) => {
    a.at(10, 'setOptions', { sleepMs: 5000 });
    a.at(500, 'setOptions', { collarPaint: true });
    for (let i = 0; i < 8; i++) a.tap(700 + i * 120, i % 2 ? 'KeyA' : 'KeyP', 60);
    for (let i = 0; i < 10; i++) a.move(1800 + i * 60, 400 + i * 30, 420);
    a.at(3000, 'setOptions', { collarPaint: false });
    a.at(3500, 'setOptions', { collarPaint: true });
    // A new name glints and kicks the tag; the chain strap changes the band on the body.
    a.at(5000, 'setOptions', { collarPaint: { name: 'Mochi', strap: 'chain', material: 'gold' } });
    a.at(9500, 'wake');
    for (let i = 0; i < 6; i++) a.tap(10500 + i * 120, i % 2 ? 'KeyQ' : 'KeyM', 60);
  }),
  // The trackpad (setPadSource and the frames padSource() returns): the pad replaces the mouse, the toy mouse and the
  // paw follow the finger, contacts and the click mark show, a press tints the glass; then the mouse comes back.
  timeline('pad', { seed: 32, end: 9000 }, (a) => {
    a.at(300, 'setPadSource', true);
    for (let i = 0; i < 40; i++) {
      const t = 600 + i * 60, x = 0.2 + 0.6 * (i / 39), y = 0.3 + 0.3 * Math.sin(i / 6);
      const contacts = i % 10 < 6 ? [{ x, y }] : [{ x, y }, { x: x + 0.1, y: y + 0.15 }];
      const click = i >= 20 && i < 26 ? { x: 0.5, y: 0.5, scale: 0.6 + (i - 20) * 0.1, opacity: 1 - (i - 20) * 0.15 } : null;
      a.at(t, 'padFrame', { x, y, pressed: i >= 20 && i < 24, contacts, click });
      a.move(t, 600 + i * 8, 420);
    }
    a.press(1800, 'left');
    a.release(2000, 'left');
    a.at(3200, 'padFrame', null);
    a.move(3300, 700, 420);
    a.tap(4000, 'KeyF', 60);
    a.at(5000, 'setPadSource', false);
    for (let i = 0; i < 10; i++) a.move(5200 + i * 60, 600 + i * 10, 420);
    a.at(6500, 'setPadSource', true);
    a.at(6600, 'padFrame', { x: 0.7, y: 0.4, pressed: false, contacts: [{ x: 0.7, y: 0.4 }], click: null });
    for (let i = 0; i < 6; i++) a.move(6700 + i * 60, 650, 420 + i * 5);
  }),
  // The keyboard push scene (idleScene): a short one (3 nudges, the hard push, the fall off the frame, the peer and
  // the look back) leaves the keyboard away until idleScene(null); one started while typing is still hot and one cut
  // short by a key end at once with the keyboard home.
  timeline('scene-kb', { seed: 33, end: 34000 }, (a) => {
    a.tap(200, 'KeyF', 60);
    a.at(1000, 'idleScene', 'keyboard', 18000);
    a.at(4000, 'idleScene', 'keyboard', 18000);
    a.at(25000, 'idleScene', null);
    a.at(26500, 'idleScene', 'keyboard', 18000);
    a.tap(32000, 'KeyJ', 60);
  }),
  // A long keyboard push (strokes out and back before the nudges) with the mouse on the left, so it goes left.
  timeline('scene-kb-long', { seed: 34, end: 36000 }, (a) => {
    a.at(10, 'setOptions', { leftMouse: true });
    a.at(1500, 'idleScene', 'keyboard', 30000);
    a.at(33000, 'idleScene', null);
  }),
  // The butterfly scene: flies in, swats, a perch and the ear flick, out before the end; a second one cut short.
  timeline('butterfly', { seed: 35, end: 32000 }, (a) => {
    a.at(1000, 'idleScene', 'butterfly', 20000);
    a.at(23000, 'idleScene', 'butterfly', 15000);
    a.tap(29000, 'KeyF', 60);
  }),
  // A butterfly that perches on the nose (seed 36): the eyes cross while it sits there.
  timeline('butterfly-nose', { seed: 36, end: 22000 }, (a) => {
    a.at(1000, 'idleScene', 'butterfly', 20000);
  }),
  // Coats (setOptions coat, customCoat and the colour tweaks): every preset, custom coats reaching each paint layer,
  // the pale and dark rules and pickHex's fallbacks, each tweak set and cleared, the toy mouse's body colour, the cap
  // letters, a board colour kept across a coat change, a glass run on a pale coat and the shut lids of a pointed one.
  timeline('coats', { seed: 37, end: 30000 }, (a) => {
    const ids = ['black-green', 'black-blue', 'black-gold', 'orange', 'tabby', 'calico', 'white', 'blue', 'gray-white',
      'orange-white', 'tortie', 'cream', 'custom', 'silver', 'siamese', 'flame-point', 'tuxedo'];
    ids.forEach((id, i) => {
      a.at(200 + i * 300, 'setOptions', { coat: id });
      a.tap(300 + i * 300, i % 2 ? 'KeyF' : 'KeyJ', 60);
    });
    const customs = [
      { fur: '#a0522d', pattern: 'tabby' },
      { fur: '#f8f6ef', pattern: 'calico', spotA: '#d2691e', spotB: '#2f2f2f', eyeLeft: '#3366cc', eyeRight: '#cc9933' },
      { fur: '#e2d6c0', mask: '#4a3020', shut: '#221111', pupilRight: '#331100' },
      { fur: '#333333', pattern: 'bicolor', bib: true, blaze: 0.4, paw: '#ffccdd', leg: '#333333' },
      { fur: '#a08a6c', pattern: 'tabbyWhite', ring: '#4d3d2b', ringWide: true, tail: '#806040', stripe: '#552211' },
      { fur: '#8a7a6a', pattern: 'bicolor', blaze: 0, mask: '#202020', bib: true, white: '#ABCDEF' },
      { fur: '#f0ece0', ring: '#c0a080', eyeLeftBottom: '#112233', pupilLeft: '#330000' },
      { fur: '#0a0a0a', inner: '#ff8899', ear: '#222244', eyeRightBottom: '#00ff00', leg: '#555555' },
      { fur: 'red', eyeLeft: '#12345', pattern: '', blaze: 7 },
    ];
    customs.forEach((c, i) => a.at(5600 + i * 400, 'setOptions', i ? { customCoat: c } : { customCoat: c, coat: 'custom' }));
    // A custom coat sent while another coat is on waits for the coat to switch to it.
    a.at(9400, 'setOptions', { coat: 'tabby' });
    a.at(9600, 'setOptions', { customCoat: { fur: '#336699', pattern: 'calico' } });
    a.at(9900, 'setOptions', { coat: 'custom' });
    a.at(10200, 'setOptions', { coat: 'siamese' });
    const tweaks = [['eyeColor', '#ff0000'], ['eyeColorRight', '#0000ff'], ['earColor', '#00ff00'], ['innerEarColor', '#ff00ff'],
      ['armColor', '#884400'], ['pawColor', '#ffff00'], ['accentColor', '#00ffff'], ['keyColor', '#123456'], ['mouseColor', '#654321']];
    tweaks.forEach(([k, v], i) => {
      a.at(10500 + i * 300, 'setOptions', { [k]: v });
      a.tap(10600 + i * 300, i % 2 ? 'Enter' : 'KeyD', 60);
    });
    a.press(13400, 'middle');
    a.release(13600, 'middle');
    a.at(13800, 'setOptions', { mouseBodyColor: '#223344', capLetters: true });
    a.press(14000, 'left');
    a.release(14200, 'left');
    a.at(14400, 'setOptions', { eyeColor: '', accentColor: '', mouseBodyColor: '' });
    a.tap(14500, 'Enter', 60);
    a.at(14800, 'setOptions', Object.fromEntries(tweaks.map(([k]) => [k, ''])));
    a.tap(14900, 'Backquote', 60);
    a.at(15200, 'setOptions', { boardColor: '#335577', keyColor: '#aa3300' });
    a.at(15500, 'setOptions', { coat: 'tortie', capLetters: false });
    a.tap(15600, 'Enter', 60);
    a.at(15900, 'setOptions', { boardColor: '', keyColor: '', coat: 'cream' });
    a.move(16000, 800, 500);
    for (let t = 16200; t < 17800; t += 60) {
      a.at(t, 'wheel', -120, -1, false);
      if (t % 240 === 40) a.move(t, 800 + (t - 16000) / 10, 500);
    }
    a.at(19000, 'setOptions', { coat: 'flame-point', eyeColorRight: '#00aaff', sleepMs: 5000 });
  }),
  // A butterfly scene on an orange coat (the wings take the colour farthest from the fur), then one on a white coat.
  timeline('butterfly-coat', { seed: 35, end: 32000 }, (a) => {
    a.at(10, 'setOptions', { coat: 'orange' });
    a.at(1000, 'idleScene', 'butterfly', 20000);
    a.at(22500, 'setOptions', { coat: 'white' });
    a.at(23000, 'idleScene', 'butterfly', 8000);
  }),
  // The automatic act pool (autoActs on): an act every 6-14 s while idle, the pounce pushing the next one back,
  // and privacy mode leaving out stretch and tail.
  timeline('autoacts', { seed: 30, end: 60000, options: { autoActs: true } }, (a) => {
    a.tap(200, 'KeyF', 60);
    for (let i = 0; i < 12; i++) a.at(20000 + i * 40, 'lookAt', 0.5 - i * 0.04, -0.2);
    a.at(25000, 'lookAt', 0, 0);
    a.at(35000, 'setSecure', true);
  }),
];
