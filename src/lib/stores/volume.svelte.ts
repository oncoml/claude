import type { VolumeInfo, BlendMode } from '$lib/types';

class VolumeState {
  info: VolumeInfo | null = $state(null);
  loaded = $state(false);
  loading = $state(false);
  progress = $state(0);
  error: string | null = $state(null);

  // Render parameters
  opacity = $state(1.0);
  colorPreset = $state('Cool to Warm');
  windowCenter = $state(0.5);
  windowWidth = $state(1.0);
  blendMode: BlendMode = $state('composite');
  shading = $state(false);

  reset() {
    this.info = null;
    this.loaded = false;
    this.loading = false;
    this.progress = 0;
    this.error = null;
    this.opacity = 1.0;
    this.colorPreset = 'Cool to Warm';
    this.windowCenter = 0.5;
    this.windowWidth = 1.0;
    this.blendMode = 'composite';
    this.shading = false;
  }
}

export const volume = new VolumeState();
