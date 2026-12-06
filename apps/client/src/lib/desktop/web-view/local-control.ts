import { invoke } from '@tauri-apps/api/core';

export type PreviewControl = { operation: 'navigate'; url: string } | { operation: 'zoom'; scale: number } | { operation: 'stop' };

export function drivePreview(tabId: string, control: PreviewControl): Promise<void> {
  return invoke('web_view_local_control', { tabId, control });
}
