<script lang="ts">
  import { cloud } from '$lib/stores/cloud.svelte';
  import { slides } from '$lib/stores/slides.svelte';
  import {
    gdriveAuthStart,
    gdriveAuthStatus,
    gdriveAuthLogout,
    gdriveListFolder,
    gdriveScanDzi,
    openUrl,
  } from '$lib/services/bridge';
  import type { GdriveFile } from '$lib/types';

  let scanning = $state(false);

  async function handleSignIn() {
    cloud.loading = true;
    cloud.error = null;
    try {
      const { authUrl } = await gdriveAuthStart();
      await openUrl(authUrl);
      // Poll for auth completion
      await pollAuthStatus();
    } catch (e) {
      cloud.error = e instanceof Error ? e.message : String(e);
    } finally {
      cloud.loading = false;
    }
  }

  async function pollAuthStatus() {
    for (let i = 0; i < 60; i++) {
      await new Promise(r => setTimeout(r, 2000));
      try {
        const status = await gdriveAuthStatus();
        if (status.authenticated) {
          cloud.gdriveAuth = status;
          await navigateFolder(null);
          return;
        }
      } catch { /* keep polling */ }
    }
    cloud.error = 'OAuth timed out. Please try again.';
  }

  async function handleSignOut() {
    try {
      await gdriveAuthLogout();
      cloud.gdriveAuth = null;
      cloud.gdriveFolders = [];
      cloud.gdriveBreadcrumb = [];
      cloud.gdriveCurrentFolder = null;
    } catch (e) {
      cloud.error = e instanceof Error ? e.message : String(e);
    }
  }

  async function navigateFolder(folderId: string | null) {
    cloud.loading = true;
    cloud.error = null;
    try {
      const files = await gdriveListFolder(folderId ?? undefined);
      cloud.gdriveFolders = files;
      cloud.gdriveCurrentFolder = folderId;

      if (folderId === null) {
        cloud.gdriveBreadcrumb = [];
      }
    } catch (e) {
      cloud.error = e instanceof Error ? e.message : String(e);
    } finally {
      cloud.loading = false;
    }
  }

  async function enterFolder(folder: GdriveFile) {
    cloud.gdriveBreadcrumb = [...cloud.gdriveBreadcrumb, { id: folder.id, name: folder.name }];
    await navigateFolder(folder.id);
  }

  async function navigateBreadcrumb(index: number) {
    if (index < 0) {
      cloud.gdriveBreadcrumb = [];
      await navigateFolder(null);
    } else {
      const target = cloud.gdriveBreadcrumb[index];
      cloud.gdriveBreadcrumb = cloud.gdriveBreadcrumb.slice(0, index + 1);
      await navigateFolder(target.id);
    }
  }

  async function handleScanDzi() {
    if (!cloud.gdriveCurrentFolder) return;
    scanning = true;
    cloud.error = null;
    try {
      const result = await gdriveScanDzi(cloud.gdriveCurrentFolder);
      slides.active = result.slideInfo;
      cloud.dialogOpen = false;
    } catch (e) {
      cloud.error = e instanceof Error ? e.message : String(e);
    } finally {
      scanning = false;
    }
  }

  // Check auth on mount
  async function checkAuth() {
    try {
      const status = await gdriveAuthStatus();
      if (status.authenticated) {
        cloud.gdriveAuth = status;
        await navigateFolder(null);
      }
    } catch { /* not authenticated */ }
  }

  $effect(() => {
    if (cloud.activeTab === 'gdrive' && !cloud.gdriveAuth) {
      checkAuth();
    }
  });
</script>

