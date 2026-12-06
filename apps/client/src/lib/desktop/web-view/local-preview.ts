import { invoke } from '@tauri-apps/api/core';

export function captureLocalPreview(tabId: string): Promise<unknown> {
  return invoke('web_view_local_capture', { tabId });
}

export function inspectLocalElement(tabId: string, snapshotUrl: string, ticket: string, point: { x: number; y: number }): Promise<unknown> {
  return invoke('web_view_local_element', { tabId, input: { snapshotUrl, ticket, point } });
}
