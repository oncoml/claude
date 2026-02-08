import { invoke } from '@tauri-apps/api/core';
import { open, save } from '@tauri-apps/plugin-dialog';
import type { SlideInfo, VolumeInfo, PythonEnvStatus, InferenceRequest, GdriveAuthState, GdriveFile, GdriveDziInfo } from '$lib/types';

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

// ML functions

export async function checkPythonEnv(): Promise<PythonEnvStatus> {
  return invoke<PythonEnvStatus>('check_python_env');
}

export async function setupPythonEnv(): Promise<PythonEnvStatus> {
  return invoke<PythonEnvStatus>('setup_python_env');
}

export async function loadModelMetadata(modelPath: string): Promise<Record<string, unknown>> {
  return invoke<Record<string, unknown>>('load_model_metadata', { modelPath });
}

export async function runInference(request: InferenceRequest): Promise<Record<string, unknown>> {
  return invoke<Record<string, unknown>>('run_inference', { request });
}

export async function cancelInference(): Promise<void> {
  return invoke('cancel_inference');
}

export async function pickModelFile(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    directory: false,
    filters: [{
      name: 'ONNX Models',
      extensions: ['onnx'],
    }],
  });
  return selected as string | null;
}

export async function pickBatchFolder(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    directory: true,
  });
  return selected as string | null;
}

export async function pickExportPath(): Promise<string | null> {
  const selected = await save({
    filters: [{
      name: 'JSON',
      extensions: ['json'],
    }],
  });
  return selected as string | null;
}

export async function exportJson(path: string, data: string): Promise<void> {
  return invoke('export_json', { path, data });
}

export async function openUrl(url: string): Promise<void> {
  return invoke('open_url', { url });
}

// Cloud / remote functions

export async function getRemoteDziInfo(url: string): Promise<SlideInfo> {
  return invoke<SlideInfo>('get_remote_dzi_info', { url });
}

export async function gdriveAuthStart(): Promise<{ authUrl: string }> {
  return invoke<{ authUrl: string }>('gdrive_auth_start');
}

export async function gdriveAuthStatus(): Promise<GdriveAuthState> {
  return invoke<GdriveAuthState>('gdrive_auth_status');
}

export async function gdriveAuthLogout(): Promise<void> {
  return invoke('gdrive_auth_logout');
}

export async function gdriveListFolder(folderId?: string): Promise<GdriveFile[]> {
  return invoke<GdriveFile[]>('gdrive_list_folder', { folderId: folderId ?? null });
}

export async function gdriveScanDzi(folderId: string): Promise<GdriveDziInfo> {
  return invoke<GdriveDziInfo>('gdrive_scan_dzi', { folderId });
}

export async function gdriveClearCache(): Promise<void> {
  return invoke('gdrive_clear_cache');
}
