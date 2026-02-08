<script lang="ts">
  import { annotations } from '$lib/stores/annotations.svelte';
  import { mode } from '$lib/stores/mode.svelte';
  import { LABEL_PRESETS, type DrawTool } from '$lib/types';

  const tools: { id: DrawTool; label: string }[] = [
    { id: 'polygon', label: 'Polygon' },
    { id: 'rect', label: 'Rectangle' },
    { id: 'freehand', label: 'Freehand' },
  ];

  function selectTool(tool: DrawTool) {
    if (annotations.activeTool === tool) {
      annotations.activeTool = null;
      mode.current = 'view';
    } else {
      annotations.activeTool = tool;
      mode.current = 'draw';
    }
  }
</script>

<div class="drawing-tools">
  <div class="section-header">Draw</div>
  <div class="tool-row">
    {#each tools as tool}
      <button
        class="tool-btn"
        class:active={annotations.activeTool === tool.id}
        onclick={() => selectTool(tool.id)}
      >
        {tool.label}
      </button>
    {/each}
  </div>

  <div class="section-header">Label</div>
  <div class="label-grid">
    {#each LABEL_PRESETS as preset}
      <button
        class="label-btn"
        class:active={annotations.activeLabel === preset.name}
        onclick={() => annotations.setLabel(preset.name, preset.color)}
      >
        <span class="label-dot" style="background: {preset.color}"></span>
        {preset.name}
      </button>
    {/each}
  </div>
</div>

<style>
  .drawing-tools {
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

  .tool-row {
    display: flex;
    gap: 0.25rem;
  }

  .tool-btn {
    flex: 1;
    padding: 0.375rem 0.5rem;
    background: rgba(255, 255, 255, 0.05);
    color: var(--text-secondary);
    border: 1px solid transparent;
    border-radius: 4px;
    font-size: 0.75rem;
    cursor: pointer;
    font-family: inherit;
    transition: all 0.15s;
  }

  .tool-btn:hover {
    background: rgba(255, 255, 255, 0.1);
    color: var(--text-primary);
  }

  .tool-btn.active {
    background: var(--accent-muted);
    color: var(--accent);
    border-color: var(--accent);
  }

  .label-grid {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem;
  }

  .label-btn {
    display: flex;
    align-items: center;
    gap: 0.375rem;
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

  .label-btn:hover {
    background: rgba(255, 255, 255, 0.08);
  }

  .label-btn.active {
    background: rgba(255, 255, 255, 0.08);
    border-color: var(--border);
    color: var(--text-primary);
  }

  .label-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }
</style>
