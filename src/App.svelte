<script lang="ts">
  import Toolbar from '$lib/components/layout/Toolbar.svelte';
  import StatusBar from '$lib/components/layout/StatusBar.svelte';
  import SlideViewer from '$lib/components/viewer/SlideViewer.svelte';
  import VolumeViewer from '$lib/components/viewer/VolumeViewer.svelte';
  import Sidebar from '$lib/components/layout/Sidebar.svelte';
  import VolumeSidebar from '$lib/components/volume/VolumeSidebar.svelte';
  import FilterSidebar from '$lib/components/filters/FilterSidebar.svelte';
  import MlSidebar from '$lib/components/ml/MlSidebar.svelte';
  import RemoteDialog from '$lib/components/cloud/RemoteDialog.svelte';
  import { slides } from '$lib/stores/slides.svelte';
  import { volume } from '$lib/stores/volume.svelte';
  import { mode } from '$lib/stores/mode.svelte';

  let isVolumeMode = $derived(mode.current === 'volume');
  let showAnnotationSidebar = $derived(
    !isVolumeMode && (mode.current === 'draw' || mode.current === 'annotate')
  );
  let showVolumeSidebar = $derived(isVolumeMode && volume.loaded);
  let showFilterSidebar = $derived(!isVolumeMode && mode.current === 'filter' && slides.active);
  let showMlSidebar = $derived(!isVolumeMode && mode.current === 'ml');

  let volumeViewer: VolumeViewer | undefined = $state();
</script>

<div class="app">
  <Toolbar {volumeViewer} />

  <main class="workspace">
    {#if isVolumeMode}
      {#if volume.loaded || volume.loading}
        <VolumeViewer bind:this={volumeViewer} />
      {:else}
        <div class="empty-state">
          <p class="empty-title">No volume loaded</p>
          <p class="empty-hint">Click "Load Volume" to open a folder of slice images</p>
        </div>
      {/if}
      {#if showVolumeSidebar}
        <VolumeSidebar />
      {/if}
    {:else}
      {#if slides.active}
        <SlideViewer />
      {:else}
        <div class="empty-state">
          <p class="empty-title">No slide loaded</p>
          <p class="empty-hint">Click "Open Slide" for local files or "Remote" for URLs, IIIF, or Google Drive</p>
        </div>
      {/if}
      {#if showAnnotationSidebar}
        <Sidebar />
      {/if}
      {#if showFilterSidebar}
        <FilterSidebar />
      {/if}
      {#if showMlSidebar}
        <MlSidebar />
      {/if}
    {/if}
  </main>

  <StatusBar />
  <RemoteDialog />
</div>

<style>
  .app {
    display: flex;
    flex-direction: column;
    height: 100vh;
    background: var(--bg-primary);
    color: var(--text-primary);
  }

  .workspace {
    flex: 1;
    display: flex;
    overflow: hidden;
    position: relative;
  }

  .empty-state {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.5rem;
  }

  .empty-title {
    color: var(--text-secondary);
    font-size: 1rem;
  }

  .empty-hint {
    color: var(--text-muted);
    font-size: 0.8125rem;
  }
</style>
