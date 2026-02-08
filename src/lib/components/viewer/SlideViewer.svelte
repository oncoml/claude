<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import OpenSeadragon from 'openseadragon';
  import { createViewer, openSlide } from '$lib/services/osd';
  import { slides } from '$lib/stores/slides.svelte';
  import { viewerState } from '$lib/stores/viewer.svelte';
  import { annotations } from '$lib/stores/annotations.svelte';
  import { mode } from '$lib/stores/mode.svelte';
  import { filters } from '$lib/stores/filters.svelte';
  import { DrawingManager } from '$lib/services/drawing';
  import { saveAnnotations, loadAnnotations } from '$lib/services/bridge';
  import {
    applyHematoxylin,
    applyEosin,
    applyCLAHE,
    applySobel,
    applyThreshold,
    applyChannelIsolation,
    applyRemoveBackground,
  } from '$lib/services/filter-processing';

  let container: HTMLElement;
  let svgOverlay: SVGSVGElement;
  let transformGroup: SVGGElement;
  let filterCanvas: HTMLCanvasElement;
  let viewer: OpenSeadragon.Viewer | null = null;
  let drawingManager: DrawingManager | null = null;
  let rafId: number = 0;
  let filterProcessing = $state(false);

  function pointsStr(points: { x: number; y: number }[]): string {
    return points.map(p => `${p.x},${p.y}`).join(' ');
  }

  function syncTransform() {
    if (!viewer || !transformGroup || !viewer.world.getItemCount()) return;
    const tiledImage = viewer.world.getItemAt(0);
    if (!tiledImage) return;

    // Use current=true to read the instantaneous spring position,
    // not the target — matches exactly where OSD's tiles are rendered
    const bounds = tiledImage.getBounds(true);
    const topLeft = viewer.viewport.pixelFromPoint(
      new OpenSeadragon.Point(bounds.x, bounds.y), true
    );
    const bottomRight = viewer.viewport.pixelFromPoint(
      new OpenSeadragon.Point(bounds.x + bounds.width, bounds.y + bounds.height), true
    );

    const contentSize = tiledImage.getContentSize();
    const scaleX = (bottomRight.x - topLeft.x) / contentSize.x;
    const scaleY = (bottomRight.y - topLeft.y) / contentSize.y;

    transformGroup.setAttribute(
      'transform',
      `translate(${topLeft.x},${topLeft.y}) scale(${scaleX},${scaleY})`
    );
  }

  function syncLoop() {
    syncTransform();
    rafId = requestAnimationFrame(syncLoop);
  }

  // --- CSS Filter Application ---
  function applyCssFilters() {
    if (!viewer) return;
    const canvasEl = viewer.canvas as HTMLElement;
    const canvases = canvasEl.querySelectorAll('canvas:not([data-filter-overlay])');
    const filterStr = filters.cssFilterString;
    canvases.forEach((c) => {
      (c as HTMLElement).style.filter = filterStr;
    });
  }

  // --- Pixel Filter Processing ---
  function processPixelFilter() {
    if (!viewer || !filterCanvas) return;
    const activeFilter = filters.activePixelFilter;

    if (!activeFilter) {
      filterCanvas.style.visibility = 'hidden';
      return;
    }

    // Get OSD's rendering canvas
    const osdCanvas = (viewer.canvas as HTMLElement).querySelector('canvas');
    if (!osdCanvas) return;

    filterProcessing = true;

    // Match overlay size to OSD canvas
    const w = osdCanvas.width;
    const h = osdCanvas.height;
    if (filterCanvas.width !== w || filterCanvas.height !== h) {
      filterCanvas.width = w;
      filterCanvas.height = h;
    }

    const ctx = filterCanvas.getContext('2d', { willReadFrequently: true });
    if (!ctx) return;

    // Copy OSD canvas content
    ctx.drawImage(osdCanvas, 0, 0);
    const imageData = ctx.getImageData(0, 0, w, h);

    // Apply the active pixel filter
    let result: ImageData;
    switch (activeFilter) {
      case 'hematoxylin':
        result = applyHematoxylin(imageData);
        break;
      case 'eosin':
        result = applyEosin(imageData);
        break;
      case 'clahe':
        result = applyCLAHE(imageData, filters.claheClipLimit, filters.claheTileSize);
        break;
      case 'sobel':
        result = applySobel(imageData);
        break;
      case 'threshold':
        result = applyThreshold(imageData, filters.thresholdLevel);
        break;
      case 'red':
        result = applyChannelIsolation(imageData, 'red');
        break;
      case 'green':
        result = applyChannelIsolation(imageData, 'green');
        break;
      case 'blue':
        result = applyChannelIsolation(imageData, 'blue');
        break;
      case 'removeBackground':
        result = applyRemoveBackground(imageData, filters.backgroundCutoff);
        break;
      default:
        result = imageData;
    }

    ctx.putImageData(result, 0, 0);
    filterCanvas.style.visibility = 'visible';
    filterProcessing = false;
  }

  function hideFilterOverlay() {
    if (filterCanvas) {
      filterCanvas.style.visibility = 'hidden';
    }
  }

  function resizeFilterCanvas() {
    if (!viewer || !filterCanvas) return;
    const osdCanvas = (viewer.canvas as HTMLElement).querySelector('canvas');
    if (osdCanvas) {
      filterCanvas.style.width = osdCanvas.style.width || `${osdCanvas.clientWidth}px`;
      filterCanvas.style.height = osdCanvas.style.height || `${osdCanvas.clientHeight}px`;
    }
  }

  onMount(() => {
    viewer = createViewer(container);

    viewer.addHandler('zoom', (e: any) => {
      viewerState.zoom = e.zoom;
    });

    viewer.addHandler('pan', (e: any) => {
      viewerState.centerX = e.center.x;
      viewerState.centerY = e.center.y;
    });

    viewer.addHandler('open', () => {
      viewerState.ready = true;
      viewerState.minZoom = viewer!.viewport.getMinZoom();
      viewerState.maxZoom = viewer!.viewport.getMaxZoom();
    });

    viewer.addHandler('close', () => {
      viewerState.ready = false;
    });

    new OpenSeadragon.MouseTracker({
      element: container,
      moveHandler: (e: any) => {
        if (viewer && e.position) {
          const viewportPoint = viewer.viewport.pointFromPixel(e.position);
          const imagePoint = viewer.viewport.viewportToImageCoordinates(viewportPoint);
          viewerState.imageX = Math.round(imagePoint.x);
          viewerState.imageY = Math.round(imagePoint.y);
        }
      },
    });

    // Move SVG and filter canvas inside OSD's canvas container
    const osdCanvasContainer = viewer.canvas as HTMLElement;
    osdCanvasContainer.appendChild(filterCanvas);
    osdCanvasContainer.appendChild(svgOverlay);

    // Sync during OSD's own render cycle (same JS execution context = zero lag)
    viewer.addHandler('animation', syncTransform);
    viewer.addHandler('animation-finish', syncTransform);
    viewer.addHandler('open', syncTransform);
    viewer.addHandler('resize', syncTransform);

    // Filter overlay: hide during pan/zoom, re-apply when settled
    viewer.addHandler('animation', hideFilterOverlay);
    viewer.addHandler('animation-finish', () => {
      processPixelFilter();
      resizeFilterCanvas();
    });
    viewer.addHandler('resize', resizeFilterCanvas);

    // rAF loop as continuous fallback for edge cases
    syncLoop();

    drawingManager = new DrawingManager(viewer, svgOverlay);
    window.addEventListener('keydown', handleKeyDown);
  });

  onDestroy(() => {
    cancelAnimationFrame(rafId);
    window.removeEventListener('keydown', handleKeyDown);
    drawingManager?.destroy();
    viewer?.destroy();
  });

  $effect(() => {
    const slide = slides.active;
    if (slide && viewer) {
      openSlide(viewer, slide);
    }
  });

  // Enable/disable drawing and OSD navigation based on mode
  $effect(() => {
    const isDraw = mode.current === 'draw';
    drawingManager?.setEnabled(isDraw);
    if (viewer) {
      viewer.setMouseNavEnabled(!isDraw);
    }
  });

  // Load annotations when a slide is opened
  $effect(() => {
    const slide = slides.active;
    if (slide) {
      loadAnnotations(slide.path).then((json) => {
        annotations.clear();
        if (json) annotations.fromJSON(json);
      });
    }
  });

  // Auto-save annotations (debounced) when they change
  let saveTimer: ReturnType<typeof setTimeout>;
  $effect(() => {
    const json = annotations.toJSON();
    const slide = slides.active;
    if (!slide) return;

    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      saveAnnotations(slide.path, json).catch((e) =>
        console.error('Failed to save annotations:', e)
      );
    }, 500);
  });

  // Apply CSS filters whenever the filter string changes
  $effect(() => {
    filters.cssFilterString;
    applyCssFilters();
  });

  // Re-process pixel filter when filter settings change
  $effect(() => {
    // Access reactive dependencies
    filters.activePixelFilter;
    filters.thresholdLevel;
    filters.backgroundCutoff;
    filters.claheClipLimit;
    filters.claheTileSize;
    processPixelFilter();
  });

  // Escape key: cancel drawing or return to view mode
  function handleKeyDown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      if (annotations.drawingPoints.length > 0) {
        drawingManager?.cancelDrawing();
      } else {
        mode.current = 'view';
      }
    }
  }

  // Compute sharpen kernel values based on amount
  function sharpenKernel(amount: number): string {
    const edge = -amount;
    const center = 1 + 4 * amount;
    return `0 ${edge} 0 ${edge} ${center} ${edge} 0 ${edge} 0`;
  }
