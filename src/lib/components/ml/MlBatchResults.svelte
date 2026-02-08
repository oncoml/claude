<script lang="ts">
  import { mlState } from '$lib/stores/ml.svelte';
  import { slides } from '$lib/stores/slides.svelte';
  import { annotations } from '$lib/stores/annotations.svelte';
  import { labels } from '$lib/stores/labels.svelte';
  import { getSlideInfo, pickExportPath, exportJson } from '$lib/services/bridge';
  import type { BatchSlideResult } from '$lib/types';

  async function handleRowClick(row: BatchSlideResult) {
    if (row.error) return;
    try {
      const info = await getSlideInfo(row.slidePath);
      slides.active = info;
      annotations.clear();
      for (const region of row.regions) {
        annotations.add({
          id: crypto.randomUUID(),
          type: 'polygon',
          points: region.points,
          label: region.label,
          color: region.color,
          visible: true,
          text: `ML: ${region.label} (${(region.confidence * 100).toFixed(1)}%)`,
        });
        labels.add(region.label, region.color);
      }
    } catch (e) {
      console.error('Failed to open batch slide:', e);
    }
  }

  async function handleExport() {
    const path = await pickExportPath();
    if (!path) return;
    const data = JSON.stringify(mlState.batchResults, null, 2);
    try {
      await exportJson(path, data);
    } catch (e) {
      console.error('Export failed:', e);
    }
  }
</script>

{#if mlState.batchResults.length > 0}
  <div class="batch-section">
    <div class="batch-header">
      <span class="section-label">Batch Results</span>
      <button class="btn-small" onclick={handleExport}>Export JSON</button>
    </div>

    <div class="batch-table">
      <div class="table-header">
        <span class="col-name">Slide</span>
        <span class="col-status">Status</span>
        <span class="col-count">Regions</span>
      </div>

      {#each mlState.batchResults as row}
        <button
          class="table-row"
          class:positive={row.isPositive}
          class:error={!!row.error}
          onclick={() => handleRowClick(row)}
        >
          <span class="col-name" title={row.slidePath}>{row.slideName}</span>
          <span class="col-status">
            {#if row.error}
              <span class="status-dot error-dot"></span> Error
            {:else if row.isPositive}
              <span class="status-dot positive-dot"></span> Positive
            {:else}
              <span class="status-dot negative-dot"></span> Negative
            {/if}
          </span>
          <span class="col-count">{row.regions.length}</span>
        </button>
      {/each}
    </div>
  </div>
{/if}

<style>
  .batch-section {
    padding: 0.75rem;
  }

  .batch-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 0.5rem;
  }

  .section-label {
    font-size: 0.6875rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
  }

  .btn-small {
    padding: 0.25rem 0.5rem;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 4px;
    background: rgba(255, 255, 255, 0.06);
    color: var(--text-secondary);
    font-size: 0.6875rem;
    cursor: pointer;
    font-family: inherit;
  }

  .btn-small:hover {
    background: rgba(255, 255, 255, 0.1);
    color: var(--text-primary);
  }

  .batch-table {
    display: flex;
    flex-direction: column;
    gap: 1px;
    background: rgba(255, 255, 255, 0.04);
    border-radius: 6px;
    overflow: hidden;
  }

  .table-header {
    display: flex;
    gap: 0.5rem;
    padding: 0.375rem 0.5rem;
    font-size: 0.625rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
    background: rgba(255, 255, 255, 0.04);
  }

  .table-row {
    display: flex;
    gap: 0.5rem;
    padding: 0.375rem 0.5rem;
    font-size: 0.75rem;
    color: var(--text-secondary);
    cursor: pointer;
    border: none;
    background: transparent;
    text-align: left;
    font-family: inherit;
    width: 100%;
  }

  .table-row:hover {
    background: rgba(255, 255, 255, 0.06);
  }

  .table-row.error {
    opacity: 0.6;
  }

  .col-name {
    flex: 1;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .col-status {
    width: 5rem;
    display: flex;
    align-items: center;
    gap: 0.25rem;
    flex-shrink: 0;
  }

  .col-count {
    width: 2.5rem;
    text-align: right;
    flex-shrink: 0;
    font-variant-numeric: tabular-nums;
  }

  .status-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .positive-dot {
    background: #e74c5e;
  }

  .negative-dot {
    background: #4caf80;
  }

  .error-dot {
    background: var(--text-muted);
  }
</style>
