<script lang="ts">
  import { filters } from '$lib/stores/filters.svelte';
  import type { PixelFilterId } from '$lib/types';

  function setPixelFilter(id: PixelFilterId) {
    filters.activePixelFilter = filters.activePixelFilter === id ? null : id;
  }
</script>

<div class="filter-controls">
  <!-- Adjustments (always visible) -->
  <div class="section-header">Adjustments</div>

  <div class="param-row">
    <span class="param-label">Brightness</span>
    <div class="slider-row">
      <input
        type="range"
        min="0"
        max="200"
        step="1"
        bind:value={filters.brightness}
        class="slider"
      />
      <span class="slider-value">{filters.brightness}%</span>
    </div>
  </div>

  <div class="param-row">
    <span class="param-label">Contrast</span>
    <div class="slider-row">
      <input
        type="range"
        min="0"
        max="300"
        step="1"
        bind:value={filters.contrast}
        class="slider"
      />
      <span class="slider-value">{filters.contrast}%</span>
    </div>
  </div>

  <div class="param-row">
    <span class="param-label">Saturate</span>
    <div class="slider-row">
      <input
        type="range"
        min="0"
        max="300"
        step="1"
        bind:value={filters.saturate}
        class="slider"
      />
      <span class="slider-value">{filters.saturate}%</span>
    </div>
  </div>

  <!-- Stain Separation -->
  <div class="section-header">Stain Separation</div>
  <div class="filter-grid">
    <button
      class="filter-btn"
      class:active={filters.activePixelFilter === 'hematoxylin'}
      onclick={() => setPixelFilter('hematoxylin')}
    >
      Hematoxylin
    </button>
    <button
      class="filter-btn"
      class:active={filters.activePixelFilter === 'eosin'}
      onclick={() => setPixelFilter('eosin')}
    >
      Eosin
    </button>
  </div>

  <!-- Enhancement -->
  <div class="section-header">Enhancement</div>
  <div class="filter-grid">
    <button
      class="filter-btn"
      class:active={filters.activePixelFilter === 'clahe'}
      onclick={() => setPixelFilter('clahe')}
    >
      CLAHE
    </button>
  </div>

  {#if filters.activePixelFilter === 'clahe'}
    <div class="param-row nested">
      <span class="param-label">Clip Limit</span>
      <div class="slider-row">
        <input
          type="range"
          min="1"
          max="10"
          step="0.5"
          bind:value={filters.claheClipLimit}
          class="slider"
        />
        <span class="slider-value">{filters.claheClipLimit}</span>
      </div>
    </div>
    <div class="param-row nested">
      <span class="param-label">Tile Size</span>
      <div class="tile-grid">
        {#each [8, 16, 32] as size}
          <button
            class="filter-btn small"
            class:active={filters.claheTileSize === size}
            onclick={() => filters.claheTileSize = size as 8 | 16 | 32}
          >
            {size}
          </button>
        {/each}
      </div>
    </div>
  {/if}

  <div class="param-row">
    <span class="param-label">Sharpen</span>
    <div class="slider-row">
      <input
        type="range"
        min="0"
        max="2"
        step="0.1"
        bind:value={filters.sharpenAmount}
        class="slider"
      />
      <span class="slider-value">{filters.sharpenAmount.toFixed(1)}</span>
    </div>
  </div>

  <!-- Color -->
  <div class="section-header">Color</div>
  <div class="toggle-grid">
    <label class="toggle-row">
      <input type="checkbox" bind:checked={filters.grayscale} class="toggle-checkbox" />
      <span class="toggle-label">Grayscale</span>
    </label>
    <label class="toggle-row">
      <input type="checkbox" bind:checked={filters.invert} class="toggle-checkbox" />
      <span class="toggle-label">Invert</span>
    </label>
  </div>

  <div class="filter-grid" style="margin-top: 0.375rem;">
    <button
      class="filter-btn"
      class:active={filters.activePixelFilter === 'red'}
      onclick={() => setPixelFilter('red')}
    >
      Red
    </button>
    <button
      class="filter-btn"
      class:active={filters.activePixelFilter === 'green'}
      onclick={() => setPixelFilter('green')}
    >
      Green
    </button>
    <button
      class="filter-btn"
      class:active={filters.activePixelFilter === 'blue'}
      onclick={() => setPixelFilter('blue')}
    >
      Blue
    </button>
  </div>

  <!-- Segmentation Aids -->
  <div class="section-header">Segmentation Aids</div>
  <div class="filter-grid">
    <button
      class="filter-btn"
      class:active={filters.activePixelFilter === 'sobel'}
      onclick={() => setPixelFilter('sobel')}
    >
      Edge Detection
    </button>
    <button
      class="filter-btn"
      class:active={filters.activePixelFilter === 'threshold'}
      onclick={() => setPixelFilter('threshold')}
    >
      Threshold
    </button>
    <button
      class="filter-btn"
      class:active={filters.activePixelFilter === 'removeBackground'}
      onclick={() => setPixelFilter('removeBackground')}
    >
      Remove Background
    </button>
  </div>

  {#if filters.activePixelFilter === 'removeBackground'}
    <div class="param-row nested">
      <span class="param-label">Cutoff</span>
      <div class="slider-row">
        <input
          type="range"
          min="150"
          max="255"
          step="1"
          bind:value={filters.backgroundCutoff}
          class="slider"
        />
        <span class="slider-value">{filters.backgroundCutoff}</span>
      </div>
    </div>
  {/if}

  {#if filters.activePixelFilter === 'threshold'}
    <div class="param-row nested">
      <span class="param-label">Level</span>
      <div class="slider-row">
        <input
          type="range"
          min="0"
          max="255"
          step="1"
          bind:value={filters.thresholdLevel}
          class="slider"
        />
        <span class="slider-value">{filters.thresholdLevel}</span>
      </div>
    </div>
  {/if}

  <!-- Noise Reduction -->
  <div class="section-header">Noise Reduction</div>
  <div class="param-row">
    <span class="param-label">Blur</span>
    <div class="slider-row">
      <input
        type="range"
        min="0"
        max="10"
        step="0.5"
        bind:value={filters.blurRadius}
        class="slider"
      />
      <span class="slider-value">{filters.blurRadius}px</span>
    </div>
  </div>

  <!-- Reset -->
  <div class="reset-section">
    <button class="btn-reset" onclick={() => filters.reset()} disabled={!filters.hasActiveFilter}>
      Reset All
    </button>
  </div>
</div>

<style>
  .filter-controls {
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

  .filter-grid,
  .tile-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem;
  }

  .filter-btn {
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

  .filter-btn:hover {
    background: rgba(255, 255, 255, 0.08);
    color: var(--text-primary);
  }

  .filter-btn.active {
    background: var(--accent-muted);
    color: var(--accent);
    border-color: var(--accent);
  }

  .filter-btn.small {
    padding: 0.2rem 0.4rem;
    font-size: 0.6875rem;
  }

  .param-row {
    margin-bottom: 0.5rem;
  }

  .param-row.nested {
    margin-left: 0.5rem;
    margin-top: 0.375rem;
    padding-left: 0.5rem;
    border-left: 2px solid rgba(42, 53, 80, 0.6);
  }

  .param-label {
    font-size: 0.75rem;
    color: var(--text-secondary);
    display: block;
    margin-bottom: 0.25rem;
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

  .toggle-grid {
    display: flex;
    flex-direction: column;
    gap: 0.375rem;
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

  .reset-section {
    margin-top: 1.25rem;
    padding-top: 0.75rem;
    border-top: 1px solid rgba(42, 53, 80, 0.6);
  }

  .btn-reset {
    width: 100%;
    padding: 0.375rem 0.75rem;
    background: rgba(255, 255, 255, 0.03);
    color: var(--text-secondary);
    border: 1px solid rgba(42, 53, 80, 0.6);
    border-radius: 4px;
    font-size: 0.8125rem;
    cursor: pointer;
    font-family: inherit;
    transition: all 0.15s;
  }

  .btn-reset:hover:not(:disabled) {
    background: rgba(231, 76, 94, 0.1);
    color: var(--danger);
    border-color: rgba(231, 76, 94, 0.3);
  }

  .btn-reset:disabled {
    opacity: 0.35;
    cursor: not-allowed;
  }
</style>
