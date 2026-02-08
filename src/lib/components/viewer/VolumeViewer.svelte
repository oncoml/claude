<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { VtkPipeline } from '$lib/services/vtk-pipeline';
  import { volume } from '$lib/stores/volume.svelte';

  let container: HTMLElement;
  let pipeline: VtkPipeline | null = null;
  let resizeObserver: ResizeObserver | null = null;

  onMount(() => {
    pipeline = new VtkPipeline();
    pipeline.initialize(container);

    resizeObserver = new ResizeObserver(() => {
      pipeline?.resize();
    });
    resizeObserver.observe(container);
  });

  onDestroy(() => {
    resizeObserver?.disconnect();
    pipeline?.destroy();
    pipeline = null;
  });

  // React to volume data being loaded
  export function setPipelineData(
    rgbaData: Uint8Array,
    width: number,
    height: number,
    depth: number,
  ) {
    pipeline?.setVolumeData(rgbaData, width, height, depth);
  }

  // React to color preset changes
  $effect(() => {
    const preset = volume.colorPreset;
    pipeline?.applyColorPreset(preset);
  });

  // React to opacity / window-level changes
  $effect(() => {
    const { windowCenter, windowWidth, opacity } = volume;
    pipeline?.applyOpacity(windowCenter, windowWidth, opacity);
  });

  // React to blend mode changes
  $effect(() => {
    const bm = volume.blendMode;
    pipeline?.setBlendMode(bm);
  });

  // React to shading toggle
  $effect(() => {
    const s = volume.shading;
    pipeline?.setShading(s);
  });

  export function getPipeline(): VtkPipeline | null {
    return pipeline;
  }
</script>

<div class="volume-viewer" bind:this={container}></div>

<style>
  .volume-viewer {
    width: 100%;
    height: 100%;
    background: #1a1a26;
  }
</style>
