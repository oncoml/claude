import type { PixelFilterId } from '$lib/types';

class FilterState {
  // CSS adjustments (always active)
  brightness = $state(100);     // percent, 100 = normal
  contrast = $state(100);       // percent, 100 = normal
  saturate = $state(100);       // percent, 100 = normal

  // CSS toggles
  grayscale = $state(false);
  invert = $state(false);

  // Parameterized CSS
  blurRadius = $state(0);       // px, 0 = off
  sharpenAmount = $state(0);    // 0 = off, 0.5-2 = active

  // Active pixel filter (mutually exclusive)
  activePixelFilter: PixelFilterId | null = $state(null);

  // Pixel filter params
  thresholdLevel = $state(128);
  backgroundCutoff = $state(220);   // luminance above this → black
  claheClipLimit = $state(2);
  claheTileSize: 8 | 16 | 32 = $state(8);

  get cssFilterString(): string {
    const parts: string[] = [];

    if (this.brightness !== 100) parts.push(`brightness(${this.brightness}%)`);
    if (this.contrast !== 100) parts.push(`contrast(${this.contrast}%)`);
    if (this.saturate !== 100) parts.push(`saturate(${this.saturate}%)`);
    if (this.grayscale) parts.push('grayscale(1)');
    if (this.invert) parts.push('invert(1)');
    if (this.blurRadius > 0) parts.push(`blur(${this.blurRadius}px)`);
    if (this.sharpenAmount > 0) parts.push('url(#sharpen-filter)');

    return parts.length ? parts.join(' ') : 'none';
  }

  get hasActiveFilter(): boolean {
    return (
      this.brightness !== 100 ||
      this.contrast !== 100 ||
      this.saturate !== 100 ||
      this.grayscale ||
      this.invert ||
      this.blurRadius > 0 ||
      this.sharpenAmount > 0 ||
      this.activePixelFilter !== null
    );
  }

  reset() {
    this.brightness = 100;
    this.contrast = 100;
    this.saturate = 100;
    this.grayscale = false;
    this.invert = false;
    this.blurRadius = 0;
    this.sharpenAmount = 0;
    this.activePixelFilter = null;
    this.thresholdLevel = 128;
    this.backgroundCutoff = 220;
    this.claheClipLimit = 2;
    this.claheTileSize = 8;
  }
}

export const filters = new FilterState();
