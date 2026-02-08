<script lang="ts">
  import { pickSlideFile, getSlideInfo, pickVolumeFolder, scanVolumeFolder, readVolumeSlices } from '$lib/services/bridge';
  import { slides } from '$lib/stores/slides.svelte';
  import { volume } from '$lib/stores/volume.svelte';
  import { mode } from '$lib/stores/mode.svelte';
  import { cloud } from '$lib/stores/cloud.svelte';
  import type { AppMode } from '$lib/types';
  import type VolumeViewer from '$lib/components/viewer/VolumeViewer.svelte';

  let { volumeViewer }: { volumeViewer?: VolumeViewer } = $props();

  let loading = $state(false);

  async function handleOpenSlide() {
    const path = await pickSlideFile();
    if (!path) return;

    loading = true;
    try {
      const slideInfo = await getSlideInfo(path);
      slides.active = slideInfo;
    } catch (e) {
      console.error('Failed to open slide:', e);
    } finally {
      loading = false;
    }
  }

  const BATCH_SIZE = 10;

  async function handleLoadVolume() {
    const folder = await pickVolumeFolder();
    if (!folder) return;

    volume.reset();
    volume.loading = true;
    volume.error = null;

    try {
      const info = await scanVolumeFolder(folder);
      volume.info = info;

      // Load slices in batches
      const totalSlices = info.fileNames.length;
      const allRgba = new Uint8Array(totalSlices * info.width * info.height * 4);
      let loaded = 0;

      for (let i = 0; i < totalSlices; i += BATCH_SIZE) {
        const batch = info.fileNames.slice(i, i + BATCH_SIZE);
        const batchData = await readVolumeSlices(info.folderPath, batch);
        const batchBytes = new Uint8Array(batchData);

        allRgba.set(batchBytes, loaded * info.width * info.height * 4);
        loaded += batch.length;
        volume.progress = loaded / totalSlices;
      }

      volume.loaded = true;
      volume.loading = false;

      // Feed data to VTK pipeline via the VolumeViewer component
      // Use a microtask to let Svelte mount the viewer first
      await new Promise(r => setTimeout(r, 50));
      volumeViewer?.setPipelineData(allRgba, info.width, info.height, totalSlices);

    } catch (e) {
      volume.error = e instanceof Error ? e.message : String(e);
      volume.loading = false;
      console.error('Failed to load volume:', e);
    }
  }

  let isVolumeMode = $derived(mode.current === 'volume');

  const modes: { id: AppMode; label: string }[] = [
    { id: 'view', label: 'View' },
    { id: 'draw', label: 'Draw' },
    { id: 'annotate', label: 'Annotate' },
    { id: 'filter', label: 'Filter' },
    { id: 'volume', label: '3D' },
    { id: 'ml', label: 'ML' },
  ];
</script>

<header class="toolbar">
  <div class="toolbar-brand">WSI Viewer</div>

  <div class="toolbar-group">
    {#if isVolumeMode}
      <button
        class="btn btn-primary"
        onclick={handleLoadVolume}
        disabled={volume.loading}
      >
        {#if volume.loading}
          Loading {(volume.progress * 100).toFixed(0)}%
        {:else}
          Load Volume
        {/if}
      </button>
    {:else}
      <button class="btn btn-primary" onclick={handleOpenSlide} disabled={loading}>
        {loading ? 'Opening...' : 'Open Slide'}
      </button>
      <button class="btn btn-secondary" onclick={() => cloud.dialogOpen = true}>
        Remote
      </button>
    {/if}
  </div>

  <div class="toolbar-divider"></div>

  <div class="toolbar-group toolbar-modes">
    {#each modes as m}
      <button
        class="btn btn-mode"
        class:active={mode.current === m.id}
        onclick={() => mode.current = m.id}
      >
        {m.label}
      </button>
    {/each}
  </div>

  <div class="toolbar-spacer"></div>

  {#if volume.error}
    <span class="error-msg">{volume.error}</span>
  {/if}
</header>

<style>
  .toolbar {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0 1rem;
    height: var(--toolbar-height);
    background: var(--bg-surface);
    border-bottom: 1px solid var(--border);
    flex-shrink: 0;
  }

  .toolbar-brand {
    font-weight: 600;
    font-size: 0.875rem;
    letter-spacing: 0.025em;
    color: var(--text-secondary);
    text-transform: uppercase;
    margin-right: 0.25rem;
  }

  .toolbar-group {
    display: flex;
    gap: 0.25rem;
  }

  .toolbar-modes {
    background: var(--bg-primary);
    border-radius: 6px;
    padding: 2px;
  }

  .toolbar-divider {
    width: 1px;
    height: 24px;
    background: var(--border);
  }

  .toolbar-spacer {
    flex: 1;
  }

  .btn {
    padding: 0.375rem 0.75rem;
    border: none;
    border-radius: 4px;
    font-size: 0.8125rem;
    cursor: pointer;
    font-family: inherit;
    transition: background 0.15s;
  }

  .btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .btn-primary {
    background: var(--accent);
    color: var(--text-on-accent);
  }

  .btn-primary:hover:not(:disabled) {
    background: var(--accent-hover);
  }

  .btn-secondary {
    background: rgba(255, 255, 255, 0.06);
    color: var(--text-secondary);
    border: 1px solid var(--border);
  }

  .btn-secondary:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.1);
    color: var(--text-primary);
  }

  .btn-mode {
    background: transparent;
    color: var(--text-muted);
    padding: 0.25rem 0.625rem;
  }

  .btn-mode:hover {
    color: var(--text-primary);
  }

  .btn-mode.active {
    background: var(--accent);
    color: var(--text-on-accent);
  }

  .error-msg {
    font-size: 0.75rem;
    color: var(--danger);
    max-width: 300px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
