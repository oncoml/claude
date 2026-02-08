import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import type { SlideInfo, VolumeInfo } from '$lib/types';

const SLIDE_PROTOCOL = 'slide://localhost';

export function slideUrl(filePath: string): string {
  return SLIDE_PROTOCOL + encodeURI(filePath);
}

export async function pickSlideFile(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    directory: false,
    filters: [{
      name: 'Slide Images',
      extensions: ['dzi', 'jpg', 'jpeg', 'png', 'tif', 'tiff'],
    }],
  });
  return selected as string | null;
}

export async function getSlideInfo(path: string): Promise<SlideInfo> {
  return invoke<SlideInfo>('get_slide_info', { path });
}

export async function saveAnnotations(slidePath: string, data: string): Promise<void> {
  return invoke('save_annotations', { slidePath, data });
}

export async function loadAnnotations(slidePath: string): Promise<string | null> {
  return invoke<string | null>('load_annotations', { slidePath });
}

export async function pickVolumeFolder(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    directory: true,
  });
  return selected as string | null;
}

export async function scanVolumeFolder(folderPath: string): Promise<VolumeInfo> {
  return invoke<VolumeInfo>('scan_volume_folder', { folderPath });
}

export async function readVolumeSlices(
  folderPath: string,
  fileNames: string[],
): Promise<number[]> {
  return invoke<number[]>('read_volume_slices', { folderPath, fileNames });
}
