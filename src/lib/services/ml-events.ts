import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { MlProgressEvent } from '$lib/types';
import { mlState } from '$lib/stores/ml.svelte';

let unlisten: UnlistenFn | null = null;

export async function startMlEventListener(): Promise<void> {
  if (unlisten) return;
  unlisten = await listen<MlProgressEvent>('ml:progress', (event) => {
    mlState.progress = event.payload;
  });
}

export function stopMlEventListener(): void {
  if (unlisten) {
    unlisten();
    unlisten = null;
  }
}
