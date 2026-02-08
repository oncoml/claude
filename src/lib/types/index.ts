export type AppMode = 'view' | 'draw' | 'annotate' | 'filter' | 'volume' | 'ml';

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

export type SlideSource = 'local' | 'url' | 'iiif' | 'gdrive';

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
  source: SlideSource;
  remoteUrl?: string;
  gdriveCacheKey?: string;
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

// ML types

export interface PythonEnvStatus {
  venvExists: boolean;
  packagesInstalled: boolean;
  pythonPath: string;
}

export interface ModelMetadata {
  modelType: string | null;
  labels: string[] | null;
  patchSize: number | null;
  inputSize: number[] | null;
  inputName: string;
  inputShape: (number | string)[];
  outputName: string;
  outputShape: (number | string)[];
}

export interface MlProgressEvent {
  current: number;
  total: number;
  message: string;
  phase: string;
}

export interface MlRegion {
  label: string;
  color: string;
  confidence: number;
  points: Point[];
}

export interface InferenceSummary {
  totalPatches: number;
  positivePatches: number;
  positiveRatio: number;
  perLabel: Record<string, { count: number; avgConfidence: number }>;
}

export interface InferenceResult {
  status: string;
  slidePath: string;
  modelType: string;
  labels: string[];
  isPositive: boolean;
  regions: MlRegion[];
  summary: InferenceSummary;
}

export interface BatchSlideResult {
  slidePath: string;
  slideName: string;
  isPositive: boolean;
  regions: MlRegion[];
  summary: InferenceSummary | null;
  error: string | null;
}

export interface InferenceRequest {
  modelPath: string;
  mode: 'single' | 'batch';
  slidePath?: string;
  batchFolder?: string;
  patchSize?: number;
  modelType?: string;
  labels?: string[];
  confidenceThreshold?: number;
}

// Cloud / remote source types

export interface GdriveAuthState {
  authenticated: boolean;
  userEmail: string | null;
  accessToken: string | null;
}

export interface GdriveFile {
  id: string;
  name: string;
  mimeType: string;
  isFolder: boolean;
}

export interface GdriveDziInfo {
  dziFileId: string;
  cacheKey: string;
  slideInfo: SlideInfo;
}
