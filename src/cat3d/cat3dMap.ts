// Pure helpers between the app's data and the native 3D cat (coats).
import type { CatSkinConfig } from '../cat/catSkins.ts';
import type { Coat3dColors, Coat3dStyle } from './modelCoats.ts';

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
