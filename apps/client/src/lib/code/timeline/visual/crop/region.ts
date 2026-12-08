export interface ImageRegion {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}

interface ImageDimensions {
  readonly width: number;
  readonly height: number;
}

interface ImageBounds extends ImageDimensions {
  readonly left: number;
  readonly top: number;
}

interface Point {
  readonly x: number;
  readonly y: number;
}

export interface CroppedRegion {
  readonly dataUrl: string;
  readonly region: ImageRegion;
}

export function imagePoint(point: Point, bounds: ImageBounds, image: ImageDimensions): Point {
  const pixel = (offset: number, size: number, imageSize: number) =>
    size <= 0 ? 0 : Math.min(imageSize, Math.max(0, Math.round((offset / size) * imageSize)));
  return { x: pixel(point.x - bounds.left, bounds.width, image.width), y: pixel(point.y - bounds.top, bounds.height, image.height) };
}

export function between(a: Point, b: Point): ImageRegion {
  return {
    x: Math.min(a.x, b.x),
    y: Math.min(a.y, b.y),
    width: Math.abs(a.x - b.x),
    height: Math.abs(a.y - b.y),
  };
}

export function validRegion(region: ImageRegion, image: ImageDimensions): boolean {
  const { x, y, width, height } = region;
  return [x, y, width, height].every(Number.isSafeInteger)
    && x >= 0 && y >= 0 && width > 0 && height > 0
    && x + width <= image.width && y + height <= image.height;
}

export function cropImage(element: HTMLImageElement, region: ImageRegion, maxBytes: number): CroppedRegion | null {
  if (!validRegion(region, { width: element.naturalWidth, height: element.naturalHeight })) return null;
  const canvas = element.ownerDocument.createElement('canvas');
  canvas.width = region.width;
  canvas.height = region.height;
  try {
    const context = canvas.getContext('2d');
    if (context === null) return null;
    context.drawImage(element, region.x, region.y, region.width, region.height, 0, 0, region.width, region.height);
    const dataUrl = canvas.toDataURL('image/png');
    const prefix = 'data:image/png;base64,';
    if (!dataUrl.startsWith(prefix)) return null;
    const data = dataUrl.slice(prefix.length);
    const padding = data.endsWith('==') ? 2 : data.endsWith('=') ? 1 : 0;
    if (data === '' || data.length * 3 / 4 - padding > maxBytes) return null;
    return { dataUrl, region };
  } catch {
    return null;
  }
}
