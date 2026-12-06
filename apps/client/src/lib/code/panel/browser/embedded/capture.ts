import { captureLocalPreview } from '$lib/desktop/web-view/local-preview';
import { MOST_IMAGE_BYTES } from '$lib/agent-threads/live/attachments';
import type { PreviewCapture } from '../../../composer/context/preview-evidence';

export interface LocalCapture extends PreviewCapture {
  readonly pickTicket: string | undefined;
}

const TICKET = /^[a-f0-9]{8}(?:-[a-f0-9]{4}){3}-[a-f0-9]{12}$/iu;
const PNG_SIGNATURE = [137, 80, 78, 71, 13, 10, 26, 10];

export async function capturePreview(tabId: string, address: string): Promise<LocalCapture> {
  const capture = response(await captureLocalPreview(tabId));
  const url = scopedAddress(capture.url, address);
  const bytes = Uint8Array.from(atob(capture.png), (char) => char.charCodeAt(0));
  if (bytes.length > MOST_IMAGE_BYTES || !PNG_SIGNATURE.every((value, i) => bytes[i] === value)) {
    throw new Error('Invalid preview image');
  }
  return {
    pickTicket: capture.pickTicket,
    file: new File([bytes], 'Local preview.png', { type: 'image/png' }),
    provenance: { kind: 'preview-capture', url, width: capture.width, height: capture.height },
  };
}

function scopedAddress(url: string, address: string): string {
  const source = new URL(url);
  if (source.origin !== new URL(address).origin || source.username || source.password || source.search || source.hash) {
    throw new Error('The preview address changed');
  }
  return source.href;
}

function response(value: unknown): { png: string; url: string; width: number; height: number; pickTicket: string | undefined } {
  if (typeof value !== 'object' || value === null) throw new Error('Missing preview capture');
  const { png, url, width, height, pick_ticket } = value as Record<string, unknown>;
  if (typeof png !== 'string' || png.length === 0 || png.length > Math.ceil(MOST_IMAGE_BYTES / 3) * 4 ||
      typeof url !== 'string' || url.length > 2048 || !isSide(width) || !isSide(height)) throw new Error('Invalid preview capture');
  return { png, url, width, height, pickTicket: typeof pick_ticket === 'string' && TICKET.test(pick_ticket) ? pick_ticket : undefined };
}

function isSide(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value > 0 && value <= 4096;
}
