import type { AppMode } from '$lib/types';

class ModeState {
  current: AppMode = $state('view');
}

export const mode = new ModeState();
