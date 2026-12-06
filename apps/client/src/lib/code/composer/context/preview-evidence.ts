import type { ImageRegion } from '../../timeline/visual/crop/region';
import type { Attachment } from '../attachments/attach';

export interface PreviewProvenance {
  readonly kind: 'preview-capture';
  readonly url: string;
  readonly width: number;
  readonly height: number;
  readonly note: string;
  readonly region?: ImageRegion;
}

export interface PreviewCapture {
  readonly file: File;
  readonly provenance: Omit<PreviewProvenance, 'note'>;
}

export interface PreviewRecipient {
  readonly kind: 'main' | 'side';
  readonly thread: string;
}

export type SendPreview = (capture: PreviewCapture, note: string, recipient: PreviewRecipient) => boolean;

export function promptWithPreview(prompt: string, attachments: readonly Attachment[]): string {
  const captured = attachments.flatMap(({ capture }) => capture === undefined ? [] : [
    JSON.stringify({ source: capture.url, viewport: [capture.width, capture.height], note: capture.note, region: capture.region }),
  ]);
  return captured.length === 0 ? prompt : [prompt, 'Local preview captures (in attachment order):', ...captured].join('\n');
}
