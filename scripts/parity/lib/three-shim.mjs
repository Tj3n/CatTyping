// three for the model parity harness: the real three r124, except a WebGLRenderer that draws nothing. Its render()
// updates the scene's world matrices, as three's does, and hands the scene to the harness.
export * from 'three';
import { MathUtils } from 'three';

// three's object ids would draw from Math.random, which is the model's seeded random here: count them instead.
let uuid = 0;
MathUtils.generateUUID = () => `uuid-${++uuid}`;

export class WebGLRenderer {
  constructor() {
    this.domElement = { width: 0, height: 0, style: {}, remove() {}, addEventListener() {}, removeEventListener() {} };
    this.capabilities = { isWebGL2: false };
    this.pixelRatio = 1;
  }
  setPixelRatio(p) {
    this.pixelRatio = p;
  }
  getPixelRatio() {
    return this.pixelRatio;
  }
  setSize(w, h) {
    this.domElement.width = Math.round(w * this.pixelRatio);
    this.domElement.height = Math.round(h * this.pixelRatio);
  }
  setRenderTarget() {}
  setClearColor() {}
  setClearAlpha() {}
  clear() {}
  dispose() {}
  forceContextLoss() {}
  render(scene, camera) {
    if (scene.autoUpdate !== false) scene.updateMatrixWorld();
    if (camera.parent === null) camera.updateMatrixWorld();
    globalThis.__onRender?.(scene, camera);
  }
}
