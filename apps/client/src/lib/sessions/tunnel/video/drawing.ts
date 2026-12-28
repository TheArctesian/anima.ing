import type { Area } from './wire';

/**
 * Draws `areas` of `picture` in their own place on `canvas`; `false` where there is no canvas. The whole picture is
 * drawn through a clip: WebKit takes no part of a `VideoFrame`, it draws all of it in the place of the part (2.52).
 */
export function drawAreas(canvas: HTMLCanvasElement, picture: VideoFrame, areas: readonly Area[]): boolean {
  const context = canvas.getContext('2d');
  if (context === null) return false;
  context.save();
  context.globalCompositeOperation = 'source-over';
  context.beginPath();
  for (const { x, y, width, height } of areas) context.rect(x, y, width, height);
  context.clip();
  context.drawImage(picture, 0, 0);
  context.restore();
  return true;
}
