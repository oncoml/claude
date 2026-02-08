<script lang="ts">
  import { cloud } from '$lib/stores/cloud.svelte';
  import UrlTab from './UrlTab.svelte';
  import IiifTab from './IiifTab.svelte';
  import GdriveTab from './GdriveTab.svelte';

  const tabs = [
    { id: 'url' as const, label: 'URL' },
    { id: 'iiif' as const, label: 'IIIF' },
    { id: 'gdrive' as const, label: 'Google Drive' },
  ];

  function handleBackdropClick(e: MouseEvent) {
    if (e.target === e.currentTarget) {
      cloud.dialogOpen = false;
    }
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === 'Escape') {
      cloud.dialogOpen = false;
    }
  }
</script>

<svelte:window onkeydown={handleKeydown} />

{#if cloud.dialogOpen}
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_static_element_interactions -->
  <div class="backdrop" onclick={handleBackdropClick}>
    <div class="dialog">
      <div class="dialog-header">
        <span class="dialog-title">Open Remote Slide</span>
        <button class="btn-close" onclick={() => cloud.dialogOpen = false}>&times;</button>
      </div>

      <div class="tab-bar">
        {#each tabs as tab}
          <button
            class="tab-btn"
            class:active={cloud.activeTab === tab.id}
            onclick={() => { cloud.activeTab = tab.id; cloud.clearError(); }}
          >
            {tab.label}
          </button>
        {/each}
      </div>

      {#if cloud.error}
        <div class="error-bar">{cloud.error}</div>
      {/if}

      <div class="tab-body">
        {#if cloud.activeTab === 'url'}
          <UrlTab />
        {:else if cloud.activeTab === 'iiif'}
          <IiifTab />
        {:else}
          <GdriveTab />
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.5);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 100;
    animation: fade-in 0.15s ease-out;
  }

  @keyframes fade-in {
    from { opacity: 0; }
    to { opacity: 1; }
  }

  .dialog {
    width: 460px;
    max-height: 80vh;
    background: var(--bg-surface);
    border: 1px solid var(--border);
    border-radius: 8px;
    box-shadow: 0 16px 48px rgba(0, 0, 0, 0.4);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    animation: dialog-in 0.15s ease-out;
  }

  @keyframes dialog-in {
    from {
      transform: scale(0.95) translateY(8px);
      opacity: 0;
    }
    to {
      transform: scale(1) translateY(0);
      opacity: 1;
    }
  }

  .dialog-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.75rem 1rem;
    border-bottom: 1px solid var(--border);
  }

  .dialog-title {
    font-size: 0.875rem;
    font-weight: 600;
    color: var(--text-primary);
  }

  .btn-close {
    background: none;
    border: none;
    color: var(--text-muted);
    font-size: 1.25rem;
    cursor: pointer;
    padding: 0 0.25rem;
    line-height: 1;
  }

  .btn-close:hover {
    color: var(--text-primary);
  }

  .tab-bar {
    display: flex;
    border-bottom: 1px solid var(--border);
    padding: 0 0.75rem;
  }

  .tab-btn {
    padding: 0.5rem 0.75rem;
    background: none;
    border: none;
    border-bottom: 2px solid transparent;
    color: var(--text-muted);
    font-size: 0.8125rem;
    cursor: pointer;
    font-family: inherit;
    transition: all 0.15s;
    margin-bottom: -1px;
  }

  .tab-btn:hover {
    color: var(--text-secondary);
  }

  .tab-btn.active {
    color: var(--accent);
    border-bottom-color: var(--accent);
  }

  .error-bar {
    padding: 0.5rem 1rem;
    background: rgba(231, 76, 94, 0.1);
    color: var(--danger);
    font-size: 0.75rem;
    border-bottom: 1px solid rgba(231, 76, 94, 0.2);
  }

  .tab-body {
    overflow-y: auto;
  }
</style>
