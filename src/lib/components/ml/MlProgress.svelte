<script lang="ts">
  import { mlState } from '$lib/stores/ml.svelte';

  let progress = $derived(mlState.progress);
  let percent = $derived(
    progress && progress.total > 0
      ? Math.round((progress.current / progress.total) * 100)
      : 0
  );
</script>

{#if mlState.running && progress}
  <div class="progress-section">
    <div class="progress-header">
      <span class="progress-label">{progress.phase}</span>
      <span class="progress-pct">{percent}%</span>
    </div>
    <div class="progress-bar">
      <div class="progress-fill" style="width: {percent}%"></div>
    </div>
    <p class="progress-message">{progress.message}</p>
  </div>
{/if}

<style>
  .progress-section {
    padding: 0.75rem;
  }

  .progress-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 0.375rem;
  }

  .progress-label {
    font-size: 0.6875rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
  }

  .progress-pct {
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--accent);
    font-variant-numeric: tabular-nums;
  }

  .progress-bar {
    height: 4px;
    background: rgba(255, 255, 255, 0.08);
    border-radius: 2px;
    overflow: hidden;
  }

  .progress-fill {
    height: 100%;
    background: var(--accent);
    border-radius: 2px;
    transition: width 0.3s ease;
  }

  .progress-message {
    font-size: 0.6875rem;
    color: var(--text-muted);
    margin-top: 0.375rem;
  }
</style>
