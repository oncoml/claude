<script lang="ts">
  import { slides } from '$lib/stores/slides.svelte';
  import { viewerState } from '$lib/stores/viewer.svelte';
  import { volume } from '$lib/stores/volume.svelte';
  import { mode } from '$lib/stores/mode.svelte';

  let isVolumeMode = $derived(mode.current === 'volume');

  let zoomPercent = $derived(
    viewerState.ready ? `${(viewerState.zoom * 100).toFixed(1)}%` : '--'
  );
</script>

<footer class="statusbar">
  <div class="statusbar-section left">
    {#if !isVolumeMode && viewerState.ready}
      <span>X: {viewerState.imageX}  Y: {viewerState.imageY}</span>
    {/if}
  </div>
  <div class="statusbar-section center">
    {#if isVolumeMode}
      {#if volume.info}
        <span>Volume: {volume.info.sliceCount} slices</span>
        <span class="dim">
          {volume.info.width} &times; {volume.info.height} &times; {volume.info.sliceCount}
        </span>
      {:else if volume.loading}
        <span>Loading volume...</span>
      {:else}
        <span>No volume loaded</span>
      {/if}
    {:else if slides.active}
      <span>{slides.active.name}</span>
      {#if slides.active.width > 0}
        <span class="dim">{slides.active.width} &times; {slides.active.height}</span>
      {/if}
    {:else}
      <span>No slide loaded</span>
    {/if}
  </div>
  <div class="statusbar-section right">
    {#if isVolumeMode}
      <span>3D Volume</span>
    {:else}
      <span>Zoom: {zoomPercent}</span>
    {/if}
  </div>
</footer>

<style>
  .statusbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 1rem;
    height: var(--statusbar-height);
    background: var(--bg-surface);
    border-top: 1px solid var(--border);
    font-size: 0.75rem;
    color: var(--text-muted);
    flex-shrink: 0;
  }

  .statusbar-section {
    display: flex;
    gap: 0.75rem;
    align-items: center;
  }

  .left {
    min-width: 180px;
  }

  .center {
    flex: 1;
    justify-content: center;
  }

  .right {
    min-width: 120px;
    justify-content: flex-end;
  }

  .dim {
    opacity: 0.6;
  }
</style>
