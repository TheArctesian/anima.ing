import { invoke } from '@tauri-apps/api/core';

export function captureLocalPreview(tabId: string): Promise<unknown> {
  return invoke('web_view_local_capture', { tabId });
}
