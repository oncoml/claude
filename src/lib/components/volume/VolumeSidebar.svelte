<script lang="ts">
  import VolumeControls from './VolumeControls.svelte';
  import { volume } from '$lib/stores/volume.svelte';
</script>

<aside class="sidebar">
  <div class="sidebar-header">
    <span class="sidebar-title">Volume</span>
    {#if volume.info}
      <span class="dim-badge">
        {volume.info.width}&times;{volume.info.height}&times;{volume.info.sliceCount}
      </span>
    {/if}
  </div>
  <div class="divider"></div>
  <div class="sidebar-body">
    <VolumeControls />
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

  .dim-badge {
    font-size: 0.625rem;
    background: rgba(255, 255, 255, 0.1);
    color: var(--text-secondary);
    padding: 0.0625rem 0.375rem;
    border-radius: 8px;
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