<div class="tab-content">
  {#if !cloud.gdriveAuth?.authenticated}
    <div class="auth-section">
      <p class="auth-message">Sign in with Google to browse your Drive folders.</p>
      <button class="btn-signin" onclick={handleSignIn} disabled={cloud.loading}>
        {cloud.loading ? 'Waiting for sign-in...' : 'Sign in with Google'}
      </button>
    </div>
  {:else}
    <div class="auth-bar">
      <span class="user-email">{cloud.gdriveAuth.userEmail}</span>
      <button class="btn-signout" onclick={handleSignOut}>Sign out</button>
    </div>

    <div class="breadcrumb">
      <button class="crumb" onclick={() => navigateBreadcrumb(-1)}>My Drive</button>
      {#each cloud.gdriveBreadcrumb as crumb, i}
        <span class="crumb-sep">/</span>
        <button class="crumb" onclick={() => navigateBreadcrumb(i)}>{crumb.name}</button>
      {/each}
    </div>

    <div class="folder-list">
      {#if cloud.loading}
        <div class="loading-msg">Loading...</div>
      {:else if cloud.gdriveFolders.length === 0}
        <div class="empty-msg">No files in this folder</div>
      {:else}
        {#each cloud.gdriveFolders as file}
          {#if file.isFolder}
            <button class="folder-item" onclick={() => enterFolder(file)}>
              <span class="folder-icon">&#128193;</span>
              <span class="file-name">{file.name}</span>
            </button>
          {:else}
            <div class="file-item">
              <span class="file-name">{file.name}</span>
            </div>
          {/if}
        {/each}
      {/if}
    </div>

    {#if cloud.gdriveCurrentFolder}
      <button class="btn-open" onclick={handleScanDzi} disabled={scanning}>
        {scanning ? 'Scanning...' : 'Open DZI from this folder'}
      </button>
    {/if}
  {/if}
</div>

<style>
  .tab-content {
    padding: 1rem;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .auth-section {
    text-align: center;
    padding: 2rem 1rem;
  }

  .auth-message {
    font-size: 0.8125rem;
    color: var(--text-secondary);
    margin-bottom: 1rem;
  }

  .btn-signin {
    padding: 0.5rem 1.25rem;
    background: var(--accent);
    color: var(--text-on-accent);
    border: none;
    border-radius: 4px;
    font-size: 0.8125rem;
    cursor: pointer;
    font-family: inherit;
    transition: background 0.15s;
  }

  .btn-signin:hover:not(:disabled) {
    background: var(--accent-hover);
  }

  .btn-signin:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .auth-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.375rem 0;
  }

  .user-email {
    font-size: 0.75rem;
    color: var(--text-secondary);
  }

  .btn-signout {
    padding: 0.2rem 0.5rem;
    background: transparent;
    color: var(--text-muted);
    border: 1px solid var(--border);
    border-radius: 3px;
    font-size: 0.6875rem;
    cursor: pointer;
    font-family: inherit;
  }

  .btn-signout:hover {
    color: var(--danger);
    border-color: rgba(231, 76, 94, 0.3);
  }

  .breadcrumb {
    display: flex;
    align-items: center;
    gap: 0.125rem;
    flex-wrap: wrap;
    padding: 0.25rem 0;
  }

  .crumb {
    background: none;
    border: none;
    color: var(--accent);
    font-size: 0.75rem;
    cursor: pointer;
    font-family: inherit;
    padding: 0.1rem 0.2rem;
    border-radius: 2px;
  }

  .crumb:hover {
    background: var(--accent-muted);
  }

  .crumb-sep {
    color: var(--text-muted);
    font-size: 0.6875rem;
  }

  .folder-list {
    border: 1px solid var(--border);
    border-radius: 4px;
    background: var(--bg-input);
    max-height: 240px;
    overflow-y: auto;
  }

  .folder-item,
  .file-item {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    padding: 0.375rem 0.5rem;
    font-size: 0.8125rem;
    border-bottom: 1px solid rgba(42, 53, 80, 0.3);
  }

  .folder-item {
    background: none;
    border: none;
    border-bottom: 1px solid rgba(42, 53, 80, 0.3);
    width: 100%;
    text-align: left;
    cursor: pointer;
    color: var(--text-primary);
    font-family: inherit;
  }

  .folder-item:hover {
    background: rgba(255, 255, 255, 0.04);
  }

  .file-item {
    color: var(--text-secondary);
  }

  .folder-icon {
    font-size: 0.875rem;
  }

  .file-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .loading-msg,
  .empty-msg {
    padding: 1.5rem;
    text-align: center;
    font-size: 0.75rem;
    color: var(--text-muted);
  }

  .btn-open {
    margin-top: 0.25rem;
    padding: 0.4rem 1rem;
    background: var(--accent);
    color: var(--text-on-accent);
    border: none;
    border-radius: 4px;
    font-size: 0.8125rem;
    cursor: pointer;
    font-family: inherit;
    transition: background 0.15s;
  }

  .btn-open:hover:not(:disabled) {
    background: var(--accent-hover);
  }

  .btn-open:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }
</style>
