<script lang="ts">
  import MlControls from './MlControls.svelte';
  import MlProgress from './MlProgress.svelte';
  import MlBatchResults from './MlBatchResults.svelte';
  import { mlState } from '$lib/stores/ml.svelte';
</script>

<aside class="sidebar">
  <div class="sidebar-header">
    <span class="sidebar-title">ML Inference</span>
    {#if mlState.running}
      <span class="active-badge">Running</span>
    {:else if mlState.lastResult || mlState.batchResults.length > 0}
      <span class="done-badge">Done</span>
    {/if}
  </div>
  <div class="divider"></div>
  <div class="sidebar-body">
    <MlControls />
    <MlProgress />
    <MlBatchResults />
  </div>
</aside>

<style>
  .sidebar {
    position: absolute;
    right: 0;
    top: 0;
    bottom: 0;
    width: var(--sidebar-width);
    display: flex;
    flex-direction: column;
    background: rgba(22, 33, 62, 0.88);
    backdrop-filter: blur(24px);
    -webkit-backdrop-filter: blur(24px);
    border-left: 1px solid rgba(42, 53, 80, 0.6);
    z-index: 10;
    animation: slide-in 0.2s ease-out;
  }

  @keyframes slide-in {
    from {
      transform: translateX(20px);
      opacity: 0;
    }
    to {
      transform: translateX(0);
      opacity: 1;
    }
  }

  .sidebar-header {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.75rem;
  }

  .sidebar-title {
    font-size: 0.6875rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
  }

  .active-badge {
    font-size: 0.5625rem;
    background: rgba(99, 135, 255, 0.15);
    color: var(--accent);
    padding: 0.0625rem 0.375rem;
    border-radius: 8px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.03em;
  }

  .done-badge {
    font-size: 0.5625rem;
    background: rgba(76, 175, 128, 0.15);
    color: #4caf80;
    padding: 0.0625rem 0.375rem;
    border-radius: 8px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.03em;
  }

  .divider {
    height: 1px;
    background: rgba(42, 53, 80, 0.6);
    margin: 0 0.75rem;
  }

  .sidebar-body {
    flex: 1;
    overflow-y: auto;
  }
</style>
