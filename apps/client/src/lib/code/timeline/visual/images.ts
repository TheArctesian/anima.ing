export const COMPARISON_FENCE = 'anima-compare-v1';
export const IMAGE_FENCE = 'anima-image-v1';
export const GALLERY_FENCE = 'anima-gallery-v1';
export const IMAGE_FENCES = [COMPARISON_FENCE, IMAGE_FENCE, GALLERY_FENCE];
const GALLERY_IMAGES_MAX = 4;
const GALLERY_PIXELS_MAX = 8_000_000;
const PNG_PREFIX = 'data:image/png;base64,';
export const REPLY_PNG_BYTES_MAX = 96 * 1024;
const BASE64_MAX = Math.ceil(REPLY_PNG_BYTES_MAX / 3) * 4;
const DIMENSION_MAX = 2_048;
const PIXELS_MAX = 4_000_000;
const BASE64 = /^[0-9A-Za-z+/]*={0,2}$/;

export interface ReplyImage {
  readonly src: string;
  readonly alt: string;
  readonly width: number;
  readonly height: number;
}

export interface ReplyImages {
  readonly kind: 'images';
  readonly format: 'comparison' | 'single' | 'gallery';
  readonly images: readonly [ReplyImage, ...ReplyImage[]];
  readonly fallback: string;
}

export type ImageReply = ReplyImages
  | { readonly kind: 'waiting' }
  | { readonly kind: 'unavailable'; readonly fallback: string };

function fields(value: unknown, keys: readonly string[]): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value)
    && Object.keys(value).length === keys.length && keys.every((key) => Object.hasOwn(value, key));
}

function unsigned(bytes: string, at: number): number {
  return (bytes.charCodeAt(at) * 0x1000000) + (bytes.charCodeAt(at + 1) << 16)
    + (bytes.charCodeAt(at + 2) << 8) + bytes.charCodeAt(at + 3);
}

function pngSize(bytes: string): { width: number; height: number } | null {
  if (!bytes.startsWith('\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR')) return null;
  const width = unsigned(bytes, 16);
  const height = unsigned(bytes, 20);
  return width > 0 && height > 0 && width <= DIMENSION_MAX && height <= DIMENSION_MAX && width * height <= PIXELS_MAX
    ? { width, height } : null;
}

function hasRaster(bytes: string): boolean {
  let foundData = false;
  for (let at = 33; at + 12 <= bytes.length;) {
    const length = unsigned(bytes, at);
    const chunk = bytes.slice(at + 4, at + 8);
    const next = at + length + 12;
    if (next > bytes.length || !/^[A-Za-z]{4}$/.test(chunk) || ['IHDR', 'acTL', 'fcTL', 'fdAT'].includes(chunk)) return false;
    if (chunk === 'IDAT' && length > 0) foundData = true;
    if (chunk === 'IEND') return foundData && length === 0 && next === bytes.length;
    at = next;
  }
  return false;
}

function image(value: unknown): ReplyImage | null {
  if (!fields(value, ['src', 'alt']) || typeof value.src !== 'string' || typeof value.alt !== 'string'
    || value.alt.trim() === '' || value.alt.length > 200 || !value.src.startsWith(PNG_PREFIX)) return null;
  const encoded = value.src.slice(PNG_PREFIX.length);
  if (encoded === '' || encoded.length > BASE64_MAX || encoded.length % 4 !== 0 || !BASE64.test(encoded)) return null;
  const bytes = atob(encoded);
  if (bytes.length > REPLY_PNG_BYTES_MAX || btoa(bytes) !== encoded) return null;
  const size = pngSize(bytes);
  return size === null || !hasRaster(bytes) ? null : { src: value.src, alt: value.alt, ...size };
}

const unavailable = (fallback = ''): ImageReply => ({ kind: 'unavailable', fallback });

function single(value: unknown, fallback: string): ImageReply {
  if (!fields(value, ['image', 'fallback'])) return unavailable(fallback);
  const photo = image(value.image);
  return photo === null ? unavailable(fallback) : { kind: 'images', format: 'single', images: [photo], fallback };
}

function comparison(value: unknown, fallback: string): ImageReply {
  if (!fields(value, ['before', 'after', 'fallback'])) return unavailable(fallback);
  const before = image(value.before);
  const after = image(value.after);
  return before === null || after === null ? unavailable(fallback)
    : { kind: 'images', format: 'comparison', images: [before, after], fallback };
}

function gallery(value: unknown, fallback: string): ImageReply {
  if (!fields(value, ['images', 'fallback']) || !Array.isArray(value.images)) return unavailable(fallback);
  if (value.images.length < 2 || value.images.length > GALLERY_IMAGES_MAX) return unavailable(fallback);
  const first = image(value.images[0]);
  if (first === null) return unavailable(fallback);
  const images: [ReplyImage, ...ReplyImage[]] = [first];
  let pixels = first.width * first.height;
  for (const entry of value.images.slice(1)) {
    const photo = image(entry);
    if (photo === null) return unavailable(fallback);
    pixels += photo.width * photo.height;
    if (pixels > GALLERY_PIXELS_MAX) return unavailable(fallback);
    images.push(photo);
  }
  return { kind: 'images', format: 'gallery', images, fallback };
}

export function imageReply(language: string, text: string, complete: boolean): ImageReply {
  const count = language === IMAGE_FENCE ? 1 : language === COMPARISON_FENCE ? 2 : GALLERY_IMAGES_MAX;
  if (!complete || text.length > BASE64_MAX * count + 2_048) return unavailable();
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return unavailable();
  }
  if (typeof value !== 'object' || value === null || !('fallback' in value)
    || typeof value.fallback !== 'string' || value.fallback.trim() === '' || value.fallback.length > 1024) return unavailable();
  if (language === IMAGE_FENCE) return single(value, value.fallback);
  if (language === GALLERY_FENCE) return gallery(value, value.fallback);
  if (language === COMPARISON_FENCE) return comparison(value, value.fallback);
  return unavailable();
}
