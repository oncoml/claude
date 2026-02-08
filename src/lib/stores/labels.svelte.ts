import type { LabelPreset } from '$lib/types';
import { LABEL_PRESETS } from '$lib/types';

const DEFAULT_COLORS = [
  '#e74c5e', '#4caf80', '#e6a23c', '#9c6ade', '#4a9eff',
  '#f06292', '#26c6da', '#ff8a65', '#ab47bc', '#66bb6a',
];

class LabelsState {
  items: LabelPreset[] = $state([...LABEL_PRESETS]);

  add(name: string, color: string) {
    const trimmed = name.trim();
    if (!trimmed) return;
    // Avoid duplicates
    if (this.items.some(l => l.name === trimmed)) return;
    this.items.push({ name: trimmed, color });
  }

  remove(name: string) {
    this.items = this.items.filter(l => l.name !== name);
  }

  nextColor(): string {
    // Pick a color not currently in use
    const used = new Set(this.items.map(l => l.color));
    for (const c of DEFAULT_COLORS) {
      if (!used.has(c)) return c;
    }
    // Fallback: random hue
    const hue = Math.floor(Math.random() * 360);
    return `hsl(${hue}, 65%, 55%)`;
  }
}

export const labels = new LabelsState();
