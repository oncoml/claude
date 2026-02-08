<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import OpenSeadragon from 'openseadragon';
  import { createViewer, openSlide } from '$lib/services/osd';
  import { slides } from '$lib/stores/slides.svelte';
  import { viewerState } from '$lib/stores/viewer.svelte';
  import { annotations } from '$lib/stores/annotations.svelte';
  import { mode } from '$lib/stores/mode.svelte';
  import { DrawingManager } from '$lib/services/drawing';
  import { saveAnnotations, loadAnnotations } from '$lib/services/bridge';

  let container: HTMLElement;
  let svgOverlay: SVGSVGElement;
  let transformGroup: SVGGElement;
  let viewer: OpenSeadragon.Viewer | null = null;
  let drawingManager: DrawingManager | null = null;
  let rafId: number = 0;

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

    // Move SVG inside OSD's canvas container so both layers composite together
    (viewer.canvas as HTMLElement).appendChild(svgOverlay);

    // Sync during OSD's own render cycle (same JS execution context = zero lag)
    viewer.addHandler('animation', syncTransform);
    viewer.addHandler('animation-finish', syncTransform);
    viewer.addHandler('open', syncTransform);
    viewer.addHandler('resize', syncTransform);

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
</script>

<div class="viewer-wrapper">
  <div class="slide-viewer" bind:this={container}></div>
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
</style>
