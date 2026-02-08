<script lang="ts">
  import { mlState } from '$lib/stores/ml.svelte';
  import { slides } from '$lib/stores/slides.svelte';
  import { annotations } from '$lib/stores/annotations.svelte';
  import { labels } from '$lib/stores/labels.svelte';
  import {
    checkPythonEnv,
    setupPythonEnv,
    loadModelMetadata,
    runInference,
    cancelInference,
    pickModelFile,
    pickBatchFolder,
  } from '$lib/services/bridge';
  import { startMlEventListener, stopMlEventListener } from '$lib/services/ml-events';
  import type { ModelMetadata, InferenceResult, BatchSlideResult } from '$lib/types';
  import { onMount, onDestroy } from 'svelte';

  onMount(async () => {
    await startMlEventListener();
    try {
      mlState.envStatus = await checkPythonEnv();
    } catch (e) {
      console.error('Failed to check Python env:', e);
    }
  });

  onDestroy(() => {
    stopMlEventListener();
  });

  async function handleSetupEnv() {
    mlState.envInstalling = true;
    mlState.error = null;
    try {
      mlState.envStatus = await setupPythonEnv();
    } catch (e) {
      mlState.error = e instanceof Error ? e.message : String(e);
    } finally {
      mlState.envInstalling = false;
    }
  }

  async function handleLoadModel() {
    const path = await pickModelFile();
    if (!path) return;
    mlState.modelPath = path;
    mlState.error = null;
    try {
      const raw = await loadModelMetadata(path);
      mlState.modelMetadata = raw as unknown as ModelMetadata;
    } catch (e) {
      mlState.error = e instanceof Error ? e.message : String(e);
      mlState.modelMetadata = null;
    }
  }

  async function handleRunSingle() {
    if (!slides.active || !mlState.modelPath) return;
    mlState.running = true;
    mlState.error = null;
    mlState.clearResults();
    try {
      const raw = await runInference({
        modelPath: mlState.modelPath,
        mode: 'single',
        slidePath: slides.active.path,
        patchSize: mlState.overridePatchSize ?? undefined,
        modelType: mlState.overrideModelType ?? undefined,
        labels: mlState.effectiveLabels,
        confidenceThreshold: mlState.confidenceThreshold,
      });
      const result = raw as unknown as InferenceResult;
      mlState.lastResult = result;

      if (result.status === 'error') {
        mlState.error = (raw as any).error ?? 'Inference failed';
        return;
      }

      // Convert regions to annotations
      for (const region of result.regions) {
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
      mlState.error = e instanceof Error ? e.message : String(e);
    } finally {
      mlState.running = false;
      mlState.progress = null;
    }
  }

  async function handleRunBatch() {
    if (!mlState.modelPath || !mlState.batchFolder) return;
    mlState.running = true;
    mlState.error = null;
    mlState.clearResults();
    try {
      const raw = await runInference({
        modelPath: mlState.modelPath,
        mode: 'batch',
        batchFolder: mlState.batchFolder,
        patchSize: mlState.overridePatchSize ?? undefined,
        modelType: mlState.overrideModelType ?? undefined,
        labels: mlState.effectiveLabels,
        confidenceThreshold: mlState.confidenceThreshold,
      });

      if ((raw as any).status === 'error') {
        mlState.error = (raw as any).error ?? 'Batch inference failed';
        return;
      }

      mlState.batchResults = (raw as any).results as BatchSlideResult[];
    } catch (e) {
      mlState.error = e instanceof Error ? e.message : String(e);
    } finally {
      mlState.running = false;
      mlState.progress = null;
    }
  }

  async function handlePickBatchFolder() {
    const folder = await pickBatchFolder();
    if (folder) mlState.batchFolder = folder;
  }

  async function handleCancel() {
    mlState.cancelling = true;
    try {
      await cancelInference();
    } catch {
      // Process may have already exited
    } finally {
      mlState.cancelling = false;
      mlState.running = false;
    }
  }

  let modelFileName = $derived(
    mlState.modelPath ? mlState.modelPath.split('/').pop() ?? mlState.modelPath : null
  );
  let batchFolderName = $derived(
    mlState.batchFolder ? mlState.batchFolder.split('/').pop() ?? mlState.batchFolder : null
  );
</script>

<div class="controls">
  <!-- Python Environment -->
  <div class="section">
    <span class="section-label">Python Environment</span>
    <div class="env-row">
      <span
        class="status-dot"
        class:ready={mlState.envReady}
        class:missing={!mlState.envReady}
      ></span>
      {#if mlState.envReady}
        <span class="env-text">Ready</span>
      {:else if mlState.envInstalling}
        <span class="env-text">Installing...</span>
      {:else}
        <span class="env-text">Not configured</span>
        <button class="btn-action" onclick={handleSetupEnv}>Setup Python</button>
      {/if}
    </div>
  </div>

  <div class="divider"></div>

  <!-- Model -->
  <div class="section">
    <span class="section-label">Model</span>
    <button
      class="btn-action"
      onclick={handleLoadModel}
      disabled={!mlState.envReady}
    >
      {modelFileName ?? 'Load Model'}
    </button>

    {#if mlState.modelMetadata}
      <div class="meta-grid">
        {#if mlState.modelMetadata.modelType}
          <span class="meta-key">Type</span>
          <span class="meta-val">{mlState.modelMetadata.modelType}</span>
        {/if}
        {#if mlState.modelMetadata.labels}
          <span class="meta-key">Labels</span>
          <span class="meta-val">{mlState.modelMetadata.labels.join(', ')}</span>
        {/if}
        {#if mlState.modelMetadata.patchSize}
          <span class="meta-key">Patch</span>
          <span class="meta-val">{mlState.modelMetadata.patchSize}px</span>
        {/if}
        {#if mlState.modelMetadata.inputSize}
          <span class="meta-key">Input</span>
          <span class="meta-val">{mlState.modelMetadata.inputSize.join(' x ')}</span>
        {/if}
      </div>
    {/if}

    {#if mlState.modelPath && !mlState.modelMetadata?.modelType}
      <div class="override-group">
        <label class="override-label">
          Model type
          <select
            class="override-select"
            value={mlState.overrideModelType ?? 'classification'}
            onchange={(e) => mlState.overrideModelType = (e.target as HTMLSelectElement).value}
          >
            <option value="classification">Classification</option>
            <option value="segmentation">Segmentation</option>
          </select>
        </label>
      </div>
    {/if}

    {#if mlState.modelPath && !mlState.modelMetadata?.patchSize}
      <div class="override-group">
        <label class="override-label">
          Patch size
          <input
            type="number"
            class="override-input"
            value={mlState.overridePatchSize ?? 256}
            onchange={(e) => mlState.overridePatchSize = parseInt((e.target as HTMLInputElement).value) || 256}
            min="64"
            max="1024"
            step="64"
          />
        </label>
      </div>
    {/if}
  </div>

  <div class="divider"></div>

  <!-- Configuration -->
  <div class="section">
    <span class="section-label">Configuration</span>
    <label class="slider-label">
      <span>Confidence threshold</span>
      <span class="slider-value">{mlState.confidenceThreshold.toFixed(2)}</span>
      <input
        type="range"
        class="slider"
        min="0"
        max="1"
        step="0.05"
        bind:value={mlState.confidenceThreshold}
      />
    </label>
  </div>

  <div class="divider"></div>

  <!-- Single Slide -->
  <div class="section">
    <span class="section-label">Single Slide</span>
    <button
      class="btn-action btn-run"
      onclick={handleRunSingle}
      disabled={!mlState.modelReady || !slides.active || mlState.running}
    >
      Run on Current Slide
    </button>

    {#if mlState.lastResult}
      <div class="result-summary">
        <span class="result-badge" class:positive={mlState.lastResult.isPositive}>
          {mlState.lastResult.isPositive ? 'Positive' : 'Negative'}
        </span>
        <span class="result-detail">
          {mlState.lastResult.regions.length} regions &middot;
          {mlState.lastResult.summary.totalPatches} patches
        </span>
      </div>
    {/if}
  </div>

  <div class="divider"></div>

  <!-- Batch Mode -->
  <div class="section">
    <span class="section-label">Batch Mode</span>
    <button
      class="btn-action"
      onclick={handlePickBatchFolder}
      disabled={!mlState.modelReady || mlState.running}
    >
      {batchFolderName ?? 'Select Folder'}
    </button>
    {#if mlState.batchFolder}
      <button
        class="btn-action btn-run"
        onclick={handleRunBatch}
        disabled={!mlState.modelReady || mlState.running}
      >
        Run Batch
      </button>
    {/if}
  </div>

  <!-- Cancel -->
  {#if mlState.running}
    <div class="divider"></div>
    <div class="section">
      <button
        class="btn-action btn-cancel"
        onclick={handleCancel}
        disabled={mlState.cancelling}
      >
        {mlState.cancelling ? 'Cancelling...' : 'Cancel'}
      </button>
    </div>
  {/if}

  <!-- Error -->
  {#if mlState.error}
    <div class="divider"></div>
    <div class="section">
      <p class="error-msg">{mlState.error}</p>
    </div>
  {/if}
</div>

<style>
  .controls {
    padding: 0;
  }

  .section {
    padding: 0.75rem;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .section-label {
    font-size: 0.6875rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-muted);
  }

  .divider {
    height: 1px;
    background: rgba(42, 53, 80, 0.6);
    margin: 0 0.75rem;
  }

  .env-row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .status-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .status-dot.ready {
    background: #4caf80;
    box-shadow: 0 0 4px rgba(76, 175, 128, 0.4);
  }

  .status-dot.missing {
    background: var(--text-muted);
  }

  .env-text {
    font-size: 0.75rem;
    color: var(--text-secondary);
  }

  .btn-action {
    padding: 0.375rem 0.625rem;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 6px;
    background: rgba(255, 255, 255, 0.06);
    color: var(--text-secondary);
    font-size: 0.75rem;
    cursor: pointer;
    font-family: inherit;
    transition: background 0.15s;
    text-align: left;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .btn-action:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.1);
    color: var(--text-primary);
  }

  .btn-action:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .btn-run {
    background: rgba(99, 135, 255, 0.15);
    border-color: rgba(99, 135, 255, 0.3);
    color: var(--accent);
  }

  .btn-run:hover:not(:disabled) {
    background: rgba(99, 135, 255, 0.25);
  }

  .btn-cancel {
    background: rgba(231, 76, 94, 0.15);
    border-color: rgba(231, 76, 94, 0.3);
    color: #e74c5e;
  }

  .btn-cancel:hover:not(:disabled) {
    background: rgba(231, 76, 94, 0.25);
  }

  .meta-grid {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0.25rem 0.5rem;
    font-size: 0.6875rem;
  }

  .meta-key {
    color: var(--text-muted);
    font-weight: 500;
  }

  .meta-val {
    color: var(--text-secondary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .override-group {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }

  .override-label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    font-size: 0.6875rem;
    color: var(--text-muted);
    gap: 0.5rem;
  }

  .override-select,
  .override-input {
    padding: 0.25rem 0.375rem;
    border: 1px solid rgba(255, 255, 255, 0.12);
    border-radius: 4px;
    background: rgba(255, 255, 255, 0.06);
    color: var(--text-primary);
    font-size: 0.6875rem;
    font-family: inherit;
    width: 8rem;
  }

  .slider-label {
    display: flex;
    justify-content: space-between;
    font-size: 0.6875rem;
    color: var(--text-muted);
  }

  .slider-value {
    color: var(--text-secondary);
    font-variant-numeric: tabular-nums;
  }

  .slider {
    width: 100%;
    accent-color: var(--accent);
  }

  .result-summary {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .result-badge {
    font-size: 0.625rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.03em;
    padding: 0.125rem 0.375rem;
    border-radius: 8px;
    background: rgba(76, 175, 128, 0.15);
    color: #4caf80;
  }

  .result-badge.positive {
    background: rgba(231, 76, 94, 0.15);
    color: #e74c5e;
  }

  .result-detail {
    font-size: 0.6875rem;
    color: var(--text-muted);
  }

  .error-msg {
    font-size: 0.6875rem;
    color: #e74c5e;
    word-break: break-word;
  }
</style>
