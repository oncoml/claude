import OpenSeadragon from 'openseadragon';
import type { Point, DrawTool } from '$lib/types';
import { annotations } from '$lib/stores/annotations.svelte';
import { simplifyPath } from '$lib/utils/geometry';

export class DrawingManager {
  private viewer: OpenSeadragon.Viewer;
  private svg: SVGSVGElement;
  private enabled = false;
  private isDrawing = false;
  private startPoint: Point | null = null;

  constructor(viewer: OpenSeadragon.Viewer, svg: SVGSVGElement) {
    this.viewer = viewer;
    this.svg = svg;
  }

  setEnabled(enabled: boolean) {
    this.enabled = enabled;
    if (!enabled) {
      this.cancelDrawing();
    }
  }

  handleMouseDown(e: MouseEvent) {
    if (!this.enabled || e.button !== 0) return;

    const tool = annotations.activeTool;
    if (!tool) return;

    const point = this.screenToImage(e.clientX, e.clientY);

    if (tool === 'polygon') {
      annotations.drawingPoints = [...annotations.drawingPoints, point];
    } else if (tool === 'rect') {
      this.startPoint = point;
      this.isDrawing = true;
      annotations.drawingPoints = [point, point, point, point];
    } else if (tool === 'freehand') {
      this.isDrawing = true;
      annotations.drawingPoints = [point];
    }
  }

  handleMouseMove(e: MouseEvent) {
    if (!this.enabled) return;

    const tool = annotations.activeTool;
    if (!tool) return;

    const point = this.screenToImage(e.clientX, e.clientY);

    if (tool === 'rect' && this.isDrawing && this.startPoint) {
      const s = this.startPoint;
      annotations.drawingPoints = [
        s,
        { x: point.x, y: s.y },
        point,
        { x: s.x, y: point.y },
      ];
    } else if (tool === 'freehand' && this.isDrawing) {
      annotations.drawingPoints = [...annotations.drawingPoints, point];
    }
  }

  handleMouseUp(e: MouseEvent) {
    if (!this.enabled || e.button !== 0) return;

    const tool = annotations.activeTool;

    if (tool === 'rect' && this.isDrawing) {
      this.finishDrawing('rect');
    } else if (tool === 'freehand' && this.isDrawing) {
      this.finishDrawing('freehand');
    }
  }

  handleDblClick(e: MouseEvent) {
    if (!this.enabled) return;
    e.preventDefault();

    const tool = annotations.activeTool;
    if (tool === 'polygon' && annotations.drawingPoints.length >= 3) {
      // Remove duplicate point from the second click of dblclick
      if (annotations.drawingPoints.length > 3) {
        annotations.drawingPoints = annotations.drawingPoints.slice(0, -1);
      }
      this.finishDrawing('polygon');
    }
  }

  private finishDrawing(type: DrawTool) {
    let points = [...annotations.drawingPoints];

    if (type === 'freehand') {
      points = simplifyPath(points, 3);
    }

    if (points.length >= 3) {
      annotations.add({
        id: crypto.randomUUID?.() || `${Date.now()}-${Math.random().toString(36).slice(2)}`,
        type,
        points,
        label: annotations.activeLabel,
        color: annotations.activeColor,
        visible: true,
        text: '',
      });
    }

    this.isDrawing = false;
    this.startPoint = null;
    annotations.drawingPoints = [];
  }

  cancelDrawing() {
    this.isDrawing = false;
    this.startPoint = null;
    annotations.drawingPoints = [];
  }

  private screenToImage(clientX: number, clientY: number): Point {
    const rect = this.svg.getBoundingClientRect();
    const screenX = clientX - rect.left;
    const screenY = clientY - rect.top;

    const viewportPoint = this.viewer.viewport.pointFromPixel(
      new OpenSeadragon.Point(screenX, screenY)
    );
    const imagePoint = this.viewer.viewport.viewportToImageCoordinates(viewportPoint);

    return { x: imagePoint.x, y: imagePoint.y };
  }

  destroy() {
    this.cancelDrawing();
  }
}
