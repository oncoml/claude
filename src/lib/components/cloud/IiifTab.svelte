<script lang="ts">
  import { cloud } from '$lib/stores/cloud.svelte';
  import { slides } from '$lib/stores/slides.svelte';
  import type { SlideInfo } from '$lib/types';

  let url = $state('');

  async function handleOpen() {
    const trimmed = url.trim();
    if (!trimmed) return;

    cloud.loading = true;
    cloud.error = null;

    try {
      // IIIF info.json — OSD auto-detects and loads natively
      const slide: SlideInfo = {
        id: Date.now().toString(16),
        name: extractName(trimmed),
        path: '',
        fileType: 'dzi',
        width: 0,
        height: 0,
        tileSize: 256,
        tileOverlap: 0,
        format: 'jpg',
        levels: 1,
        source: 'iiif',
        remoteUrl: trimmed,
      };
      slides.active = slide;
      cloud.dialogOpen = false;
    } catch (e) {
      cloud.error = e instanceof Error ? e.message : String(e);
    } finally {
      cloud.loading = false;
    }
  }

  function extractName(u: string): string {
    // Try to extract a meaningful name from the IIIF URL
    const parts = u.replace(/\/info\.json$/i, '').split('/');
    return decodeURIComponent(parts[parts.length - 1] || 'IIIF Image');
  }
</script>

<div class="tab-content">
  <label class="field-label" for="iiif-input">IIIF Image API endpoint</label>
  <input
    id="iiif-input"
    type="text"
    class="text-input"
    placeholder="https://server/iiif/image-id/info.json"
    bind:value={url}
    onkeydown={(e) => e.key === 'Enter' && handleOpen()}
  />
  <p class="hint">Paste a IIIF Image API <code>info.json</code> URL. OpenSeadragon loads it natively.</p>
  <button class="btn-open" onclick={handleOpen} disabled={!url.trim() || cloud.loading}>
    {cloud.loading ? 'Opening...' : 'Open'}
  </button>
</div>

<style>
  .tab-content {
    padding: 1rem;
  }

  .field-label {
    display: block;
    font-size: 0.75rem;
    color: var(--text-secondary);
    margin-bottom: 0.375rem;
  }

  .text-input {
    width: 100%;
    padding: 0.5rem 0.625rem;
    background: var(--bg-input);
    color: var(--text-primary);
    border: 1px solid var(--border);
    border-radius: 4px;
    font-size: 0.8125rem;
    font-family: inherit;
    outline: none;
    transition: border-color 0.15s;
  }

  .text-input:focus {
    border-color: var(--border-focus);
  }

  .hint {
    font-size: 0.6875rem;
    color: var(--text-muted);
    margin-top: 0.375rem;
    line-height: 1.4;
  }

  .hint code {
    background: rgba(255, 255, 255, 0.06);
    padding: 0.05rem 0.25rem;
    border-radius: 2px;
    font-size: 0.6875rem;
  }

  .btn-open {
    margin-top: 0.75rem;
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
