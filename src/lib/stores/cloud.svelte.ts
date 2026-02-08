import type { GdriveAuthState, GdriveFile } from '$lib/types';

class CloudState {
  dialogOpen = $state(false);
  activeTab: 'url' | 'iiif' | 'gdrive' = $state('url');
  gdriveAuth: GdriveAuthState | null = $state(null);
  gdriveFolders: GdriveFile[] = $state([]);
  gdriveCurrentFolder: string | null = $state(null);
  gdriveBreadcrumb: { id: string; name: string }[] = $state([]);
  loading = $state(false);
  error: string | null = $state(null);

  clearError() {
    this.error = null;
  }

  reset() {
    this.dialogOpen = false;
    this.activeTab = 'url';
    this.loading = false;
    this.error = null;
  }
}

export const cloud = new CloudState();
