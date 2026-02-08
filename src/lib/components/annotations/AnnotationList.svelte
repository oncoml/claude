<script lang="ts">
  import { annotations } from '$lib/stores/annotations.svelte';
  import AnnotationLabel from './AnnotationLabel.svelte';
</script>

<div class="annotation-list">
  <div class="list-header">
    <span class="section-title">Annotations</span>
    {#if annotations.items.length > 0}
      <span class="count">{annotations.items.length}</span>
    {/if}
  </div>

  {#if annotations.items.length === 0}
    <div class="empty">
      <p>No annotations yet.</p>
      <p class="hint">Select a tool and draw on the slide.</p>
    </div>
  {:else}
    <div class="list-body">
      {#each annotations.items as anno (anno.id)}
        <AnnotationLabel annotation={anno} />
      {/each}
    </div>
  {/if}
</div>

<style>
  .annotation-list {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
  }

  .list-header {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.75rem;
    padding-bottom: 0.5rem;
  }

  .section-title {
    font-size: 0.6875rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
  }

  .count {
    font-size: 0.625rem;
    background: rgba(255, 255, 255, 0.1);
    color: var(--text-secondary);
    padding: 0.0625rem 0.375rem;
    border-radius: 8px;
  }

  .empty {
    padding: 1.5rem 0.75rem;
    text-align: center;
  }

  .empty p {
    font-size: 0.8125rem;
    color: var(--text-muted);
  }

  .empty .hint {
    font-size: 0.75rem;
    margin-top: 0.25rem;
    opacity: 0.7;
  }

  .list-body {
    flex: 1;
    overflow-y: auto;
    padding: 0 0.375rem 0.5rem;
    display: flex;
    flex-direction: column;
    gap: 0.125rem;
  }
</style>
