// 3D cat model imported from a fork of KuroCat. MIT License, Copyright (c) 2026 KuroCat Contributors.
// Generated from cat.js (sha256 8a235736dc550f3e4c36b6c40f2be3be9563cba14b128b45689d02060b6bb5be)
// by scripts/cat3d/import.mjs with names from scripts/cat3d/rename-map.json.
// Commit 1 is generated only (verify with --check); later commits edit this file by hand.

import * as THREE from 'three';
import { frameGap3dMs, POINTER_ONLY_AFTER_MS, RIGHT_PAW_CODES } from './cat3dMap.ts';
import { pushBeats } from './catScenes.ts';
import { drawGlassPaw, GLASS_HOLD_MS, GLASS_SETTLE_MS, stepGlassPaw } from '../cat/glassPaws.ts';
import { createFlight, stepFlight, dodgeFlight, landFlight, leaveFlight, createButterflyMesh } from './butterfly3d.js';

// Camera framing and the pointer-velocity reference width; Task 6 tunes them to the pet window.
export const CAMERA_EYE = new THREE.Vector3(0, 5, 10.2);
export const CAMERA_TARGET = new THREE.Vector3(0, 1.59, 0.45);
export const CAMERA_FOV_WIDE = 29.4;
export const CAMERA_FOV_TALL = 28.6;
export const POINTER_REF_WIDTH = 730;

// K33 mood overlays, drawn like the 2D cat's anger vein, dizzy stars and chin hearts.
const VEIN_SVG = '<svg viewBox="-8.5 -8.5 17 17"><g transform="rotate(-8)" fill="none" stroke-linecap="round"><path stroke="#fbfaf3" stroke-width="5.2" d="M-.86-5.19A5.2 5.2 0 0 1-5.19-.86M5.19-.86A5.2 5.2 0 0 1 .86-5.19M.86 5.19A5.2 5.2 0 0 1 5.19.86M-5.19.86A5.2 5.2 0 0 1-.86 5.19"/><path stroke="#e2483d" stroke-width="2.6" d="M-.86-5.19A5.2 5.2 0 0 1-5.19-.86M5.19-.86A5.2 5.2 0 0 1 .86-5.19M.86 5.19A5.2 5.2 0 0 1 5.19.86M-5.19.86A5.2 5.2 0 0 1-.86 5.19"/></g></svg>';
const STAR_SVG = '<svg viewBox="-11.5 -11.5 23 23"><polygon fill="#ffe14d" stroke="#251d14" stroke-width="1.6" stroke-linejoin="round" points="0,-10 2.59,-3.56 9.51,-3.09 4.19,1.36 5.88,8.09 0,4.4 -5.88,8.09 -4.19,1.36 -9.51,-3.09 -2.59,-3.56"/></svg>';
const HEART_SVG = '<svg viewBox="-11 -9 22 19.5"><path fill="#ffcb52" stroke="#241f1c" stroke-width="1.9" stroke-linejoin="round" d="M0 9C-14.5-1-11-13.5 0-4.5C11-13.5 14.5-1 0 9Z"/></svg>';