</script>

<div class="viewer-wrapper">
  <div class="slide-viewer" bind:this={container}></div>

  <!-- Filter overlay canvas for pixel processing -->
  <canvas
    class="filter-overlay"
    data-filter-overlay
    bind:this={filterCanvas}
  ></canvas>

  <svg
    class="annotation-overlay"
    class:drawing={mode.current === 'draw'}
    bind:this={svgOverlay}
    onmousedown={(e) => drawingManager?.handleMouseDown(e)}
    onmousemove={(e) => drawingManager?.handleMouseMove(e)}
    onmouseup={(e) => drawingManager?.handleMouseUp(e)}
    ondblclick={(e) => drawingManager?.handleDblClick(e)}
  >
    <g bind:this={transformGroup} style="will-change: transform;">
      {#each annotations.items as anno (anno.id)}
        {#if anno.visible}
          <polygon
            points={pointsStr(anno.points)}
            fill="{anno.color}33"
            stroke={anno.color}
            stroke-width="2"
            vector-effect="non-scaling-stroke"
            pointer-events={mode.current === 'annotate' ? 'visiblePainted' : 'none'}
            class:selected={annotations.selected === anno.id}
            onclick={(e) => { e.stopPropagation(); annotations.select(anno.id); }}
          />
        {/if}
      {/each}

      {#if annotations.drawingPoints.length >= 2}
        <polygon
          points={pointsStr(annotations.drawingPoints)}
          fill="rgba(255,255,255,0.05)"
          stroke="white"
          stroke-width="1.5"
          stroke-dasharray="6,4"
          vector-effect="non-scaling-stroke"
          pointer-events="none"
        />
      {/if}
    </g>
  </svg>

  <!-- Inline SVG filter definition for sharpen -->
  <svg class="filter-defs" aria-hidden="true">
    <defs>
      <filter id="sharpen-filter">
        <feConvolveMatrix
          order="3"
          kernelMatrix={sharpenKernel(filters.sharpenAmount)}
          preserveAlpha="true"
        />
      </filter>
    </defs>
  </svg>
</div>

<style>
  .viewer-wrapper {
    width: 100%;
    height: 100%;
    position: relative;
  }

  .slide-viewer {
    width: 100%;
    height: 100%;
    background: var(--bg-primary);
  }

  .filter-overlay {
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
    visibility: hidden;
  }

  .annotation-overlay {
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
    overflow: hidden;
  }

  .annotation-overlay.drawing {
    pointer-events: auto;
    cursor: crosshair;
  }

  .annotation-overlay :global(polygon.selected) {
    stroke-width: 3;
  }

  .filter-defs {
    position: absolute;
    width: 0;
    height: 0;
    overflow: hidden;
  }
</style>
