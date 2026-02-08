<script lang="ts">
  import type { Annotation } from '$lib/types';
  import { labels } from '$lib/stores/labels.svelte';
  import { annotations } from '$lib/stores/annotations.svelte';
  import { polygonArea, formatArea } from '$lib/utils/geometry';

  let { annotation }: { annotation: Annotation } = $props();

  let area = $derived(formatArea(polygonArea(annotation.points)));
  let showLabelPicker = $derived(annotations.editingLabelId === annotation.id);
  let editingText = $derived(annotations.editingTextId === annotation.id);
  let textInput: HTMLInputElement | undefined = $state();

  function togglePicker(e: MouseEvent) {
    e.stopPropagation();
    annotations.editingTextId = null;
    annotations.editingLabelId = showLabelPicker ? null : annotation.id;
  }

  function pickLabel(presetName: string, presetColor: string, e: MouseEvent) {
    e.stopPropagation();
    annotations.updateLabel(annotation.id, presetName, presetColor);
    annotations.editingLabelId = null;
  }

  function startEditText(e: MouseEvent) {
    e.stopPropagation();
    annotations.editingLabelId = null;
    annotations.editingTextId = annotation.id;
    requestAnimationFrame(() => textInput?.focus());
  }

  function commitText() {
    annotations.editingTextId = null;
  }

  function handleTextKeydown(e: KeyboardEvent) {
    if (e.key === 'Enter') {
      commitText();
    } else if (e.key === 'Escape') {
      annotations.editingTextId = null;
    }
    e.stopPropagation();
  }

  function handleTextInput(e: Event) {
    const val = (e.target as HTMLInputElement).value;
    annotations.updateText(annotation.id, val);
  }

  function selectItem() {
    annotations.select(annotation.id);
  }
</script>

<div
  class="annotation-item"
  class:selected={annotations.selected === annotation.id}
  class:hidden-anno={!annotation.visible}
  onclick={selectItem}
  role="button"
  tabindex="0"
