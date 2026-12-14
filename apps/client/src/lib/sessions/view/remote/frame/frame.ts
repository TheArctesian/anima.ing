/** The parts of a Guacamole display that the last picture needs. */
export interface Flattened {
  getWidth(): number;
  getHeight(): number;
  flatten(): HTMLCanvasElement;
}

/**
 * The last picture of a remote display, taken when its tunnel goes (RA-088). `undefined` when the display drew nothing,
 * so an attempt that never showed a picture keeps the picture of the attempt before it.
 */
export function lastFrame(display: Flattened): HTMLCanvasElement | undefined {
  if (display.getWidth() <= 0 || display.getHeight() <= 0) return undefined;
  try {
    return display.flatten();
  } catch {
    return undefined;
  }
}
