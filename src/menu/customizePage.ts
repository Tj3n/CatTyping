// The Customize tab's page: layers on the left, colours on the right.
import { CHESTS, FACES, MARKINGS } from './customizeModel';

export type ShapeField = 'marking' | 'chest' | 'face';
export type OpacityField = 'markingOpacity' | 'patchesOpacity' | 'pointsOpacity';
export type SwitchField = 'points' | 'armMarking';

const SHAPES: readonly [ShapeField, readonly string[]][] = [['marking', MARKINGS], ['chest', CHESTS], ['face', FACES]];
const CELL_COUNT = MARKINGS.length + CHESTS.length + FACES.length;

/** `key` names the layer: the three sliders all read "Opacity" on screen. */
const opacityRow = (field: OpacityField, key: string) => `
  <label class="cz-row">
    <span data-i18n="menu.opacity_label"></span>
    <input type="range" class="scale-slider" min="5" max="100" step="1" data-opacity="${field}" data-i18n-label="${key}">
    <output></output>
  </label>`;
const switchRow = (field: SwitchField, key: string) => `
  <button class="toggle-row" type="button" role="switch" data-switch="${field}">
    <span class="toggle-label" data-i18n="${key}"></span>
    <span class="toggle-track" aria-hidden="true"><span class="toggle-thumb"></span></span>
  </button>`;
const shapeGrid = (field: ShapeField, key: string) =>
  `<div class="cz-cells cz-cells-${field}" role="group" data-shapes="${field}" data-i18n-label="${key}"></div>`;

export const PAGE = `
  <div class="cz-head">
    <span class="cz-editing"><span data-i18n="menu.customize_editing"></span> <button class="cz-name" type="button" id="cz-name"></button><input class="cz-rename" id="cz-rename" type="text" maxlength="24" autocomplete="off" spellcheck="false" hidden> <span id="cz-from"></span></span>
    <button class="cz-btn" type="button" id="cz-undo" data-i18n="menu.customize_undo" hidden></button>
    <button class="cz-btn" type="button" id="cz-random" data-i18n="menu.customize_random" data-i18n-title="menu.customize_random_title"></button>
  </div>
  <div class="menu-col">
    <section class="menu-card">
      <span class="card-title" data-i18n="menu.customize_markings"></span>
      ${shapeGrid('marking', 'menu.customize_markings')}
      ${opacityRow('markingOpacity', 'menu.customize_markings')}
      ${switchRow('armMarking', 'menu.customize_arm_marking')}
    </section>
    <section class="menu-card">
      <span class="card-title" data-i18n="menu.customize_patches"></span>
      <span class="cz-group" data-i18n="menu.customize_chest"></span>
      ${shapeGrid('chest', 'menu.customize_chest')}
      <span class="cz-group" data-i18n="menu.customize_face"></span>
      ${shapeGrid('face', 'menu.customize_face')}
      ${opacityRow('patchesOpacity', 'menu.customize_patches')}
    </section>
    <section class="menu-card">
      ${switchRow('points', 'menu.customize_points')}
      ${opacityRow('pointsOpacity', 'menu.customize_points')}
    </section>
  </div>
  <div class="menu-col">
    <section class="menu-card">
      <span class="card-title" data-i18n="menu.customize_colors"></span>
      <div class="cz-parts" id="cz-parts"></div>
    </section>
    <section class="menu-card" id="cz-picker">
      <span class="card-title" id="cz-part-name"></span>
      <div class="cz-swatches"></div>
      <div class="cz-wheel-row">
        <div class="cz-wheel"></div>
        <div class="cz-side">
          <input class="cz-hex" type="text" maxlength="7" autocomplete="off" spellcheck="false">
          <button class="cz-btn" type="button" id="cz-reset" data-i18n="menu.customize_reset"></button>
        </div>
      </div>
      <p class="cz-error" id="cz-error" role="alert" data-i18n="menu.customize_failed" hidden></p>
    </section>
  </div>`;

/** Fills the shape grids with a button for each marking, chest and face. */
export function addCells(host: HTMLElement, onPick: (field: ShapeField, shape: string) => void): void {
  const cells = SHAPES.flatMap(([field, shapes]) => shapes.map((shape) => ({ field, shape })));
  cells.forEach(({ field, shape }, i) => {
    const b = document.createElement('button');
    b.type = 'button';
    b.className = 'cz-cell';
    b.dataset.shape = shape;
    const picture = document.createElement('i');
    picture.style.backgroundPosition = `${(i / (CELL_COUNT - 1)) * 100}% 0`;
    b.append(picture, document.createElement('span'));
    b.addEventListener('click', () => onPick(field, shape));
    host.querySelector(`[data-shapes="${field}"]`)!.appendChild(b);
  });
}
