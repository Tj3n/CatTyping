// The 3D model's 18 built-in coats, in the model's order. Pure data: the menu windows import it without three.
export const MODEL_COATS: readonly { id: string; fur: string; eye: string }[] = [
  { id: 'tuxedo', fur: '#151515', eye: '#e2b93b' },
  { id: 'black-green', fur: '#101010', eye: '#b9d36b' },
  { id: 'black-blue', fur: '#101010', eye: '#74b9ec' },
  { id: 'black-gold', fur: '#101010', eye: '#eab03c' },
  { id: 'orange', fur: '#e9973f', eye: '#5c8a3a' },
  { id: 'tabby', fur: '#a08a6c', eye: '#8fae4a' },
  { id: 'calico', fur: '#f8f6ef', eye: '#c79a2e' },
  { id: 'white', fur: '#f8f6ef', eye: '#5aa9c9' },
  { id: 'blue', fur: '#8090a0', eye: '#e0a63a' },
  { id: 'gray-white', fur: '#77808b', eye: '#e0a63a' },
  { id: 'orange-white', fur: '#e9973f', eye: '#5c9a3a' },
  { id: 'tortie', fur: '#24201d', eye: '#e2a83a' },
  { id: 'cream', fur: '#f2dcb3', eye: '#c4722a' },
  { id: 'silver', fur: '#d6dadd', eye: '#4aa868' },
  { id: 'siamese', fur: '#e2d6c0', eye: '#8fbde8' },
  { id: 'flame-point', fur: '#f1e6d4', eye: '#8fbde8' },
  { id: 'raccoon', fur: '#9a9ca1', eye: '#3b2a20' },
  { id: 'raccoon-orange', fur: '#ef9d36', eye: '#3b2a20' },
];

/** K35: one model coat's colour tweaks, each "#rrggbb"; an absent field keeps the coat's own colour. */
export type Coat3dColors = {
  armColor?: string; pawColor?: string; eyeColor?: string;
  rightEyeColor?: string; earColor?: string; innerEarColor?: string; accentColor?: string;
};

export function isModelCoat(id: string | null | undefined): boolean {
  return typeof id === 'string' && MODEL_COATS.some((c) => c.id === id);
}

export function coat3dLabelKey(id: string): string {
  return 'menu.coat3d_' + id.replace(/-/g, '_');
}
