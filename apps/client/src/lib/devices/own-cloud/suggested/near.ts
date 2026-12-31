import { CITIES, type Point } from './cities';

/** A place of a provider, or a region of its form. */
export interface Place {
  readonly id: string;
  readonly name: string;
}

/** Regions that a new account cannot use until its owner turns them on, so none is suggested. */
const OFF_AT_FIRST: ReadonlySet<string> = new Set([
  'af-south-1', 'ap-east-1', 'ap-east-2', 'ap-south-2', 'ap-southeast-3', 'ap-southeast-4', 'ap-southeast-5', 'ap-southeast-6', 'ap-southeast-7',
  'ca-west-1', 'eu-central-2', 'eu-south-1', 'eu-south-2', 'il-central-1', 'me-central-1', 'me-south-1', 'mx-central-1', 'me-central2',
]);

/** For a time zone whose city is not known, the latitude of most people in its part of the world. */
const LATITUDES: Readonly<Record<string, number>> = { Africa: 5, America: 40, Asia: 25, Australia: -30, Europe: 50, Indian: -10, Pacific: -15 };

/** The city with the longest name that the text has, so "Canada Central" wins over a shorter word. */
function cityIn(text: string): Point | null {
  const plain = text.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().replace(/[^a-z]+/g, ' ');
  const names = Object.keys(CITIES).filter((name) => ` ${plain} `.includes(` ${name} `));
  const [longest] = names.sort((a, b) => b.length - a.length);
  return longest === undefined ? null : CITIES[longest] ?? null;
}

/** About where a person is, from the time zone of the computer. Null when the zone does not say it, for example UTC. */
export function pointOf(zone: string, hoursFromUtc: number): Point | null {
  const latitude = LATITUDES[zone.split('/')[0] ?? ''];
  return latitude === undefined ? null : cityIn(zone.split('/').at(-1) ?? '') ?? [latitude, hoursFromUtc * 15];
}

export function here(): Point | null {
  const hours = -new Date(new Date().getFullYear(), 0, 1).getTimezoneOffset() / 60;
  return pointOf(new Intl.DateTimeFormat().resolvedOptions().timeZone, hours);
}

/** Grows with the distance on the globe; only for a comparison. */
function apart([latitude, longitude]: Point, [other, far]: Point): number {
  const turn = Math.PI / 180;
  const across = Math.sin(((far - longitude) * turn) / 2) ** 2;
  return Math.sin(((other - latitude) * turn) / 2) ** 2 + Math.cos(latitude * turn) * Math.cos(other * turn) * across;
}

/** Where a place is, when its name has a city that is known. */
export const pointOfPlace = (place: Place): Point | null => cityIn(place.name);

/** The nearest place first. One that nobody can suggest, or whose city is not known, comes last in its own order. */
export function byDistance<T extends Place>(places: readonly T[], from: Point | null): readonly T[] {
  const far = (place: T): number => {
    const point = from === null || OFF_AT_FIRST.has(place.id) ? null : pointOfPlace(place);
    return from === null || point === null ? Infinity : apart(from, point);
  };
  return places.map((place) => ({ place, far: far(place) })).sort((a, b) => (a.far === b.far ? 0 : a.far - b.far)).map(({ place }) => place);
}
