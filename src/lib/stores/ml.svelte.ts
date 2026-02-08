import type {
  PythonEnvStatus,
  ModelMetadata,
  MlProgressEvent,
  InferenceResult,
  BatchSlideResult,
} from '$lib/types';

class MlState {
  envStatus: PythonEnvStatus | null = $state(null);
  envInstalling = $state(false);
  modelPath: string | null = $state(null);
  modelMetadata: ModelMetadata | null = $state(null);
  overridePatchSize: number | null = $state(null);
  overrideModelType: string | null = $state(null);
  confidenceThreshold = $state(0.5);
  running = $state(false);
  cancelling = $state(false);
  progress: MlProgressEvent | null = $state(null);
  lastResult: InferenceResult | null = $state(null);
  batchFolder: string | null = $state(null);
  batchResults: BatchSlideResult[] = $state([]);
  error: string | null = $state(null);

  get envReady(): boolean {
    return !!(this.envStatus?.venvExists && this.envStatus?.packagesInstalled);
  }

  get modelReady(): boolean {
    return !!(this.modelPath && (this.modelMetadata || this.overrideModelType));
  }

  get effectivePatchSize(): number {
    return this.overridePatchSize ?? this.modelMetadata?.patchSize ?? 256;
  }

  get effectiveModelType(): string {
    return this.overrideModelType ?? this.modelMetadata?.modelType ?? 'classification';
  }

  get effectiveLabels(): string[] | undefined {
    return this.modelMetadata?.labels ?? undefined;
  }

  clearResults() {
    this.lastResult = null;
    this.batchResults = [];
    this.progress = null;
    this.error = null;
  }

  reset() {
    this.modelPath = null;
    this.modelMetadata = null;
    this.overridePatchSize = null;
    this.overrideModelType = null;
    this.confidenceThreshold = 0.5;
    this.running = false;
    this.cancelling = false;
    this.progress = null;
    this.lastResult = null;
    this.batchFolder = null;
    this.batchResults = [];
    this.error = null;
  }
}

export const mlState = new MlState();
