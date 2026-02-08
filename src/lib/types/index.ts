export type AppMode = 'view' | 'draw' | 'annotate' | 'filter' | 'volume';

export type PixelFilterId =
  | 'hematoxylin'
  | 'eosin'
  | 'clahe'
  | 'sobel'
  | 'threshold'
  | 'red'
  | 'green'
  | 'blue'
  | 'removeBackground';

export type DrawTool = 'polygon' | 'rect' | 'freehand';

export interface Point {
  x: number;
  y: number;
}

export interface SlideInfo {
  id: string;
  name: string;
  path: string;
  fileType: 'dzi' | 'image';
  width: number;
  height: number;
  tileSize: number;
  tileOverlap: number;
  format: string;
  levels: number;
}

export interface Annotation {
  id: string;
  type: DrawTool;
  points: Point[];
  label: string;
  color: string;
  visible: boolean;
  text?: string;
}

export interface VolumeInfo {
  folderPath: string;
  sliceCount: number;
  width: number;
  height: number;
  fileNames: string[];
}

export type BlendMode = 'composite' | 'maximum' | 'minimum' | 'average';

export interface LabelPreset {
  name: string;
  color: string;
}

export const LABEL_PRESETS: LabelPreset[] = [
  { name: 'Tumor', color: '#e74c5e' },
  { name: 'Stroma', color: '#4caf80' },
  { name: 'Necrosis', color: '#e6a23c' },
  { name: 'Immune', color: '#9c6ade' },
  { name: 'Other', color: '#4a9eff' },
];
