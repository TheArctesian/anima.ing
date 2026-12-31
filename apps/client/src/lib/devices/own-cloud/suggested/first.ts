import type { Options } from '../api';
import { imagesIn, sizesIn, type Size } from '../offer';
import type { Point } from './cities';
import { byDistance } from './near';

/** Less is too little for a server that also runs Anima. */
const ENOUGH_MB = 2000;

/** The name that a new server starts with; the hub gives the number that is free. */
export const BASE = 'server';

/** The nearest place that can make a server now. */
export function firstPlace(options: Options, byHand: boolean, from: Point | null): string {
  const open = options.locations.filter((one) => imagesIn(options, one.id).length > 0 && (byHand || sizesIn(options, one.id).length > 0));
  return byDistance(open.length > 0 ? open : options.locations, from)[0]?.id ?? '';
}

/** The cheapest size with enough memory; `sizes` has the cheapest first. */
export function firstSize(sizes: readonly Size[]): Size | undefined {
  return sizes.find((size) => size.memoryMb >= ENOUGH_MB) ?? sizes[0];
}

type Image = Options['images'][number];

function newest(images: readonly Image[], release: RegExp, fits: (version: number) => boolean = () => true): Image | undefined {
  return images
    .map((image) => ({ image, version: Number(release.exec(image.name)?.[1] ?? 0) }))
    .filter(({ version }) => version > 0 && fits(version))
    .sort((a, b) => b.version - a.version)[0]?.image;
}

/** The systems that are shown first: the newest Ubuntu with long support and the newest Debian, or the first ones that there are. */
export function firstImages(images: readonly Image[]): readonly Image[] {
  // Each second April has a release with long support.
  const known = [newest(images, /ubuntu\D{0,3}(\d\d)[._]?04/i, (version) => version % 2 === 0), newest(images, /debian\D{0,3}(\d\d)/i)];
  const found = known.filter((image) => image !== undefined);
  return found.length > 0 ? found : images.slice(0, 3);
}

/** Small, medium and large: the cheapest with enough memory, then with twice and with four times as much. */
export function firstSizes(sizes: readonly Size[]): readonly Size[] {
  const small = firstSize(sizes);
  if (small === undefined) return [];
  const larger = [2, 4].map((times) => sizes.find((size) => size.memoryMb >= small.memoryMb * times));
  return [...new Set([small, ...larger.filter((size) => size !== undefined)])];
}

/** `shown` and the chosen one, when it is a different one. */
export function withChosen<T extends { readonly id: string }>(shown: readonly T[], chosen: T | undefined): readonly T[] {
  return chosen === undefined || shown.some((one) => one.id === chosen.id) ? shown : [...shown, chosen];
}
