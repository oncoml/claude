import type { SlideInfo } from '$lib/types';

class SlidesState {
  active: SlideInfo | null = $state(null);
}

export const slides = new SlidesState();
