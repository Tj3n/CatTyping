// Pure helpers between the app's data and the native 3D cat (coats, the peek overlays).
import type { CatSkinConfig } from '../cat/catSkins.ts';
import type { Coat3dColors, Coat3dStyle } from './modelCoats.ts';

// K38 edge peek, for the native renderer's overlays. PEEK_HEAD is the model's head at rest
// projected onto the pet box (CAMERA_EYE, CAMERA_TARGET, CAMERA_FOV_TALL at 420 x 440): the stage turns about it.
export const PEEK_HEAD = { x: 0.5, y: 0.356 };
// The 2D gripping paw (`drawScreenEdgePeekPaws`), only the part inside the edge; x = 0 is the edge.
export const PEEK_PAW_SVG =
  '<svg viewBox="0 -13 19 26"><path d="M-18 -11.5H5.5C14.5 -11.5 17.5 -5.5 17.5 0C17.5 5.5 14.5 11.5 5.5 11.5H-18Z"/>' +
  '<path class="toes" d="M15.6 -4.2L10.6 -3.5M15.6 4.2L10.6 3.5"/></svg>';
export const PEEK_PAW_Y = [0.41, 0.66]; // paw centres, fractions of the pet box height

/**
 * What the 3D cat draws. `coat3d: 'skin'` means the custom skin `cat` (settings.catBreed): its base coat, or the drawn
 * skin (coat3d '': cat-core's skin_to_coat paints it), with its colours and layers. A missing or built-in cat there falls
 * back to tuxedo. `preview` is an unsaved skin from the Customize tab; it wins over both.
 */
export function resolveLook(
  coat3d: string,
  cat: CatSkinConfig | null,
  preview?: CatSkinConfig | null,
): { coat3d: string; colors3d: Coat3dColors; style3d: Coat3dStyle; skin: CatSkinConfig | null } {
  if (preview) return resolveLook('skin', { ...preview, builtin: false });
  if (coat3d !== 'skin') return { coat3d: coat3d || 'tuxedo', colors3d: {}, style3d: {}, skin: cat };
  if (!cat || cat.builtin !== false) return { coat3d: 'tuxedo', colors3d: {}, style3d: {}, skin: cat };
  return { coat3d: cat.coat3d ?? '', colors3d: cat.coat3dColors ?? {}, style3d: cat.coat3dStyle ?? {}, skin: cat };
}
