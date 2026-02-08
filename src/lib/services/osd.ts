import OpenSeadragon from 'openseadragon';
import type { SlideInfo } from '$lib/types';
import { slideUrl } from './bridge';

export function createViewer(element: HTMLElement): OpenSeadragon.Viewer {
  return OpenSeadragon({
    element,
    prefixUrl: '',
    showNavigationControl: false,
    showNavigator: true,
    navigatorPosition: 'BOTTOM_LEFT',
    navigatorSizeRatio: 0.15,
    navigatorAutoFade: true,
    navigatorBackground: '#16213e',
    navigatorBorderColor: '#2a3550',
    animationTime: 0.3,
    blendTime: 0.1,
    constrainDuringPan: true,
    maxZoomPixelRatio: 4,
    minZoomImageRatio: 0.8,
    visibilityRatio: 0.5,
    zoomPerScroll: 1.2,
    zoomPerClick: 2,
    gestureSettingsMouse: {
      clickToZoom: false,
      dblClickToZoom: true,
    },
    crossOriginPolicy: 'Anonymous',
    loadTilesWithAjax: false,
    immediateRender: true,
  });
}

export function openSlide(viewer: OpenSeadragon.Viewer, slide: SlideInfo) {
  viewer.close();

  const source = slide.source ?? 'local';

  switch (source) {
    case 'local':
      if (slide.fileType === 'image') {
        viewer.open({
          type: 'image',
          url: slideUrl(slide.path),
        });
      } else {
        const baseDir = slide.path.replace(/\.dzi$/i, '_files');
        viewer.open({
          width: slide.width,
          height: slide.height,
          tileSize: slide.tileSize,
          tileOverlap: slide.tileOverlap,
          maxLevel: slide.levels - 1,
          minLevel: 0,
          getTileUrl: (level: number, x: number, y: number) => {
            return slideUrl(`${baseDir}/${level}/${x}_${y}.${slide.format}`);
          },
        });
      }
      break;

    case 'url':
      if (slide.fileType === 'image') {
        viewer.open({ type: 'image', url: slide.remoteUrl! });
      } else {
        viewer.open(slide.remoteUrl!);
      }
      break;

    case 'iiif':
      viewer.open(slide.remoteUrl!);
      break;

    case 'gdrive': {
      const base = `gdrive/${slide.gdriveCacheKey}`;
      viewer.open({
        width: slide.width,
        height: slide.height,
        tileSize: slide.tileSize,
        tileOverlap: slide.tileOverlap,
        maxLevel: slide.levels - 1,
        minLevel: 0,
        getTileUrl: (level: number, x: number, y: number) => {
          return slideUrl(`/${base}/${level}/${x}_${y}.${slide.format}`);
        },
      });
      break;
    }
  }
}