export function createCat3d(stageEl, initialOptions = {}) {
  const stage = stageEl;
  let destroyed = false;
  let frameId = 0;
  let followKeys = initialOptions.followKeys === true;
  let lastKeyPressAt = -1000000000;
  let lastFrameAt = -1000000000;
  let frameTimer = 0;
  let paused = false;
  let lastLookAt = -1000000000;
  let secure = false;
  // Colour options over the coat; "" gives the part back to the coat (the accent and mouse to the model's orange).
  const overrides = { eyeColor: "", keyColor: "", mouseColor: "", armColor: "", pawColor: "", eyeColorRight: "", earColor: "", innerEarColor: "", accentColor: "" };
  let coatIndex = 0;
  let mouseBodyColor = new THREE.Color("#fbfbf3");
  let outlineEnabled = initialOptions.outline === true;
  let followEverywhere = initialOptions.everywhere === true;
  // False: the caller plays the small idle acts with playAct, so the random idle-act pool stays off.
  let autoActs = initialOptions.autoActs !== false;
  const prefersReducedMotion = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const clamp = (value, min, max) => Math.max(min, Math.min(max, value));
  const lerp = (start, end, amount) => start + (end - start) * amount;
  const rand = (low, high) => low + Math.random() * (high - low);
  const vec3 = (x, y, z) => new THREE.Vector3(x, y, z);
  let renderer;
  try {
    renderer = new THREE.WebGLRenderer({
      // The scene gets its MSAA in sceneTarget and reaches the canvas as one full-screen quad, so canvas MSAA adds nothing.
      antialias: false,
      alpha: true
    });
  } catch (error) {
    return null;
  }
  renderer.setPixelRatio(Math.min(2, devicePixelRatio || 1));
  stage.appendChild(renderer.domElement);
  const sceneTarget = renderer.capabilities.isWebGL2 && THREE.WebGLMultisampleRenderTarget ? new THREE.WebGLMultisampleRenderTarget(1, 1, {
    samples: 4
  }) : new THREE.WebGLRenderTarget(1, 1);
  const outlineMaterial = new THREE.ShaderMaterial({
    uniforms: {
      map: {
        value: sceneTarget.texture
      },
      px: {
        value: new THREE.Vector2()
      },
      rim: {
        value: new THREE.Color("#f1eee2")
      },
      on: {
        value: 1
      }
    },
    vertexShader: "varying vec2 v; void main() { v = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }",
    fragmentShader: "uniform sampler2D map; uniform vec2 px; uniform vec3 rim; uniform float on; varying vec2 v; void main() { vec4 c = texture2D(map, v); float a = 0.0; for (int i = 0; i < 8; i++) { float k = float(i) * 0.7853982; a = max(a, texture2D(map, v + vec2(cos(k), sin(k)) * px).a); } a *= on; gl_FragColor = vec4(c.rgb + rim * a * (1.0 - c.a), c.a + a * (1.0 - c.a)); }",
    depthTest: false,
    depthWrite: false,
    blending: THREE.NoBlending,
    toneMapped: false
  });
  const outlineScene = new THREE.Scene();
  const outlineCamera = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
  outlineScene.add(new THREE.Mesh(new THREE.PlaneGeometry(2, 2), outlineMaterial));
  let outlineScale = 1;
  let framesRendered = 0;
  // Always through sceneTarget, outline or not: the canvas has no MSAA of its own.
  const renderScene = () => {
    framesRendered += 1;
    const canvasWidth = renderer.domElement.width;
    const canvasHeight = renderer.domElement.height;
    if (sceneTarget.width !== canvasWidth || sceneTarget.height !== canvasHeight) {
      sceneTarget.setSize(canvasWidth, canvasHeight);
    }
    const outlineRadius = outlineScale * renderer.getPixelRatio();
    outlineMaterial.uniforms.on.value = outlineEnabled ? 1 : 0;
    outlineMaterial.uniforms.px.value.set(outlineRadius / canvasWidth, outlineRadius / canvasHeight);
    renderer.setRenderTarget(sceneTarget);
    renderer.render(scene, camera);
    renderer.setRenderTarget(null);
    renderer.render(outlineScene, outlineCamera);
  };
  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(29, 1, 0.1, 100);
  const cameraHome = CAMERA_EYE;
  const cameraFocus = CAMERA_TARGET;
  const basicMaterial = color => new THREE.MeshBasicMaterial({
    color: color
  });
  const backFaceMaterial = color => new THREE.MeshBasicMaterial({
    color: color,
    side: THREE.BackSide
  });
  const offsetMaterial = (color, layer) => new THREE.MeshBasicMaterial({
    color: color,
    polygonOffset: true,
    polygonOffsetFactor: layer * -4,
    polygonOffsetUnits: layer * -4
  });
  const materials = {
    lid: offsetMaterial("#101010", 3),
    blush: basicMaterial("#f08f9c"),
    shut: offsetMaterial("#8b8f86", 1),
    fur: basicMaterial("#101010"),
    patch: basicMaterial("#101010"),
    paw: basicMaterial("#101010"),
    line: backFaceMaterial("#8b8f86"),
    eye: offsetMaterial("#ffffff", 1),
    pupil: offsetMaterial("#0b0b0b", 2),
    whisker: basicMaterial("#f4f4ee"),
    whiskerOut: basicMaterial("#101010"),
    stripe: offsetMaterial("#101010", 1),
    inner: basicMaterial("#101010")
  };
  const floorMaterial = basicMaterial("#e9ebb6");
  const floorEdgeMaterial = basicMaterial("#1c1d1a");
  const floorMesh = new THREE.Mesh(new THREE.BoxGeometry(40, 0.4, 7), floorMaterial);
  floorMesh.position.set(0, -0.2, 1.2);
  scene.add(floorMesh);
  floorMesh.visible = false;
  const floorEdgeMesh = new THREE.Mesh(new THREE.BoxGeometry(40, 0.05, 0.05), floorEdgeMaterial);
  floorEdgeMesh.position.set(0, 0, -2.3);
  scene.add(floorEdgeMesh);
  floorEdgeMesh.visible = false;
  const KEY_ROWS = [[["Backquote", 1, "`"], ["Digit1", 1, "1"], ["Digit2", 1, "2"], ["Digit3", 1, "3"], ["Digit4", 1, "4"], ["Digit5", 1, "5"], ["Digit6", 1, "6"], ["Digit7", 1, "7"], ["Digit8", 1, "8"], ["Digit9", 1, "9"], ["Digit0", 1, "0"], ["Minus", 1, "-"], ["Equal", 1, "="], ["Backspace", 2, "⌫"]], [["Tab", 1.5, "⇥"], ["KeyQ", 1, "Q"], ["KeyW", 1, "W"], ["KeyE", 1, "E"], ["KeyR", 1, "R"], ["KeyT", 1, "T"], ["KeyY", 1, "Y"], ["KeyU", 1, "U"], ["KeyI", 1, "I"], ["KeyO", 1, "O"], ["KeyP", 1, "P"], ["BracketLeft", 1, "["], ["BracketRight", 1, "]"], ["Backslash", 1.5, "\\"]], [["CapsLock", 1.75, "⇪"], ["KeyA", 1, "A"], ["KeyS", 1, "S"], ["KeyD", 1, "D"], ["KeyF", 1, "F"], ["KeyG", 1, "G"], ["KeyH", 1, "H"], ["KeyJ", 1, "J"], ["KeyK", 1, "K"], ["KeyL", 1, "L"], ["Semicolon", 1, ";"], ["Quote", 1, "'"], ["Enter", 2.25, "⏎"]], [["ShiftLeft", 2.25, "⇧"], ["KeyZ", 1, "Z"], ["KeyX", 1, "X"], ["KeyC", 1, "C"], ["KeyV", 1, "V"], ["KeyB", 1, "B"], ["KeyN", 1, "N"], ["KeyM", 1, "M"], ["Comma", 1, ","], ["Period", 1, "."], ["Slash", 1, "/"], ["ShiftRight", 2.75, "⇧"]], /Windows/.test(navigator.userAgent) ? [["ControlLeft", 1.25, "ctrl"], ["MetaLeft", 1.25, "win"], ["AltLeft", 1.25, "alt"], ["Space", 7.5, "space"], ["AltRight", 1.25, "alt"], ["MetaRight", 1.25, "win"], ["ControlRight", 1.25, "ctrl"]] : [["ControlLeft", 1.25, "⌃"], ["AltLeft", 1.25, "⌥"], ["MetaLeft", 1.25, "⌘"], ["Space", 7.5, "space"], ["MetaRight", 1.25, "⌘"], ["AltRight", 1.25, "⌥"], ["ControlRight", 1.25, "⌃"]]];
  const keyGrid = {
    unit: 0.18,
    z0: 0.92,
    x0: 0
  };
  const KEY_TOP_Y = 0.2;
  const KEYBOARD_X = 0.2825;
  const keyboardGroup = new THREE.Group();
  scene.add(keyboardGroup);
  const makeRoundedSlab = (width, length, radius, height) => {
    const slabShape = new THREE.Shape();
    const halfWidth = width / 2;
    const halfLength = length / 2;
    slabShape.moveTo(-halfWidth + radius, -halfLength);
    slabShape.lineTo(halfWidth - radius, -halfLength);
    slabShape.quadraticCurveTo(halfWidth, -halfLength, halfWidth, -halfLength + radius);
    slabShape.lineTo(halfWidth, halfLength - radius);
    slabShape.quadraticCurveTo(halfWidth, halfLength, halfWidth - radius, halfLength);
    slabShape.lineTo(-halfWidth + radius, halfLength);
    slabShape.quadraticCurveTo(-halfWidth, halfLength, -halfWidth, halfLength - radius);
    slabShape.lineTo(-halfWidth, -halfLength + radius);
    slabShape.quadraticCurveTo(-halfWidth, -halfLength, -halfWidth + radius, -halfLength);
    const slabGeometry = new THREE.ExtrudeGeometry(slabShape, {
      depth: height,
      bevelEnabled: false,
      curveSegments: 6
    });
    slabGeometry.rotateX(-Math.PI / 2);
    return slabGeometry;
  };
  const keyboardBase = new THREE.Mesh(makeRoundedSlab(keyGrid.unit * 15 + 0.2, keyGrid.unit * 5 + 0.2, 0.11, 0.1), basicMaterial("#22231f"));
  keyboardBase.position.set(KEYBOARD_X, 0, keyGrid.z0 + keyGrid.unit * 2.5);
  keyboardGroup.add(keyboardBase);
  const keyPalette = {
    plain: new THREE.Color("#fbfbf3"),
    mod: new THREE.Color("#e3dfce"),
    accent: new THREE.Color("#f2b25c")
  };
  const keyLabelMeshes = [];
  const mouseMotion = {
    px: null,
    pz: null,
    at: -1000000000,
    vx: 0,
    vz: 0
  };
  let mouseRange = clamp(+initialOptions.mouseRange || 1, 0.5, 2.5);
  const keyByCode = new Map();
  // Key labels, for keyAt; the caps answer through keyCodesByInstance.
  const keyCodeByMesh = new Map();
  const keyRestColor = new THREE.Color("#fbfbf3");
  const keyGlowColor = new THREE.Color("#b9d36b");
  // One InstancedMesh per key width: 8 draw calls for the 60 caps instead of 60.
  const keyCapCounts = new Map();
  KEY_ROWS.flat().forEach(([, keyWidth]) => keyCapCounts.set(keyWidth, (keyCapCounts.get(keyWidth) || 0) + 1));
  const keyCapsByWidth = new Map();
  // Each caps mesh's key codes by instance id.
  const keyCodesByInstance = new Map();
  keyCapCounts.forEach((count, keyWidth) => {
    // White material: setColorAt's colour multiplies it.
    const caps = new THREE.InstancedMesh(makeRoundedSlab(keyWidth * keyGrid.unit - 0.03, keyGrid.unit - 0.03, 0.035, 0.09).translate(0, -0.045, 0), basicMaterial("#ffffff"), count);
    // three r124 culls an InstancedMesh by one cap's bounds at the board's origin, not by where its instances are.
    caps.frustumCulled = false;
    keyboardGroup.add(caps);
    keyCapsByWidth.set(keyWidth, caps);
    keyCodesByInstance.set(caps, []);
  });
  const keyMatrix = new THREE.Matrix4();
  const keyTint = new THREE.Color();
  // Writes a key's place and colour into its caps mesh, and moves its label along.
  const syncKey = key => {
    key.caps.setMatrixAt(key.index, keyMatrix.makeTranslation(key.x, key.y, key.z));
    key.caps.setColorAt(key.index, key.tint);
    key.caps.instanceMatrix.needsUpdate = true;
    key.caps.instanceColor.needsUpdate = true;
    key.labelMesh.position.set(key.x, key.y + 0.047, key.z);
  };
  KEY_ROWS.forEach((row, rowIndex) => {
    let rowCursor = 0;
    row.forEach(([code, keyWidth, label]) => {
      const keyX = KEYBOARD_X + (7.5 - (rowCursor + keyWidth / 2)) * keyGrid.unit;
      const keyZ = keyGrid.z0 + (4 - rowIndex + 0.5) * keyGrid.unit;
      const baseColor = code === "Enter" || code === "Backquote" ? keyPalette.accent : keyWidth > 1 && code !== "Space" || /^(Alt|Meta|Control)/.test(code) ? keyPalette.mod : keyPalette.plain;
      const caps = keyCapsByWidth.get(keyWidth);
      const key = {
        code: code,
        label: label,
        caps: caps,
        index: keyCodesByInstance.get(caps).push(code) - 1,
        labelMesh: null,
        base: baseColor,
        tint: baseColor.clone(),
        ox: keyX - KEYBOARD_X,
        x: keyX,
        y: 0.145,
        w: keyWidth * keyGrid.unit,
        z: keyZ,
        down: false,
        glow: 0
      };
      keyByCode.set(code, key);
      {
        const labelCanvasWidth = Math.round(Math.max(1, keyWidth) * 96);
        const labelCanvas = document.createElement("canvas");
        labelCanvas.width = labelCanvasWidth;
        labelCanvas.height = 96;
        const labelContext = labelCanvas.getContext("2d");
        const labelText = String(label || "");
        labelContext.fillStyle = "#4a473e";
        labelContext.textAlign = "center";
        labelContext.textBaseline = "middle";
        let fontSize = labelText.length <= 1 ? 62 : labelText.length <= 3 ? 40 : 30;
        labelContext.font = "700 " + fontSize + "px ui-rounded, 'SF Pro Rounded', system-ui, sans-serif";
        while (labelContext.measureText(labelText).width > labelCanvasWidth * 0.86 && fontSize > 14) {
          fontSize -= 2;
          labelContext.font = "700 " + fontSize + "px ui-rounded, system-ui, sans-serif";
        }
        labelContext.fillText(labelText, labelCanvasWidth / 2, 50);
        const labelTexture = new THREE.CanvasTexture(labelCanvas);
        labelTexture.anisotropy = 4;
        const labelMesh = new THREE.Mesh(new THREE.PlaneGeometry(keyWidth * keyGrid.unit - 0.05, keyGrid.unit - 0.05), new THREE.MeshBasicMaterial({
          map: labelTexture,
          transparent: true,
          depthWrite: false
        }));
        labelMesh.rotation.set(-Math.PI / 2, 0, Math.PI);
        labelMesh.renderOrder = 2;
        labelMesh.visible = initialOptions.capLetters === true;
        keyboardGroup.add(labelMesh);
        keyCodeByMesh.set(labelMesh, code);
        keyLabelMeshes.push(labelMesh);
        key.labelMesh = labelMesh;
      }
      syncKey(key);
      rowCursor += keyWidth;
    });
  });
  const mouseRest = vec3(-1.795 + KEYBOARD_X, 0, 1.08);
  const mouseGroup = new THREE.Group();
  mouseGroup.position.copy(mouseRest);
  scene.add(mouseGroup);
  let mousePawSide = "L";
  let mouseSign = 1;
  function setLeftMouse(leftMouse) {
    mouseSign = leftMouse ? -1 : 1;
    mousePawSide = leftMouse ? "R" : "L";
    keyboardBase.position.x = KEYBOARD_X * mouseSign;
    keyByCode.forEach(key => {
      key.x = KEYBOARD_X * mouseSign + key.ox;
      syncKey(key);
    });
    mouseRest.x = (-1.795 + KEYBOARD_X) * mouseSign;
  }
  const pawSideFor = code => RIGHT_PAW_CODES.has(code) ? "R" : "L";
  const mouseBody = new THREE.Mesh(new THREE.SphereGeometry(0.3, 24, 16), basicMaterial("#fbfbf3"));
  mouseBody.scale.set(0.7, 0.42, 1.2);
  mouseBody.position.y = 0.1;
  mouseGroup.add(mouseBody);
  const mouseBodyOutline = new THREE.Mesh(mouseBody.geometry, backFaceMaterial("#1c1d1a"));
  mouseBodyOutline.scale.set(0.77, 0.47, 1.27);
  mouseBodyOutline.position.y = 0.1;
  mouseGroup.add(mouseBodyOutline);
  const mouseSeam = new THREE.Mesh(new THREE.BoxGeometry(0.018, 0.02, 0.16), basicMaterial("#1c1d1a"));
  mouseSeam.position.set(0, 0.215, 0.24);
  mouseGroup.add(mouseSeam);
  const mouseWheel = new THREE.Mesh(new THREE.BoxGeometry(0.04, 0.03, 0.09), basicMaterial("#f2b25c"));
  mouseWheel.position.set(0, 0.222, 0.16);
  mouseGroup.add(mouseWheel);
  const makeButtonCover = isLeft => {
    const cover = new THREE.Mesh(new THREE.SphereGeometry(0.303, 16, 8, isLeft ? Math.PI / 2 : 0, Math.PI / 2, 0, 1.5), mouseWheel.material);
    cover.scale.copy(mouseBody.scale);
    cover.position.y = 0.1;
    cover.visible = false;
    mouseGroup.add(cover);
    return cover;
  };
  const leftButtonCover = makeButtonCover(true);
  const rightButtonCover = makeButtonCover(false);
  // Magic Trackpad in the mouse's place (160 x 114.9 footprint), narrowed from 0.9 so it clears the keyboard base.
  const PAD_WIDTH = 0.64;
  const PAD_DEPTH = PAD_WIDTH * 114.9 / 160;
  const PAD_TOP_Y = 0.034;
  // Moved out from the mouse spot: the keyboard base is taller and hides the pad's inner edge in perspective.
  const PAD_OUTSET = 0.1;
  let padSource = null;
  let pad = null;
  const buildPad = () => {
    const padGroup = new THREE.Group();
    const padEdge = new THREE.Mesh(makeRoundedSlab(PAD_WIDTH, PAD_DEPTH, 0.04, 0.03), basicMaterial("#b2b7bc"));
    const padGlass = new THREE.Mesh(makeRoundedSlab(PAD_WIDTH - 0.024, PAD_DEPTH - 0.024, 0.03, PAD_TOP_Y - 0.03), basicMaterial("#e9ecee"));
    padGlass.position.y = 0.03;
    const dotGeometry = new THREE.CircleGeometry(0.03, 16).rotateX(-Math.PI / 2);
    const dotMaterial = basicMaterial("#9aa0a6");
    const padDots = Array.from({
      length: 5
    }, () => new THREE.Mesh(dotGeometry, dotMaterial));
    // The click mark: a #1555bd ring with white edges (radii as the removed 2D drawClickMark at a 0.06 base radius).
    const ringMaterials = ["#ffffff", "#1555bd"].map(ringColor => new THREE.MeshBasicMaterial({
      color: ringColor,
      transparent: true,
      depthWrite: false
    }));
    const clickMark = new THREE.Group();
    const whiteRing = new THREE.Mesh(new THREE.RingGeometry(0.0345, 0.058, 32).rotateX(-Math.PI / 2), ringMaterials[0]);
    const blueRing = new THREE.Mesh(new THREE.RingGeometry(0.0396, 0.0528, 32).rotateX(-Math.PI / 2), ringMaterials[1]);
    whiteRing.renderOrder = 3;
    blueRing.renderOrder = 4;
    blueRing.position.y = 0.001;
    clickMark.add(whiteRing, blueRing);
    padGroup.add(padEdge, padGlass, ...padDots, clickMark);
    scene.add(padGroup);
    return {
      group: padGroup,
      glass: padGlass,
      dots: padDots,
      clickMark: clickMark,
      ringMaterials: ringMaterials
    };
  };
  // Pad fractions run from the user's top left: the user's left edge is the KeyQ side (+x), the top edge the Digit1 row (+z).
  const setPadPoint = (target, point, y) => target.set((0.5 - clamp(point.x, 0, 1)) * PAD_WIDTH, y, (0.5 - clamp(point.y, 0, 1)) * PAD_DEPTH);
  function updatePad(padFrame) {
    pad.group.position.set(mouseRest.x + Math.sign(mouseRest.x) * PAD_OUTSET, 0, mouseRest.z);
    pad.glass.material.color.setHex(padFrame && padFrame.pressed ? 0xdfe3e5 : 0xe9ecee);
    pad.dots.forEach((dot, index) => {
      const contact = padFrame && padFrame.contacts[index];
      dot.visible = !!contact;
      if (contact) {
        setPadPoint(dot.position, contact, PAD_TOP_Y + 0.002);
      }
    });
    const click = padFrame && padFrame.click;
    pad.clickMark.visible = !!click;
    if (click) {
      setPadPoint(pad.clickMark.position, click, PAD_TOP_Y + 0.003);
      pad.clickMark.scale.setScalar(click.scale);
      pad.ringMaterials.forEach(ringMaterial => ringMaterial.opacity = click.opacity);
    }
    if (padFrame) {
      setPadPoint(mouseGroup.position, padFrame, 0).add(pad.group.position);
    }
  }
  const catGroup = new THREE.Group();
  catGroup.position.set(0, 0, 0.08);
  scene.add(catGroup);
  const makeEllipsoid = (radius, material, scaleX = 1, scaleY = 1, scaleZ = 1) => {
    const ellipsoid = new THREE.Mesh(new THREE.SphereGeometry(radius, 40, 28), material);
    ellipsoid.scale.set(scaleX, scaleY, scaleZ);
    return ellipsoid;
  };
  const addAt = (parent, child, x, y, z) => {
    child.position.set(x, y, z);
    parent.add(child);
    return child;
  };
  const makeProfile = points => {
    const curve = new THREE.SplineCurve(points.map(([x, y]) => new THREE.Vector2(x, y)));
    const samples = curve.getPoints(120);
    return along => {
      let index = 0;
      while (index < samples.length - 2 && samples[index + 1].x < along) {
        index++;
      }
      const lower = samples[index];
      const upper = samples[index + 1];
      const fraction = clamp((along - lower.x) / Math.max(0.000001, upper.x - lower.x), 0, 1);
      return lower.y + (upper.y - lower.y) * fraction;
    };
  };
  const BODY_HEIGHT = 2.5;
  const bodyRadiusX = makeProfile([[0, 0.86], [0.07, 0.9], [0.3, 1], [0.62, 1.03], [0.95, 0.93], [1.3, 0.75], [1.6, 0.58], [1.85, 0.47], [2.02, 0.41], [BODY_HEIGHT, 0.37]]);
  const bodyFrontZ = makeProfile([[0, 0.4], [0.07, 0.43], [0.3, 0.5], [0.6, 0.54], [0.95, 0.52], [1.3, 0.48], [1.6, 0.46], [1.9, 0.42], [2.02, 0.4], [BODY_HEIGHT, 0.36]]);
  const bodyBackZ = makeProfile([[0, -1.14], [0.07, -1.19], [0.3, -1.32], [0.6, -1.38], [0.95, -1.24], [1.3, -1], [1.6, -0.76], [1.9, -0.56], [2.02, -0.5], [BODY_HEIGHT, -0.44]]);
  const bodyRadiusZ = profileY => (bodyFrontZ(profileY) - bodyBackZ(profileY)) / 2;
  const bodyCenterZ = centerY => (bodyFrontZ(centerY) + bodyBackZ(centerY)) / 2;
  const bodyShearGroup = new THREE.Group();
  catGroup.add(bodyShearGroup);
  const bodyGroup = new THREE.Group();
  bodyShearGroup.add(bodyGroup);
  let neckWidth = 1;
  let shoulderWidth = 1;
  let bodyShapeKey = -1;
  const bodyMesh = new THREE.Mesh(new THREE.BufferGeometry(), new THREE.MeshBasicMaterial({
    color: 1052688,
    side: THREE.DoubleSide
  }));
  bodyGroup.add(bodyMesh);
  materials.body = bodyMesh.material;
  function rebuildBodyGeometry() {
    if (bodyShapeKey === neckWidth + shoulderWidth * 100) {
      return;
    }
    bodyShapeKey = neckWidth + shoulderWidth * 100;
    bodyMesh.geometry.dispose();
    bodyMesh.geometry = new THREE.ParametricGeometry(bodySurface, 56, 44);
  }
  // A point of the body mesh (before bodyGroup's scale): aroundT 0.25 is the front, heightT runs up to BODY_HEIGHT.
  function bodySurface(aroundT, heightT, outPoint) {
    const bodyY = heightT * BODY_HEIGHT;
    const angle = aroundT * Math.PI * 2;
    const baseRound = Math.sqrt(1 - (1 - Math.min(1, bodyY / 0.12)) ** 2);
    const widthScale = (1 + (neckWidth - 1) * smoothstep(1.15, 1.95, bodyY)) * (1 + (shoulderWidth - 1) * smoothstep(0.55, 1.4, bodyY) * (1 - smoothstep(1.6, 2.25, bodyY))) * (1 + smoothstep(1.72, 2.2, bodyY) * 0.34);
    const depthScale = 1 + (widthScale / (1 + smoothstep(1.72, 2.2, bodyY) * 0.34) - 1) * 0.3;
    const topTaper = 1 - smoothstep(2.17, 2.46, bodyY) * 0.8;
    return outPoint.set(Math.cos(angle) * bodyRadiusX(bodyY) * widthScale * baseRound * topTaper, bodyY, bodyCenterZ(bodyY) + (1 - topTaper) * 0.1 + Math.sin(angle) * bodyRadiusZ(bodyY) * depthScale * baseRound * topTaper);
  }
  const chestPatch = addAt(bodyGroup, makeEllipsoid(1, materials.patch, 0.3, 0.5, 0.16), 0, 1.22, 0.4);
  const footGroups = [-1, 1].map(footSide => {
    const footGroup = new THREE.Group();
    footGroup.position.set(footSide * 0.6, 0.1, 0.25);
    catGroup.add(footGroup);
    const footOutline = addAt(footGroup, makeEllipsoid(1, materials.line, 0.216, 0.118, 0.325), 0, -0.012, 0.022);
    const footFill = addAt(footGroup, makeEllipsoid(1, materials.paw, 0.2, 0.11, 0.31), 0, 0, 0);
    footFill.renderOrder = 1;
    footOutline.renderOrder = 0;
    return footGroup;
  });
  const HEAD_RADII = [0.86, 0.66, 0.7];
  bodyShearGroup.matrixAutoUpdate = false;
  const headShearGroup = new THREE.Group();
  headShearGroup.matrixAutoUpdate = false;
  bodyShearGroup.add(headShearGroup);
  const headGroup = new THREE.Group();
  headGroup.position.set(0, 2.3, 0.1);
  headShearGroup.add(headGroup);
  // K32: the collar. The strap is painted round the neck on the body texture (collarBand), so the head covers it
  // when the cat looks down. The bell and name tag hang from it: the caller draws them (the 2D CatNameTag2D) into a
  // 160 x 90 box with the strap centre at (80, 14), shown on a plane at the strap's front, its origin at that point.
  const COLLAR_W = 160;
  const COLLAR_H = 90;
  const COLLAR_RES = 3;
  const COLLAR_UNIT = 0.0102;
  const collarCanvas = document.createElement("canvas");
  collarCanvas.width = COLLAR_W * COLLAR_RES;
  collarCanvas.height = COLLAR_H * COLLAR_RES;
  const collarCtx = collarCanvas.getContext("2d");
  const collarTexture = new THREE.CanvasTexture(collarCanvas);
  collarTexture.anisotropy = 4;
  const collarMesh = new THREE.Mesh(new THREE.PlaneGeometry(COLLAR_W * COLLAR_UNIT, COLLAR_H * COLLAR_UNIT).translate(0, (14 - COLLAR_H / 2) * COLLAR_UNIT, 0), new THREE.MeshBasicMaterial({
    map: collarTexture,
    transparent: true,
    depthWrite: false
  }));
  collarMesh.visible = false;
  // Only overCollar sees it, where the canvas is drawn: the general raycasts (overPet, overBody, keyAt) skip it.
  collarMesh.raycast = () => {};
  catGroup.add(collarMesh);
  let collarPaint = null;
  const collarWorldTemp = new THREE.Vector3();
  // heightT of the strap on the body (bodyY / BODY_HEIGHT).
  const COLLAR_BAND_T = 0.72;
  let collarBand = null;
  let paintedCoat = null;
  const COAT_TEXTURE_SIZE = 256;
  const makePaintLayer = () => {
    const paintCanvas = document.createElement("canvas");
    paintCanvas.width = paintCanvas.height = COAT_TEXTURE_SIZE;
    return {
      g: paintCanvas.getContext("2d"),
      t: new THREE.CanvasTexture(paintCanvas)
    };
  };
  const bodyPaint = makePaintLayer();
  const headPaint = makePaintLayer();
  const tailPaint = makePaintLayer();
  materials.body.map = bodyPaint.t;
  materials.head = new THREE.MeshBasicMaterial({
    map: headPaint.t
  });
  materials.tail = basicMaterial("#101010");
  const paintBlob = (blobCtx, centerU, centerV, radiusU, radiusV, blobColor, blobRotation = 0) => {
    blobCtx.fillStyle = blobColor;
    for (const blobWrap of [-1, 0, 1]) {
      blobCtx.beginPath();
      blobCtx.ellipse((centerU + blobWrap) * COAT_TEXTURE_SIZE, (1 - centerV) * COAT_TEXTURE_SIZE, radiusU * COAT_TEXTURE_SIZE, radiusV * COAT_TEXTURE_SIZE, blobRotation, 0, 7);
      blobCtx.fill();
    }
  };
  function paintCoat(coat) {
    const bodyCtx = bodyPaint.g;
    const headCtx = headPaint.g;
    const pattern = coat.pattern || "";
    for (const layerCtx of [bodyCtx, headCtx]) {
      layerCtx.fillStyle = coat.fur;
      layerCtx.fillRect(0, 0, COAT_TEXTURE_SIZE, COAT_TEXTURE_SIZE);
    }
    if (pattern.includes("tabby")) {
      const paintStripe = (stripeCtx, fromU, fromV, toU, toV, halfWidth) => {
        stripeCtx.fillStyle = coat.stripe;
        for (const stripeWrap of [-1, 0, 1]) {
          const startX = (fromU + stripeWrap) * COAT_TEXTURE_SIZE;
          const startY = (1 - fromV) * COAT_TEXTURE_SIZE;
          const endX = (toU + stripeWrap) * COAT_TEXTURE_SIZE;
          const endY = (1 - toV) * COAT_TEXTURE_SIZE;
          const midX = (startX + endX) / 2;
          const midY = (startY + endY) / 2;
          const strokeLength = Math.hypot(endX - startX, endY - startY);
          const bulgeX = -(endY - startY) / strokeLength * halfWidth * COAT_TEXTURE_SIZE;
          const bulgeY = (endX - startX) / strokeLength * halfWidth * COAT_TEXTURE_SIZE;
          stripeCtx.beginPath();
          stripeCtx.moveTo(startX, startY);
          stripeCtx.quadraticCurveTo(midX + bulgeX, midY + bulgeY, endX, endY);
          stripeCtx.quadraticCurveTo(midX - bulgeX * 0.9, midY - bulgeY * 0.9, startX, startY);
          stripeCtx.fill();
        }
      };
      const ribStripes = [[0.2, 0.17, 0.05], [0.285, 0.1, 0.03], [0.37, 0.19, 0.06], [0.455, 0.12, 0.035], [0.54, 0.16, 0.05], [0.62, 0.09, 0.03]];
      for (const [ribV, ribReachU, ribDropV] of ribStripes) {
        paintStripe(bodyCtx, 0.86, ribV + 0.02, 0.86 + ribReachU + 0.12, ribV - ribDropV, 0.02);
        paintStripe(bodyCtx, 0.64, ribV + 0.02, 0.64 - ribReachU - 0.12, ribV - ribDropV, 0.02);
      }
      paintStripe(bodyCtx, 0.75, 0.12, 0.75, 0.7, 0.02);
      paintStripe(headCtx, 0.75, 0.35, 0.75, 0.85, 0.022);
      paintStripe(headCtx, 0.68, 0.45, 0.62, 0.72, 0.016);
      paintStripe(headCtx, 0.82, 0.45, 0.88, 0.72, 0.016);
    }
    if (pattern.includes("calico")) {
      paintBlob(bodyCtx, 0.04, 0.42, 0.15, 0.2, coat.patchA);
      paintBlob(bodyCtx, 0.56, 0.22, 0.13, 0.13, coat.patchB);
      paintBlob(bodyCtx, 0.78, 0.5, 0.16, 0.22, coat.patchB);
      paintBlob(bodyCtx, 0.5, 0.56, 0.1, 0.12, coat.patchA);
      paintBlob(headCtx, 0.11, 0.7, 0.13, 0.24, coat.patchA, 0.3);
      paintBlob(headCtx, 0.42, 0.72, 0.11, 0.22, coat.patchB, -0.3);
      paintBlob(headCtx, 0.75, 0.5, 0.2, 0.3, coat.patchB);
    }
    if (pattern.includes("points")) {
      const maskColor = new THREE.Color(coat.mask);
      const maskRgb = Math.round(maskColor.r * 255) + "," + Math.round(maskColor.g * 255) + "," + Math.round(maskColor.b * 255);
      // A bicolor mask (the app's ragdoll) caps the whole upper head, as in 2D; the bicolor blaze then carves its white V.
      if (pattern.includes("bicolor")) {
        const capGradient = headCtx.createLinearGradient(0, (1 - 0.48) * COAT_TEXTURE_SIZE, 0, (1 - 0.36) * COAT_TEXTURE_SIZE);
        capGradient.addColorStop(0, "rgba(" + maskRgb + ",1)");
        capGradient.addColorStop(1, "rgba(" + maskRgb + ",0)");
        headCtx.fillStyle = capGradient;
        headCtx.fillRect(0, 0, COAT_TEXTURE_SIZE, (1 - 0.36) * COAT_TEXTURE_SIZE);
      }
      for (const maskWrap of pattern.includes("bicolor") ? [] : [-1, 0, 1]) {
        headCtx.save();
        headCtx.translate((0.25 + maskWrap) * COAT_TEXTURE_SIZE, COAT_TEXTURE_SIZE * 0.5349999999999999);
        headCtx.scale(COAT_TEXTURE_SIZE * 0.18, COAT_TEXTURE_SIZE * 0.24);
        const maskGradient = headCtx.createRadialGradient(0, 0, 0, 0, 0, 1);
        maskGradient.addColorStop(0, "rgba(" + maskRgb + ",1)");
        maskGradient.addColorStop(0.62, "rgba(" + maskRgb + ",1)");
        maskGradient.addColorStop(1, "rgba(" + maskRgb + ",0)");
        headCtx.fillStyle = maskGradient;
        headCtx.beginPath();
        headCtx.arc(0, 0, 1, 0, 7);
        headCtx.fill();
        headCtx.restore();
      }
    }
    if (pattern.includes("bicolor")) {
      const toPixelX = pixelU => pixelU * COAT_TEXTURE_SIZE;
      const toPixelY = pixelV => (1 - pixelV) * COAT_TEXTURE_SIZE;
      const seededRandom = (() => {
        let randomSeed = 7;
        return () => (randomSeed = randomSeed * 16807 % 2147483647) / 2147483647;
      })();
      const ellipsePoint = ellipseAngle => [0.25 + Math.cos(ellipseAngle) * 0.15, 0.28 + Math.sin(ellipseAngle) * 0.38];
      const bezierPoint = (startPoint, controlA, controlB, endPoint, bezierRatio) => {
        const bezierRemaining = 1 - bezierRatio;
        return [0, 1].map(axis => bezierRemaining * bezierRemaining * bezierRemaining * startPoint[axis] + bezierRemaining * 3 * bezierRemaining * bezierRatio * controlA[axis] + bezierRemaining * 3 * bezierRatio * bezierRatio * controlB[axis] + bezierRatio * bezierRatio * bezierRatio * endPoint[axis]);
      };
      const blazeWidth = coat.blaze ?? 1;
      const patchLeftEdge = [[0.25, 0.715], [0.17, 0.715], [0.09, 0.5], [0.04, 0.02]].map(([u, v]) => [0.25 + (u - 0.25) * blazeWidth, v]);
      const patchRightEdge = [[0.25, 0.715], [0.33, 0.715], [0.41, 0.5], [0.46, 0.02]].map(([u, v]) => [0.25 + (u - 0.25) * blazeWidth, v]);
      for (const shadowCtx of [bodyCtx, headCtx]) {
        shadowCtx.save();
        shadowCtx.shadowColor = coat.patch;
        shadowCtx.shadowBlur = COAT_TEXTURE_SIZE * 0.03;
        shadowCtx.fillStyle = coat.patch;
      }
      bodyCtx.beginPath();
      bodyCtx.ellipse(toPixelX(0.25), toPixelY(0.28), COAT_TEXTURE_SIZE * 0.15, COAT_TEXTURE_SIZE * 0.38, 0, 0, 7);
      bodyCtx.fill();
      if (blazeWidth > 0) {
        headCtx.beginPath();
        headCtx.moveTo(toPixelX(patchLeftEdge[0][0]), toPixelY(patchLeftEdge[0][1]));
        headCtx.bezierCurveTo(toPixelX(patchLeftEdge[1][0]), toPixelY(patchLeftEdge[1][1]), toPixelX(patchLeftEdge[2][0]), toPixelY(patchLeftEdge[2][1]), toPixelX(patchLeftEdge[3][0]), toPixelY(patchLeftEdge[3][1]));
        headCtx.lineTo(toPixelX(patchRightEdge[3][0]), toPixelY(patchRightEdge[3][1]));
        headCtx.bezierCurveTo(toPixelX(patchRightEdge[2][0]), toPixelY(patchRightEdge[2][1]), toPixelX(patchRightEdge[1][0]), toPixelY(patchRightEdge[1][1]), toPixelX(patchRightEdge[0][0]), toPixelY(patchRightEdge[0][1]));
        headCtx.fill();
      }
      for (const restoreCtx of [bodyCtx, headCtx]) {
        restoreCtx.restore();
      }
    }
    if (collarBand) {
      const bandY = (1 - COLLAR_BAND_T) * COAT_TEXTURE_SIZE;
      bodyCtx.fillStyle = "rgba(0,0,0,0.26)";
      bodyCtx.fillRect(0, bandY - 3, COAT_TEXTURE_SIZE, 7.5);
      bodyCtx.fillStyle = collarBand.edge;
      bodyCtx.fillRect(0, bandY - 3.5, COAT_TEXTURE_SIZE, 7);
      bodyCtx.fillStyle = collarBand.color;
      bodyCtx.fillRect(0, bandY - 2.3, COAT_TEXTURE_SIZE, 4.6);
    }
    paintedCoat = coat;
    bodyPaint.t.needsUpdate = headPaint.t.needsUpdate = true;
    if (coat.ring) {
      // K42: rings where the 2D tail has them (v is the tail curve's t): four wide bands, or thin lines.
      const tailCtx = tailPaint.g;
      tailCtx.fillStyle = coat.tail || coat.fur;
      tailCtx.fillRect(0, 0, COAT_TEXTURE_SIZE, COAT_TEXTURE_SIZE);
      tailCtx.fillStyle = coat.ring;
      const rings = coat.ringWide ? [0.18, 0.4, 0.62, 0.84].map(ringFrom => [ringFrom, ringFrom + 0.1]) : [0.24, 0.44, 0.64, 0.82].map(ringAt => [ringAt - 0.015, ringAt + 0.015]);
      for (const [ringFrom, ringTo] of rings) {
        tailCtx.fillRect(0, (1 - ringTo) * COAT_TEXTURE_SIZE, COAT_TEXTURE_SIZE, (ringTo - ringFrom) * COAT_TEXTURE_SIZE);
      }
      tailPaint.t.needsUpdate = true;
      materials.tail.map = tailPaint.t;
      materials.tail.color.set("#ffffff");
    } else {
      materials.tail.map = null;
      materials.tail.color.set(coat.tail || coat.fur);
    }
    // r124 rebuilds the shader for a map that comes or goes only on needsUpdate.
    materials.tail.needsUpdate = true;
  }
  addAt(headGroup, makeEllipsoid(1, materials.head, HEAD_RADII[0], HEAD_RADII[1], HEAD_RADII[2]), 0, 0, 0);
  const tongue = addAt(headGroup, makeEllipsoid(1, new THREE.MeshBasicMaterial({
    color: "#f08a98"
  }), 0.06, 0.085, 0.04), 0.02, -0.36, 0.6);
  tongue.visible = false;
  const chinPatch = addAt(headGroup, makeEllipsoid(1, materials.patch, 0.13, 0.08, 0.1), 0, -0.4, 0.5);
  for (const materialName of ["eye", "pupil", "stripe", "inner"]) {
    materials[materialName].side = THREE.DoubleSide;
  }
  const earProfile = makeProfile([[0, 0.3], [0.12, 0.285], [0.32, 0.22], [0.48, 0.13], [0.56, 0.062], [0.588, 0]]);
  const EAR_HEIGHT = 0.588;
  const EAR_DEPTH = 0.5;
  const earGeometry = new THREE.LatheGeometry(Array.from({
    length: 29
  }, (unusedItem, step) => new THREE.Vector2(Math.max(0, earProfile(step / 28 * EAR_HEIGHT)), step / 28 * EAR_HEIGHT)), 32);
  const innerEarGeometry = new THREE.ParametricGeometry((acrossT, earT, earOutPoint) => {
    const earY = lerp(0.1, 0.47, earT);
    const earRadius = earProfile(earY);
    const sweepAngle = (acrossT - 0.5) * 2 * 0.72 * Math.sqrt(Math.max(0, 1 - earT ** 5)) * (0.72 + Math.min(1, earT * 6) * 0.28);
    earOutPoint.set(earRadius * Math.sin(sweepAngle), earY, earRadius * Math.cos(sweepAngle) * EAR_DEPTH + 0.007);
  }, 20, 28);
  const earPivots = [-1, 1].map(earSide => {
    const earPivot = new THREE.Group();
    earPivot.position.set(earSide * 0.46, 0.3, -0.04);
    earPivot.rotation.z = -earSide * 0.24;
    headGroup.add(earPivot);
    materials.ear = materials.ear || new THREE.MeshBasicMaterial({
      color: 1052688,
      side: THREE.DoubleSide
    });
    const earOuter = new THREE.Mesh(earGeometry, materials.ear);
    earOuter.scale.z = EAR_DEPTH;
    earPivot.add(earOuter);
    const earInner = new THREE.Mesh(innerEarGeometry, materials.inner);
    earInner.renderOrder = 3;
    earPivot.add(earInner);
    return earPivot;
  });
  const DISC_RINGS = 6;
  const DISC_SEGMENTS = 32;
  function makeFaceDisc(discMaterial, discOrder) {
    const discGeometry = new THREE.BufferGeometry();
    const discIndices = [];
    discGeometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array((1 + DISC_RINGS * DISC_SEGMENTS) * 3), 3));
    for (let i = 0; i < DISC_SEGMENTS; i++) {
      discIndices.push(0, 1 + i, 1 + (i + 1) % DISC_SEGMENTS);
    }
    for (let j = 0; j < DISC_RINGS - 1; j++) {
      for (let k = 0; k < DISC_SEGMENTS; k++) {
        const currIndex = 1 + j * DISC_SEGMENTS + k;
        const currNextIndex = 1 + j * DISC_SEGMENTS + (k + 1) % DISC_SEGMENTS;
        const outerIndex = currIndex + DISC_SEGMENTS;
        const outerNextIndex = currNextIndex + DISC_SEGMENTS;
        discIndices.push(currIndex, outerIndex, currNextIndex, currNextIndex, outerIndex, outerNextIndex);
      }
    }
    discGeometry.setIndex(discIndices);
    const disc = new THREE.Mesh(discGeometry, discMaterial);
    disc.renderOrder = discOrder;
    disc.frustumCulled = false;
    headGroup.add(disc);
    return disc;
  }
  const placeOnHeadSurface = (x, y, z, lift, positions, vertexIndex) => {
    const fitScale = 1 / Math.sqrt((x / HEAD_RADII[0]) ** 2 + (y / HEAD_RADII[1]) ** 2 + (z / HEAD_RADII[2]) ** 2);
    x *= fitScale;
    y *= fitScale;
    z *= fitScale;
    const normalX = x / HEAD_RADII[0] ** 2;
    const normalY = y / HEAD_RADII[1] ** 2;
    const normalZ = z / HEAD_RADII[2] ** 2;
    const normalLength = Math.hypot(normalX, normalY, normalZ);
    positions.setXYZ(vertexIndex, x + normalX / normalLength * lift, y + normalY / normalLength * lift, z + normalZ / normalLength * lift);
  };
  function placeDecal(decalMesh, centerX, centerY, radiusX, radiusY, rotation, lift) {
    centerX = clamp(centerX, -0.78, 0.78);
    centerY = clamp(centerY, -0.58, 0.58);
    const positionAttr = decalMesh.geometry.attributes.position;
    const depthRatioSq = Math.max(0.03, 1 - (centerX / HEAD_RADII[0]) ** 2 - (centerY / HEAD_RADII[1]) ** 2);
    const centerZ = HEAD_RADII[2] * Math.sqrt(depthRatioSq);
    let tangentUx = 1;
    let tangentUz = -(centerX / HEAD_RADII[0] ** 2) / (centerZ / HEAD_RADII[2] ** 2);
    let tangentULength = Math.hypot(tangentUx, tangentUz);
    tangentUx /= tangentULength;
    tangentUz /= tangentULength;
    let tangentVy = 1;
    let tangentVz = -(centerY / HEAD_RADII[1] ** 2) / (centerZ / HEAD_RADII[2] ** 2);
    let tangentVLength = Math.hypot(tangentVy, tangentVz);
    tangentVy /= tangentVLength;
    tangentVz /= tangentVLength;
    const cosRotation = Math.cos(rotation);
    const sinRotation = Math.sin(rotation);
    placeOnHeadSurface(centerX, centerY, centerZ, lift, positionAttr, 0);
    for (let ring = 1; ring <= DISC_RINGS; ring++) {
      for (let segment = 0; segment < DISC_SEGMENTS; segment++) {
        const segmentAngle = segment / DISC_SEGMENTS * Math.PI * 2;
        const ellipseX = Math.cos(segmentAngle) * radiusX * ring / DISC_RINGS;
        const ellipseY = Math.sin(segmentAngle) * radiusY * ring / DISC_RINGS;
        const localU = ellipseX * cosRotation - ellipseY * sinRotation;
        const localV = ellipseX * sinRotation + ellipseY * cosRotation;
        placeOnHeadSurface(centerX + tangentUx * localU, centerY + tangentVy * localV, centerZ + tangentUz * localU + tangentVz * localV, lift, positionAttr, 1 + (ring - 1) * DISC_SEGMENTS + segment);
      }
    }
    positionAttr.needsUpdate = true;
  }
  materials.mouth = offsetMaterial("#d8667c", 2);
  const mouthMesh = makeFaceDisc(materials.mouth, 4);
  mouthMesh.visible = false;
  materials.eye2 = materials.eye.clone();
  materials.pupil2 = materials.pupil.clone();
  const eyes = [-1, 1].map(sideSign => ({
    s: sideSign,
    iris: makeFaceDisc(sideSign < 0 ? materials.eye : materials.eye2, 3),
    pupil: makeFaceDisc(sideSign < 0 ? materials.pupil : materials.pupil2, 4),
    lid: makeFaceDisc(materials.lid, 5),
    blush: makeFaceDisc(materials.blush, 2)
  }));
  // Iris colours live in the discs' vertex colours (paintIris); the eye materials stay white.
  for (const eye of eyes) {
    eye.iris.geometry.setAttribute("color", new THREE.BufferAttribute(new Float32Array((1 + DISC_RINGS * DISC_SEGMENTS) * 3), 3));
  }
  materials.eye.vertexColors = materials.eye2.vertexColors = true;
  const irisTopColor = new THREE.Color();
  const irisBottomColor = new THREE.Color();
  const irisBlendColor = new THREE.Color();
  function paintIris(index, topHex, bottomHex) {
    irisTopColor.set(topHex);
    irisBottomColor.set(bottomHex);
    const colorAttr = eyes[index].iris.geometry.attributes.color;
    irisBlendColor.copy(irisTopColor).lerp(irisBottomColor, 0.5);
    colorAttr.setXYZ(0, irisBlendColor.r, irisBlendColor.g, irisBlendColor.b);
    for (let ring = 1; ring <= DISC_RINGS; ring++) {
      for (let segment = 0; segment < DISC_SEGMENTS; segment++) {
        // Positive sine is the top of the disc (see placeDecal).
        irisBlendColor.copy(irisTopColor).lerp(irisBottomColor, (1 - Math.sin(segment / DISC_SEGMENTS * Math.PI * 2) * ring / DISC_RINGS) / 2);
        colorAttr.setXYZ(1 + (ring - 1) * DISC_SEGMENTS + segment, irisBlendColor.r, irisBlendColor.g, irisBlendColor.b);
      }
    }
    colorAttr.needsUpdate = true;
  }
  // K33 dizzy: an Archimedean spiral (as drawDizzySpiralEye in 2D) over each iris, mirrored on the left eye, turned by the texture's rotation.
  const spiralCanvas = document.createElement("canvas");
  spiralCanvas.width = spiralCanvas.height = 128;
  {
    const spiralContext = spiralCanvas.getContext("2d");
    spiralContext.strokeStyle = "#0e0e10";
    spiralContext.lineWidth = 10.5;
    spiralContext.lineCap = spiralContext.lineJoin = "round";
    spiralContext.beginPath();
    for (let i = 0; i <= 120; i++) {
      const spiralT = i / 120;
      const spiralAngle = spiralT * 2.25 * Math.PI * 2;
      spiralContext.lineTo(64 + Math.cos(spiralAngle) * spiralT * 55, 64 + Math.sin(spiralAngle) * spiralT * 55);
    }
    spiralContext.stroke();
  }
  const spiralTexture = new THREE.CanvasTexture(spiralCanvas);
  spiralTexture.center.set(0.5, 0.5);
  materials.spiral = offsetMaterial("#ffffff", 2);
  materials.spiral.map = spiralTexture;
  materials.spiral.transparent = true;
  materials.spiral.side = THREE.DoubleSide;
  for (const eye of eyes) {
    eye.spiral = makeFaceDisc(materials.spiral, 4);
    eye.spiral.visible = false;
    const spiralUv = new Float32Array((1 + DISC_RINGS * DISC_SEGMENTS) * 2).fill(0.5);
    for (let ring = 1; ring <= DISC_RINGS; ring++) {
      for (let segment = 0; segment < DISC_SEGMENTS; segment++) {
        const segmentAngle = segment / DISC_SEGMENTS * Math.PI * 2;
        const uvIndex = (1 + (ring - 1) * DISC_SEGMENTS + segment) * 2;
        spiralUv[uvIndex] = 0.5 + eye.s * Math.cos(segmentAngle) * ring / DISC_RINGS / 2;
        spiralUv[uvIndex + 1] = 0.5 + Math.sin(segmentAngle) * ring / DISC_RINGS / 2;
      }
    }
    eye.spiral.geometry.setAttribute("uv", new THREE.BufferAttribute(spiralUv, 2));
  }
  const foreheadStripes = [-0.2, 0, 0.2].map(stripeX => ({
    x: stripeX,
    mesh: makeFaceDisc(materials.stripe, 2)
  }));
  const whiskers = [];
  for (const sideSign of [-1, 1]) {
    for (let i = 0; i < 3; i++) {
      const pivot = new THREE.Group();
      headGroup.add(pivot);
      const whiskerPoints = new THREE.QuadraticBezierCurve3(vec3(0, 0, 0), vec3(sideSign * 0.24, 0.005, 0), vec3(sideSign * 0.44, -0.075, 0)).getPoints(14);
      pivot.add(new THREE.Mesh(new THREE.TubeGeometry(new THREE.CatmullRomCurve3(whiskerPoints.slice(0, 7)), 8, 0.008, 5), materials.whisker));
      pivot.add(new THREE.Mesh(new THREE.TubeGeometry(new THREE.CatmullRomCurve3(whiskerPoints.slice(6)), 10, 0.008, 5), materials.whiskerOut));
      whiskers.push({
        s: sideSign,
        i: i,
        pivot: pivot
      });
    }
  }
  const TUBE_STEPS = 48;
  const TUBE_SIDES = 14;
  const TUBE_CAP_STEPS = 5;
  const TUBE_ROWS = TUBE_STEPS + 1 + TUBE_CAP_STEPS;
  // Legs and tail: their vertices move every frame, so a raycast needs fresh bounds (see nearestShownHit).
  const tubeMeshes = [];
  function makeTubeMesh(material, renderOrder) {
    const geometry = new THREE.BufferGeometry();
    const indices = [];
    geometry.setAttribute("position", new THREE.BufferAttribute(new Float32Array(TUBE_ROWS * TUBE_SIDES * 3), 3));
    for (let row = 0; row < TUBE_ROWS - 1; row++) {
      for (let col = 0; col < TUBE_SIDES; col++) {
        const vertexIndex = row * TUBE_SIDES + col;
        const nextColIndex = row * TUBE_SIDES + (col + 1) % TUBE_SIDES;
        const nextRowIndex = vertexIndex + TUBE_SIDES;
        const nextRowNextColIndex = nextColIndex + TUBE_SIDES;
        indices.push(vertexIndex, nextColIndex, nextRowIndex, nextColIndex, nextRowNextColIndex, nextRowIndex);
      }
    }
    geometry.setIndex(indices);
    // Static uv for the tail's ring texture: v is the curve's t, base 0 to tip 1; the tip cap's rows stay at 1.
    const uv = new Float32Array(TUBE_ROWS * TUBE_SIDES * 2);
    for (let row = 0; row < TUBE_ROWS; row++) {
      for (let col = 0; col < TUBE_SIDES; col++) {
        uv.set([0.5, Math.min(row / TUBE_STEPS, 1)], (row * TUBE_SIDES + col) * 2);
      }
    }
    geometry.setAttribute("uv", new THREE.BufferAttribute(uv, 2));
    const tubeMesh = new THREE.Mesh(geometry, material);
    tubeMesh.frustumCulled = false;
    tubeMesh.renderOrder = renderOrder;
    tubeMeshes.push(tubeMesh);
    return tubeMesh;
  }
  const tubePoint = vec3(0, 0, 0);
  const tubeTangent = vec3(0, 0, 0);
  const tubeNormal = vec3(0, 0, 0);
  const tubeBinormal = vec3(0, 0, 0);
  function updateTube(tubeMesh, curve, radiusAt, upHint) {
    const positionAttr = tubeMesh.geometry.attributes.position;
    let writeIndex = 0;
    let endRadius = 0;
    for (let row = 0; row < TUBE_ROWS; row++) {
      let radius;
      if (row <= TUBE_STEPS) {
        const curveT = row / TUBE_STEPS;
        curve.getPoint(curveT, tubePoint);
        curve.getTangent(curveT, tubeTangent);
        radius = radiusAt(curveT);
        if (row === TUBE_STEPS) {
          endRadius = radius;
        }
      } else {
        const capAngle = (row - TUBE_STEPS) / TUBE_CAP_STEPS * Math.PI / 2;
        curve.getPoint(1, tubePoint);
        curve.getTangent(1, tubeTangent);
        tubePoint.addScaledVector(tubeTangent, endRadius * Math.sin(capAngle));
        radius = endRadius * Math.cos(capAngle);
      }
      tubeNormal.copy(upHint).addScaledVector(tubeTangent, -upHint.dot(tubeTangent)).normalize();
      tubeBinormal.crossVectors(tubeTangent, tubeNormal);
      for (let col = 0; col < TUBE_SIDES; col++) {
        const ringAngle = col / TUBE_SIDES * Math.PI * 2;
        const normalOffset = Math.cos(ringAngle) * radius;
        const binormalOffset = Math.sin(ringAngle) * radius;
        positionAttr.setXYZ(writeIndex++, tubePoint.x + tubeNormal.x * normalOffset + tubeBinormal.x * binormalOffset, tubePoint.y + tubeNormal.y * normalOffset + tubeBinormal.y * binormalOffset, tubePoint.z + tubeNormal.z * normalOffset + tubeBinormal.z * binormalOffset);
      }
    }
    positionAttr.needsUpdate = true;
  }
  const smoothstep = (edge0, edge1, value) => {
    const ratio = clamp((value - edge0) / (edge1 - edge0), 0, 1);
    return ratio * ratio * (3 - ratio * 2);
  };
  const unitX = vec3(1, 0, 0);
  const unitZ = vec3(0, 0, 1);
  const tailCurve = new THREE.CatmullRomCurve3([vec3(0.3, 0.36, -0.75), vec3(0.82, 0.2, -0.64), vec3(1.16, 0.3, -0.5), vec3(1.3, 0.58, -0.42), vec3(1.46, 0.8, -0.37), vec3(1.66, 0.87, -0.35)], false, "catmullrom", 0.5);
  const tailMesh = makeTubeMesh(materials.tail, 1);
  catGroup.add(tailMesh);
  let tailThickness = 1;
  const setTailThickness = thickness => {
    tailThickness = thickness;
    updateTube(tailMesh, tailCurve, alongTail => tailThickness * 0.16 * (1 + (1 - smoothstep(0, 0.16, alongTail)) ** 2 * 0.7), unitZ);
  };
  setTailThickness(1);
  const tailUpPoints = tailCurve.points.map(point => point.clone());
  const tailDownPoints = [vec3(0.3, 0.36, -0.75), vec3(0.84, 0.15, -0.62), vec3(1.22, 0.12, -0.42), vec3(1.44, 0.12, -0.1), vec3(1.46, 0.12, 0.26), vec3(1.3, 0.12, 0.52)];
  // K30: the tail's key-pressing pose. Hip (fixed), out past the +x flank, along it, up over the board's front edge, onto the key.
  // The last three points follow the target in poseTail; the flank and arch numbers are the ones to tune by eye.
  const tailReachPoints = [tailUpPoints[0].clone(), vec3(0.84, 0.2, -0.62), vec3(1.28, 0.26, -0.36), vec3(0, 0, 0), vec3(0, 0, 0), vec3(0, 0, 0)];
  // The tail's key tap, shaped like a paw's so landPaw can land it. Positions are in catGroup space.
  const tailTap = {
    side: "T",
    to: vec3(0, 0, 0),
    from: vec3(0, 0, 0),
    pos: vec3(0, 0, 0),
    tapAt: -1000000000,
    landed: true,
    landedAt: -1000000000,
    pending: null,
    held: 0,
    releasedAt: -1000000000
  };
  let lastTailDown = 0;
  let lastTailSway = 0;
  let lastTailReach = 0;
  const lastTailTarget = vec3(0, 0, 0);
  const poseTail = (down, sway, reach, target) => {
    if (Math.abs(down - lastTailDown) < 0.002 && Math.abs(sway - lastTailSway) < 0.002 && Math.abs(reach - lastTailReach) < 0.002 && target.distanceToSquared(lastTailTarget) < 0.000001) {
      return;
    }
    lastTailDown = down;
    lastTailSway = sway;
    lastTailReach = reach;
    lastTailTarget.copy(target);
    if (reach > 0) {
      const [, , , flank, arch, tip] = tailReachPoints;
      tip.copy(target);
      flank.set(lerp(1.34, tip.x, 0.3), 0.38, 0.45);
      arch.set(lerp(flank.x, tip.x, 0.5), Math.max(0.55, tip.y + 0.1), lerp(flank.z, tip.z, 0.5));
    }
    const downEase = down * down * (3 - down * 2);
    const reachEase = reach * reach * (3 - reach * 2);
    const pointCount = tailCurve.points.length;
    tailCurve.points.forEach((point, index) => {
      point.lerpVectors(tailUpPoints[index], tailDownPoints[index], downEase);
      const tipWeight = Math.max(0, (index - (pointCount - 3)) / 2);
      point.x += sway * 0.22 * tipWeight * tipWeight;
      point.y += Math.abs(sway) * 0.05 * tipWeight;
      if (reachEase > 0) {
        point.lerp(tailReachPoints[index], reachEase);
      }
    });
    setTailThickness(tailThickness);
  };
  const shoulderAnchor = {
    L: vec3(-0.25, 1.5, 0.19),
    R: vec3(0.25, 1.5, 0.19)
  };
  let legRadius = 0.16;
  let footScale = 1;
  const pawRestPos = {
    L: vec3(-0.23, 0.11, 0.76),
    R: vec3(0.23, 0.11, 0.76)
  };
  const pawRaisedPos = {
    L: vec3(-0.46, 1.1, 0.9),
    R: vec3(0.46, 1.1, 0.9)
  };
  materials.leg = new THREE.MeshBasicMaterial({
    color: "#ffffff",
    vertexColors: true
  });
  materials.legTop = materials.fur.clone();
  const legs = {};
  const glassPawCanvas = document.createElement("canvas");
  glassPawCanvas.width = glassPawCanvas.height = 256;
  const glassPawTexture = new THREE.CanvasTexture(glassPawCanvas);
  // Premultiplied and unmipmapped: straight alpha filters the transparent black into a grey halo round the paw,
  // and mipmaps blur its edge, so the outline pass would draw a soft rim instead of the cat's crisp one.
  glassPawTexture.premultiplyAlpha = true;
  glassPawTexture.generateMipmaps = false;
  glassPawTexture.minFilter = THREE.LinearFilter;
  let glassPawColors = "";
  // The swiping arm draws over the body (no depth test), outlined in the cat's rim colour.
  const glassArmLine = backFaceMaterial("#f1eee2");
  glassArmLine.depthTest = false;
  glassArmLine.depthWrite = false;
  const glassArmCore = materials.leg.clone();
  glassArmCore.depthTest = false;
  glassArmCore.depthWrite = false;
  // Repainted at the start of a glass run, so a coat or paw colour change since the last one shows.
  function paintGlassPaw() {
    const fill = "#" + materials.paw.color.getHexString();
    // The screen-space outline's rim colour, so the paw is outlined like the rest of the cat.
    glassArmLine.color.copy(outlineMaterial.uniforms.rim.value);
    const line = "#" + outlineMaterial.uniforms.rim.value.getHexString();
    if (fill + line === glassPawColors) {
      return;
    }
    glassPawColors = fill + line;
    const glassPawContext = glassPawCanvas.getContext("2d");
    glassPawContext.clearRect(0, 0, 256, 256);
    drawGlassPaw(glassPawContext, 128, 128, 232, fill, line);
    glassPawTexture.needsUpdate = true;
  }
  for (const side of ["L", "R"]) {
    const rimMesh = makeTubeMesh(materials.line, 1);
    const coreMesh = makeTubeMesh(materials.leg, 2);
    scene.add(rimMesh, coreMesh);
    const rootMesh = makeEllipsoid(1, materials.legTop);
    scene.add(rootMesh);
    const footGroup = new THREE.Group();
    scene.add(footGroup);
    const footOutline = addAt(footGroup, makeEllipsoid(1, materials.line, 0.216, 0.118, 0.325), 0, -0.012, 0.022);
    const footFill = addAt(footGroup, makeEllipsoid(1, materials.paw, 0.2, 0.11, 0.31), 0, 0, 0);
    footOutline.renderOrder = 2;
    footFill.renderOrder = 3;
    // The paw pressed on the glass: a flat drawing of the sole that always faces the camera, over everything.
    const glassSprite = new THREE.Sprite(new THREE.SpriteMaterial({
      map: glassPawTexture,
      transparent: true,
      blending: THREE.CustomBlending,
      blendSrc: THREE.OneFactor,
      blendDst: THREE.OneMinusSrcAlphaFactor,
      depthTest: false,
      depthWrite: false
    }));
    glassSprite.renderOrder = 10;
    glassSprite.visible = false;
    scene.add(glassSprite);
    legs[side] = {
      side: side,
      rim: rimMesh,
      core: coreMesh,
      foot: footGroup,
      root: rootMesh,
      pos: pawRestPos[side].clone(),
      to: pawRestPos[side].clone(),
      from: vec3(0, 0, 0),
      tapAt: -1000000000,
      landed: true,
      landedAt: -1000000000,
      pending: null,
      held: 0,
      mode: "rest",
      glassSprite: glassSprite,
      glass: { u: -1, dir: -1 },
      glassAmt: 0
    };
  }
  for (const side of ["L", "R"]) {
    legs[side].core.geometry.setAttribute("color", new THREE.BufferAttribute(new Float32Array(TUBE_ROWS * TUBE_SIDES * 3), 3));
  }
  const legTopColor = new THREE.Color();
  const legBottomColor = new THREE.Color();
  const legBlendColor = new THREE.Color();
  function applyLegColors(coat) {
    legTopColor.set(coat.legTop || coat.fur);
    legBottomColor.set(coat.leg || coat.fur);
    const [fadeStart, fadeEnd] = coat.legFade || [0.5, 0.5];
    materials.legTop.color.copy(legTopColor);
    for (const side of ["L", "R"]) {
      const colorAttr = legs[side].core.geometry.attributes.color;
      let writeIndex = 0;
      for (let row = 0; row < TUBE_ROWS; row++) {
        const alongLeg = row <= TUBE_STEPS ? row / TUBE_STEPS : 1;
        const blend = fadeStart === fadeEnd ? alongLeg < fadeStart ? 0 : 1 : smoothstep(fadeStart, fadeEnd, alongLeg);
        legBlendColor.copy(legTopColor).lerp(legBottomColor, blend);
        for (let col = 0; col < TUBE_SIDES; col++) {
          colorAttr.setXYZ(writeIndex++, legBlendColor.r, legBlendColor.g, legBlendColor.b);
        }
      }
      colorAttr.needsUpdate = true;
    }
  }
  const pawEndScratch = vec3(0, 0, 0);
  const legCurve = new THREE.QuadraticBezierCurve3(vec3(0, 0, 0), vec3(0, 0, 0), vec3(0, 0, 0));
  const legRadiusAt = progress => legRadius * lerp(1.6, 0.8, smoothstep(0, 0.8, progress));
  const legOutlineRadiusAt = progress => legRadiusAt(progress) + outlineExtra * smoothstep(0.3, 0.6, progress);
  let outlineExtra = 0.03;
  function poseLeg(leg, shoulder) {
    const sideSign = leg.side === "L" ? -1 : 1;
    const pawEnd = pawEndScratch.copy(leg.pos);
    leg.foot.position.copy(leg.pos);
    pawEnd.y += footScale * 0.05;
    pawEnd.z -= footScale * 0.1;
    const deltaX = pawEnd.x - shoulder.x;
    const deltaZ = pawEnd.z - shoulder.z;
    const drop = shoulder.y - pawEnd.y;
    const elbowFactor = clamp(1 - drop / 1.25, 0, 1);
    const reach = Math.hypot(deltaX, deltaZ);
    legCurve.v0.copy(shoulder);
    legCurve.v2.copy(pawEnd);
    legCurve.v1.set(shoulder.x + deltaX * 0.5 + sideSign * (elbowFactor * 0.1 + reach * 0.04), pawEnd.y + drop * (0.5 - elbowFactor * 0.35) + reach * 0.16, shoulder.z + deltaZ * 0.5 + 0.08 + elbowFactor * 0.45 + reach * 0.1);
    const farAmount = smoothstep(0.6, 1, reach);
    const liftAmount = smoothstep(0.25, 0.7, leg.pos.y);
    {
      const outline = leg.foot.children[0];
      outline.position.set(0, -0.012 - liftAmount * 0.024, (1 - liftAmount) * 0.022);
      outline.scale.set(0.216 - liftAmount * 0.01, 0.118, 0.325 - liftAmount * 0.01);
    }
    legCurve.v1.z = lerp(Math.max(legCurve.v1.z, pawEnd.z + 0.32), legCurve.v1.z, Math.max(farAmount, liftAmount));
    // Glass paws: keep the elbow behind the raised sole, or the arm bulges out in front of it.
    legCurve.v1.z = lerp(legCurve.v1.z, Math.min(legCurve.v1.z, pawEnd.z - 0.15), leg.glassAmt);
    outlineExtra = lerp(0.03, 0.013, Math.max(farAmount, liftAmount));
    updateTube(leg.core, legCurve, legRadiusAt, unitX);
    updateTube(leg.rim, legCurve, legOutlineRadiusAt, unitX);
    leg.root.position.copy(shoulder);
    leg.root.scale.setScalar(legRadiusAt(0) * 1.02);
  }
  const coats = [{
    id: "tuxedo",
    fur: "#151515",
    patch: "#f8f6ef",
    line: "#8b8f86",
    eye: "#e2b93b",
    whisker: "#f4f4ee",
    stripe: "#151515",
    inner: "#e6aca0"
  }, {
    id: "black-green",
    dark: true,
    fur: "#101010",
    patch: "#101010",
    line: "#8b8f86",
    eye: "#b9d36b",
    whisker: "#a4a79e",
    whiskerOut: "#101010",
    stripe: "#101010",
    inner: "#101010"
  }, {
    id: "black-blue",
    dark: true,
    fur: "#101010",
    patch: "#101010",
    line: "#8b8f86",
    eye: "#74b9ec",
    whisker: "#a4a79e",
    whiskerOut: "#101010",
    stripe: "#101010",
    inner: "#101010"
  }, {
    id: "black-gold",
    dark: true,
    fur: "#101010",
    patch: "#101010",
    line: "#8b8f86",
    eye: "#eab03c",
    whisker: "#a4a79e",
    whiskerOut: "#101010",
    stripe: "#101010",
    inner: "#101010"
  }, {
    id: "orange",
    pattern: "tabby",
    fur: "#e9973f",
    patch: "#fbe8c9",
    line: "#7a4312",
    eye: "#5c8a3a",
    whisker: "#fffaf0",
    stripe: "#c26a1f",
    inner: "#e9973f"
  }, {
    id: "tabby",
    pattern: "tabby",
    fur: "#a08a6c",
    patch: "#a08a6c",
    line: "#3f3324",
    eye: "#8fae4a",
    whisker: "#f4f0e4",
    stripe: "#4d3d2b",
    inner: "#d9a79a"
  }, {
    id: "calico",
    pattern: "calico",
    fur: "#f8f6ef",
    patch: "#f8f6ef",
    patchA: "#e9973f",
    patchB: "#1d1c1a",
    tail: "#1d1c1a",
    line: "#8a8676",
    eye: "#c79a2e",
    whisker: "#b5b1a2",
    whiskerOut: "#b5b1a2",
    stripe: "#f8f6ef",
    inner: "#f2b9b0"
  }, {
    id: "white",
    fur: "#f8f6ef",
    patch: "#f8f6ef",
    line: "#8a8676",
    eye: "#5aa9c9",
    whisker: "#b5b1a2",
    whiskerOut: "#b5b1a2",
    stripe: "#f8f6ef",
    inner: "#f2b9b0"
  }, {
    id: "blue",
    fur: "#8090a0",
    patch: "#8090a0",
    line: "#3c4650",
    eye: "#e0a63a",
    whisker: "#f4f4ee",
    stripe: "#667686",
    inner: "#c59aa0"
  }, {
    id: "gray-white",
    pattern: "tabby bicolor",
    brow: true,
    blaze: 0.7,
    legTop: "#f8f6ef",
    leg: "#f8f6ef",
    fur: "#bdb4a9",
    patch: "#f8f6ef",
    line: "#4c443c",
    eye: "#e0a63a",
    whisker: "#8f8579",
    whiskerOut: "#8f8579",
    stripe: "#7f7366",
    inner: "#e6aca0"
  }, {
    id: "orange-white",
    fur: "#e9973f",
    patch: "#fbf3e4",
    line: "#7a4312",
    eye: "#5c9a3a",
    whisker: "#fffaf0",
    stripe: "#e9973f",
    inner: "#efb0a0"
  }, {
    id: "tortie",
    pattern: "calico",
    dark: true,
    fur: "#24201d",
    patch: "#24201d",
    patchA: "#c8692c",
    patchB: "#8c4d22",
    tail: "#24201d",
    line: "#8b8f86",
    eye: "#e2a83a",
    whisker: "#e8e4da",
    whiskerOut: "#24201d",
    stripe: "#24201d",
    inner: "#b98a80"
  }, {
    id: "cream",
    pattern: "tabby",
    pale: true,
    fur: "#f2dcb3",
    patch: "#faf0dc",
    line: "#9a7b52",
    eye: "#c4722a",
    whisker: "#b5a688",
    whiskerOut: "#b5a688",
    stripe: "#e2bf8a",
    inner: "#eeaaa0"
  }, {
    id: "custom",
    fur: "#151515",
    patch: "#f8f6ef",
    line: "#8b8f86",
    eye: "#e2b93b",
    whisker: "#f4f4ee",
    stripe: "#151515",
    inner: "#151515"
  }, {
    id: "silver",
    pale: true,
    fur: "#d6dadd",
    patch: "#f1f2f2",
    line: "#6e767c",
    eye: "#4aa868",
    whisker: "#9ea6ac",
    whiskerOut: "#9ea6ac",
    stripe: "#d6dadd",
    inner: "#e6b6b6"
  }, {
    id: "siamese",
    pattern: "points",
    mask: "#2e2521",
    lid: "#2e2521",
    shut: "#16110f",
    leg: "#2e2521",
    legFade: [0.38, 0.62],
    fur: "#e2d6c0",
    patch: "#2e2521",
    line: "#4a3c30",
    eye: "#8fbde8",
    whisker: "#efe8dc",
    whiskerOut: "#8a7b66",
    stripe: "#e2d6c0",
    inner: "#3a2f28",
    ear: "#2e2521",
    tail: "#2e2521"
  }, {
    id: "flame-point",
    pattern: "points",
    mask: "#d98a4a",
    lid: "#c77a3e",
    shut: "#7a4a26",
    leg: "#d98a4a",
    legFade: [0.38, 0.62],
    fur: "#f1e6d4",
    patch: "#d98a4a",
    line: "#b86e38",
    eye: "#8fbde8",
    whisker: "#f6f0e6",
    whiskerOut: "#b08a66",
    stripe: "#f1e6d4",
    inner: "#c9875a",
    ear: "#d98a4a",
    tail: "#d98a4a"
  }];
  materials.shut2 = materials.shut.clone();
  function applyCoat(index) {
    const coat = coats[index];
    for (const materialName of ["fur", "patch", "line", "whisker", "stripe", "inner"]) {
      materials[materialName].color.set(coat[materialName]);
    }
    materials.paw.color.set(coat.paw || coat.patch);
    materials.body.color.set("#ffffff");
    materials.ear.color.set(coat.ear || coat.fur);
    paintIris(0, coat.eye, coat.eyeBottom || coat.eye);
    paintIris(1, coat.eye2 || coat.eye, coat.eye2Bottom || coat.eyeBottom || coat.eye2 || coat.eye);
    materials.pupil.color.set(coat.pupil || "#0b0b0b");
    materials.pupil2.color.set(coat.pupil2 || coat.pupil || "#0b0b0b");
    paintCoat(coat);
    placeForeheadStripes();
    materials.lid.color.set(coat.lid || coat.fur);
    applyLegColors(coat);
    whiskers.forEach(whisker => whisker.pivot.scale.setScalar(0.78));
    {
      const isPale = !!coat.pale || coat.fur === "#f8f6ef";
      const rimColor = isPale ? "#b5b1a2" : "#f1eee2";
      const coatOutlineScale = isPale ? 0.7 : 1;
      outlineMaterial.uniforms.rim.value.set(rimColor);
      outlineScale = coatOutlineScale;
    }
    materials.shut.color.set(coat.shut || coat.eye);
    materials.shut2.color.set(coat.shut || coat.eye2 || coat.eye);
    materials.whiskerOut.color.set(coat.whiskerOut || coat.line);
    chinPatch.visible = false;
    chestPatch.visible = false;
    keyGlowColor.set(coat.eye);
  }
  // The shape editor's slider defaults.
  const SHAPE = {
    headSize: 0.86,
    headW: 0.94,
    headH: 1.01,
    neck: 0.02,
    neckW: 1.31,
    earSize: 1.05,
    earSpread: 0.95,
    eyeSize: 1.2,
    eyeSpread: 0.9,
    eyeY: 0.31,
    eyeTilt: -0.08,
    bodyW: 0.86,
    bodyH: 0.98,
    legThick: 0.97,
    legGap: 1,
    footSize: 0.89,
    tailThick: 0.73,
    shoulderW: 1.15,
    whiskY: 0.08
  };
  // K45: a coat with `brow` draws the three forehead marks as long stripes running up over the crown.
  function placeForeheadStripes() {
    const brow = !!coats[coatIndex].brow;
    const markY = clamp(SHAPE.eyeY + 0.3, 0.34, 0.5);
    foreheadStripes.forEach(stripe => brow
      ? placeDecal(stripe.mesh, stripe.x * 0.6, markY + 0.06 - Math.abs(stripe.x) * 0.1, 0.035, 0.16, -stripe.x * 0.6, 0.006)
      : placeDecal(stripe.mesh, stripe.x * 0.8, markY - Math.abs(stripe.x) * 0.25, 0.04, 0.09, 0, 0.006));
  }
  function applyShape() {
    headGroup.scale.set(SHAPE.headSize * SHAPE.headW, SHAPE.headSize * SHAPE.headH, SHAPE.headSize);
    earPivots.forEach((ear, earIndex) => {
      const earSign = earIndex ? 1 : -1;
      ear.position.x = earSign * 0.46 * SHAPE.earSpread;
      ear.scale.setScalar(SHAPE.earSize);
    });
    neckWidth = SHAPE.neckW;
    shoulderWidth = SHAPE.shoulderW;
    rebuildBodyGeometry();
    placeForeheadStripes();
    whiskers.forEach(whisker => {
      const whiskerX = whisker.s * 0.4;
      const whiskerY = SHAPE.eyeY * 0.35 - 0.2 + SHAPE.whiskY - whisker.i * 0.085;
      const whiskerZ = HEAD_RADII[2] * Math.sqrt(Math.max(0.03, 1 - (whiskerX / HEAD_RADII[0]) ** 2 - (whiskerY / HEAD_RADII[1]) ** 2));
      whisker.pivot.position.set(whiskerX, whiskerY, whiskerZ + 0.008);
      whisker.pivot.rotation.set(0, -whisker.s * 0.52, whisker.s * (0.2 - whisker.i * 0.2));
    });
    footGroups.forEach((hindFoot, hindFootIndex) => {
      hindFoot.position.x = (hindFootIndex ? 1 : -1) * 0.6 * SHAPE.bodyW;
      hindFoot.scale.setScalar(SHAPE.footSize);
    });
    legRadius = SHAPE.legThick * 0.16;
    footScale = SHAPE.footSize;
    for (const footSide of ["L", "R"]) {
      legs[footSide].foot.scale.setScalar(SHAPE.footSize);
    }
    for (const legSide of ["L", "R"]) {
      const sideSign = legSide === "L" ? -1 : 1;
      shoulderAnchor[legSide].x = sideSign * Math.min(SHAPE.legGap * 0.25, SHAPE.bodyW * 0.42);
      shoulderAnchor[legSide].y = SHAPE.bodyH * 1.5;
      pawRestPos[legSide].x = sideSign * 0.23 * SHAPE.legGap;
      pawRaisedPos[legSide].x = sideSign * 0.46 * SHAPE.legGap;
      pawRaisedPos[legSide].y = SHAPE.bodyH * 1.1;
    }
    setTailThickness(SHAPE.tailThick);
  }
  const PAW_RISE_MS = 30;
  const PAW_FALL_MS = 46;
  const PAW_STROKE_MS = PAW_RISE_MS + PAW_FALL_MS;
  // Glass paws: the paw away from the mouse on an imaginary glass in front of the face, sole to the viewer.
  // The stroke runs straight up and down, a little out to the paw's own side of the face.
  const GLASS_X = 0.52;
  const GLASS_Y_HIGH = 2.6;
  const GLASS_Y_LOW = 1.6;
  const GLASS_Z = 1.7;
  const GLASS_LIFT_Z = 0.14;
  const GLASS_PAW_SIZE = 0.6;
  // At the bottom of the stroke the paw is drawn this much smaller, as if it slid away down the glass.
  const GLASS_PAW_LOW_SCALE = 0.85;
  const GLASS_PAW_TILT = 0.15;
  // The drawn paw sits this far above the arm's end, so the arm meets it at the heel, not the middle.
  const GLASS_PAW_RAISE = 0.14;
  // The arm roots drop this far while on the glass, so the raised arms start lower on the body.
  const GLASS_SHOULDER_DROP = 0.4;
  const TAIL_TIP_Y = KEY_TOP_Y + 0.06;
  const TAIL_LIFT = 0.4;
  const TAIL_LINGER_MS = 250;
  // K36: the automatic stare starts 9 s into a quiet spell and lasts 3.5 s.
  const STARE_AFTER_MS = 9000, STARE_FOR_MS = 3500;
  const state = {
    last: performance.now(),
    lastKey: -1000000000,
    lastMouse: -1000000000,
    lastClick: -1000000000,
    lastInput: performance.now(),
    sleepAt: 0,
    down: new Map(),
    thump: 0,
    thumpSide: 0,
    jolt: -1000000000,
    rate: 0,
    tailReach: 0,
    turn: 0,
    nod: 0,
    tilt: 0,
    lid: 0,
    blinkAt: performance.now() + 2500,
    blinkUntil: 0,
    happyUntil: 0,
    bounceAt: -1000000000,
    act: null,
    actUntil: 0,
    nextAct: performance.now() + 6000,
    gazeX: 0,
    gazeY: 0,
    pointer: null,
    phase: 0,
    lastSide: "L",
    alt: "L",
    mouseDown: false,
    wigX: 0,
    wigZ: 0,
    lidDir: 1,
    mouseLean: 0,
    sx: 0,
    fwd: 0,
    fwdGoal: 0,
    chips: [],
    lastWheel: -1000000000,
    wheelAt: -1000000000,
    wheelDir: 1,
    glassAt: 0,
    glassUntil: 0,
    glassDir: -1,
    glassStill: false,
    pupil: 1,
    mood: null,
    moodAt: 0,
    moodUntil: 0,
    crossAmt: 0,
    // K33: the other moods' eased amounts, the cross glance side, the dizzy spiral's turn, the boop sneeze, the next chin heart.
    boopAmt: 0,
    dizzyAmt: 0,
    chinAmt: 0,
    crossSide: -1,
    dizzyPhase: 0,
    sneezed: false,
    nextHeartAt: 0,
    loaf: 0,
    // K36 idle scenes: the running one ({ kind, t0, until, data }), when the last one ended, and a keyboard left off the frame.
    scene: null,
    sceneEndAt: 0,
    kbAway: false
  };
  const isAsleep = now => state.sleepAt && now > state.sleepAt;
  const resumeLoop = () => {
    if (frameTimer && !destroyed && !paused) {
      clearTimeout(frameTimer);
      frameTimer = 0;
      lastFrameAt = -1000000000;
      frameId = requestAnimationFrame(animateFrame);
    }
  };
  // K36: what the running scene asks of this frame. The stepper for the scene's kind fills it; the frame loop reads it.
  const sceneOutRest = { look: null, stare: false, crouch: 0, crossEyes: 0, pupil: 1, paw: null };
  const sceneOut = { ...sceneOutRest };
  const sceneSteppers = {};
  const sceneCleanups = {};
  const kbScene = { x: 0, y: 0, tilt: 0 };
  let showKeyboard = true;
  function resetKeyboard() {
    kbScene.x = kbScene.y = kbScene.tilt = 0;
    // Also now, so a scene ended inside the frame loop has the keyboard home before this frame's paws aim at its keys.
    keyboardGroup.position.x = keyboardGroup.position.y = keyboardGroup.rotation.z = 0;
    keyboardGroup.visible = showKeyboard;
    state.kbAway = false;
  }
  function endScene(returnKeyboard) {
    if (state.scene) {
      sceneCleanups[state.scene.kind]?.();
    }
    state.scene = null;
    state.sceneEndAt = performance.now();
    if (returnKeyboard || !state.kbAway) {
      resetKeyboard();
    }
  }
  // K36 keyboard push: nudges away from the mouse with stares at the viewer between them, then a harder push
  // slides it over the desk edge and out of the bottom of the frame. It stays away until endScene(true). Scenes of 25 s
  // or more first push it partly out and pull it back.
  const KB_LOOK_MS = 1500;        // look down at the keyboard
  const KB_STARE_MS = 1500;       // then at the viewer, before the first nudge
  const KB_LAND_MS = 350;         // the paw hovers over the keyboard and lands, before each nudge
  const KB_SLIDE_MS = 1000;       // one nudge
  const KB_LIFT_MS = 400;         // the paw lifts off after a nudge
  const KB_PUSH_MS = 700;         // the last, harder push
  const KB_NUDGE = 0.18;          // travel per nudge
  const KB_PUSH = 0.25;           // travel during the last push, which leaves it sliding at 2 * KB_PUSH / KB_PUSH_MS
  const KB_FRICTION = 0.5;        // slide deceleration after the push, units/s²
  const KB_CREEP = 0.3;           // friction stops slowing it here, so it always reaches the edge, units/s
  const KB_LAND_X = 0.55;         // paw lands this far out from the cat's middle (plus the travel so far), on the near rows
  const KB_LAND_Y = KEY_TOP_Y + 0.06;
  const KB_LAND_Z = keyGrid.z0 + 0.2;
  const KB_HOVER_Y = 0.3;         // paw height over the keys while landing and lifting
  const KB_REACH = 1.3;           // the paw follows the keyboard no further out than this
  const KB_TIP_X = 2.85;          // far end's distance from the middle when it tips (the frame edge is about 2.3 to 2.5)
  const KB_PIVOT_IN = 1.6;        // desk edge, in from the far end: past the keyboard's middle (half length 1.45) so it falls rather than levers up; 0 pivots on the far edge itself
  const KB_TIP_ACCEL = 6;         // rad/s² while it rolls over the edge
  const KB_TIP_FREE = 0.5;        // tilt (rad) at which it leaves the edge and falls
  const KB_GRAVITY = 14;          // units/s²
  const KB_PEER_MS = 2000;        // look down where it fell
  const KB_PEER_CROUCH = 0.3;
  const KB_BACK_MS = 1200;        // stare back at the viewer with a slow blink, then nothing until the scene ends
  keyboardBase.geometry.computeBoundingBox();
  const KB_HALF = keyboardBase.geometry.boundingBox.max.x;
  // Long scenes' partial push: the far end stops 0.1 short of where it tips, past the frame edge.
  const KB_OUT = KB_TIP_X - KEYBOARD_X - KB_HALF - 0.1;
  // The edge nearest the cat is the last to leave the bottom of the frame.
  const KB_BACK_Z = keyboardBase.position.z + keyboardBase.geometry.boundingBox.min.z;
  const KB_MID_Y = KEY_TOP_Y / 2;
  const kbLook = vec3(0, 0, 0);
  const kbCorner = vec3(0, 0, 0);
  const kbPaw = { side: "R", mode: "push", target: vec3(0, 0, 0), speed: 30 };
  // The keyboard's middle in world space, from kbScene.
  const kbMiddle = out => {
    const cos = Math.cos(kbScene.tilt), sin = Math.sin(kbScene.tilt), x = KEYBOARD_X * mouseSign;
    return out.set(kbScene.x + cos * x - sin * KB_MID_Y, kbScene.y + sin * x + cos * KB_MID_Y, keyboardBase.position.z);
  };
  const kbBelowFrame = () => {
    const cos = Math.cos(kbScene.tilt), sin = Math.sin(kbScene.tilt);
    for (const x of [KEYBOARD_X * mouseSign - KB_HALF, KEYBOARD_X * mouseSign + KB_HALF]) {
      for (const y of [0, KEY_TOP_Y]) {
        if (kbCorner.set(kbScene.x + cos * x - sin * y, kbScene.y + sin * x + cos * y, KB_BACK_Z).project(camera).y > -1) {
          return false;
        }
      }
    }
    return true;
  };
  sceneSteppers.keyboard = (scene, now, dt) => {
    if (!showKeyboard) {
      return;
    }
    const d = scene.data;
    const dir = mouseSign;
    kbPaw.side = mousePawSide === "L" ? "R" : "L";
    if (!d.n) {
      ({ nudges: d.n, pauseMs: d.pause, firstAt: d.firstAt, strokes: d.strokes } = pushBeats(scene.until - scene.t0));
      d.base = d.strokes.length ? KB_OUT * d.strokes[d.strokes.length - 1].to : 0; // where the pull back leaves it
    }
    const sinceStart = now - scene.t0;
    const cycle = KB_SLIDE_MS + KB_LIFT_MS + d.pause;
    const firstAt = d.firstAt;
    const lastAt = firstAt + (d.n - 1) * cycle;
    const strokes = d.strokes, lastStroke = strokes[strokes.length - 1];
    const inStrokes = lastStroke !== undefined && sinceStart < lastStroke.at + lastStroke.ms + KB_LIFT_MS;
    if (inStrokes || sinceStart < lastAt + KB_PUSH_MS) {
      let at, slideMs, travel;
      if (inStrokes) {
        // Long scene stroke k (partial push or pull back), landed, slid and lifted like a nudge. The paw lands where
        // the whole stroke stays in reach and moves with the keyboard.
        let k = 0;
        while (k < strokes.length - 1 && sinceStart >= strokes[k + 1].at - KB_LAND_MS) {
          k++;
        }
        const s = strokes[k];
        at = sinceStart - s.at;
        slideMs = s.ms;
        const u = clamp(at / slideMs, 0, 1);
        const from = KB_OUT * s.from;
        travel = from + KB_OUT * (s.to - s.from) * u * u * (3 - 2 * u);
        const reach = KB_REACH - Math.max(0, KB_OUT * (s.to - s.from));
        d.pawX = dir * (Math.min(reach, KB_LAND_X + from) + travel - from);
      } else {
        // Nudge i: hover and land in the KB_LAND_MS before its start, slide (or push, the last one), lift, pause.
        const i = clamp(Math.floor((sinceStart - firstAt + KB_LAND_MS) / cycle), 0, d.n - 1);
        at = sinceStart - firstAt - i * cycle;
        const isLast = i === d.n - 1;
        slideMs = isLast ? KB_PUSH_MS : KB_SLIDE_MS;
        const u = clamp(at / slideMs, 0, 1);
        travel = d.base + KB_NUDGE * i + (isLast ? KB_PUSH * u * u : KB_NUDGE * u * u * (3 - 2 * u));
        d.pawX = dir * Math.min(KB_REACH, KB_LAND_X + travel);
      }
      kbScene.x = dir * travel;
      const hover = at < -KB_LAND_MS / 2 || at >= slideMs;
      kbPaw.target.set(d.pawX, KB_LAND_Y + (hover ? KB_HOVER_Y : 0), KB_LAND_Z - (hover ? 0.1 : 0));
      if (at < -KB_LAND_MS) {
        if (sinceStart < KB_LOOK_MS) {
          sceneOut.look = kbMiddle(kbLook);
        } else {
          sceneOut.stare = true;
        }
      } else if (at < slideMs) {
        kbPaw.speed = at < 0 ? 16 : 30;
        sceneOut.paw = kbPaw;
        sceneOut.look = kbLook.copy(kbPaw.target);
      } else {
        if (at < slideMs + KB_LIFT_MS) {
          kbPaw.speed = 10;
          sceneOut.paw = kbPaw;
        }
        sceneOut.stare = true;
      }
      return;
    }
    if (!d.phase) {
      d.phase = "slide";
      d.travel = d.base + KB_NUDGE * (d.n - 1) + KB_PUSH;
      d.v = 2 * KB_PUSH / (KB_PUSH_MS / 1000);
    }
    if (sinceStart < lastAt + KB_PUSH_MS + KB_LIFT_MS) {
      kbPaw.target.set(d.pawX, KB_LAND_Y + KB_HOVER_Y, KB_LAND_Z - 0.1);
      kbPaw.speed = 10;
      sceneOut.paw = kbPaw;
    }
    if (d.phase === "slide") {
      d.v = Math.max(KB_CREEP, d.v - KB_FRICTION * dt);
      d.travel += d.v * dt;
      kbScene.x = dir * d.travel;
      if (KEYBOARD_X + KB_HALF + d.travel >= KB_TIP_X) {
        d.phase = "tip";
        d.pivot = KEYBOARD_X + KB_HALF + d.travel - KB_PIVOT_IN;
        d.angle = d.spin = 0;
      }
    } else if (d.phase === "tip") {
      // Rolls over the desk edge (world x = dir * pivot, y = 0) while it keeps sliding across it.
      const fromX = kbMiddle(kbLook).x, fromY = kbLook.y;
      d.travel += d.v * dt;
      d.spin += KB_TIP_ACCEL * dt;
      d.angle += d.spin * dt;
      kbScene.tilt = -dir * d.angle;
      const onEdge = dir * (d.pivot - d.travel);
      kbScene.x = dir * d.pivot - Math.cos(kbScene.tilt) * onEdge;
      kbScene.y = -Math.sin(kbScene.tilt) * onEdge;
      if (d.angle >= KB_TIP_FREE) {
        kbMiddle(kbLook);
        d.phase = "fall";
        d.cx = kbLook.x;
        d.cy = kbLook.y;
        d.vx = (kbLook.x - fromX) / Math.max(dt, 0.001);
        d.vy = (kbLook.y - fromY) / Math.max(dt, 0.001);
      }
    } else if (d.phase === "fall") {
      d.vy -= KB_GRAVITY * dt;
      d.cx += d.vx * dt;
      d.cy += d.vy * dt;
      d.angle += d.spin * dt;
      kbScene.tilt = -dir * d.angle;
      const cos = Math.cos(kbScene.tilt), sin = Math.sin(kbScene.tilt), x = KEYBOARD_X * dir;
      kbScene.x = d.cx - (cos * x - sin * KB_MID_Y);
      kbScene.y = d.cy - (sin * x + cos * KB_MID_Y);
      if (kbBelowFrame()) {
        keyboardGroup.visible = false;
        state.kbAway = true;
        d.phase = "gone";
        d.goneAt = now;
        d.lookX = clamp(d.cx, -2, 2);
      }
    }
    if (d.phase !== "gone") {
      sceneOut.look = kbMiddle(kbLook);
    } else if (now - d.goneAt < KB_PEER_MS) {
      sceneOut.look = kbLook.set(d.lookX, -0.8, keyboardBase.position.z);
      sceneOut.crouch = KB_PEER_CROUCH;
    } else if (now - d.goneAt < KB_PEER_MS + KB_BACK_MS) {
      if (!d.blinked) {
        d.blinked = true;
        state.blinkUntil = now + 500;
        state.blinkAt = Math.max(state.blinkAt, now + 600);
      }
      sceneOut.stare = true;
    }
  };
  // K36 butterfly: flies in from a side and around the head, dodges the swats, perches once on the nose or an ear tip
  // until an ear flick sends it off, and flies out of the frame before the scene ends.
  const BF_COLORS = ["#ff9f1c", "#4cc9f0", "#ffd23f", "#f15bb5"]; // the one farthest from the coat's fur
  const BF_BOX_X = 1.9;           // wander box half width around the head, in head sizes (and BF_EDGE_IN inside the frame)
  const BF_BOX_Y0 = -0.5;         // box bottom and top over the head's middle, in head sizes
  const BF_BOX_Y1 = 1.4;
  const BF_BOX_Z0 = 1;            // box near and far sides in front of the head's middle, in head sizes (the face is at 0.6)
  const BF_BOX_Z1 = 2.2;
  const BF_EDGE_IN = 0.4;         // the box stays this far inside the frame edge
  const BF_OUT = 0.3;             // it enters and leaves this far past the frame edge (wingspan 0.22 * BF_SCALE)
  const BF_SWAT_MIN_MS = 2500;    // gap before the next swat
  const BF_SWAT_MAX_MS = 4500;
  const BF_CROUCH_MS = 400;       // crouch before each swat
  const BF_CROUCH = 0.55;
  const BF_SWAT_MS = 350;         // the paw goes for it
  const BF_IN_REACH = 0.3;        // a swat starts only with the butterfly this close to the paw's reach
  const BF_DODGE_NEAR = 0.35;     // the paw this close makes it dodge, so every swat misses
  const BF_REACH_X = 0.9;         // the paw's reach: |x| up to this, y and z in these ranges
  const BF_REACH_Y0 = 1.2;        // (the shoulders are at y 1.5; the pounce swat goes to ±0.62, 1.25, 1.05)
  const BF_REACH_Y1 = 2.5;
  const BF_REACH_Z0 = 0.8;
  const BF_REACH_Z1 = 1.5;
  const BF_LAND_FROM = 0.4;       // it lands once, starting between these fractions of the scene
  const BF_LAND_TO = 0.6;
  const BF_PERCH_MIN_MS = 2000;   // perched this long, timed from touchdown
  const BF_PERCH_MAX_MS = 3000;
  const BF_LEAVE_MS = 3000;       // it leaves this long before the scene ends
  const BF_EXIT_LOOK_MS = 1000;   // the cat keeps looking where it left
  const BF_PUPIL = 1.5;
  const BF_SCALE = 1.8;           // mesh scale: at 1 (wingspan 0.22) it reads as a dot in the 420 px window
  const BF_NOSE = vec3(0, -0.12, 0.73);   // head space: on the face between the eyes and the mouth
  const BF_EAR_TIP_Y = EAR_HEIGHT + 0.02; // ear-pivot space: just over the tip
  const bfMeshes = {};            // one mesh per wing colour, built on first use and kept
  let bfMesh = null;
  const bfLook = vec3(0, 0, 0);
  const bfPerch = vec3(0, 0, 0);
  const bfHead = vec3(0, 0, 0);
  const bfColor = new THREE.Color();
  const bfPaw = { side: "R", mode: "swat", target: vec3(0, 0, 0), speed: 26 };
  // World point it perches on: spot 0 and 1 are the left and right ear tips, 2 the nose.
  const bfPerchPoint = spot => {
    const part = spot < 2 ? earPivots[spot] : headGroup;
    part.updateWorldMatrix(true, false);
    return part.localToWorld(spot < 2 ? bfPerch.set(0, BF_EAR_TIP_Y, 0) : bfPerch.copy(BF_NOSE));
  };
  const bfReach = (pos, out) => out.set(clamp(pos.x, -BF_REACH_X, BF_REACH_X), clamp(pos.y, BF_REACH_Y0, BF_REACH_Y1), clamp(pos.z, BF_REACH_Z0, BF_REACH_Z1));
  sceneSteppers.butterfly = (run, now, dt) => {
    const d = run.data;
    if (!d.f) {
      const head = headGroup.getWorldPosition(bfHead);
      const size = SHAPE.headSize;
      const y0 = head.y + BF_BOX_Y0 * size, y1 = head.y + BF_BOX_Y1 * size;
      const z0 = head.z + BF_BOX_Z0 * size, z1 = head.z + BF_BOX_Z1 * size;
      // The frame edge at the box's far side, where the frame is widest; the camera sits on x = 0.
      const edge = bfLook.set(0, (y0 + y1) / 2, z0).project(camera);
      const edgeX = Math.abs(edge.set(1, edge.y, edge.z).unproject(camera).x);
      const box = {
        x0: Math.max(head.x - BF_BOX_X * size, BF_EDGE_IN - edgeX),
        x1: Math.min(head.x + BF_BOX_X * size, edgeX - BF_EDGE_IN),
        y0, y1, z0, z1
      };
      const fur = materials.fur.color;
      let color = BF_COLORS[0];
      let farthest = -1;
      for (const hex of BF_COLORS) {
        bfColor.set(hex);
        const dist = (bfColor.r - fur.r) ** 2 + (bfColor.g - fur.g) ** 2 + (bfColor.b - fur.b) ** 2;
        if (dist > farthest) {
          farthest = dist;
          color = hex;
        }
      }
      if (!bfMeshes[color]) {
        bfMeshes[color] = createButterflyMesh(THREE, color);
        bfMeshes[color].group.scale.setScalar(BF_SCALE);
        scene.add(bfMeshes[color].group);
      }
      bfMesh = bfMeshes[color];
      bfMesh.group.visible = true;
      d.f = createFlight(Math.random, box, Math.random() < 0.5 ? -1 : 1, edgeX + BF_OUT);
      d.headX = head.x;
      d.nextSwat = now + rand(BF_SWAT_MIN_MS, BF_SWAT_MAX_MS);
      d.landAt = run.t0 + (run.until - run.t0) * rand(BF_LAND_FROM, BF_LAND_TO);
      d.spot = Math.floor(Math.random() * 3);
      d.perchMs = rand(BF_PERCH_MIN_MS, BF_PERCH_MAX_MS);
    }
    const f = d.f;
    if (!d.left && now >= run.until - BF_LEAVE_MS) {
      d.left = true;
      leaveFlight(f);
    } else if (!d.landed && !d.swatAt && f.mode === "wander" && now >= d.landAt) {
      d.landed = true;
      landFlight(f, bfPerchPoint(d.spot));
    }
    if (f.mode === "land" || f.mode === "perch") {
      Object.assign(f.target, bfPerchPoint(d.spot));
    }
    stepFlight(f, dt, Math.random);
    if (f.mode === "perch") {
      d.perchedAt = d.perchedAt || now;
      if (d.spot === 2) {
        sceneOut.crossEyes = 1;
      }
      if (now - d.perchedAt >= d.perchMs) {
        state.earTw = now + 420;
        dodgeFlight(f, d.headX, Math.random);
        // No swat the moment it takes off: the overdue timer would fire at once.
        d.nextSwat = now + rand(BF_SWAT_MIN_MS, BF_SWAT_MAX_MS);
      }
    }
    if (d.swatAt) {
      const sinceSwat = now - d.swatAt;
      if (sinceSwat < BF_CROUCH_MS) {
        sceneOut.crouch = BF_CROUCH;
      } else if (sinceSwat < BF_CROUCH_MS + BF_SWAT_MS) {
        // The paw follows it until it dodges, then swipes through the spot it left.
        const pawPos = legs[bfPaw.side].pos;
        if (!d.dodged) {
          bfReach(f.pos, bfPaw.target);
          if (f.mode === "wander" && pawPos.distanceTo(f.pos) < BF_DODGE_NEAR) {
            d.dodged = true;
            dodgeFlight(f, pawPos.x, Math.random);
          }
        }
        sceneOut.paw = bfPaw;
      } else {
        d.swatAt = 0;
        d.nextSwat = now + rand(BF_SWAT_MIN_MS, BF_SWAT_MAX_MS);
      }
    } else if (f.mode === "wander" && now >= d.nextSwat && bfReach(f.pos, bfPaw.target).distanceTo(f.pos) < BF_IN_REACH) {
      d.swatAt = now;
      d.dodged = false;
      bfPaw.side = f.pos.x > 0 ? "R" : "L";
    }
    bfMesh.group.position.copy(f.pos);
    if (f.vel.x || f.vel.z) {
      bfMesh.group.rotation.y = Math.atan2(f.vel.x, f.vel.z);
    }
    bfMesh.flap(now, f.mode === "perch");
    if (f.done) {
      d.doneAt = d.doneAt || now;
    }
    if (!f.done || now - d.doneAt < BF_EXIT_LOOK_MS) {
      sceneOut.look = bfLook.copy(f.pos);
      sceneOut.pupil = BF_PUPIL;
    }
  };
  sceneCleanups.butterfly = () => {
    if (bfMesh) {
      bfMesh.group.visible = false;
    }
  };
  let sleepAfterMs = clamp(+initialOptions.sleepMs || 300000, 5000, 7200000);
  let activeFrameMs = initialOptions.fpsCap ? Math.max(16, 1000 / initialOptions.fpsCap) : 16;
  const zzzEl = document.createElement("div");
  zzzEl.className = "cat3d-zzz";
  zzzEl.innerHTML = "<span>Z</span><span>Z</span><span>Z</span>";
  stage.appendChild(zzzEl);
  const veinEl = document.createElement("div");
  veinEl.className = "cat3d-vein";
  veinEl.innerHTML = VEIN_SVG;
  const starsEl = document.createElement("div");
  starsEl.className = "cat3d-stars";
  starsEl.innerHTML = ("<i>" + STAR_SVG + "</i>").repeat(3);
  stage.append(veinEl, starsEl);
  const hearts = new Set();
  const markInput = now => {
    resumeLoop();
    if (state.sleepAt) {
      state.sleepAt = 0;
      state.blinkUntil = now + 320;
      state.blinkAt = now + 620;
      state.wokeAt = now;
      state.bounceAt = now + 150;
      state.stretchBy = now + 10000;
    }
    state.lastInput = now;
  };
  function landPaw(paw, now) {
    paw.landed = true;
    paw.landedAt = now;
    state.thump = 1;
    state.thumpSide = paw.side === "L" ? -1 : 1;
    state.jolt = now;
    const pendingKey = paw.pending;
    paw.pending = null;
    if (!pendingKey) {
      return;
    }
    pendingKey.glow = 1;
    pendingKey.down = state.down.has(pendingKey.code);
    addChip(pendingKey);
    if (!pendingKey.down) {
      const chip = state.chips[state.chips.length - 1];
      setTimeout(() => chip.gone = performance.now(), 160);
    }
  }
  function reachForKey(side, targetX, targetZ, now, keyInfo) {
    const paw = legs[side];
    if (!paw.landed) {
      landPaw(paw, now);
    }
    if (paw.mode === "up") {
      paw.pos.copy(pawRaisedPos[side]);
    }
    paw.from.copy(paw.pos);
    paw.to.set(targetX, KEY_TOP_Y + 0.09, targetZ);
    paw.tapAt = paw.mode === "up" ? now - PAW_RISE_MS : now;
    paw.landed = false;
    paw.pending = keyInfo || null;
    paw.mode = "key";
    state.lastKey = now;
    lastKeyPressAt = now;
    state.rate = Math.min(12, state.rate + 1);
    state.lastSide = side;
  }
  function pressKey(code, now = performance.now()) {
    if (state.down.has(code)) {
      return;
    }
    markInput(now);
    const keyInfo = keyByCode.get(code);
    let side;
    let targetX;
    let targetZ;
    side = code === "Space" && now - state.lastMouse < 1600 ? mousePawSide === "L" ? "R" : "L" : pawSideFor(code);
    if (keyInfo) {
      targetX = keyInfo.x;
      targetZ = keyInfo.z;
      if (code === "Space") {
        targetX += (side === "L" ? -1 : 1) * 0.3;
      }
    } else {
      targetX = (side === "L" ? -1 : 1) * 0.8;
      targetZ = keyGrid.z0 + 0.55;
    }
    state.down.set(code, side);
    reachForKey(side, targetX, targetZ, now, keyInfo);
    legs[side].held = 1;
  }
  // K30: the tail takes a key the adapter gave it; side "T" in state.down.
  function pressTail(code, now) {
    if (state.down.has(code)) {
      return;
    }
    markInput(now);
    const keyInfo = keyByCode.get(code);
    if (!tailTap.landed) {
      landPaw(tailTap, now);
    }
    state.down.set(code, "T");
    tailTap.to.set(keyInfo.x + (code === "Space" ? 0.45 : 0), TAIL_TIP_Y, keyInfo.z - catGroup.position.z);
    // From the key the tip is on; a tail at rest swings in through the reach blend instead.
    tailTap.from.copy(state.tailReach > 0.01 ? tailTap.pos : tailTap.to);
    tailTap.tapAt = now;
    tailTap.landed = false;
    tailTap.pending = keyInfo;
    tailTap.held = 1;
    state.lastKey = now;
    lastKeyPressAt = now;
    state.rate = Math.min(12, state.rate + 1);
  }
  function releaseKey(code) {
    const side = state.down.get(code);
    if (!side) {
      return;
    }
    state.down.delete(code);
    const keyInfo = keyByCode.get(code);
    if (keyInfo) {
      keyInfo.down = false;
    }
    if (![...state.down.values()].includes(side)) {
      if (side === "T") {
        tailTap.held = 0;
        tailTap.releasedAt = performance.now();
      } else {
        legs[side].held = 0;
      }
    }
    const now = performance.now();
    state.chips.forEach(chip => {
      if (chip.code === code && !chip.gone) {
        chip.gone = now;
      }
    });
  }
  let showKeyLabels = initialOptions.keyLabels !== false;
  function addChip(keyInfo) {
    const chipEl = document.createElement("div");
    chipEl.className = "cat3d-chip";
    if (!showKeyLabels) {
      chipEl.style.display = "none";
    }
    chipEl.textContent = keyInfo.label;
    stage.appendChild(chipEl);
    state.chips.push({
      el: chipEl,
      k: keyInfo,
      code: keyInfo.code,
      born: performance.now(),
      gone: 0
    });
  }
  const raycaster = new THREE.Raycaster();
  const ndc = new THREE.Vector2();
  // The nearest shown hit under a canvas NDC point, or null (the floor does not count).
  const nearestShownHit = (ndcX, ndcY) => {
    for (const tubeMesh of tubeMeshes) {
      tubeMesh.geometry.boundingSphere = null;
    }
    ndc.set(ndcX, -ndcY);
    raycaster.setFromCamera(ndc, camera);
    for (const hit of raycaster.intersectObjects(scene.children, true)) {
      if (hit.object === floorMesh || hit.object === floorEdgeMesh) {
        continue;
      }
      let shown = true;
      for (let node = hit.object; node && shown; node = node.parent) {
        shown = node.visible;
      }
      if (shown) {
        return hit;
      }
    }
    return null;
  };
  const endPetting = () => {
    if (state.pet) {
      state.pet = false;
      state.happyUntil = performance.now() + 900;
    }
  };
  const scrollWheel = (direction, now = performance.now()) => {
    markInput(now);
    state.lastMouse = now;
    state.lastWheel = now;
    if (now - state.wheelAt > 170 || direction !== state.wheelDir) {
      state.wheelAt = now;
      state.wheelDir = direction;
    }
  };
  const shoulderTemp = vec3(0, 0, 0);
  const headScreenTemp = vec3(0, 0, 0);
  const sceneLookTemp = vec3(0, 0, 0);
  const pawTargetTemp = vec3(0, 0, 0);
  function animateFrame() {
    const now = performance.now();
    const rawDt = Math.min(1, (now - state.last) / 1000);
    const dt = Math.min(0.05, rawDt);
    state.last = now;
    const damp = speed => 1 - Math.exp(-dt * speed);
    if (!state.sleepAt && now - state.lastInput > sleepAfterMs) {
      state.sleepAt = now;
    }
    if (state.pet && now > state.petUntil) {
      endPetting();
    }
    const isTyping = now - state.lastKey < 3000;
    const pawsUp = now - state.lastKey < 900;
    const glassOn = now < state.glassUntil && !secure;
    // Pointer at rest: the cat sits upright, lets go of the mouse and only swipes; its eyes still follow the pointer. Moving, it keeps the mouse pose.
    const glassUpright = glassOn && state.glassStill;
    const asleep = isAsleep(now);
    const mouseInUse = mouseGroup.visible && now - state.lastMouse < 1600 && !asleep;
    const mouseFocus = mouseGroup.visible && now - state.lastMouse < 2200 && state.lastMouse > state.lastKey && !asleep;
    if (now - mouseMotion.at < 2000) {
      if (now - mouseMotion.at > 90) {
        mouseMotion.vx *= Math.exp(-dt * 10);
        mouseMotion.vz *= Math.exp(-dt * 10);
      }
      const wigBlend = 1 - Math.exp(-dt * 10);
      const wigLimitX = Math.min(mouseRange * 0.16, 0.32);
      const wigLimitZ = Math.min(mouseRange * 0.12, 0.24);
      const wigGoalX = clamp(mouseMotion.vx * 0.05 * mouseRange, -wigLimitX, wigLimitX);
      const wigGoalZ = clamp(mouseMotion.vz * 0.05 * mouseRange, -wigLimitZ, wigLimitZ);
      state.wigX += (wigGoalX - state.wigX) * wigBlend;
      state.wigZ += (wigGoalZ - state.wigZ) * wigBlend;
    } else {
      state.wigX *= Math.exp(-dt * 5);
      state.wigZ *= Math.exp(-dt * 5);
    }
    // On the glass the cat faces the screen square, not the mouse.
    state.mouseLean += ((mouseFocus && !glassUpright ? 1 : 0) - state.mouseLean) * damp(6);
    {
      const wheelActive = now - state.lastWheel < 260 && !glassUpright;
      mouseWheel.scale.set(1, wheelActive ? 1.4 : 1, 1);
      mouseWheel.rotation.x = wheelActive ? Math.sin(clamp((now - state.wheelAt) / 170, 0, 1) * Math.PI) * 0.4 * state.wheelDir : 0;
    }
    if (padSource) {
      updatePad(padSource());
    } else {
      mouseGroup.position.set(mouseRest.x + (mouseSign > 0 ? Math.min(state.wigX, 0.05) : Math.max(state.wigX, -0.05)), 0, mouseRest.z + state.wigZ);
    }
    mouseBody.material.color.copy(mouseBodyColor).lerp(mouseWheel.material.color, state.mouseDown && mouseInUse && (state.btnM || !state.btnL && !state.btnR) ? 1 : 0);
    leftButtonCover.visible = !padSource && !!state.btnL && state.mouseDown && mouseInUse;
    rightButtonCover.visible = !padSource && !!state.btnR && state.mouseDown && mouseInUse;
    state.rate *= Math.exp(-dt * 1.2);
    // K31/K33: the adapter's mood eases in and out; cross also drives the excitement hooks.
    const moodNow = now < state.moodUntil ? state.mood : null;
    const easeMood = (amount, name, speed) => amount + ((moodNow === name ? 1 : 0) - amount) * damp(speed);
    state.crossAmt = easeMood(state.crossAmt, "cross", 6);
    state.boopAmt = easeMood(state.boopAmt, "boop", 14);
    state.dizzyAmt = easeMood(state.dizzyAmt, "dizzy", 8);
    state.chinAmt = easeMood(state.chinAmt, "chin", 8);
    const excitement = state.crossAmt;
    state.thump *= Math.exp(-dt * 13);
    if (destroyed || paused) {
      frameId = 0;
      return;
    }
    {
      const throttleNow = performance.now();
      const calm = !state.pet && throttleNow >= state.happyUntil && !moodNow && state.crossAmt + state.boopAmt + state.dizzyAmt + state.chinAmt <= 0.01;
      // A glass run counts as input: upright on the glass the wheel no longer touches lastMouse or lastWheel.
      const isQuiet = !state.scene && throttleNow - Math.max(state.lastKey, state.lastMouse, state.wokeAt || 0, lastLookAt, state.glassUntil) > 8000 && calm;
      // Keys, clicks, the wheel, waking and a pounce keep the full rate; the pointer moving alone does not.
      const pointerOnly = calm && !state.mouseDown && !state.down.size && state.act !== "pounce" && throttleNow - Math.max(state.lastKey, state.lastClick, state.lastWheel, state.wokeAt || 0, state.glassUntil) > POINTER_ONLY_AFTER_MS;
      const frameGapMs = frameGap3dMs({
        activeMs: activeFrameMs,
        scene: !!state.scene,
        quiet: isQuiet,
        asleepForMs: isAsleep(throttleNow) ? throttleNow - state.sleepAt : null,
        pointerOnly
      });
      const waitMs = frameGapMs - (throttleNow - lastFrameAt);
      if (waitMs > 4) {
        frameId = 0;
        frameTimer = setTimeout(() => {
          frameTimer = 0;
          if (!destroyed) {
            frameId = requestAnimationFrame(animateFrame);
          }
        }, waitMs - 2);
        return;
      }
      lastFrameAt = throttleNow;
    }
    const stageWidth = stage.clientWidth;
    const stageHeight = stage.clientHeight;
    if (!stageWidth || !stageHeight) {
      frameId = requestAnimationFrame(animateFrame);
      return;
    }
    zzzEl.style.fontSize = stageWidth * 0.063 + "px";
    if (renderer.domElement.width !== Math.round(stageWidth * renderer.getPixelRatio()) || renderer.domElement.height !== Math.round(stageHeight * renderer.getPixelRatio())) {
      renderer.setSize(stageWidth, stageHeight, false);
      camera.aspect = stageWidth / stageHeight;
      camera.fov = stageWidth / stageHeight < 1 ? CAMERA_FOV_TALL : CAMERA_FOV_WIDE;
      camera.updateProjectionMatrix();
    }
    camera.position.copy(cameraHome);
    camera.lookAt(cameraFocus);
    // K33 boop: a sneeze at 900 ms jerks the head, squashes the body, shuts the eyes and twitches the ears.
    const boopMs = moodNow === "boop" ? now - state.moodAt : -1;
    if (boopMs >= 900 && !state.sneezed) {
      state.sneezed = true;
      state.blinkUntil = now + 150;
      if (!prefersReducedMotion) {
        state.thump = 2.5;
        state.thumpSide = 0;
        state.earTw = now + 420;
      }
    }
    const sneezeT = (boopMs - 900) / 280;
    const sneeze = prefersReducedMotion || sneezeT < 0 || sneezeT >= 1 ? 0 : Math.sin(Math.PI * Math.sqrt(sneezeT));
    const wobble = prefersReducedMotion ? 0 : state.dizzyAmt;
    const keyboardDip = Math.exp(-(now - state.jolt) / 55) * 0.03;
    keyboardGroup.position.x = kbScene.x;
    keyboardGroup.position.y = kbScene.y - keyboardDip;
    keyboardGroup.rotation.z = kbScene.tilt;
    keyByCode.forEach(key => {
      if (!key.down && key.glow > 0) {
        key.glow = Math.max(0, key.glow - dt * 5);
      }
      const keyY = 0.145 - (key.down ? 0.045 : 0);
      keyTint.copy(key.base).lerp(keyGlowColor, key.glow);
      // Only a key that changed goes to the GPU: a board at rest uploads nothing.
      if (keyY !== key.y || !keyTint.equals(key.tint)) {
        key.y = keyY;
        key.tint.copy(keyTint);
        syncKey(key);
      }
    });
    state.phase += dt * (asleep ? 0.9 : 1.7 + Math.min(1.4, state.rate * 0.14));
    const breath = prefersReducedMotion ? 0 : Math.sin(state.phase);
    const bounceProgress = (now - state.bounceAt) / 420;
    const bounce = bounceProgress < 1 ? Math.sin(Math.PI * bounceProgress) : 0;
    const pawReachX = (legs.L.pos.z > 0.86 ? legs.L.pos.x - pawRestPos.L.x : 0) + (legs.R.pos.z > 0.86 ? legs.R.pos.x - pawRestPos.R.x : 0);
    const currentAct = state.act;
    const isStretching = currentAct === "stretch";
    const isLicking = currentAct === "lick";
    const isYawning = currentAct === "yawn";
    const isTailFlicking = currentAct === "tail";
    const isPouncing = currentAct === "pounce";
    const actRemaining = state.actUntil - now;
    const yawnOpen = isYawning ? Math.sin(clamp(1 - actRemaining / 1900, 0, 1) * Math.PI) ** 0.7 : 0;
    const pounceCrouch = isPouncing && actRemaining > 520;
    const pounceSwat = isPouncing && actRemaining <= 520 && actRemaining > 120;
    if (isPouncing && actRemaining <= 520 && !state.pounced) {
      state.pounced = true;
      state.bounceAt = now;
    }
    if (!isPouncing) {
      state.pounced = false;
    }
    // K36: a sleeping cat settles into a loaf and gets up on waking.
    state.loaf += ((asleep && !prefersReducedMotion ? 1 : 0) - state.loaf) * damp(asleep ? 1.5 : 6);
    // The scene's crouch is last frame's: sceneOut is filled further down.
    state.low = (state.low || 0) + ((isStretching ? 1 : pounceCrouch ? 0.55 : sceneOut.crouch) - (state.low || 0)) * damp(pounceCrouch ? 9 : 5);
    const loaf = state.loaf < 0.003 ? 0 : state.loaf;
    const heightScale = 1 - loaf * 0.4 - state.low * 0.16;
    bodyGroup.scale.set(SHAPE.bodyW * (1 + loaf * 0.14 + breath * (0.012 + loaf * 0.012) - bounce * 0.03), SHAPE.bodyH * heightScale * (1 + breath * 0.012 + bounce * 0.05 - state.thump * (0.012 + excitement * 0.02)), 1 + loaf * 0.1 + breath * 0.02);
    let maxTapZ = 0;
    for (const tapSide of ["L", "R"]) {
      const tapPaw = legs[tapSide];
      if (tapPaw.held || now - tapPaw.tapAt < 260) {
        maxTapZ = Math.max(maxTapZ, tapPaw.to.z);
      }
    }
    if (maxTapZ) {
      state.fwdGoal = clamp(0.14 + (maxTapZ - keyGrid.z0) * 0.32, 0.14, 0.42);
    }
    state.fwd += ((asleep || glassUpright ? 0 : mouseFocus ? 0.2 : pawsUp ? state.fwdGoal : 0) - state.fwd) * damp(7);
    state.sx += (clamp(pawReachX * 0.13, -0.2, 0.2) - mouseSign * state.mouseLean * 0.24 - state.sx) * damp(9);
    const shearX = state.sx + state.thump * state.thumpSide * 0.012 + (pounceCrouch ? Math.sin(now / 55) * 0.02 : 0);
    const shearZ = state.fwd;
    bodyShearGroup.matrix.set(1, shearX, 0, 0, 0, 1 - shearZ * shearZ * 0.35, 0, 0, 0, shearZ, 1, 0, 0, 0, 0, 1);
    state.tailDown = (state.tailDown || 0) + ((asleep ? 1 : 0) - (state.tailDown || 0)) * damp(2.6);
    const tailReachGoal = tailTap.held || now - tailTap.releasedAt < TAIL_LINGER_MS ? 1 : 0;
    state.tailReach += (tailReachGoal - state.tailReach) * damp(tailReachGoal ? 24 : 6);
    const tailReach = state.tailReach < 0.003 ? 0 : state.tailReach > 0.997 ? 1 : state.tailReach;
    const sinceTailTap = now - tailTap.tapAt;
    if (sinceTailTap < PAW_STROKE_MS) {
      tailTap.pos.lerpVectors(tailTap.from, tailTap.to, 1 - Math.pow(1 - Math.min(1, sinceTailTap / 60), 3));
      tailTap.pos.y += TAIL_LIFT * (sinceTailTap < PAW_RISE_MS ? sinceTailTap / PAW_RISE_MS : 1 - Math.pow((sinceTailTap - PAW_RISE_MS) / PAW_FALL_MS, 2));
    } else {
      if (!tailTap.landed) {
        landPaw(tailTap, now);
      }
      tailTap.pos.copy(tailTap.to);
    }
    poseTail(state.tailDown < 0.003 ? 0 : state.tailDown > 0.997 ? 1 : state.tailDown, isTailFlicking ? Math.sin(now / 85) * Math.sin(clamp(1 - actRemaining / 1400, 0, 1) * Math.PI) : pounceCrouch ? Math.sin(now / 60) * 0.5 : !isTyping ? Math.sin(now / 120) * 0.6 * excitement : 0, tailReach, tailTap.pos);
    tailMesh.rotation.z = (Math.sin(now / 900) * 0.05 * (1 - state.tailDown) + (isTyping ? Math.sin(now / (160 - excitement * 70)) * (0.02 + excitement * 0.07) : 0)) * (1 - tailReach);
    const isHappy = now < state.happyUntil;
    // As in 2D, a mood (cross, boop, dizzy, chin) ends a running idle act and starts none.
    const isIdle = !isTyping && !asleep && !isHappy && !mouseFocus && !moodNow;
    Object.assign(sceneOut, sceneOutRest);
    if (state.scene) {
      if (now > state.scene.until) {
        endScene(false);
      } else if (!isIdle || secure || prefersReducedMotion) {
        endScene(true);
      } else {
        sceneSteppers[state.scene.kind]?.(state.scene, now, dt);
      }
    }
    // K36: a stretch once after waking, at the first idle moment within 10 s.
    if (state.stretchBy && now >= state.stretchBy) {
      state.stretchBy = 0;
    } else if (state.stretchBy && isIdle && !state.act && !state.scene && !secure && !prefersReducedMotion) {
      state.stretchBy = 0;
      state.act = "stretch";
      state.actUntil = now + 1700;
      state.nextAct = now + rand(6000, 12000);
    }
    if (autoActs && isIdle && !state.scene && !prefersReducedMotion && now > state.nextAct) {
      // Stretch and tail stay last: privacy mode leaves them out.
      const idleActs = ["lookL", "lookR", "tilt", "ear", "ear", "lick", "lick", "stare", "stare", "stretch", "tail"];
      state.act = idleActs[Math.floor(Math.random() * (idleActs.length - (secure ? 2 : 0)))];
      state.actUntil = now + ({
        ear: 420,
        lick: 3200,
        stare: 4200,
        tail: 1400
      }[state.act] || 1700);
      state.nextAct = now + rand(6000, 14000);
    }
    if (state.act && (now > state.actUntil || !isIdle)) {
      state.act = null;
    }
    const typingHot = isTyping && now - state.lastKey < 1000;
    const trackingPointer = mouseFocus && state.pointer;
    let pointerDx = 0;
    let pointerDy = 0;
    if (trackingPointer) {
      headScreenTemp.setFromMatrixPosition(headGroup.matrixWorld).project(camera);
      pointerDx = state.pointer.x - headScreenTemp.x;
      pointerDy = state.pointer.y + headScreenTemp.y;
    }
    const softLimit = (vecX, vecY, limit) => {
      const vecLength = Math.hypot(vecX, vecY);
      if (vecLength <= limit) {
        return [vecX, vecY];
      }
      const softScale = (limit + (1 - limit) * (1 - Math.exp(-(vecLength - limit) / 4))) / vecLength;
      return [vecX * softScale, vecY * softScale];
    };
    const lookVec = trackingPointer ? softLimit(pointerDx * 2.2, pointerDy * 2.2, 0.8) : state.pointer ? softLimit(state.pointer.x * 1.2, state.pointer.y * 1.3, 0.8) : [0, 0];
    let pointerNear = 0;
    if (state.pointer && !asleep) {
      if (!trackingPointer) {
        headScreenTemp.setFromMatrixPosition(headGroup.matrixWorld).project(camera);
      }
      pointerNear = 1 - smoothstep(0.25, 1.6, Math.hypot(state.pointer.x - headScreenTemp.x, state.pointer.y + headScreenTemp.y));
    }
    // K36: a scene's look point, projected and limited like the tracked pointer.
    let sceneLook = null;
    if (sceneOut.look && !asleep) {
      headScreenTemp.setFromMatrixPosition(headGroup.matrixWorld).project(camera);
      sceneLookTemp.copy(sceneOut.look).project(camera);
      sceneLook = softLimit((sceneLookTemp.x - headScreenTemp.x) * 2.2, (headScreenTemp.y - sceneLookTemp.y) * 2.2, 0.8);
    }
    const quietMs = now - Math.max(state.lastMouse, state.lastKey, lastLookAt || 0, state.sceneEndAt || 0);
    const isStaring = !asleep && !isTyping && !isHappy && !state.pet && !mouseFocus && (state.act === "stare" || sceneOut.stare || !state.scene && quietMs >= STARE_AFTER_MS && quietMs < STARE_AFTER_MS + STARE_FOR_MS);
    state.pupil += ((asleep ? 1 : isStaring ? 1.5 : 0.85 + pointerNear * 0.6) - state.pupil) * damp(4);
    const turnGoal = asleep || isStaring ? 0 : sceneLook ? sceneLook[0] * 0.4 : trackingPointer ? lookVec[0] * 0.4 : mouseFocus ? mouseSign * -0.36 : typingHot ? state.lastSide === "L" ? -0.3 : 0.3 : state.act === "lookL" ? -0.45 : state.act === "lookR" ? 0.45 : state.pointer && !isTyping ? lookVec[0] * 0.22 : 0;
    const nodGoal = asleep ? 0.5 : moodNow === "chin" ? -0.22 : isStaring ? -0.03 : isYawning ? yawnOpen * -0.3 : pounceCrouch ? 0.16 : isHappy ? -0.12 : isLicking ? 0.34 + Math.sin(now / 140) * 0.09 : isStretching ? -0.18 : typingHot ? 0.3 : sceneLook ? clamp(sceneLook[1] * 0.4, -0.28, 0.4) : trackingPointer ? clamp(lookVec[1] * 0.4, -0.28, 0.4) : mouseFocus ? 0.22 : state.pointer && !isTyping ? clamp(lookVec[1] * 0.2, -0.16, 0.2) : 0;
    const tiltGoal = asleep ? 0.16 : isLicking ? -0.12 : state.act === "tilt" ? 0.2 : isHappy ? (state.petSide || -1) * 0.1 + Math.sin(now / 330) * 0.06 : 0;
    state.turn += (turnGoal - state.turn) * damp(7);
    state.nod += (nodGoal - state.nod) * damp(6);
    state.tilt += (tiltGoal - state.tilt) * damp(5);
    {
      const wakeProgress = (now - (state.wokeAt || -1000000000)) / 750;
      state.shake = wakeProgress > 0.15 && wakeProgress < 1 ? Math.sin(wakeProgress * 26) * 0.16 * (1 - wakeProgress) : 0;
    }
    headGroup.rotation.set(state.nod + excitement * 0.12 + state.thump * (0.05 + excitement * 0.05) + sneeze * 0.3, state.turn + state.shake + Math.sin(now / 330) * 0.12 * wobble, state.tilt + Math.sin(now / 227) * 0.2 * wobble);
    headGroup.position.z = 0.1 - shearZ * 0.5 + loaf * 0.3;
    headGroup.position.y = (SHAPE.bodyH * 2.3 + SHAPE.neck) * (1 - loaf * 0.43 - state.low * 0.16) + breath * 0.018 + bounce * 0.09 - (asleep ? 0.14 : 0) - state.thump * 0.02;
    {
      const headY = headGroup.position.y;
      headShearGroup.matrix.set(1, -shearX, 0, shearX * headY, 0, 1, 0, 0, 0, -shearZ, 1, shearZ * headY, 0, 0, 0, 1);
    }
    if (collarPaint) {
      // At the strap's front on the body, leaning back to face the camera and clear the chest. The 2D drawing hangs
      // the bell and tag from its strap's dip, 10 px below (80, 14); lift it by that so they hang from the painted strap.
      // The plane is in catGroup: it takes the body shear's move but not its skew, so a lean doesn't stretch the tag.
      bodySurface(0.25, COLLAR_BAND_T, collarWorldTemp).multiply(bodyGroup.scale).applyMatrix4(bodyShearGroup.matrix);
      collarMesh.position.set(collarWorldTemp.x, collarWorldTemp.y + 10 * COLLAR_UNIT, collarWorldTemp.z + 0.015);
      collarMesh.rotation.set(-0.34, 0, 0);
      collarMesh.getWorldPosition(collarWorldTemp);
      collarCtx.setTransform(COLLAR_RES, 0, 0, COLLAR_RES, 0, 0);
      // The sway is the neck's sideways position in canvas units: the tag lags behind when the neck moves.
      if (collarPaint(collarCtx, dt, collarWorldTemp.x / COLLAR_UNIT)) {
        collarTexture.needsUpdate = true;
      }
    }
    if (pointerNear > 0.55 && !asleep && !prefersReducedMotion && now > (state.earAt || 0)) {
      state.earTw = now + 420;
      state.earAt = now + rand(2500, 6000);
    }
    // K36: a cursor near the head of an idle cat sets off a pounce, at most every 10 to 15 s.
    if (pointerNear > 0.55 && isIdle && !state.act && !state.scene && !secure && !prefersReducedMotion && now > (state.pounceAt || 0)) {
      state.act = "pounce";
      state.actUntil = now + 1400;
      state.pounceAt = now + rand(10000, 15000);
      // Keep the small-act pool from cutting it short.
      state.nextAct = Math.max(state.nextAct, state.actUntil);
    }
    const earTwitch = state.act === "ear" ? Math.sin((state.actUntil - now) / 420 * Math.PI * 2) * 0.28 : now < (state.earTw || 0) ? Math.sin((state.earTw - now) / 420 * Math.PI * 2) * 0.28 : 0;
    {
      const earHappyLift = state.lidDir < 0 ? smoothstep(0.5, 1, state.lid) * 0.2 : 0;
      // Cross: airplane ears, each tipped outward.
      earPivots[0].rotation.z = 0.24 + earHappyLift + earTwitch + excitement * 0.35;
      earPivots[1].rotation.z = -0.24 - earHappyLift - earTwitch * 0.5 - excitement * 0.35;
      earPivots[0].rotation.x = earPivots[1].rotation.x = excitement * -0.32;
    }
    if (rawDt > 0.4) {
      state.blinkUntil = 0;
      state.blinkAt = now + rand(1500, 3000);
      if (!asleep && !isHappy && !isLicking && !isStretching) {
        state.lid = 0;
      }
    }
    if (now > state.blinkAt) {
      state.blinkUntil = now + 130;
      state.blinkAt = now + rand(2600, 5600);
    }
    state.lidDir = 1;
    const lidGoal = asleep || secure || now < state.blinkUntil && moodNow !== "dizzy" || isHappy || isLicking || isStretching || yawnOpen > 0.25 ? 1 : 0;
    state.lid += (lidGoal - state.lid) * (1 - Math.exp(-rawDt * (lidGoal > state.lid ? 34 : 16)));
    const gazeGoalX = lerp(isStaring ? 0 : sceneLook ? sceneLook[0] : trackingPointer ? lookVec[0] : mouseFocus ? mouseSign * -0.8 : typingHot ? state.lastSide === "L" ? -0.5 : 0.5 : state.pointer ? lookVec[0] : 0, state.crossSide * 0.8, excitement);
    const gazeGoalY = isStaring ? 0 : sceneLook ? sceneLook[1] : trackingPointer ? lookVec[1] : typingHot || mouseFocus ? 1 : state.pointer ? lookVec[1] : 0;
    state.gazeX += (gazeGoalX - state.gazeX) * damp(9);
    state.gazeY += (gazeGoalY - state.gazeY) * damp(9);
    const pupilBoost = (typingHot ? 1.25 : isPouncing ? 1.9 : 1) * (1 - excitement * 0.3) * sceneOut.pupil;
    // Boop, or a scene's butterfly on the nose, crosses the pupils.
    const crossEyes = Math.max(state.boopAmt, sceneOut.crossEyes);
    const eyeX = SHAPE.eyeSpread * 0.37;
    const eyeY = SHAPE.eyeY;
    const eyeW = SHAPE.eyeSize * 0.205;
    const eyeBaseH = eyeW * 0.74;
    const lidClose = state.lid;
    const lidSign = state.lidDir || 1;
    const spiralAmt = state.dizzyAmt;
    if (!prefersReducedMotion && spiralAmt > 0.004) {
      state.dizzyPhase = (state.dizzyPhase + dt * (7.2 + spiralAmt * 3.6)) % (Math.PI * 2);
    }
    spiralTexture.rotation = state.dizzyPhase;
    materials.spiral.opacity = spiralAmt;
    for (const eye of eyes) {
      const archedLid = lidSign < 0;
      const lidShut = lidClose > 0.7;
      const irisH = eyeBaseH * lerp(1, archedLid ? 0.7 : 0.3, smoothstep(0, 0.8, lidClose));
      const irisY = eyeY + (lidSign * irisH * (archedLid ? 0.84 : 0.7) - eyeBaseH) * smoothstep(0.35, 0.7, lidClose);
      eye.iris.material = lidShut ? eye.s < 0 ? materials.shut : materials.shut2 : eye.s < 0 ? materials.eye : materials.eye2;
      placeDecal(eye.iris, eye.s * eyeX, irisY, eyeW * (lidShut ? archedLid ? 0.8 : 0.92 : 1), irisH, eye.s * SHAPE.eyeTilt, 0.008);
      // Dizzy shrinks the pupils away under the spiral; boop crosses them toward the nose and down.
      const pupilW = eyeW * 0.3 * pupilBoost * state.pupil * (1 - spiralAmt);
      const pupilDx = clamp(lerp(state.gazeX, -eye.s * 1.6, crossEyes) * eyeW * 0.42, -(eyeW * 0.9 - pupilW), eyeW * 0.9 - pupilW);
      const irisReach = irisH * Math.sqrt(Math.max(0, 1 - ((Math.abs(pupilDx) + pupilW * 0.7) / eyeW) ** 2));
      const pupilH = Math.min(eyeW * 0.62, irisReach * 0.68) * (1 - spiralAmt);
      const pupilDy = clamp(-lerp(state.gazeY, 1, crossEyes) * eyeBaseH * 0.34, -(irisReach - pupilH), irisReach - pupilH);
      placeDecal(eye.pupil, eye.s * eyeX + pupilDx, irisY + pupilDy, pupilW, pupilH, eye.s * SHAPE.eyeTilt * 0.5, 0.013);
      eye.pupil.visible = lidClose < 0.45 && spiralAmt < 0.97;
      eye.spiral.visible = spiralAmt > 0.01 && !lidShut;
      if (eye.spiral.visible) {
        placeDecal(eye.spiral, eye.s * eyeX, irisY, eyeW, irisH, eye.s * SHAPE.eyeTilt, 0.011);
      }
      eye.lid.visible = lidShut || excitement > 0.02;
      if (lidShut) {
        placeDecal(eye.lid, eye.s * eyeX, irisY + lidSign * irisH * (archedLid ? 0.32 : 0.6), eyeW * (archedLid ? 0.8 : 1.08), irisH, eye.s * SHAPE.eyeTilt, 0.018);
      } else if (eye.lid.visible) {
        // Cross: a wide, shallow lid whose flat lower edge covers the top 0.45 of the eye, slanted down to the nose.
        const crossLidH = irisH * 0.6;
        placeDecal(eye.lid, eye.s * eyeX, irisY + irisH * (1 - 0.9 * excitement) + crossLidH, eyeW * 1.3, crossLidH, eye.s * (SHAPE.eyeTilt + 0.18), 0.018);
      }
      const blushAmount = Math.max(archedLid ? smoothstep(0.5, 1, lidClose) : 0, state.chinAmt);
      eye.blush.visible = blushAmount > 0.02;
      if (eye.blush.visible) {
        placeDecal(eye.blush, eye.s * eyeX * 1.42, eyeY - eyeW * 1.3, eyeW * 0.46 * blushAmount, eyeW * 0.25 * blushAmount, 0, 0.007);
      }
    }
    let pawNearMouth = false;
    // The pounce swats with the paw on the cursor's side, or the other one if that paw is on the mouse.
    const cursorSide = state.pointer && state.pointer.x > 0 ? "R" : "L";
    const swatSide = cursorSide === mousePawSide && mouseInUse ? cursorSide === "L" ? "R" : "L" : cursorSide;
    for (const side of ["L", "R"]) {
      const paw = legs[side];
      const sinceTap = now - paw.tapAt;
      if (sinceTap < PAW_STROKE_MS) {
        const tapEase = 1 - Math.pow(1 - Math.min(1, sinceTap / 60), 3);
        paw.pos.lerpVectors(paw.from, paw.to, tapEase);
        paw.pos.y = sinceTap < PAW_RISE_MS ? lerp(paw.from.y, Math.max(paw.from.y, paw.to.y + 0.7), sinceTap / PAW_RISE_MS) : lerp(Math.max(paw.from.y, paw.to.y + 0.7), paw.to.y - 0.03, Math.pow((sinceTap - PAW_RISE_MS) / PAW_FALL_MS, 2));
      } else {
        if (!paw.landed) {
          landPaw(paw, now);
        }
        if (paw.held) {
          paw.pos.x += (paw.to.x - paw.pos.x) * damp(30);
          paw.pos.z += (paw.to.z - paw.pos.z) * damp(30);
          paw.pos.y += (paw.to.y - 0.04 - paw.pos.y) * damp(30);
        } else if (glassOn && side !== mousePawSide && sinceTap > PAW_STROKE_MS + 110) {
          paw.mode = "glass";
          const { pressed, s } = stepGlassPaw(paw.glass, now - state.glassAt, state.glassDir, prefersReducedMotion);
          const sideSign = side === "L" ? -1 : 1;
          const startY = paw.glass.dir < 0 ? GLASS_Y_HIGH : GLASS_Y_LOW;
          const endY = paw.glass.dir < 0 ? GLASS_Y_LOW : GLASS_Y_HIGH;
          const glassEase = smoothstep(0, 1, s);
          // Pressed: slide from start to end; lifted: back to the start, pulled off the glass.
          const glassY = pressed ? lerp(startY, endY, glassEase) : lerp(endY, startY, glassEase);
          pawTargetTemp.set(sideSign * GLASS_X, glassY, pressed ? GLASS_Z : GLASS_Z - GLASS_LIFT_Z * Math.sin(Math.PI * s));
          paw.pos.lerp(pawTargetTemp, damp(22));
        } else if (side !== mousePawSide && state.glassUntil > 0 && now < state.glassUntil + GLASS_SETTLE_MS && !secure && sinceTap > PAW_STROKE_MS + 110) {
          // Scrolling stopped: the swiping paw comes to the chest, as after typing, then lowers.
          paw.mode = "up";
          pawTargetTemp.copy(pawRaisedPos[side]);
          pawTargetTemp.z += shearZ * 0.6;
          paw.pos.lerp(pawTargetTemp, damp(20));
        } else if (side === mousePawSide && mouseInUse && !glassUpright && sinceTap > PAW_STROKE_MS + 110) {
          paw.mode = "mouse";
          pawTargetTemp.copy(mouseGroup.position);
          // On the pad the paw rests on the glass (a resting foot sits 0.11 above its surface).
          pawTargetTemp.y = padSource ? PAD_TOP_Y + (state.mouseDown ? 0.11 : 0.13) : 0.3 - (state.mouseDown ? 0.05 : 0);
          pawTargetTemp.z += 0.02;
          if (!padSource && now - state.lastWheel < 420) {
            const wheelT = clamp((now - state.wheelAt) / 170, 0, 1);
            pawTargetTemp.y = 0.34 - Math.sin(Math.PI * wheelT) * 0.045;
            pawTargetTemp.z += 0.04 + state.wheelDir * lerp(0.015, -0.015, wheelT);
            paw.pos.lerp(pawTargetTemp, damp(30));
          } else {
            paw.pos.lerp(pawTargetTemp, damp(16));
          }
        } else if (sceneOut.paw && side === sceneOut.paw.side && sinceTap > PAW_STROKE_MS + 110) {
          paw.mode = sceneOut.paw.mode;
          paw.pos.lerp(sceneOut.paw.target, damp(sceneOut.paw.speed));
        } else if (isLicking && side === "R" && sinceTap > PAW_STROKE_MS + 110) {
          paw.mode = "lick";
          headGroup.getWorldPosition(pawTargetTemp);
          pawTargetTemp.x += 0.06;
          pawTargetTemp.y += SHAPE.headSize * -0.56 - Math.sin(now / 140) * 0.05;
          pawTargetTemp.z += SHAPE.headSize * 0.66;
          paw.pos.lerp(pawTargetTemp, damp(12));
          pawNearMouth = paw.pos.distanceTo(pawTargetTemp) < 0.12;
        } else if (pounceSwat && side === swatSide && sinceTap > PAW_STROKE_MS + 110) {
          paw.mode = "swat";
          pawTargetTemp.set((side === "L" ? -1 : 1) * 0.62, 1.25, 1.05);
          paw.pos.lerp(pawTargetTemp, damp(26));
        } else if ((isStretching || loaf > 0.05) && sinceTap > PAW_STROKE_MS + 110) {
          paw.mode = "rest";
          pawTargetTemp.copy(pawRestPos[side]);
          pawTargetTemp.z += isStretching ? 0.85 : loaf * 0.2;
          paw.pos.lerp(pawTargetTemp, damp(8));
        } else if (sinceTap > PAW_STROKE_MS + 110) {
          paw.mode = pawsUp ? "up" : "rest";
          const pawTarget = pawsUp ? pawTargetTemp.copy(pawRaisedPos[side]) : pawRestPos[side];
          if (pawsUp) {
            pawTarget.z += shearZ * 0.6;
          }
          paw.pos.lerp(pawTarget, damp(pawsUp ? 20 : 9));
          if (pawsUp) {
            paw.pos.y += Math.sin(now / 240 + (side === "L" ? 0 : 1.8)) * 0.004;
          }
        }
      }
      shoulderTemp.copy(shoulderAnchor[side]);
      shoulderTemp.x += shearX * shoulderTemp.y;
      shoulderTemp.z += shearZ * shoulderTemp.y;
      shoulderTemp.y = shoulderTemp.y * (1 - shearZ * shearZ * 0.35) * heightScale + breath * 0.02 + bounce * 0.06;
      shoulderTemp.y -= GLASS_SHOULDER_DROP * paw.glassAmt;
      poseLeg(paw, shoulderTemp);
      paw.glassAmt += ((paw.mode === "glass" ? 1 : 0) - paw.glassAmt) * damp(12);
      const onGlass = paw.glassAmt > 0.5;
      paw.foot.visible = !onGlass;
      paw.glassSprite.visible = onGlass;
      // On the glass the arm draws over the body, so its outline shows on the chest and face.
      paw.rim.material = onGlass ? glassArmLine : materials.line;
      paw.core.material = onGlass ? glassArmCore : materials.leg;
      paw.rim.renderOrder = onGlass ? 8 : 1;
      paw.core.renderOrder = onGlass ? 9 : 2;
      if (onGlass) {
        paw.glassSprite.position.copy(paw.pos);
        paw.glassSprite.position.y += GLASS_PAW_RAISE;
        const glassSize = GLASS_PAW_SIZE * lerp(GLASS_PAW_LOW_SCALE, 1, clamp((paw.pos.y - GLASS_Y_LOW) / (GLASS_Y_HIGH - GLASS_Y_LOW), 0, 1));
        paw.glassSprite.scale.set(glassSize, glassSize, 1);
        paw.glassSprite.material.rotation = (side === "L" ? 1 : -1) * GLASS_PAW_TILT;
      }
    }
    renderScene();
    tongue.visible = isLicking && pawNearMouth;
    if (tongue.visible) {
      const tongueSin = Math.sin(now / 140);
      const tongueLen = 0.075 + Math.max(0, -tongueSin) * 0.03;
      tongue.position.set(0.02, -0.32 - tongueLen, 0.64);
      tongue.scale.set(0.05, tongueLen, 0.035);
    }
    mouthMesh.visible = yawnOpen > 0.04;
    if (mouthMesh.visible) {
      placeDecal(mouthMesh, 0, -0.29 - yawnOpen * 0.05, 0.03 + yawnOpen * 0.085, 0.01 + yawnOpen * 0.14, 0, 0.012);
    }
    zzzEl.style.display = asleep ? "block" : "none";
    if (asleep) {
      headGroup.getWorldPosition(headScreenTemp);
      headScreenTemp.x += 0.5;
      headScreenTemp.y += 0.5;
      headScreenTemp.project(camera);
      zzzEl.style.left = (headScreenTemp.x + 1) / 2 * stageWidth + "px";
      zzzEl.style.top = (1 - headScreenTemp.y) / 2 * stageHeight + "px";
    }
    // K33 overlays, none while asleep or in privacy mode.
    const moodFx = !asleep && !secure;
    const overlayFont = stageWidth * 0.063 + "px";
    const placeOverlay = (el, amount, dx, dy) => {
      el.style.display = amount > 0.02 ? "block" : "none";
      if (amount > 0.02) {
        headGroup.getWorldPosition(headScreenTemp);
        headScreenTemp.x += dx;
        headScreenTemp.y += dy;
        headScreenTemp.project(camera);
        el.style.left = (headScreenTemp.x + 1) / 2 * stageWidth + "px";
        el.style.top = (1 - headScreenTemp.y) / 2 * stageHeight + "px";
        el.style.opacity = String(Math.min(1, amount));
        el.style.fontSize = overlayFont;
      }
    };
    placeOverlay(veinEl, moodFx ? excitement : 0, -0.85, 0.45);
    placeOverlay(starsEl, moodFx ? state.dizzyAmt : 0, 0, 0.78);
    if (moodFx && moodNow === "chin" && state.chinAmt > 0.42 && now >= state.nextHeartAt) {
      state.nextHeartAt = now + rand(440, 680);
      const heartSide = Math.random() < 0.5 ? -1 : 1;
      headGroup.getWorldPosition(headScreenTemp);
      headScreenTemp.x += heartSide * rand(0.62, 0.8);
      headScreenTemp.y += rand(-0.2, 0);
      headScreenTemp.project(camera);
      const heartEl = document.createElement("div");
      heartEl.className = "cat3d-heart";
      heartEl.innerHTML = HEART_SVG;
      heartEl.style.cssText = "left:" + (headScreenTemp.x + 1) / 2 * stageWidth + "px;top:" + (1 - headScreenTemp.y) / 2 * stageHeight + "px;font-size:" + overlayFont + ";--side:" + heartSide;
      heartEl.onanimationend = () => {
        heartEl.remove();
        hearts.delete(heartEl);
      };
      hearts.add(heartEl);
      stage.appendChild(heartEl);
    }
    if (!moodFx && hearts.size) {
      hearts.forEach(heartEl => heartEl.remove());
      hearts.clear();
    }
    state.chips = state.chips.filter(chip => {
      if (!chip.gone && !state.down.has(chip.code) && now - chip.born > 300) {
        chip.gone = now;
      }
      const fadeOut = chip.gone ? (now - chip.gone) / 240 : 0;
      if (fadeOut >= 1) {
        chip.el.remove();
        return false;
      }
      headScreenTemp.set(chip.k.x, 0.75, chip.k.z).project(camera);
      chip.el.style.left = (headScreenTemp.x + 1) / 2 * stageWidth + "px";
      chip.el.style.top = (1 - headScreenTemp.y) / 2 * stageHeight - fadeOut * 8 + "px";
      chip.el.style.opacity = String(Math.min(1, (now - chip.born) / 80) * (1 - fadeOut));
      return true;
    });
    frameId = requestAnimationFrame(animateFrame);
  }
  const findCoatIndex = coatId => Math.max(0, coats.findIndex(coat => coat.id === coatId));
  coatIndex = findCoatIndex(initialOptions.coat);
  applyCoat(coatIndex);
  applyShape();
  frameId = requestAnimationFrame(animateFrame);
  // Runs after applyCoat, which restores every part an empty override leaves alone.
  const applyColorOverrides = () => {
    const { eyeColor, keyColor, mouseColor, armColor, pawColor, eyeColorRight, earColor, innerEarColor, accentColor } = overrides;
    if (eyeColor) {
      paintIris(0, eyeColor, eyeColor);
      paintIris(1, eyeColor, eyeColor);
      materials.shut.color.set(eyeColor);
      materials.shut2.color.set(eyeColor);
      keyGlowColor.set(eyeColor);
    }
    if (eyeColorRight) {
      paintIris(1, eyeColorRight, eyeColorRight);
      materials.shut2.color.set(eyeColorRight);
    }
    if (armColor) {
      applyLegColors({ ...coats[coatIndex], leg: armColor, legFade: [0.38, 0.62] });
    }
    if (pawColor) {
      materials.paw.color.set(pawColor);
    }
    if (earColor) {
      materials.ear.color.set(earColor);
    }
    if (innerEarColor) {
      materials.inner.color.set(innerEarColor);
    }
    // No coat has an accent: unset, the keycaps and mouse are orange and the key glow keeps the eye colour.
    keyPalette.accent.set(accentColor || "#f2b25c");
    if (accentColor) {
      keyGlowColor.set(accentColor);
    }
    if (keyColor) {
      keyGlowColor.set(keyColor);
    }
    mouseWheel.material.color.set(mouseColor || accentColor || "#f2b25c");
  };
  const shadeHex = (baseColor, factor) => "#" + new THREE.Color(baseColor).multiplyScalar(factor).getHexString();
  const hexLuminance = colorHex => {
    const parsedColor = new THREE.Color(colorHex);
    return parsedColor.r * 0.2126 + parsedColor.g * 0.7152 + parsedColor.b * 0.0722;
  };
  const buildCustomCoat = custom => {
    const pickHex = (value, fallback) => /^#[0-9a-fA-F]{6}$/.test(value || "") ? value : fallback;
    const furHex = pickHex(custom.fur, "#a08a6c");
    const pattern = custom.pattern || "solid";
    const furLuma = hexLuminance(furHex);
    const isDark = furLuma < 0.08;
    const isPale = furLuma > 0.7;
    const patchHex = pickHex(custom.white, pattern === "bicolor" || pattern === "tabbyWhite" ? "#f8f6ef" : furHex);
    const maskHex = pickHex(custom.mask, undefined);
    const legHex = pickHex(custom.leg, maskHex);
    const eyeHex = pickHex(custom.eyeLeft, "#e2b93b");
    const eye2Hex = pickHex(custom.eyeRight, eyeHex);
    // paintCoat composes layers with pattern.includes(...), so a tabby can also carry points and a bib.
    const layers = [pattern.startsWith("tabby") ? "tabby" : pattern === "calico" ? "calico" : "", maskHex ? "points" : "", custom.bib === true ? "bicolor" : ""];
    return {
      id: "custom",
      pattern: layers.filter(Boolean).join(" "),
      mask: maskHex,
      lid: maskHex,
      leg: legHex,
      legFade: legHex && legHex !== furHex ? [0.38, 0.62] : undefined,
      blaze: Number.isFinite(custom.blaze) ? Math.min(Math.max(custom.blaze, 0), 1) : 1,
      shut: pickHex(custom.shut, undefined),
      dark: isDark,
      pale: isPale,
      fur: furHex,
      patch: patchHex,
      paw: pickHex(custom.paw, patchHex),
      // Off a tabby the forehead marks hide in the coat: the fur, or the bicolor cap they sit on.
      stripe: pattern.startsWith("tabby") ? pickHex(custom.stripe, shadeHex(furHex, 0.55)) : maskHex && custom.bib === true ? maskHex : furHex,
      ring: pickHex(custom.ring, undefined),
      ringWide: custom.ringWide === true,
      patchA: pickHex(custom.spotA, "#e9973f"),
      patchB: pickHex(custom.spotB, "#1d1c1a"),
      ear: pickHex(custom.ear, furHex),
      tail: pickHex(custom.tail, furHex),
      inner: pickHex(custom.inner, "#e6a6a0"),
      eye: eyeHex,
      eye2: eye2Hex,
      eyeBottom: pickHex(custom.eyeLeftBottom, eyeHex),
      eye2Bottom: pickHex(custom.eyeRightBottom, pickHex(custom.eyeLeftBottom, eye2Hex)),
      pupil: pickHex(custom.pupilLeft, "#0b0b0b"),
      pupil2: pickHex(custom.pupilRight, pickHex(custom.pupilLeft, "#0b0b0b")),
      line: isPale ? "#8a8676" : isDark ? "#8b8f86" : shadeHex(furHex, 0.4),
      whisker: isPale ? "#b5b1a2" : "#f4f4ee",
      whiskerOut: isPale ? "#b5b1a2" : isDark ? furHex : undefined
    };
  };
  const tapAnywhere = userHand => {
    const now = performance.now();
    const pawSide = userHand === "Left" ? "R" : "L";
    markInput(now);
    reachForKey(pawSide, (pawSide === "L" ? -1 : 1) * rand(0.45, 1), keyGrid.z0 + rand(0.35, 0.7), now, null);
  };
  let prevKeys = new Set();
  let prevButtonCount = 0;
  let buttonDownSince = 0;
  const SHORT_HOLD_MS = 1400;
  const LONG_HOLD_MS = 60000;
  const holdInfo = new Map();
  let holdKeys = initialOptions.holdKeys !== false;
  const isModifierCode = code => /^(Meta|Control|Alt)(Left|Right)$/.test(code);
  const hasModifier = codes => [...codes].some(isModifierCode);
  const holdTimer = setInterval(() => {
    const now = performance.now();
    for (const [code, info] of holdInfo) {
      if (now - info.at > (code === "CapsLock" ? 300 : info.command || !holdKeys ? SHORT_HOLD_MS : LONG_HOLD_MS)) {
        releaseKey(code);
        holdInfo.delete(code);
      }
    }
    if (state.mouseDown && buttonDownSince && now - buttonDownSince > LONG_HOLD_MS) {
      state.mouseDown = false;
    }
  }, 200);
  return {
    coats: coats.map(coat => coat.id),
    frames: () => framesRendered,
    setInput(keys, buttons, tail) {
      for (const releasedCode of prevKeys) {
        if (!keys.has(releasedCode)) {
          releaseKey(releasedCode);
          holdInfo.delete(releasedCode);
        }
      }
      const modifierHeld = hasModifier(keys);
      for (const pressedCode of keys) {
        if (!prevKeys.has(pressedCode)) {
          if (tail && tail.has(pressedCode) && keyByCode.has(pressedCode)) {
            pressTail(pressedCode, performance.now());
          } else {
            pressKey(pressedCode);
          }
          holdInfo.set(pressedCode, {
            at: performance.now(),
            command: modifierHeld && !isModifierCode(pressedCode)
          });
        } else if (modifierHeld && holdInfo.has(pressedCode) && !isModifierCode(pressedCode)) {
          holdInfo.get(pressedCode).command = true;
        }
      }
      prevKeys = new Set(keys);
      const now = performance.now();
      const buttonCount = buttons.size;
      if (buttonCount !== prevButtonCount) {
        markInput(now);
        state.lastMouse = state.lastClick = now;
        state.mouseDown = buttonCount > 0;
        prevButtonCount = buttonCount;
        buttonDownSince = buttonCount > 0 ? now : 0;
      }
      state.btnL = buttons.has("left");
      state.btnR = buttons.has("right");
      state.btnM = buttons.has("middle");
    },
    tap(userHand) {
      if (!followKeys) {
        tapAnywhere(userHand);
        return;
      }
      const calledAt = performance.now();
      setTimeout(() => {
        if (!destroyed && lastKeyPressAt < calledAt && !state.down.size && !prevKeys.size) {
          tapAnywhere(userHand);
        }
      }, 45);
    },
    setOptions(options) {
      if ("showKeyboard" in options) {
        showKeyboard = !!options.showKeyboard;
        keyboardGroup.visible = showKeyboard;
      }
      // K38: the adapter hides the tail while the cat peeks from a screen edge.
      if ("showTail" in options) {
        tailMesh.visible = !!options.showTail;
      }
      if ("showMouse" in options) {
        mouseGroup.visible = !!options.showMouse;
      }
      if ("followKeys" in options) {
        followKeys = !!options.followKeys;
        if (!followKeys) {
          [...state.down.keys()].forEach(releaseKey);
          prevKeys = new Set();
          holdInfo.clear();
        }
      }
      if ("leftMouse" in options) {
        setLeftMouse(!!options.leftMouse);
      }
      let recolor = false;
      for (const name of Object.keys(overrides)) {
        if (name in options) {
          overrides[name] = options[name] || "";
          recolor = true;
        }
      }
      if ("customCoat" in options && options.customCoat) {
        coats[findCoatIndex("custom")] = buildCustomCoat(options.customCoat);
        recolor = recolor || coats[coatIndex].id === "custom";
      }
      if ("coat" in options) {
        coatIndex = findCoatIndex(options.coat);
        recolor = true;
      }
      // One repaint for any coat or colour change: the coat, then the overrides on top.
      if (recolor) {
        applyCoat(coatIndex);
        applyColorOverrides();
      }
      if ("capLetters" in options) {
        keyLabelMeshes.forEach(letter => {
          letter.visible = options.capLetters === true;
        });
      }
      if ("boardColor" in options) {
        keyboardBase.material.color.set(options.boardColor || "#22231f");
      }
      if ("mouseBodyColor" in options) {
        mouseBodyColor.set(options.mouseBodyColor || "#fbfbf3");
      }
      if ("sleepMs" in options) {
        sleepAfterMs = clamp(+options.sleepMs || 300000, 5000, 7200000);
      }
      if ("fpsCap" in options) {
        activeFrameMs = options.fpsCap ? Math.max(16, 1000 / options.fpsCap) : 16;
      }
      if ("outline" in options) {
        outlineEnabled = options.outline === true;
      }
      if ("collarPaint" in options) {
        collarPaint = typeof options.collarPaint === "function" ? options.collarPaint : null;
        collarMesh.visible = !!collarPaint;
        if (!collarPaint) {
          collarCtx.setTransform(1, 0, 0, 1, 0, 0);
          collarCtx.clearRect(0, 0, collarCanvas.width, collarCanvas.height);
        }
      }
      if ("collarBand" in options) {
        const band = options.collarBand;
        const next = band && typeof band.color === "string" && typeof band.edge === "string" ? { color: band.color, edge: band.edge } : null;
        if (next?.color !== collarBand?.color || next?.edge !== collarBand?.edge) {
          collarBand = next;
          if (paintedCoat) {
            paintCoat(paintedCoat);
          }
        }
      }
      if ("autoActs" in options) {
        autoActs = options.autoActs !== false;
      }
      if ("holdKeys" in options) {
        holdKeys = options.holdKeys !== false;
      }
      if ("mouseRange" in options) {
        mouseRange = clamp(+options.mouseRange || 1, 0.5, 2.5);
      }
      if ("keyLabels" in options) {
        showKeyLabels = options.keyLabels !== false;
        state.chips.forEach(chip => chip.el.style.display = showKeyLabels ? "" : "none");
      }
      if ("everywhere" in options) {
        followEverywhere = !!options.everywhere;
        if (!followEverywhere) {
          state.pointer = null;
        }
      }
    },
    lookAt(pointerX, pointerY) {
      if (!followEverywhere || !Number.isFinite(pointerX) || !Number.isFinite(pointerY)) {
        return;
      }
      state.pointer = {
        x: clamp(pointerX, -40, 40),
        y: clamp(pointerY, -40, 40)
      };
      lastLookAt = performance.now();
    },
    pause(pauseFlag) {
      paused = !!pauseFlag;
      if (!paused && !frameId && !frameTimer && !destroyed) {
        frameId = requestAnimationFrame(animateFrame);
      }
    },
    setSecure(secureFlag) {
      const wasSecure = secure;
      secure = !!secureFlag;
      if (secure && !wasSecure) {
        [...state.down.keys()].forEach(releaseKey);
        prevKeys = new Set();
        holdInfo.clear();
        markInput(performance.now());
      }
    },
    releasePet() {
      endPetting();
    },
    overPet(ndcX, ndcY) {
      if (!Number.isFinite(ndcX) || !Number.isFinite(ndcY) || Math.abs(ndcX) > 1.05 || Math.abs(ndcY) > 1.05) {
        return false;
      }
      const isShown = object => {
        for (let node = object; node; node = node.parent) {
          if (!node.visible) {
            return false;
          }
        }
        return true;
      };
      for (const [offsetX, offsetY] of [[0, 0], [0.035, 0], [-0.035, 0], [0, 0.035], [0, -0.035]]) {
        ndc.set(ndcX + offsetX, -(ndcY + offsetY));
        raycaster.setFromCamera(ndc, camera);
        if (raycaster.intersectObjects(scene.children, true).some(hit => hit.object !== floorMesh && hit.object !== floorEdgeMesh && isShown(hit.object))) {
          return true;
        }
      }
      return false;
    },
    overHead(ndcX, ndcY) {
      if (!Number.isFinite(ndcX) || !Number.isFinite(ndcY) || Math.abs(ndcX) > 1 || Math.abs(ndcY) > 1) {
        return false;
      }
      ndc.set(ndcX, -ndcY);
      raycaster.setFromCamera(ndc, camera);
      return raycaster.intersectObject(headGroup, true).length > 0;
    },
    // A drawn (not transparent) pixel of the collar is under the point, with nothing shown in front of it.
    overCollar(ndcX, ndcY) {
      if (!collarPaint || !Number.isFinite(ndcX) || !Number.isFinite(ndcY) || Math.abs(ndcX) > 1 || Math.abs(ndcY) > 1) {
        return false;
      }
      const nearest = nearestShownHit(ndcX, ndcY);
      const hits = [];
      THREE.Mesh.prototype.raycast.call(collarMesh, raycaster, hits);
      const hit = hits[0];
      if (!hit || !hit.uv || nearest && nearest.distance < hit.distance) {
        return false;
      }
      const pixelX = Math.min(collarCanvas.width - 1, Math.floor(hit.uv.x * collarCanvas.width));
      const pixelY = Math.min(collarCanvas.height - 1, Math.floor((1 - hit.uv.y) * collarCanvas.height));
      return collarCtx.getImageData(pixelX, pixelY, 1, 1).data[3] > 24;
    },
    // The nearest shown thing under the point is the torso: not the head, legs, paws or tail (they sit on the keys), a key or the mouse.
    overBody(ndcX, ndcY) {
      if (!Number.isFinite(ndcX) || !Number.isFinite(ndcY) || Math.abs(ndcX) > 1 || Math.abs(ndcY) > 1) {
        return false;
      }
      for (let node = nearestShownHit(ndcX, ndcY)?.object; node; node = node.parent) {
        if (node === bodyGroup) {
          return true;
        }
      }
      return false;
    },
    // The KeyboardEvent code of the key under the point, when nothing shown is in front of it.
    keyAt(ndcX, ndcY) {
      if (!Number.isFinite(ndcX) || !Number.isFinite(ndcY) || Math.abs(ndcX) > 1 || Math.abs(ndcY) > 1) {
        return null;
      }
      const hit = nearestShownHit(ndcX, ndcY);
      if (hit && keyCodesByInstance.has(hit.object)) {
        return keyCodesByInstance.get(hit.object)[hit.instanceId];
      }
      if (!hit || keyCodeByMesh.has(hit.object)) {
        return hit ? keyCodeByMesh.get(hit.object) : null;
      }
      if (hit.object !== keyboardBase) {
        return null;
      }
      // The gaps between keys show the board: take the key whose cell the point is in.
      for (const key of keyByCode.values()) {
        if (Math.abs(hit.point.x - key.x) <= key.w / 2 + 0.02 && Math.abs(hit.point.z - key.z) <= keyGrid.unit / 2) {
          return key.code;
        }
      }
      return null;
    },
    wheel(deltaY, glass = 0, still = false) {
      const now = performance.now();
      if (glass !== 0 && still) {
        // Upright on the glass the cat has let go of the mouse: no wheel flick, and when the run ends the
        // paw does not go back to the mouse.
        markInput(now);
        state.lastMouse = -1000000000;
      } else {
        scrollWheel(deltaY < 0 ? -1 : 1, now);
      }
      if (glass !== 0) {
        if (now > state.glassUntil) {
          paintGlassPaw();
          state.glassAt = now;
          legs.L.glass = { u: -1, dir: glass };
          legs.R.glass = { u: -1, dir: glass };
        }
        state.glassUntil = now + GLASS_HOLD_MS;
        state.glassDir = glass;
        state.glassStill = still;
      } else {
        state.glassUntil = 0;
      }
    },
    mouseMoved() {
      const now = performance.now();
      markInput(now);
      state.lastMouse = now;
      if (now - mouseMotion.at > 2000) {
        state.wigX = clamp(state.wigX + rand(-0.07, 0.07), -0.16, 0.16);
        state.wigZ = clamp(state.wigZ + rand(-0.06, 0.06), -0.12, 0.12);
      }
    },
    pointerMoved(moveX, moveZ) {
      if (!Number.isFinite(moveX) || !Number.isFinite(moveZ)) {
        return;
      }
      const now = performance.now();
      const pixelScale = (stage.clientWidth || 300) / POINTER_REF_WIDTH;
      if (mouseMotion.px !== null && now - mouseMotion.at < 300) {
        const elapsed = Math.max(0.016, (now - mouseMotion.at) / 1000);
        const velX = (moveX - mouseMotion.px) * pixelScale / elapsed;
        const velZ = (moveZ - mouseMotion.pz) * pixelScale / elapsed;
        mouseMotion.vx += (velX - mouseMotion.vx) * 0.5;
        mouseMotion.vz += (velZ - mouseMotion.vz) * 0.5;
      }
      mouseMotion.px = moveX;
      mouseMotion.pz = moveZ;
      mouseMotion.at = now;
    },
    clear() {
      [...state.down.keys()].forEach(releaseKey);
      prevKeys = new Set();
      holdInfo.clear();
      prevButtonCount = 0;
      buttonDownSince = 0;
      state.mouseDown = false;
      state.btnL = state.btnR = state.btnM = false;
    },
    state() {
      const now = performance.now();
      if (isAsleep(now)) {
        return "sleeping";
      } else if (state.pet || now < state.happyUntil) {
        return "petting";
      } else if (now - state.lastKey < 3000) {
        return "typing";
      } else if (mouseGroup.visible && now - state.lastMouse < 2200) {
        return "mouse";
      } else {
        return "idle";
      }
    },
    stare() {
      state.act = "stare";
      state.actUntil = performance.now() + 4200;
    },
    fastForwardToSleep() {
      state.sleepAt = performance.now();
      state.lastKey = state.lastMouse = -1000000000;
    },
    destroy() {
      destroyed = true;
      clearInterval(holdTimer);
      cancelAnimationFrame(frameId);
      clearTimeout(frameTimer);
      state.chips.forEach(chip => chip.el.remove());
      if (pad) {
        pad.group.traverse(node => {
          if (node.isMesh) {
            node.geometry.dispose();
            node.material.dispose();
          }
        });
      }
      zzzEl.remove();
      veinEl.remove();
      starsEl.remove();
      hearts.forEach(heartEl => heartEl.remove());
      renderer.domElement.remove();
      sceneTarget.dispose();
      outlineMaterial.dispose();
      // Each 2D↔3D switch creates a new WebGL context and WebKit caps live contexts, so free this one now.
      renderer.forceContextLoss();
      renderer.dispose();
    },
    pet(petMs, petSide) {
      const now = performance.now();
      // The removed pointerdown listener woke the cat when its head was pressed.
      markInput(now);
      state.pet = true;
      state.petSide = petSide ?? state.petSide ?? 1;
      state.happyUntil = 1000000000000000;
      state.petUntil = now + petMs;
    },
    wake() {
      markInput(performance.now());
    },
    playAct(actName, actMs) {
      // No markInput: a yawn must not postpone sleep.
      state.act = actName;
      state.actUntil = performance.now() + (actMs ?? ({
        ear: 420,
        lick: 3200,
        stare: 4200,
        tail: 1400
      }[actName] ?? 1700));
    },
    mouseChip(button, chipBg, chipFg) {
      const mouseChips = state.chips.filter(chip => chip.code.startsWith("Mouse"));
      if (mouseChips.length > 1) {
        mouseChips[0].el.remove();
        state.chips.splice(state.chips.indexOf(mouseChips[0]), 1);
      }
      const buttonPart = button === "left" ? leftButtonCover : button === "right" ? rightButtonCover : mouseWheel;
      if (!buttonPart.geometry.boundingSphere) {
        buttonPart.geometry.computeBoundingSphere();
      }
      buttonPart.updateWorldMatrix(true, false);
      const partAt = buttonPart.localToWorld(buttonPart.geometry.boundingSphere.center.clone());
      // Never in state.down, so the frame loop fades it like a released key chip.
      addChip({
        label: button === "left" ? "LMB" : button === "right" ? "RMB" : "MMB",
        code: "Mouse" + button,
        x: partAt.x,
        z: partAt.z
      });
      const chipEl = state.chips[state.chips.length - 1].el;
      chipEl.style.background = chipBg;
      chipEl.style.color = chipFg;
    },
    setPadSource(source) {
      padSource = source || null;
      if (padSource && !pad) {
        pad = buildPad();
      }
      if (pad) {
        pad.group.visible = !!padSource;
      }
      // mouseGroup itself stays visible: it gates mouseInUse. The frame loop re-hides the button covers.
      for (const mousePart of mouseGroup.children) {
        mousePart.visible = !padSource;
      }
    },
    setMood(mood, moodMs) {
      const now = performance.now();
      // As in 2D, the cross glance locks to the side away from the pointer when cross begins.
      if (mood === "cross" && state.mood !== "cross") {
        state.crossSide = state.pointer && state.pointer.x < 0 ? 1 : -1;
      }
      state.mood = mood;
      state.moodAt = now;
      state.moodUntil = moodMs == null ? Infinity : now + moodMs;
      state.sneezed = false;
      // Boop and dizzy need open eyes, so they end a pet (a chin scratch's too), as in 2D.
      if (mood === "boop" || mood === "dizzy") {
        state.pet = false;
        state.happyUntil = 0;
      }
      if (mood === "boop" && !prefersReducedMotion) {
        state.earTw = now + 420;
      }
      resumeLoop();
    },
    // K38: the paw and outline colours, for the edge-peek paws the adapter draws.
    peekColors() {
      return { paw: "#" + materials.paw.color.getHexString(), line: "#" + materials.line.color.getHexString() };
    },
    // K36: the adapter starts a scene for sceneMs, or ends it (and brings the keyboard back) with null.
    idleScene(sceneKind, sceneMs) {
      const now = performance.now();
      if (!sceneKind) {
        if (state.scene || state.kbAway) {
          endScene(true);
        }
        return;
      }
      if (prefersReducedMotion || secure || paused || isAsleep(now)) {
        return;
      }
      if (state.scene) {
        endScene(false);
      }
      state.act = null;
      state.scene = { kind: sceneKind, t0: now, until: now + (sceneMs ?? 20000), data: {} };
      resumeLoop();
    }
  };
}
