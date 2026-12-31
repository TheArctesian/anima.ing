import type { Options } from '../api';
import { imagesIn, sizesIn, type Size } from '../offer';
import type { Point } from './cities';
import { nearest } from './near';

/** Less is too little for a server that also runs Anima. */
const ENOUGH_MB = 2000;

/** The name that a new server starts with; the hub gives the number that is free. */
export const BASE = 'server';

/** The nearest place that can make a server now. */
export function firstPlace(options: Options, byHand: boolean, from: Point | null): string {
  const open = options.locations.filter((one) => imagesIn(options, one.id).length > 0 && (byHand || sizesIn(options, one.id).length > 0));
  return nearest(open.length > 0 ? open : options.locations, from)?.id ?? '';
}

/** The cheapest size with enough memory; `sizes` has the cheapest first. */
export function firstSize(sizes: readonly Size[]): Size | undefined {
  return sizes.find((size) => size.memoryMb >= ENOUGH_MB) ?? sizes[0];
}

/** The newest Ubuntu with long support, then the newest Debian, then what there is. */
export function firstImage(images: Options['images']): Options['images'][number] | undefined {
  const newest = (release: RegExp, fits: (version: number) => boolean) => images
    .map((image) => ({ image, version: Number(release.exec(image.name)?.[1] ?? 0) }))
    .filter(({ version }) => version > 0 && fits(version))
    .sort((a, b) => b.version - a.version)[0]?.image;
  // Each second April has a release with long support.
  return newest(/ubuntu\D{0,3}(\d\d)[._]?04/i, (version) => version % 2 === 0) ?? newest(/debian\D{0,3}(\d\d)/i, () => true) ?? images[0];
}
