import type { Annotation, DrawTool, Point } from '$lib/types';
import { LABEL_PRESETS } from '$lib/types';

class AnnotationsState {
  items: Annotation[] = $state([]);
  selected: string | null = $state(null);
  editingLabelId: string | null = $state(null);
  editingTextId: string | null = $state(null);

  activeTool: DrawTool | null = $state(null);
  activeLabel: string = $state(LABEL_PRESETS[0].name);
  activeColor: string = $state(LABEL_PRESETS[0].color);
  drawingPoints: Point[] = $state([]);

  add(annotation: Annotation) {
    this.items.push(annotation);
  }

  remove(id: string) {
    this.items = this.items.filter(a => a.id !== id);
    if (this.selected === id) this.selected = null;
  }

  select(id: string | null) {
    this.selected = id;
  }

  toggleVisibility(id: string) {
    const anno = this.items.find(a => a.id === id);
    if (anno) anno.visible = !anno.visible;
  }

  setLabel(name: string, color: string) {
    this.activeLabel = name;
    this.activeColor = color;
  }

  updateLabel(id: string, label: string, color: string) {
    const anno = this.items.find(a => a.id === id);
    if (anno) {
      anno.label = label;
      anno.color = color;
    }
  }

  updateText(id: string, text: string) {
    const anno = this.items.find(a => a.id === id);
    if (anno) {
      anno.text = text;
    }
  }

  clear() {
    this.items = [];
    this.selected = null;
    this.editingLabelId = null;
    this.editingTextId = null;
    this.drawingPoints = [];
  }

  toJSON(): string {
    return JSON.stringify(this.items);
  }

  fromJSON(json: string) {
    try {
      this.items = JSON.parse(json);
    } catch {
      console.error('Failed to parse annotations JSON');
    }
  }
}

export const annotations = new AnnotationsState();
