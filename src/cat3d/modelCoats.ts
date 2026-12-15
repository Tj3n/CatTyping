// The 3D model's 14 built-in coats, in the model's order (config.rs MODEL_COAT_IDS). Pure data for the menus.
export const MODEL_COATS: readonly { id: string; fur: string; eye: string }[] = [
  { id: 'tuxedo', fur: '#151515', eye: '#e2b93b' },
  { id: 'black-green', fur: '#101010', eye: '#b9d36b' },
  { id: 'orange', fur: '#e9973f', eye: '#b9c47e' },
  { id: 'tabby', fur: '#a08a6c', eye: '#8fae4a' },
  { id: 'calico', fur: '#f8f6ef', eye: '#c79a2e' },
  { id: 'white', fur: '#f8f6ef', eye: '#5aa9c9' },
  { id: 'blue', fur: '#8090a0', eye: '#e0a63a' },
  { id: 'gray-white', fur: '#bdb4a9', eye: '#e0a63a' },
  { id: 'orange-white', fur: '#e9973f', eye: '#5c9a3a' },
  { id: 'tortie', fur: '#24201d', eye: '#e2a83a' },
  { id: 'cream', fur: '#f2dcb3', eye: '#c4722a' },
  { id: 'silver', fur: '#d6dadd', eye: '#4aa868' },
  { id: 'siamese', fur: '#e2d6c0', eye: '#8fbde8' },
  { id: 'flame-point', fur: '#f1e6d4', eye: '#8fbde8' },
];

/** K35, K71: the user's colours over a coat, each "#rrggbb"; an absent field keeps the coat's own colour. */
export type Coat3dColors = {
  armColor?: string; pawColor?: string; eyeColor?: string;
  rightEyeColor?: string; earColor?: string; innerEarColor?: string; accentColor?: string;
  bodyColor?: string; markingColor?: string; patchAColor?: string; patchBColor?: string; patchesColor?: string;
  pointsColor?: string; upperArmColor?: string; tailColor?: string; leftEyeColor?: string;
};

/** K71: the user's layers over a coat (cat-core's CoatLayers); an absent field is as the coat has it. */
export type Coat3dStyle = {
  marking?: string; chest?: string; face?: string; points?: boolean; armMarking?: boolean;
  markingOpacity?: number; patchesOpacity?: number; pointsOpacity?: number;
};

export function coat3dLabelKey(id: string): string {
  return 'menu.coat3d_' + id.replace(/-/g, '_');
}
