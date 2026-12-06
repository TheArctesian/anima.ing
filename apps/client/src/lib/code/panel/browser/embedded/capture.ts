import { invoke } from '@tauri-apps/api/core';
import { MOST_IMAGE_BYTES } from '$lib/agent-threads/live/attachments';

import type { PreviewCapture } from '../../../composer/context/preview-evidence';

const PNG_SIGNATURE = [137, 80, 78, 71, 13, 10, 26, 10];

export async function capturePreview(tabId: string, address: string): Promise<PreviewCapture> {
  const result = await invoke<unknown>('web_view_local_capture', { tabId });
  if (typeof result !== 'object' || result === null) throw new Error('Missing preview capture');
  const { png, url, width, height } = result as Record<string, unknown>;
  if (typeof png !== 'string' || png.length === 0 || png.length > Math.ceil(MOST_IMAGE_BYTES / 3) * 4 ||
      typeof url !== 'string' || url.length > 2048 || !isSide(width) || !isSide(height)) throw new Error('Invalid preview capture');
  const source = new URL(url);
  if (source.origin !== new URL(address).origin || source.username || source.password || source.search || source.hash) {
    throw new Error('The preview address changed');
  }
  const bytes = Uint8Array.from(atob(png), (char) => char.charCodeAt(0));
  if (bytes.length > MOST_IMAGE_BYTES || !PNG_SIGNATURE.every((value, i) => bytes[i] === value)) {
    throw new Error('Invalid preview image');
  }
  return { file: new File([bytes], 'Local preview.png', { type: 'image/png' }), provenance: { kind: 'preview-capture', url: source.href, width, height } };
}

function isSide(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value > 0 && value <= 4096;
}
