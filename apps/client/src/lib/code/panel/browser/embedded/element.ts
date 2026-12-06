import { inspectLocalElement } from '$lib/desktop/web-view/local-preview';
import { validRegion, type ImageRegion } from '../../../timeline/visual/crop/region';

const BASIS = 10_000;

export async function suggestRegion(
  tabId: string,
  source: { url: string; ticket: string },
  point: { x: number; y: number },
  image: { width: number; height: number },
): Promise<ImageRegion | null> {
  const x = Math.floor((point.x + 0.5) * BASIS / image.width);
  const y = Math.floor((point.y + 0.5) * BASIS / image.height);
  let value: unknown;
  try {
    value = await inspectLocalElement(tabId, source.url, source.ticket, { x, y });
  } catch {
    throw new Error('Could not pick an element. Check the page and take a new capture.');
  }
  if (typeof value !== 'object' || value === null) return null;
  const { left, top, right, bottom } = value as Record<string, unknown>;
  if (!validEdge(left) || !validEdge(top) || !validEdge(right) || !validEdge(bottom) ||
      left > x || top > y || right <= x || bottom <= y) return null;
  const regionX = Math.floor(left * image.width / BASIS);
  const regionY = Math.floor(top * image.height / BASIS);
  const region = {
    x: regionX,
    y: regionY,
    width: Math.ceil(right * image.width / BASIS) - regionX,
    height: Math.ceil(bottom * image.height / BASIS) - regionY,
  };
  return validRegion(region, image) ? region : null;
}

function validEdge(value: unknown): value is number {
  return typeof value === 'number' && Number.isSafeInteger(value) && value >= 0 && value <= BASIS;
}
