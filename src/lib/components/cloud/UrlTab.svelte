<script lang="ts">
  import { cloud } from '$lib/stores/cloud.svelte';
  import { slides } from '$lib/stores/slides.svelte';
  import { getRemoteDziInfo } from '$lib/services/bridge';
  import type { SlideInfo } from '$lib/types';

  let url = $state('');

  function detectType(u: string): 'dzi' | 'image' {
    const lower = u.toLowerCase();
    if (lower.endsWith('.dzi') || lower.endsWith('.xml')) return 'dzi';
    return 'image';
  }

  async function handleOpen() {
    const trimmed = url.trim();
    if (!trimmed) return;

    cloud.loading = true;
    cloud.error = null;

    try {
      const fileType = detectType(trimmed);

      if (fileType === 'dzi') {
        const info = await getRemoteDziInfo(trimmed);
        slides.active = info;
      } else {
        const slide: SlideInfo = {
          id: Date.now().toString(16),
          name: trimmed.split('/').pop() || 'Remote Image',
          path: '',
          fileType: 'image',
          width: 0,
          height: 0,
          tileSize: 256,
          tileOverlap: 0,
          format: '',
          levels: 1,
          source: 'url',
          remoteUrl: trimmed,
        };
        slides.active = slide;
      }
      cloud.dialogOpen = false;
    } catch (e) {
      cloud.error = e instanceof Error ? e.message : String(e);
    } finally {
      cloud.loading = false;
    }
  }
</script>

<div class="tab-content">
  <label class="field-label" for="url-input">URL to DZI file or image</label>
  <input
    id="url-input"
    type="text"
    class="text-input"
    placeholder="https://example.com/slide.dzi"
    bind:value={url}
    onkeydown={(e) => e.key === 'Enter' && handleOpen()}
  />
  <p class="hint">Paste a URL to a <code>.dzi</code> file or a direct image URL (JPEG, PNG).</p>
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
