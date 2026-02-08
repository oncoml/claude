<script lang="ts">
  import { volume } from '$lib/stores/volume.svelte';
  import type { BlendMode } from '$lib/types';

  const colorPresets = [
    'Cool to Warm',
    'Grayscale',
    'erdc_rainbow_bright',
    'X Ray',
    'Black, Blue and White',
    'Inferno (matplotlib)',
  ];

  const blendModes: { id: BlendMode; label: string }[] = [
    { id: 'composite', label: 'Composite' },
    { id: 'maximum', label: 'Max Intensity' },
    { id: 'minimum', label: 'Min Intensity' },
    { id: 'average', label: 'Average' },
  ];
</script>

<div class="volume-controls">
  <div class="section-header">Color Map</div>
  <div class="preset-grid">
    {#each colorPresets as preset}
      <button
        class="preset-btn"
        class:active={volume.colorPreset === preset}
        onclick={() => volume.colorPreset = preset}
      >
        {preset}
      </button>
    {/each}
  </div>

  <div class="section-header">Opacity</div>
  <div class="slider-row">
    <input
      type="range"
      min="0"
      max="1"
      step="0.01"
      bind:value={volume.opacity}
      class="slider"
    />
    <span class="slider-value">{(volume.opacity * 100).toFixed(0)}%</span>
  </div>

  <div class="section-header">Window Center</div>
  <div class="slider-row">
    <input
      type="range"
      min="0"
      max="1"
      step="0.01"
      bind:value={volume.windowCenter}
      class="slider"
    />
    <span class="slider-value">{(volume.windowCenter * 100).toFixed(0)}%</span>
  </div>

  <div class="section-header">Window Width</div>
  <div class="slider-row">
    <input
      type="range"
      min="0.01"
      max="1"
      step="0.01"
      bind:value={volume.windowWidth}
      class="slider"
    />
    <span class="slider-value">{(volume.windowWidth * 100).toFixed(0)}%</span>
  </div>

  <div class="section-header">Blend Mode</div>
  <div class="blend-grid">
    {#each blendModes as bm}
      <button
        class="preset-btn"
        class:active={volume.blendMode === bm.id}
        onclick={() => volume.blendMode = bm.id}
      >
        {bm.label}
      </button>
    {/each}
  </div>

  <div class="section-header">Shading</div>
  <label class="toggle-row">
    <input
      type="checkbox"
      bind:checked={volume.shading}
      class="toggle-checkbox"
    />
    <span class="toggle-label">Enable shading</span>
  </label>
</div>

<style>
  .volume-controls {
    padding: 0.75rem;
  }

  .section-header {
    font-size: 0.6875rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
    margin-bottom: 0.5rem;
  }

  .section-header:not(:first-child) {
    margin-top: 1rem;
  }

  .preset-grid,
  .blend-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem;
  }

  .preset-btn {
    padding: 0.3rem 0.5rem;
    background: rgba(255, 255, 255, 0.03);
    color: var(--text-secondary);
    border: 1px solid transparent;
    border-radius: 4px;
    font-size: 0.75rem;
    cursor: pointer;
    font-family: inherit;
    transition: all 0.15s;
  }

  .preset-btn:hover {
    background: rgba(255, 255, 255, 0.08);
    color: var(--text-primary);
  }

  .preset-btn.active {
    background: var(--accent-muted);
    color: var(--accent);
    border-color: var(--accent);
  }

  .slider-row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .slider {
    flex: 1;
    -webkit-appearance: none;
    appearance: none;
    height: 4px;
    background: var(--border);
    border-radius: 2px;
    outline: none;
  }

  .slider::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: var(--accent);
    cursor: pointer;
  }

  .slider-value {
    font-size: 0.6875rem;
    color: var(--text-muted);
    min-width: 2.5rem;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }

  .toggle-row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    cursor: pointer;
  }

  .toggle-checkbox {
    accent-color: var(--accent);
  }

  .toggle-label {
    font-size: 0.8125rem;
    color: var(--text-secondary);
  }
</style>
