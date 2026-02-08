<script lang="ts">
  import { annotations } from '$lib/stores/annotations.svelte';
  import { labels } from '$lib/stores/labels.svelte';
  import { mode } from '$lib/stores/mode.svelte';
  import type { DrawTool } from '$lib/types';

  const tools: { id: DrawTool; label: string }[] = [
    { id: 'polygon', label: 'Polygon' },
    { id: 'rect', label: 'Rectangle' },
    { id: 'freehand', label: 'Freehand' },
  ];

  let adding = $state(false);
  let newName = $state('');
  let newColor = $state('#4a9eff');
  let nameInput: HTMLInputElement | undefined = $state();

  function selectTool(tool: DrawTool) {
    if (annotations.activeTool === tool) {
      annotations.activeTool = null;
      mode.current = 'view';
    } else {
      annotations.activeTool = tool;
      mode.current = 'draw';
    }
  }

  function startAdding() {
    newColor = labels.nextColor();
    newName = '';
    adding = true;
    requestAnimationFrame(() => nameInput?.focus());
  }

  function confirmAdd() {
    if (newName.trim()) {
      labels.add(newName.trim(), newColor);
      annotations.setLabel(newName.trim(), newColor);
    }
    adding = false;
  }

  function cancelAdd() {
    adding = false;
  }

  function handleAddKeydown(e: KeyboardEvent) {
    if (e.key === 'Enter') confirmAdd();
    else if (e.key === 'Escape') cancelAdd();
    e.stopPropagation();
  }

  function removeLabel(name: string, e: MouseEvent) {
    e.stopPropagation();
    labels.remove(name);
    // If the removed label was active, switch to the first available
    if (annotations.activeLabel === name && labels.items.length > 0) {
      annotations.setLabel(labels.items[0].name, labels.items[0].color);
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

  <div class="section-header-row">
    <span class="section-header">Label</span>
    <button class="add-btn" type="button" onclick={startAdding} title="Add label">+</button>
  </div>

  {#if adding}
    <div class="add-form">
      <input
        type="color"
        class="color-input"
        bind:value={newColor}
      />
      <input
        bind:this={nameInput}
        class="name-input"
        type="text"
        placeholder="Label name..."
        bind:value={newName}
        onkeydown={handleAddKeydown}
        onblur={confirmAdd}
      />
    </div>
  {/if}

  <div class="label-grid">
    {#each labels.items as preset}
      <div
        class="label-btn"
        class:active={annotations.activeLabel === preset.name}
        onclick={() => annotations.setLabel(preset.name, preset.color)}
        onkeydown={(e) => { if (e.key === 'Enter' || e.key === ' ') annotations.setLabel(preset.name, preset.color); }}
        role="button"
        tabindex="0"
      >
        <span class="label-dot" style="background: {preset.color}"></span>
        <span class="label-name">{preset.name}</span>
        <button
          class="remove-btn"
          type="button"
          onclick={(e) => removeLabel(preset.name, e)}
          title="Remove label"
        >&times;</button>
      </div>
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

  .section-header-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-top: 1rem;
    margin-bottom: 0.5rem;
  }

  .section-header-row .section-header {
    margin: 0;
  }

  .add-btn {
    width: 20px;
    height: 20px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(255, 255, 255, 0.05);
    color: var(--text-muted);
    border: 1px solid transparent;
    border-radius: 4px;
    font-size: 0.875rem;
    line-height: 1;
    cursor: pointer;
    font-family: inherit;
    transition: all 0.15s;
    padding: 0;
  }

  .add-btn:hover {
    background: var(--accent-muted);
    color: var(--accent);
    border-color: var(--accent);
  }

  .add-form {
    display: flex;
    gap: 0.375rem;
    margin-bottom: 0.5rem;
    align-items: center;
  }

  .color-input {
    width: 24px;
    height: 24px;
    border: none;
    border-radius: 4px;
    padding: 0;
    cursor: pointer;
    background: none;
    flex-shrink: 0;
  }

  .color-input::-webkit-color-swatch-wrapper {
    padding: 0;
  }

  .color-input::-webkit-color-swatch {
    border: 1px solid var(--border);
    border-radius: 4px;
  }

  .name-input {
    flex: 1;
    font-size: 0.75rem;
    color: var(--text-primary);
    background: var(--bg-input);
    border: 1px solid var(--border-focus);
    border-radius: 4px;
    padding: 0.25rem 0.375rem;
    font-family: inherit;
    outline: none;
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

  .label-name {
    flex: 1;
  }

  .remove-btn {
    display: none;
    align-items: center;
    justify-content: center;
    width: 14px;
    height: 14px;
    background: none;
    border: none;
    border-radius: 2px;
    color: var(--text-muted);
    font-size: 0.875rem;
    line-height: 1;
    cursor: pointer;
    padding: 0;
    margin-left: 0.125rem;
    transition: color 0.1s;
  }

  .label-btn:hover .remove-btn {
    display: flex;
  }

  .remove-btn:hover {
    color: var(--danger);
  }
</style>
