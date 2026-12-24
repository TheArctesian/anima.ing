import type { RemoteProtocol } from '../../api';
import type { Size } from '../display';

/** A place in the pane, in CSS px from its start. */
export interface Offset {
  readonly x: number;
  readonly y: number;
}

function known(size: Size): boolean {
  return Number.isFinite(size.width) && Number.isFinite(size.height) && size.width > 0 && size.height > 0;
}

function pixelRatio(devicePixelRatio: number): number | undefined {
  return Number.isFinite(devicePixelRatio) && devicePixelRatio > 0 ? devicePixelRatio : undefined;
}

/** A tablet session uses as much of the view as its aspect ratio allows. */
export function fillDisplay(remote: Size, pane: Size): number {
  if (!known(remote) || !known(pane)) return 1;
  return Math.min(pane.width / remote.width, pane.height / remote.height);
}

/**
 * The scale at which each remote pixel covers a whole number of device pixels: the whole number nearest to the ratio,
 * at least one. At a ratio of 1.25 this is one device pixel (0.8 CSS px); at 1.5 it is two (1.33 CSS px).
 */
function sharpScale(devicePixelRatio: number): number {
  const ratio = pixelRatio(devicePixelRatio) ?? 1;
  return Math.max(1, Math.round(ratio)) / ratio;
}

/**
 * RDP is sized to the pane in device pixels (RA-004) and drawn one remote pixel per device pixel; a remote larger than
 * the pane (the smallest RDP size, or a size the gateway did not change yet) shrinks to fit. VNC is drawn with a whole
 * number of device pixels for each remote pixel when that fits the pane (TRL-032), so its text stays sharp at a ratio
 * of 1.25 or 1.5; else it shrinks to fit but never enlarges. The scale is a static transform, never animated (D-5,
 * MAT-008).
 */
export function displayScale(protocol: RemoteProtocol, remote: Size, pane: Size, devicePixelRatio: number): number {
  const fill = fillDisplay(remote, pane);
  if (protocol !== 'RDP') {
    const sharp = sharpScale(devicePixelRatio);
    return sharp <= fill ? sharp : Math.min(1, fill);
  }
  const devicePixel = 1 / (pixelRatio(devicePixelRatio) ?? 1);
  return Math.min(devicePixel, fill);
}

/**
 * Where a picture starts so that it is in the middle of `space`, rounded down to whole device pixels (TRL-032): a half
 * pixel would make each remote pixel fall across two. A picture larger than the space starts at its start.
 */
export function centredAt(space: Size, picture: Size, devicePixelRatio: number): Offset {
  const ratio = pixelRatio(devicePixelRatio) ?? 1;
  const side = (room: number, used: number) => {
    const gap = Math.round((room - used) * ratio);
    return Number.isFinite(gap) && gap > 0 ? Math.floor(gap / 2) / ratio : 0;
  };
  return { x: side(space.width, picture.width), y: side(space.height, picture.height) };
}
