// TH151's first-party comparison descriptor. It has no renderer-controlled host messages.

import type { Block } from '$lib/agent-threads/view/markdown';
import { chart, CHART_FENCE, type ParsedChart } from './chart/chart';
import { diagram, MERMAID_FENCE, type DiagramLayout } from './diagram/diagram';

export const VISUAL_FENCE = 'anima-compare-v1';
const PNG_PREFIX = 'data:image/png;base64,';
export const REPLY_PNG_BYTES_MAX = 96 * 1024;
const BASE64_MAX = Math.ceil(REPLY_PNG_BYTES_MAX / 3) * 4;
const DESCRIPTOR_MAX = BASE64_MAX * 2 + 2_048;
const DIMENSION_MAX = 2_048;
const PIXELS_MAX = 4_000_000;
const VISUAL_REPLIES_MAX = 6;
const BASE64 = /^[0-9A-Za-z+/]*={0,2}$/;

export interface ReplyImage {
  readonly src: string;
  readonly alt: string;
  readonly width: number;
  readonly height: number;
}

export type Comparison =
  | { readonly kind: 'waiting' }
  | { readonly kind: 'unavailable'; readonly fallback: string }
  | { readonly kind: 'images'; readonly before: ReplyImage; readonly after: ReplyImage; readonly fallback: string };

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

export function comparison(text: string, complete: boolean): Comparison {
  const unavailable = (fallback = ''): Comparison => ({ kind: 'unavailable', fallback });
  if (!complete || text.length > DESCRIPTOR_MAX) return unavailable();
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch {
    return unavailable();
  }
  if (!fields(value, ['before', 'after', 'fallback']) || typeof value.fallback !== 'string'
    || value.fallback.trim() === '' || value.fallback.length > 1024) return unavailable();
  const fallback = value.fallback;
  const before = image(value.before);
  const after = image(value.after);
  return before === null || after === null ? unavailable(fallback) : { kind: 'images', before, after, fallback };
}

type VisualBlock = Comparison | ParsedChart | { readonly kind: 'diagram'; readonly layout: DiagramLayout | null; readonly source: string };

const VISUAL_FENCES = [VISUAL_FENCE, CHART_FENCE, MERMAID_FENCE];

export function visualReplies(blocks: readonly Block[], streaming: boolean): ReadonlyMap<number, VisualBlock> {
  const results = new Map<number, VisualBlock>();
  for (const [index, block] of blocks.entries()) {
    if (block.kind !== 'code' || !VISUAL_FENCES.includes(block.language)) continue;
    if (block.language === MERMAID_FENCE) {
      if (!streaming && results.size < VISUAL_REPLIES_MAX) {
        results.set(index, { kind: 'diagram', layout: diagram(block.text, block.unterminated !== true), source: block.text });
      }
      continue;
    }
    const reply = streaming ? { kind: 'waiting' } as const
      : results.size >= VISUAL_REPLIES_MAX ? { kind: 'unavailable', fallback: '' } as const
      : block.language === CHART_FENCE ? chart(block.text, block.unterminated !== true)
      : comparison(block.text, block.unterminated !== true);
    results.set(index, reply);
  }
  return results;
}
