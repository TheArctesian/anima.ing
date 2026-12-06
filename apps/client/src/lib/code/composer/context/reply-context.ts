import { MOST_IMAGE_BYTES } from '$lib/agent-threads/live/attachments';
import type { ReplyChartSelection, ReplyImageSelection } from '../../timeline/visual/selection';
import type { DraftContext } from './context';
import type { CardState } from '../card-state.svelte';
import type { ComposerEngine } from '../engine';
import type { PreviewCapture } from './preview-evidence';

export type DraftImage =
  | ReplyImageSelection
  | { readonly kind: 'device-screenshot'; readonly file: File }
  | { readonly capture: PreviewCapture; readonly note: string };

export type ReplyImageProvenance = Pick<ReplyImageSelection, 'source' | 'label' | 'region'>;

const PREFIX = 'data:image/png;base64,';
const SIGNATURE = [137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82];
const END = [0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130];
const MAX_SIDE = 8_000;

export function replyChartContext(reply: ReplyChartSelection): DraftContext {
  return {
    kind: 'reply',
    sourceThread: reply.source.thread,
    replyId: reply.source.reply,
    text: JSON.stringify(reply.selection, null, 2),
  };
}

function dimensionsOf(bytes: Uint8Array<ArrayBuffer>): { width: number; height: number } | null {
  if (bytes.length < 45 || bytes.length > MOST_IMAGE_BYTES
    || !SIGNATURE.every((value, offset) => bytes[offset] === value)
    || !END.every((value, offset) => bytes[bytes.length - END.length + offset] === value)) return null;
  const header = new DataView(bytes.buffer);
  const width = header.getUint32(16);
  const height = header.getUint32(20);
  return [width, height].every((side) => side >= 1 && side <= MAX_SIDE) ? { width, height } : null;
}

/** Only inline PNG supplied by the visual inspector can become a local attachment. */
function replyImageFile(selection: ReplyImageSelection): File | null {
  const { image, region } = selection;
  if (image.mime !== 'image/png' || !image.dataUrl.startsWith(PREFIX)) return null;
  const base64 = image.dataUrl.slice(PREFIX.length);
  if (base64.length > Math.ceil(MOST_IMAGE_BYTES / 3) * 4 || base64.length === 0) return null;
  try {
    const bytes = Uint8Array.from(atob(base64), (char) => char.charCodeAt(0));
    const size = dimensionsOf(bytes);
    if (size === null) return null;
    if (region !== undefined && (size.width !== region.width || size.height !== region.height
      || ![region.x, region.y].every((value) => Number.isSafeInteger(value) && value >= 0))) return null;
    const name = region === undefined ? 'Reply image.png' : 'Reply region.png';
    return new File([bytes], name, { type: image.mime });
  } catch {
    return null;
  }
}

export function attachDraftImage(card: CardState, engine: ComposerEngine, target: string, image: DraftImage): string | null {
  if (!card.canAddContext(target)) return 'The conversation draft is unavailable.';
  if (!engine.attach.can) return engine.attach.reason;
  if (engine.upload === undefined) return 'The runner takes no attachments yet.';
  if ('capture' in image) return added(card, card.add([image.capture.file], 0, { ...image.capture.provenance, note: image.note }));
  if (image.kind === 'device-screenshot') {
    if (image.file.type !== 'image/png') return 'The device screenshot could not be read.';
    return added(card, card.add([image.file], 0, 'device-screen'));
  }
  const file = replyImageFile(image);
  if (file === null) return 'The reply image could not be read.';
  const { source, label, region } = image;
  return added(card, card.add([file], 0, { source, label, ...(region === undefined ? {} : { region }) }));
}

function added(card: CardState, ok: boolean): string | null {
  return ok ? null : (card.problem ?? 'The image could not be attached.');
}