>
  <div class="item-row">
    <button
      class="color-dot"
      type="button"
      style="background: {annotation.color}"
      title="Change label"
      onclick={togglePicker}
    ></button>
    <span class="item-label">{annotation.label}</span>
    <span class="item-type">{annotation.type}</span>
    <div class="item-actions">
      <button
        class="action-btn"
        type="button"
        onclick={(e) => { e.stopPropagation(); annotations.toggleVisibility(annotation.id); }}
        title={annotation.visible ? 'Hide' : 'Show'}
      >
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          {#if annotation.visible}
            <path d="M1 12s4-8 11-8 11 8 11 8-4 8-11 8-11-8-11-8z"/>
            <circle cx="12" cy="12" r="3"/>
          {:else}
            <path d="M17.94 17.94A10.07 10.07 0 0112 20c-7 0-11-8-11-8a18.45 18.45 0 015.06-5.94"/>
            <path d="M9.9 4.24A9.12 9.12 0 0112 4c7 0 11 8 11 8a18.5 18.5 0 01-2.16 3.19"/>
            <line x1="1" y1="1" x2="23" y2="23"/>
          {/if}
        </svg>
      </button>
      <button
        class="action-btn danger"
        type="button"
        onclick={(e) => { e.stopPropagation(); annotations.remove(annotation.id); }}
        title="Delete"
      >
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <line x1="18" y1="6" x2="6" y2="18"/>
          <line x1="6" y1="6" x2="18" y2="18"/>
        </svg>
      </button>
    </div>
  </div>

  {#if showLabelPicker}
    <div class="label-picker">
      {#each labels.items as preset}
        <button
          class="picker-item"
          type="button"
          class:active={annotation.label === preset.name}
          onclick={(e) => pickLabel(preset.name, preset.color, e)}
        >
          <span class="picker-dot" style="background: {preset.color}"></span>
          {preset.name}
        </button>
      {/each}
    </div>
  {/if}

  <div class="item-meta-row">
    <span class="item-meta">{area}</span>
  </div>

  <div class="text-row">
    {#if editingText}
      <input
        bind:this={textInput}
        class="text-input"
        type="text"
        value={annotation.text ?? ''}
        oninput={handleTextInput}
        onblur={commitText}
        onkeydown={handleTextKeydown}
        placeholder="Add note..."
      />
    {:else}
      <button class="text-display" type="button" onclick={startEditText}>
        {#if annotation.text}
          {annotation.text}
        {:else}
          <span class="text-placeholder">Add note...</span>
        {/if}
      </button>
    {/if}
  </div>
</div>

<style>
  .annotation-item {
    padding: 0.5rem 0.625rem;
    border-radius: 4px;
    cursor: pointer;
    transition: background 0.1s;
    border: 1px solid transparent;
  }

  .annotation-item:hover {
    background: rgba(255, 255, 255, 0.05);
  }

  .annotation-item.selected {
    background: rgba(255, 255, 255, 0.08);
    border-color: var(--border);
  }

  .annotation-item.hidden-anno {
    opacity: 0.4;
  }

  .item-row {
    display: flex;
    align-items: center;
    gap: 0.375rem;
  }

  .color-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
    border: none;
    cursor: pointer;
    transition: all 0.1s;
    padding: 0;
  }

  .color-dot:hover {
    transform: scale(1.4);
    box-shadow: 0 0 0 2px var(--text-primary);
  }

  .item-label {
    font-size: 0.8125rem;
    color: var(--text-primary);
    flex: 1;
    min-width: 0;
  }

  .item-type {
    font-size: 0.6875rem;
    color: var(--text-muted);
  }

  .item-actions {
    display: flex;
    gap: 0.125rem;
    margin-left: auto;
  }

  .action-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 22px;
    height: 22px;
    background: none;
    border: none;
    border-radius: 3px;
    color: var(--text-muted);
    cursor: pointer;
    transition: all 0.1s;
  }

  .action-btn:hover {
    background: rgba(255, 255, 255, 0.1);
    color: var(--text-primary);
  }

  .action-btn.danger:hover {
    color: var(--danger);
  }

  .label-picker {
    display: flex;
    flex-wrap: wrap;
    gap: 0.25rem;
    margin-top: 0.375rem;
    padding: 0.375rem;
    background: rgba(15, 23, 41, 0.95);
    border: 1px solid var(--border);
    border-radius: 4px;
  }

  .picker-item {
    display: flex;
    align-items: center;
    gap: 0.3rem;
    padding: 0.25rem 0.5rem;
    background: none;
    border: 1px solid transparent;
    border-radius: 3px;
    color: var(--text-secondary);
    font-size: 0.75rem;
    font-family: inherit;
    cursor: pointer;
    transition: all 0.1s;
  }

  .picker-item:hover {
    background: rgba(255, 255, 255, 0.08);
    color: var(--text-primary);
  }

  .picker-item.active {
    background: var(--accent-muted);
    color: var(--accent);
    border-color: var(--accent);
  }

  .picker-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .item-meta-row {
    padding-left: 1.125rem;
    margin-top: 0.125rem;
  }

  .item-meta {
    font-size: 0.6875rem;
    color: var(--text-muted);
  }

  .text-row {
    padding-left: 1.125rem;
    margin-top: 0.25rem;
  }

  .text-display {
    width: 100%;
    text-align: left;
    font-size: 0.75rem;
    color: var(--text-secondary);
    background: none;
    border: 1px dashed transparent;
    border-radius: 3px;
    padding: 0.125rem 0.25rem;
    cursor: text;
    font-family: inherit;
    transition: all 0.1s;
    line-height: 1.3;
  }

  .text-display:hover {
    border-color: var(--border);
    background: rgba(255, 255, 255, 0.03);
  }

  .text-placeholder {
    color: var(--text-muted);
    opacity: 0.5;
    font-style: italic;
  }

  .text-input {
    width: 100%;
    font-size: 0.75rem;
    color: var(--text-primary);
    background: var(--bg-input);
    border: 1px solid var(--border-focus);
    border-radius: 3px;
    padding: 0.125rem 0.25rem;
    font-family: inherit;
    outline: none;
    line-height: 1.3;
  }
</style>
