class ViewerState {
  zoom = $state(1);
  minZoom = $state(0);
  maxZoom = $state(0);
  centerX = $state(0);
  centerY = $state(0);
  imageX = $state(0);
  imageY = $state(0);
  ready = $state(false);
}

export const viewerState = new ViewerState();
