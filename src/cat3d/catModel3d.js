// 3D cat model imported from a fork of KuroCat. MIT License, Copyright (c) 2026 KuroCat Contributors.
// Generated from cat.js (sha256 8a235736dc550f3e4c36b6c40f2be3be9563cba14b128b45689d02060b6bb5be)
// by scripts/cat3d/import.mjs with names from scripts/cat3d/rename-map.json.
// Commit 1 is generated only (verify with --check); later commits edit this file by hand.

window.createCat = function (stageEl, initialOptions = {}) {
  const stage = stageEl;
  const statusEl = document.createElement("div");
  const elementsByName = {};
  const getElement = name => elementsByName[name] ||= document.createElement(name.startsWith("btn") ? "button" : "div");
  const listenerCleanups = [];
  const addWindowListener = (eventName, handler, listenerOptions) => {
    window.addEventListener(eventName, handler, listenerOptions);
    listenerCleanups.push(() => window.removeEventListener(eventName, handler, listenerOptions));
  };
  let destroyed = false;
  let frameId = 0;
  let followKeys = false;
  let lastKeyPressAt = -1000000000;
  let lastFrameAt = -1000000000;
  let frameTimer = 0;
  let paused = false;
  let lastLookAt = -1000000000;
  let secure = false;
  let eyeColor = "";
  let keyColor = "";
  let coatIndex = 0;
  let mouseBodyColor = new THREE.Color("#fbfbf3");
  let outlineEnabled = initialOptions.outline === true;
  let followEverywhere = false;
  const prefersReducedMotion = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const clamp = (value, min, max) => Math.max(min, Math.min(max, value));
  const lerp = (start, end, amount) => start + (end - start) * amount;
  const rand = (low, high) => low + Math.random() * (high - low);
  const vec3 = (x, y, z) => new THREE.Vector3(x, y, z);
  let renderer;
  try {
    renderer = new THREE.WebGLRenderer({
      antialias: true,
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
  const renderScene = () => {
    if (!outlineEnabled) {
      renderer.render(scene, camera);
      return;
    }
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
  const cameraHome = vec3(0, 5, 10.2);
  const cameraFocus = vec3(0, 1.35, 0.45);
  const urlParams = new URLSearchParams(location.search);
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
    line: backFaceMaterial("#8b8f86"),
    eye: offsetMaterial("#b9d36b", 1),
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
  const keyRestColor = new THREE.Color("#fbfbf3");
  const keyGlowColor = new THREE.Color("#b9d36b");
  KEY_ROWS.forEach((row, rowIndex) => {
    let rowCursor = 0;
    row.forEach(([code, keyWidth, label]) => {
      const keyX = KEYBOARD_X + (7.5 - (rowCursor + keyWidth / 2)) * keyGrid.unit;
      const keyZ = keyGrid.z0 + (4 - rowIndex + 0.5) * keyGrid.unit;
      const baseColor = code === "Enter" || code === "Backquote" ? keyPalette.accent : keyWidth > 1 && code !== "Space" || /^(Alt|Meta|Control)/.test(code) ? keyPalette.mod : keyPalette.plain;
      const keyMesh = new THREE.Mesh(makeRoundedSlab(keyWidth * keyGrid.unit - 0.03, keyGrid.unit - 0.03, 0.035, 0.09), basicMaterial("#fbfbf3"));
      keyMesh.geometry.translate(0, -0.045, 0);
      keyMesh.position.set(keyX, 0.145, keyZ);
      keyboardGroup.add(keyMesh);
      keyByCode.set(code, {
        code: code,
        label: label,
        mesh: keyMesh,
        base: baseColor,
        ox: keyX - KEYBOARD_X,
        x: keyX,
        z: keyZ,
        down: false,
        glow: 0
      });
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
        labelMesh.position.y = 0.047;
        labelMesh.renderOrder = 2;
        labelMesh.visible = initialOptions.capLetters === true;
        keyMesh.add(labelMesh);
        keyLabelMeshes.push(labelMesh);
      }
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
      key.mesh.position.x = key.x;
    });
    mouseRest.x = (-1.795 + KEYBOARD_X) * mouseSign;
  }
  const rightPawCodes = new Set(["Escape", "F1", "F2", "F3", "F4", "F5", "Backquote", "Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Tab", "KeyQ", "KeyW", "KeyE", "KeyR", "KeyT", "CapsLock", "KeyA", "KeyS", "KeyD", "KeyF", "KeyG", "ShiftLeft", "KeyZ", "KeyX", "KeyC", "KeyV", "KeyB", "ControlLeft", "AltLeft", "MetaLeft"]);
  const pawSideFor = code => rightPawCodes.has(code) ? "R" : "L";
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
    bodyMesh.geometry = new THREE.ParametricGeometry((aroundT, heightT, outPoint) => {
      const bodyY = heightT * BODY_HEIGHT;
      const angle = aroundT * Math.PI * 2;
      const baseRound = Math.sqrt(1 - (1 - Math.min(1, bodyY / 0.12)) ** 2);
      const widthScale = (1 + (neckWidth - 1) * smoothstep(1.15, 1.95, bodyY)) * (1 + (shoulderWidth - 1) * smoothstep(0.55, 1.4, bodyY) * (1 - smoothstep(1.6, 2.25, bodyY))) * (1 + smoothstep(1.72, 2.2, bodyY) * 0.34);
      const depthScale = 1 + (widthScale / (1 + smoothstep(1.72, 2.2, bodyY) * 0.34) - 1) * 0.3;
      const topTaper = 1 - smoothstep(2.17, 2.46, bodyY) * 0.8;
      outPoint.set(Math.cos(angle) * bodyRadiusX(bodyY) * widthScale * baseRound * topTaper, bodyY, bodyCenterZ(bodyY) + (1 - topTaper) * 0.1 + Math.sin(angle) * bodyRadiusZ(bodyY) * depthScale * baseRound * topTaper);
    }, 56, 44);
  }
  const chestPatch = addAt(bodyGroup, makeEllipsoid(1, materials.patch, 0.3, 0.5, 0.16), 0, 1.22, 0.4);
  const footGroups = [-1, 1].map(footSide => {
    const footGroup = new THREE.Group();
    footGroup.position.set(footSide * 0.6, 0.1, 0.25);
    catGroup.add(footGroup);
    const footOutline = addAt(footGroup, makeEllipsoid(1, materials.line, 0.216, 0.118, 0.325), 0, -0.012, 0.022);
    const footFill = addAt(footGroup, makeEllipsoid(1, materials.patch, 0.2, 0.11, 0.31), 0, 0, 0);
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
      for (const maskWrap of [-1, 0, 1]) {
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
      const patchLeftEdge = [[0.25, 0.715], [0.17, 0.715], [0.09, 0.5], [0.04, 0.02]];
      const patchRightEdge = [[0.25, 0.715], [0.33, 0.715], [0.41, 0.5], [0.46, 0.02]];
      for (const shadowCtx of [bodyCtx, headCtx]) {
        shadowCtx.save();
        shadowCtx.shadowColor = coat.patch;
        shadowCtx.shadowBlur = COAT_TEXTURE_SIZE * 0.03;
        shadowCtx.fillStyle = coat.patch;
      }
      bodyCtx.beginPath();
      bodyCtx.ellipse(toPixelX(0.25), toPixelY(0.28), COAT_TEXTURE_SIZE * 0.15, COAT_TEXTURE_SIZE * 0.38, 0, 0, 7);
      bodyCtx.fill();
      headCtx.beginPath();
      headCtx.moveTo(toPixelX(patchLeftEdge[0][0]), toPixelY(patchLeftEdge[0][1]));
      headCtx.bezierCurveTo(toPixelX(patchLeftEdge[1][0]), toPixelY(patchLeftEdge[1][1]), toPixelX(patchLeftEdge[2][0]), toPixelY(patchLeftEdge[2][1]), toPixelX(patchLeftEdge[3][0]), toPixelY(patchLeftEdge[3][1]));
      headCtx.lineTo(toPixelX(patchRightEdge[3][0]), toPixelY(patchRightEdge[3][1]));
      headCtx.bezierCurveTo(toPixelX(patchRightEdge[2][0]), toPixelY(patchRightEdge[2][1]), toPixelX(patchRightEdge[1][0]), toPixelY(patchRightEdge[1][1]), toPixelX(patchRightEdge[0][0]), toPixelY(patchRightEdge[0][1]));
      headCtx.fill();
      for (const restoreCtx of [bodyCtx, headCtx]) {
        restoreCtx.restore();
      }
    }
    bodyPaint.t.needsUpdate = headPaint.t.needsUpdate = true;
    materials.tail.color.set(coat.tail || coat.fur);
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
    const tubeMesh = new THREE.Mesh(geometry, material);
    tubeMesh.frustumCulled = false;
    tubeMesh.renderOrder = renderOrder;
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
  let lastTailDown = 0;
  let lastTailSway = 0;
  const poseTail = (down, sway = 0) => {
    if (Math.abs(down - lastTailDown) < 0.002 && Math.abs(sway - lastTailSway) < 0.002) {
      return;
    }
    lastTailDown = down;
    lastTailSway = sway;
    const downEase = down * down * (3 - down * 2);
    const pointCount = tailCurve.points.length;
    tailCurve.points.forEach((point, index) => {
      point.lerpVectors(tailUpPoints[index], tailDownPoints[index], downEase);
      const tipWeight = Math.max(0, (index - (pointCount - 3)) / 2);
      point.x += sway * 0.22 * tipWeight * tipWeight;
      point.y += Math.abs(sway) * 0.05 * tipWeight;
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
  for (const side of ["L", "R"]) {
    const rimMesh = makeTubeMesh(materials.line, 1);
    const coreMesh = makeTubeMesh(materials.leg, 2);
    scene.add(rimMesh, coreMesh);
    const rootMesh = makeEllipsoid(1, materials.legTop);
    scene.add(rootMesh);
    const footGroup = new THREE.Group();
    scene.add(footGroup);
    const footOutline = addAt(footGroup, makeEllipsoid(1, materials.line, 0.216, 0.118, 0.325), 0, -0.012, 0.022);
    const footFill = addAt(footGroup, makeEllipsoid(1, materials.patch, 0.2, 0.11, 0.31), 0, 0, 0);
    footOutline.renderOrder = 2;
    footFill.renderOrder = 3;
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
      mode: "rest"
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
    outlineExtra = lerp(0.03, 0.013, Math.max(farAmount, liftAmount));
    updateTube(leg.core, legCurve, legRadiusAt, unitX);
    updateTube(leg.rim, legCurve, legOutlineRadiusAt, unitX);
    leg.root.position.copy(shoulder);
    leg.root.scale.setScalar(legRadiusAt(0) * 1.02);
  }
  const coats = [{
    id: "tuxedo",
    name: "奶牛猫",
    fur: "#151515",
    patch: "#f8f6ef",
    line: "#8b8f86",
    eye: "#e2b93b",
    whisker: "#f4f4ee",
    stripe: "#151515",
    inner: "#151515"
  }, {
    id: "black-green",
    name: "黑猫·绿眼",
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
    name: "黑猫·蓝眼",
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
    name: "黑猫·金眼",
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
    name: "橘猫",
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
    name: "狸花猫",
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
    name: "三花猫",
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
    name: "白猫",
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
    name: "蓝灰猫",
    fur: "#8090a0",
    patch: "#8090a0",
    line: "#3c4650",
    eye: "#e0a63a",
    whisker: "#f4f4ee",
    stripe: "#667686",
    inner: "#c59aa0"
  }, {
    id: "gray-white",
    name: "灰白猫",
    fur: "#77808b",
    patch: "#f8f6ef",
    line: "#3c4650",
    eye: "#e0a63a",
    whisker: "#f4f4ee",
    stripe: "#77808b",
    inner: "#c59aa0"
  }, {
    id: "orange-white",
    name: "橘白猫",
    fur: "#e9973f",
    patch: "#fbf3e4",
    line: "#7a4312",
    eye: "#5c9a3a",
    whisker: "#fffaf0",
    stripe: "#e9973f",
    inner: "#efb0a0"
  }, {
    id: "tortie",
    name: "玳瑁猫",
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
    name: "奶油猫",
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
    name: "自定义",
    fur: "#151515",
    patch: "#f8f6ef",
    line: "#8b8f86",
    eye: "#e2b93b",
    whisker: "#f4f4ee",
    stripe: "#151515",
    inner: "#151515"
  }, {
    id: "silver",
    name: "银渐层",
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
    name: "暹罗猫",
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
    name: "火焰重点色",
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
  const wallThemes = [["浅色桌面", "transparent", "#e9ebb6"], ["深色桌面", "#1f2226", "#454c57"], ["蓝色桌面", "#2f5d8a", "#454c57"], ["照片桌面", "linear-gradient(135deg,#3b2f4a,#b8693f 55%,#e9c46a)", "#454c57"]];
  materials.shut2 = materials.shut.clone();
  function applyCoat(index) {
    const coat = coats[index];
    for (const materialName of ["fur", "patch", "line", "eye", "whisker", "stripe", "inner"]) {
      materials[materialName].color.set(coat[materialName]);
    }
    materials.body.color.set("#ffffff");
    materials.ear.color.set(coat.ear || coat.fur);
    materials.eye2.color.set(coat.eye2 || coat.eye);
    materials.pupil.color.set(coat.pupil || "#0b0b0b");
    materials.pupil2.color.set(coat.pupil2 || coat.pupil || "#0b0b0b");
    paintCoat(coat);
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
    [...stage.querySelectorAll("#coats button")].forEach((button, buttonIndex) => button.setAttribute("aria-pressed", buttonIndex === index));
  }
  function applyWall(wallIndex) {
    stage.style.background = wallThemes[wallIndex][1];
    floorMaterial.color.set(wallThemes[wallIndex][2]);
    [...stage.querySelectorAll("#walls button")].forEach((wallButtonEl, wallButtonIndex) => wallButtonEl.setAttribute("aria-pressed", wallButtonIndex === wallIndex));
  }
  coats.forEach((coat, coatIndex) => {
    const coatButton = document.createElement("button");
    coatButton.type = "button";
    coatButton.innerHTML = "<span class=\"sw\" style=\"background:" + coat.fur + "\"></span>" + coat.name;
    coatButton.onclick = () => applyCoat(coatIndex);
    getElement("coats").appendChild(coatButton);
  });
  wallThemes.forEach((wallOption, wallOptionIndex) => {
    const wallButton = document.createElement("button");
    wallButton.type = "button";
    wallButton.innerHTML = "<span class=\"sw\" style=\"background:" + wallOption[1] + "\"></span>" + wallOption[0];
    wallButton.onclick = () => applyWall(wallOptionIndex);
    getElement("walls").appendChild(wallButton);
  });
  const SHAPE_SLIDERS = [["headSize", "头的大小", 0.75, 1.5, 0.86], ["headW", "头的宽度", 0.8, 1.35, 0.94], ["headH", "头的高度", 0.75, 1.25, 1.01], ["neck", "头的高低", -0.3, 0.3, 0.02], ["neckW", "脖子宽度", 0.8, 2.2, 1.31], ["earSize", "耳朵大小", 0.5, 1.6, 1.05], ["earSpread", "耳朵间距", 0.6, 1.4, 0.95], ["eyeSize", "眼睛大小", 0.6, 1.8, 1.2], ["eyeSpread", "眼睛间距", 0.6, 1.5, 0.9], ["eyeY", "眼睛高低", -0.25, 0.4, 0.31], ["eyeTilt", "眼睛角度", -0.7, 0.7, -0.08], ["bodyW", "身体宽度", 0.7, 1.5, 0.86], ["bodyH", "身体高度", 0.8, 1.3, 0.98], ["legThick", "腿的粗细", 0.5, 1.7, 0.97], ["legGap", "两腿间距", 0.5, 1.8, 1], ["footSize", "脚的大小", 0.6, 1.7, 0.89], ["tailThick", "尾巴粗细", 0.4, 1.7, 0.73], ["shoulderW", "脖子下方宽度", 0.8, 1.6, 1.15], ["whiskY", "胡子高低", -0.15, 0.25, 0.08]];
  const shapeValues = {};
  SHAPE_SLIDERS.forEach(([shapeKey,,,, shapeDefault]) => shapeValues[shapeKey] = shapeDefault);
  function applyShape() {
    headGroup.scale.set(shapeValues.headSize * shapeValues.headW, shapeValues.headSize * shapeValues.headH, shapeValues.headSize);
    earPivots.forEach((ear, earIndex) => {
      const earSign = earIndex ? 1 : -1;
      ear.position.x = earSign * 0.46 * shapeValues.earSpread;
      ear.scale.setScalar(shapeValues.earSize);
    });
    neckWidth = shapeValues.neckW;
    shoulderWidth = shapeValues.shoulderW;
    rebuildBodyGeometry();
    foreheadStripes.forEach(stripe => placeDecal(stripe.mesh, stripe.x * 0.8, clamp(shapeValues.eyeY + 0.3, 0.34, 0.5) - Math.abs(stripe.x) * 0.25, 0.04, 0.09, 0, 0.006));
    whiskers.forEach(whisker => {
      const whiskerX = whisker.s * 0.4;
      const whiskerY = shapeValues.eyeY * 0.35 - 0.2 + shapeValues.whiskY - whisker.i * 0.085;
      const whiskerZ = HEAD_RADII[2] * Math.sqrt(Math.max(0.03, 1 - (whiskerX / HEAD_RADII[0]) ** 2 - (whiskerY / HEAD_RADII[1]) ** 2));
      whisker.pivot.position.set(whiskerX, whiskerY, whiskerZ + 0.008);
      whisker.pivot.rotation.set(0, -whisker.s * 0.52, whisker.s * (0.2 - whisker.i * 0.2));
    });
    footGroups.forEach((hindFoot, hindFootIndex) => {
      hindFoot.position.x = (hindFootIndex ? 1 : -1) * 0.6 * shapeValues.bodyW;
      hindFoot.scale.setScalar(shapeValues.footSize);
    });
    legRadius = shapeValues.legThick * 0.16;
    footScale = shapeValues.footSize;
    for (const footSide of ["L", "R"]) {
      legs[footSide].foot.scale.setScalar(shapeValues.footSize);
    }
    for (const legSide of ["L", "R"]) {
      const sideSign = legSide === "L" ? -1 : 1;
      shoulderAnchor[legSide].x = sideSign * Math.min(shapeValues.legGap * 0.25, shapeValues.bodyW * 0.42);
      shoulderAnchor[legSide].y = shapeValues.bodyH * 1.5;
      pawRestPos[legSide].x = sideSign * 0.23 * shapeValues.legGap;
      pawRaisedPos[legSide].x = sideSign * 0.46 * shapeValues.legGap;
      pawRaisedPos[legSide].y = shapeValues.bodyH * 1.1;
    }
    setTailThickness(shapeValues.tailThick);
    getElement("shapeOut").value = SHAPE_SLIDERS.filter(([changedKey,,,, changedDefault]) => shapeValues[changedKey] !== changedDefault).map(([outKey]) => outKey + "=" + shapeValues[outKey]).join(" ") || "默认";
  }
  SHAPE_SLIDERS.forEach(([sliderKey, sliderLabel, sliderMin, sliderMax, sliderDefault]) => {
    const sliderRow = document.createElement("label");
    sliderRow.style.cssText = "display:flex;flex-direction:column;font-size:13px;color:var(--muted)";
    sliderRow.textContent = sliderLabel;
    const sliderInput = document.createElement("input");
    sliderInput.type = "range";
    sliderInput.id = "sh-" + sliderKey;
    sliderInput.min = sliderMin;
    sliderInput.max = sliderMax;
    sliderInput.step = 0.01;
    sliderInput.value = sliderDefault;
    sliderInput.oninput = () => {
      shapeValues[sliderKey] = +sliderInput.value;
      applyShape();
    };
    sliderRow.appendChild(sliderInput);
    getElement("sliders").appendChild(sliderRow);
  });
  getElement("btnResetShape").onclick = () => {
    SHAPE_SLIDERS.forEach(([resetKey,,,, resetDefault]) => {
      shapeValues[resetKey] = resetDefault;
      getElement("sh-" + resetKey).value = resetDefault;
    });
    applyShape();
  };
  getElement("btnCopy").onclick = () => {
    const shapeOutEl = getElement("shapeOut");
    const copiedEl = getElement("copied");
    shapeOutEl.select();
    (navigator.clipboard ? navigator.clipboard.writeText(shapeOutEl.value) : Promise.reject()).then(() => copiedEl.textContent = "已复制，发给我就行", () => copiedEl.textContent = "请手动复制下面这行");
  };
  const PAW_RISE_MS = 30;
  const PAW_FALL_MS = 46;
  const PAW_STROKE_MS = PAW_RISE_MS + PAW_FALL_MS;
  const state = {
    last: performance.now(),
    lastKey: -1000000000,
    lastMouse: -1000000000,
    lastInput: performance.now(),
    sleepAt: 0,
    down: new Map(),
    thump: 0,
    thumpSide: 0,
    jolt: -1000000000,
    rate: 0,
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
    spin: 0,
    spinning: false,
    mouseDown: false,
    wigX: 0,
    wigZ: 0,
    lidDir: 1,
    mouseLean: 0,
    sx: 0,
    fwd: 0,
    fwdGoal: 0,
    demoMouse: 0,
    chips: [],
    lastWheel: -1000000000,
    wheelAt: -1000000000,
    wheelDir: 1,
    pupil: 1
  };
  const isAsleep = now => state.sleepAt && now > state.sleepAt;
  if (urlParams.get("eyes") === "shut") {
    state.blinkUntil = 10000000000000;
    state.blinkAt = 100000000000000;
  }
  if (urlParams.get("eyes") === "happy") {
    state.happyUntil = 10000000000000;
  }
  if (urlParams.get("coat")) {
    setTimeout(() => applyCoat(+urlParams.get("coat")), 0);
  }
  if (urlParams.get("wall")) {
    setTimeout(() => applyWall(+urlParams.get("wall")), 0);
  }
  const resumeLoop = () => {
    if (frameTimer && !destroyed && !paused) {
      clearTimeout(frameTimer);
      frameTimer = 0;
      lastFrameAt = -1000000000;
      frameId = requestAnimationFrame(animateFrame);
    }
  };
  let sleepAfterMs = urlParams.get("sleep") ? +urlParams.get("sleep") * 1000 : (initialOptions.sleepMinutes || 5) * 60000;
  const zzzEl = document.createElement("div");
  zzzEl.className = "zzz";
  zzzEl.innerHTML = "<span>Z</span><span>Z</span><span>Z</span>";
  stage.appendChild(zzzEl);
  const markInput = now => {
    resumeLoop();
    if (state.sleepAt) {
      state.sleepAt = 0;
      state.blinkUntil = now + 320;
      state.blinkAt = now + 620;
      state.wokeAt = now;
      state.bounceAt = now + 150;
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
      legs[side].held = 0;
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
    chipEl.className = "chip";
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
  let demoPlaying = false;
  const stopDemo = () => {
    if (!demoPlaying) {
      return;
    }
    demoPlaying = false;
    getElement("btnDemo").textContent = "播放演示";
    statusEl.textContent = "正在跟随你的键盘";
    [...state.down.keys()].forEach(releaseKey);
  };
  let lastPointer = null;
  addWindowListener("pointermove", moveEvent => {
    const stageRect = stage.getBoundingClientRect();
    state.pointer = {
      x: (moveEvent.clientX - stageRect.left) / stageRect.width * 2 - 1,
      y: (moveEvent.clientY - stageRect.top) / stageRect.height * 2 - 1
    };
    if (moveEvent.pointerType === "touch") {
      return;
    }
    if (lastPointer) {
      const dx = moveEvent.clientX - lastPointer.x;
      const dy = moveEvent.clientY - lastPointer.y;
      if (Math.abs(dx) + Math.abs(dy) > 2) {
        const now = performance.now();
        markInput(now);
        state.lastMouse = now;
        state.wigX = clamp(state.wigX + dx * 0.004, -0.16, 0.16);
        state.wigZ = clamp(state.wigZ + dy * 0.004, -0.12, 0.12);
      }
    }
    lastPointer = {
      x: moveEvent.clientX,
      y: moveEvent.clientY
    };
  });
  const raycaster = new THREE.Raycaster();
  const ndc = new THREE.Vector2();
  const headHitSide = hitEvent => {
    if (!stage.contains(hitEvent.target) || hitEvent.target.closest && hitEvent.target.closest("button, input, a")) {
      return 0;
    }
    const canvasRect = renderer.domElement.getBoundingClientRect();
    ndc.set((hitEvent.clientX - canvasRect.left) / canvasRect.width * 2 - 1, -((hitEvent.clientY - canvasRect.top) / canvasRect.height * 2 - 1));
    raycaster.setFromCamera(ndc, camera);
    if (!raycaster.intersectObject(headGroup, true).length) {
      return 0;
    }
    headScreenTemp.setFromMatrixPosition(headGroup.matrixWorld).project(camera);
    if (ndc.x > headScreenTemp.x) {
      return -1;
    } else {
      return 1;
    }
  };
  addWindowListener("pointerdown", downEvent => {
    const now = performance.now();
    const side = headHitSide(downEvent);
    if (side) {
      markInput(now);
      state.pet = true;
      state.petSide = side;
      state.happyUntil = 1000000000000000;
      return;
    }
  });
  addWindowListener("pointerout", outEvent => {
    if (!outEvent.relatedTarget && !followEverywhere) {
      state.pointer = null;
    }
  });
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
  addWindowListener("wheel", wheelEvent => {
    if (wheelEvent.deltaY) {
      scrollWheel(Math.sign(wheelEvent.deltaY));
    }
  }, {
    passive: true
  });
  addWindowListener("pointerup", endPetting);
  addWindowListener("pointercancel", endPetting);
  addWindowListener("blur", endPetting);
  addWindowListener("pointermove", petMoveEvent => {
    if (state.pet && petMoveEvent.buttons === 0) {
      endPetting();
    }
  });
  getElement("btnDemo").onclick = () => {
    if (demoPlaying) {
      stopDemo();
    } else {
      demoPlaying = true;
      demoCharIndex = 0;
      demoNextAt = performance.now() + 300;
      getElement("btnDemo").textContent = "停止演示";
      statusEl.textContent = "演示中，敲任意键接管";
    }
  };
  getElement("btnSleep").onclick = () => {
    stopDemo();
    state.sleepAt = performance.now() + 300;
    state.lastKey = state.lastMouse = -1000000000;
  };
  getElement("btnSpin").onclick = () => {
    state.spinning = true;
    state.spin = 0;
  };
  const DEMO_TEXT = "hello xiaozhi ";
  let demoCharIndex = 0;
  let demoNextAt = performance.now() + 900;
  let demoHeldCode = null;
  let demoMousePending = false;
  function stepDemo(now) {
    if (!demoPlaying || now < demoNextAt) {
      return;
    }
    if (demoHeldCode) {
      releaseKey(demoHeldCode);
      demoHeldCode = null;
      demoNextAt = now + rand(70, 170);
      if (demoMousePending) {
        demoMousePending = false;
        demoNextAt = now + 6200;
        state.demoMouse = now + 4600;
        state.lastMouse = now;
      }
      return;
    }
    const letter = DEMO_TEXT[demoCharIndex++];
    const code = letter === " " ? "Space" : "Key" + letter.toUpperCase();
    pressKey(code, now);
    demoHeldCode = code;
    demoNextAt = now + rand(80, 130);
    if (demoCharIndex >= DEMO_TEXT.length) {
      demoCharIndex = 0;
      demoMousePending = true;
    }
  }
  const shoulderTemp = vec3(0, 0, 0);
  const headScreenTemp = vec3(0, 0, 0);
  const pawTargetTemp = vec3(0, 0, 0);
  function animateFrame() {
    const now = performance.now();
    const rawDt = Math.min(1, (now - state.last) / 1000);
    const dt = Math.min(0.05, rawDt);
    state.last = now;
    const damp = speed => 1 - Math.exp(-dt * speed);
    stepDemo(now);
    if (!state.sleepAt && !demoPlaying && now - state.lastInput > sleepAfterMs) {
      state.sleepAt = now;
    }
    if (urlParams.get("pose")) {
      state.act = urlParams.get("pose");
      state.actUntil = now + (+urlParams.get("left") || 900);
    }
    const isTyping = now - state.lastKey < 3000;
    const pawsUp = urlParams.has("hover") || now - state.lastKey < 900;
    const asleep = isAsleep(now);
    if (demoPlaying && now < state.demoMouse) {
      state.lastMouse = now;
      state.wigX = Math.sin(now / 170) * 0.12;
      state.wigZ = Math.cos(now / 230) * 0.08;
      state.mouseDown = state.demoMouse - now < 900 && state.demoMouse - now > 650;
    }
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
    state.mouseLean += ((mouseFocus ? 1 : 0) - state.mouseLean) * damp(6);
    {
      const wheelActive = now - state.lastWheel < 260;
      mouseWheel.scale.set(1, wheelActive ? 1.4 : 1, 1);
      mouseWheel.rotation.x = wheelActive ? Math.sin(clamp((now - state.wheelAt) / 170, 0, 1) * Math.PI) * 0.4 * state.wheelDir : 0;
    }
    mouseGroup.position.set(mouseRest.x + (mouseSign > 0 ? Math.min(state.wigX, 0.05) : Math.max(state.wigX, -0.05)), 0, mouseRest.z + state.wigZ);
    mouseBody.material.color.copy(mouseBodyColor).lerp(mouseWheel.material.color, state.mouseDown && mouseInUse && (state.btnM || !state.btnL && !state.btnR) ? 1 : 0);
    leftButtonCover.visible = !!state.btnL && state.mouseDown && mouseInUse;
    rightButtonCover.visible = !!state.btnR && state.mouseDown && mouseInUse;
    state.rate *= Math.exp(-dt * 1.2);
    const excitement = 0;
    state.thump *= Math.exp(-dt * 13);
    if (destroyed || paused) {
      frameId = 0;
      return;
    }
    {
      const throttleNow = performance.now();
      const isQuiet = throttleNow - Math.max(state.lastKey, state.lastMouse, state.wokeAt || 0, lastLookAt) > 8000 && !state.pet && throttleNow >= state.happyUntil;
      const frameGapMs = isQuiet ? isAsleep(throttleNow) ? 125 : 66 : 16;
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
      camera.fov = stageWidth / stageHeight < 1 ? 38 : 31;
      camera.updateProjectionMatrix();
    }
    if (urlParams.has("a")) {
      state.spin = +urlParams.get("a");
    }
    if (state.spinning) {
      state.spin += dt * 2.4;
      if (state.spin >= Math.PI * 2) {
        state.spin = 0;
        state.spinning = false;
      }
    }
    camera.position.set(Math.sin(state.spin) * cameraHome.z, cameraHome.y, Math.cos(state.spin) * cameraHome.z + (1 - Math.cos(state.spin)) * cameraFocus.z);
    camera.lookAt(cameraFocus);
    const keyboardDip = Math.exp(-(now - state.jolt) / 55) * 0.03;
    keyboardGroup.position.y = -keyboardDip;
    keyByCode.forEach(key => {
      if (!key.down && key.glow > 0) {
        key.glow = Math.max(0, key.glow - dt * 5);
      }
      key.mesh.position.y = 0.145 - (key.down ? 0.045 : 0);
      key.mesh.material.color.copy(key.base).lerp(keyGlowColor, key.glow);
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
    state.loaf = 0;
    state.low = (state.low || 0) + ((isStretching ? 1 : pounceCrouch ? 0.55 : 0) - (state.low || 0)) * damp(pounceCrouch ? 9 : 5);
    const loaf = state.loaf;
    const heightScale = 1 - loaf * 0.4 - state.low * 0.16;
    bodyGroup.scale.set(shapeValues.bodyW * (1 + loaf * 0.14 + breath * (0.012 + loaf * 0.012) - bounce * 0.03), shapeValues.bodyH * heightScale * (1 + breath * 0.012 + bounce * 0.05 - state.thump * (0.012 + excitement * 0.02)), 1 + loaf * 0.1 + breath * 0.02);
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
    state.fwd += ((asleep ? 0 : mouseFocus ? 0.2 : pawsUp ? state.fwdGoal : 0) - state.fwd) * damp(7);
    state.sx += (clamp(pawReachX * 0.13, -0.2, 0.2) - mouseSign * state.mouseLean * 0.24 - state.sx) * damp(9);
    const shearX = state.sx + state.thump * state.thumpSide * 0.012 + (pounceCrouch ? Math.sin(now / 55) * 0.02 : 0);
    const shearZ = state.fwd;
    bodyShearGroup.matrix.set(1, shearX, 0, 0, 0, 1 - shearZ * shearZ * 0.35, 0, 0, 0, shearZ, 1, 0, 0, 0, 0, 1);
    state.tailDown = (state.tailDown || 0) + ((asleep ? 1 : 0) - (state.tailDown || 0)) * damp(2.6);
    poseTail(state.tailDown < 0.003 ? 0 : state.tailDown > 0.997 ? 1 : state.tailDown, isTailFlicking ? Math.sin(now / 85) * Math.sin(clamp(1 - actRemaining / 1400, 0, 1) * Math.PI) : pounceCrouch ? Math.sin(now / 60) * 0.5 : 0);
    tailMesh.rotation.z = Math.sin(now / 900) * 0.05 * (1 - state.tailDown) + (isTyping ? Math.sin(now / (160 - excitement * 70)) * (0.02 + excitement * 0.07) : 0);
    const isHappy = now < state.happyUntil;
    const isIdle = !isTyping && !asleep && !isHappy && !mouseFocus;
    if (state.wantStretch) {
      state.wantStretch = false;
      if (isIdle && !prefersReducedMotion) {
        state.act = "stretch";
        state.actUntil = now + 1700;
        state.nextAct = now + rand(6000, 12000);
      }
    }
    if (isIdle && !prefersReducedMotion && now > state.nextAct) {
      const idleActs = ["lookL", "lookR", "tilt", "ear", "ear", "lick", "lick", "stare", "stare"];
      state.act = idleActs[Math.floor(Math.random() * idleActs.length)];
      state.actUntil = now + ({
        ear: 420,
        lick: 3200,
        stare: 4200
      }[state.act] || 1700);
      state.nextAct = now + rand(6000, 14000);
    }
    if (state.act && (now > state.actUntil || !isIdle)) {
      state.act = null;
    }
    const typingHot = isTyping && now - state.lastKey < 1000;
    const trackingPointer = mouseFocus && state.pointer && (!demoPlaying || !(now < state.demoMouse));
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
    const isStaring = !asleep && !isTyping && !isHappy && !state.pet && !mouseFocus && (state.act === "stare" || now - Math.max(state.lastMouse, state.lastKey, lastLookAt || 0) > 9000);
    state.pupil += ((asleep ? 1 : isStaring ? 1.5 : 0.85 + pointerNear * 0.6) - state.pupil) * damp(4);
    const turnGoal = asleep || isStaring ? 0 : trackingPointer ? lookVec[0] * 0.4 : mouseFocus ? mouseSign * -0.36 : typingHot ? state.lastSide === "L" ? -0.3 : 0.3 : state.act === "lookL" ? -0.45 : state.act === "lookR" ? 0.45 : state.pointer && !isTyping ? lookVec[0] * 0.22 : 0;
    const nodGoal = asleep ? 0.5 : isStaring ? -0.03 : isYawning ? yawnOpen * -0.3 : pounceCrouch ? 0.16 : isHappy ? -0.12 : isLicking ? 0.34 + Math.sin(now / 140) * 0.09 : isStretching ? -0.18 : typingHot ? 0.3 : trackingPointer ? clamp(lookVec[1] * 0.4, -0.28, 0.4) : mouseFocus ? 0.22 : state.pointer && !isTyping ? clamp(lookVec[1] * 0.2, -0.16, 0.2) : 0;
    const tiltGoal = asleep ? 0.16 : isLicking ? -0.12 : state.act === "tilt" ? 0.2 : isHappy ? (state.petSide || -1) * 0.1 + Math.sin(now / 330) * 0.06 : 0;
    state.turn += (turnGoal - state.turn) * damp(7);
    state.nod += (nodGoal - state.nod) * damp(6);
    state.tilt += (tiltGoal - state.tilt) * damp(5);
    {
      const wakeProgress = (now - (state.wokeAt || -1000000000)) / 750;
      state.shake = wakeProgress > 0.15 && wakeProgress < 1 ? Math.sin(wakeProgress * 26) * 0.16 * (1 - wakeProgress) : 0;
    }
    headGroup.rotation.set(state.nod + state.thump * (0.05 + excitement * 0.05), state.turn + state.shake, state.tilt);
    headGroup.position.z = 0.1 - shearZ * 0.5 + loaf * 0.3;
    headGroup.position.y = (shapeValues.bodyH * 2.3 + shapeValues.neck) * (1 - loaf * 0.43 - state.low * 0.16) + breath * 0.018 + bounce * 0.09 - (asleep ? 0.14 : 0) - state.thump * 0.02;
    {
      const headY = headGroup.position.y;
      headShearGroup.matrix.set(1, -shearX, 0, shearX * headY, 0, 1, 0, 0, 0, -shearZ, 1, shearZ * headY, 0, 0, 0, 1);
    }
    if (pointerNear > 0.55 && !asleep && !prefersReducedMotion && now > (state.earAt || 0)) {
      state.earTw = now + 420;
      state.earAt = now + rand(2500, 6000);
    }
    const earTwitch = state.act === "ear" ? Math.sin((state.actUntil - now) / 420 * Math.PI * 2) * 0.28 : now < (state.earTw || 0) ? Math.sin((state.earTw - now) / 420 * Math.PI * 2) * 0.28 : 0;
    {
      const earHappyLift = state.lidDir < 0 ? smoothstep(0.5, 1, state.lid) * 0.2 : 0;
      earPivots[0].rotation.z = 0.24 + earHappyLift + earTwitch;
      earPivots[1].rotation.z = -0.24 - earHappyLift - earTwitch * 0.5;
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
    const lidGoal = asleep || secure || now < state.blinkUntil || isHappy || isLicking || isStretching || yawnOpen > 0.25 ? 1 : 0;
    state.lid += (lidGoal - state.lid) * (1 - Math.exp(-rawDt * (lidGoal > state.lid ? 34 : 16)));
    const gazeGoalX = isStaring ? 0 : trackingPointer ? lookVec[0] : mouseFocus ? mouseSign * -0.8 : typingHot ? state.lastSide === "L" ? -0.5 : 0.5 : state.pointer ? lookVec[0] : 0;
    const gazeGoalY = isStaring ? 0 : trackingPointer ? lookVec[1] : typingHot || mouseFocus ? 1 : state.pointer ? lookVec[1] : 0;
    state.gazeX += (gazeGoalX - state.gazeX) * damp(9);
    state.gazeY += (gazeGoalY - state.gazeY) * damp(9);
    const pupilBoost = (typingHot ? 1.25 : isPouncing ? 1.9 : 1) * (1 - excitement * 0.3);
    const eyeX = shapeValues.eyeSpread * 0.37;
    const eyeY = shapeValues.eyeY;
    const eyeW = shapeValues.eyeSize * 0.205;
    const eyeBaseH = eyeW * 0.74;
    const lidClose = state.lid;
    const lidSign = state.lidDir || 1;
    for (const eye of eyes) {
      const archedLid = lidSign < 0;
      const lidShut = lidClose > 0.7;
      const irisH = eyeBaseH * lerp(1, archedLid ? 0.7 : 0.3, smoothstep(0, 0.8, lidClose));
      const irisY = eyeY + (lidSign * irisH * (archedLid ? 0.84 : 0.7) - eyeBaseH) * smoothstep(0.35, 0.7, lidClose);
      eye.iris.material = lidShut ? eye.s < 0 ? materials.shut : materials.shut2 : eye.s < 0 ? materials.eye : materials.eye2;
      placeDecal(eye.iris, eye.s * eyeX, irisY, eyeW * (lidShut ? archedLid ? 0.8 : 0.92 : 1), irisH, eye.s * shapeValues.eyeTilt, 0.008);
      const pupilW = eyeW * 0.3 * pupilBoost * state.pupil;
      const pupilDx = clamp(state.gazeX * eyeW * 0.42, -(eyeW * 0.9 - pupilW), eyeW * 0.9 - pupilW);
      const irisReach = irisH * Math.sqrt(Math.max(0, 1 - ((Math.abs(pupilDx) + pupilW * 0.7) / eyeW) ** 2));
      const pupilH = Math.min(eyeW * 0.62, irisReach * 0.68);
      const pupilDy = clamp(-state.gazeY * eyeBaseH * 0.34, -(irisReach - pupilH), irisReach - pupilH);
      placeDecal(eye.pupil, eye.s * eyeX + pupilDx, irisY + pupilDy, pupilW, pupilH, eye.s * shapeValues.eyeTilt * 0.5, 0.013);
      eye.pupil.visible = lidClose < 0.45;
      eye.lid.visible = lidShut;
      if (lidShut) {
        placeDecal(eye.lid, eye.s * eyeX, irisY + lidSign * irisH * (archedLid ? 0.32 : 0.6), eyeW * (archedLid ? 0.8 : 1.08), irisH, eye.s * shapeValues.eyeTilt, 0.018);
      }
      const blushAmount = archedLid ? smoothstep(0.5, 1, lidClose) : 0;
      eye.blush.visible = blushAmount > 0.02;
      if (eye.blush.visible) {
        placeDecal(eye.blush, eye.s * eyeX * 1.42, eyeY - eyeW * 1.3, eyeW * 0.46 * blushAmount, eyeW * 0.25 * blushAmount, 0, 0.007);
      }
    }
    let pawNearMouth = false;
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
        } else if (side === mousePawSide && mouseInUse && sinceTap > PAW_STROKE_MS + 110) {
          paw.mode = "mouse";
          pawTargetTemp.copy(mouseGroup.position);
          pawTargetTemp.y = 0.3 - (state.mouseDown ? 0.05 : 0);
          pawTargetTemp.z += 0.02;
          if (now - state.lastWheel < 420) {
            const wheelT = clamp((now - state.wheelAt) / 170, 0, 1);
            pawTargetTemp.y = 0.34 - Math.sin(Math.PI * wheelT) * 0.045;
            pawTargetTemp.z += 0.04 + state.wheelDir * lerp(0.015, -0.015, wheelT);
            paw.pos.lerp(pawTargetTemp, damp(30));
          } else {
            paw.pos.lerp(pawTargetTemp, damp(16));
          }
        } else if (isLicking && side === "R" && sinceTap > PAW_STROKE_MS + 110) {
          paw.mode = "lick";
          headGroup.getWorldPosition(pawTargetTemp);
          pawTargetTemp.x += 0.06;
          pawTargetTemp.y += shapeValues.headSize * -0.56 - Math.sin(now / 140) * 0.05;
          pawTargetTemp.z += shapeValues.headSize * 0.66;
          paw.pos.lerp(pawTargetTemp, damp(12));
          pawNearMouth = paw.pos.distanceTo(pawTargetTemp) < 0.12;
        } else if (pounceSwat && side === (state.pointer && state.pointer.x > 0 ? "R" : "L") && sinceTap > PAW_STROKE_MS + 110) {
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
      poseLeg(paw, shoulderTemp);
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
  const applyColorOverrides = () => {
    if (eyeColor) {
      materials.eye.color.set(eyeColor);
      materials.eye2.color.set(eyeColor);
      materials.shut.color.set(eyeColor);
      materials.shut2.color.set(eyeColor);
      keyGlowColor.set(eyeColor);
    }
    if (keyColor) {
      keyGlowColor.set(keyColor);
    }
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
    const patchHex = pattern === "bicolor" || pattern === "tabbyWhite" ? pickHex(custom.white, "#f8f6ef") : furHex;
    return {
      id: "custom",
      name: "自定义",
      pattern: pattern.startsWith("tabby") ? "tabby" : pattern === "calico" ? "calico" : "",
      dark: isDark,
      pale: isPale,
      fur: furHex,
      patch: patchHex,
      stripe: pattern.startsWith("tabby") ? pickHex(custom.stripe, shadeHex(furHex, 0.55)) : furHex,
      patchA: pickHex(custom.spotA, "#e9973f"),
      patchB: pickHex(custom.spotB, "#1d1c1a"),
      ear: pickHex(custom.ear, furHex),
      tail: pickHex(custom.tail, furHex),
      inner: pickHex(custom.inner, "#e6a6a0"),
      eye: pickHex(custom.eyeLeft, "#e2b93b"),
      eye2: pickHex(custom.eyeRight, pickHex(custom.eyeLeft, "#e2b93b")),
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
    setInput(keys, buttons) {
      for (const releasedCode of prevKeys) {
        if (!keys.has(releasedCode)) {
          releaseKey(releasedCode);
          holdInfo.delete(releasedCode);
        }
      }
      const modifierHeld = hasModifier(keys);
      for (const pressedCode of keys) {
        if (!prevKeys.has(pressedCode)) {
          pressKey(pressedCode);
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
        state.lastMouse = now;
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
        keyboardGroup.visible = !!options.showKeyboard;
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
      if ("customCoat" in options && options.customCoat) {
        coats[findCoatIndex("custom")] = buildCustomCoat(options.customCoat);
        if (!("coat" in options) && coats[coatIndex].id === "custom") {
          applyCoat(coatIndex);
          applyColorOverrides();
        }
      }
      if ("coat" in options) {
        coatIndex = findCoatIndex(options.coat);
        applyCoat(coatIndex);
        applyColorOverrides();
      }
      if ("eyeColor" in options) {
        eyeColor = options.eyeColor || "";
        applyCoat(coatIndex);
        applyColorOverrides();
      }
      if ("keyColor" in options) {
        keyColor = options.keyColor || "";
        applyCoat(coatIndex);
        applyColorOverrides();
      }
      if ("mouseColor" in options) {
        mouseWheel.material.color.set(options.mouseColor || "#f2b25c");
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
      if ("sleepMinutes" in options && !urlParams.get("sleep")) {
        sleepAfterMs = clamp(+options.sleepMinutes || 5, 1, 120) * 60000;
      }
      if ("outline" in options) {
        outlineEnabled = options.outline === true;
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
    wheel(deltaY) {
      scrollWheel(deltaY < 0 ? -1 : 1);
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
      const pixelScale = (stage.clientWidth || 300) / 730;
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
      listenerCleanups.forEach(removeListener => removeListener());
      state.chips.forEach(chip => chip.el.remove());
      zzzEl.remove();
      renderer.domElement.remove();
      sceneTarget.dispose();
      outlineMaterial.dispose();
      renderer.dispose();
    }
  };
};
