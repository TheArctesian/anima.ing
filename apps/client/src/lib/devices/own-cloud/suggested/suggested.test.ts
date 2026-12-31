import { describe, expect, it } from 'vitest';
import type { Options } from '../api';
import { sizesIn } from '../offer';
import { firstImages, firstPlace, firstSize, firstSizes } from './first';
import { keepChoice, lastAccount, lastChoice, START } from './last';
import { byDistance, pointOf } from './near';

const place = (id: string, name: string) => ({ id, name });
const HETZNER = [place('fsn1', 'Falkenstein'), place('hel1', 'Helsinki'), place('ash', 'Ashburn, VA'), place('hil', 'Hillsboro, OR'), place('sin', 'Singapore')];
const AWS = [place('us-east-1', 'US East (N. Virginia)'), place('eu-central-1', 'Europe (Frankfurt)'), place('eu-central-2', 'Europe (Zurich)'), place('sa-east-1', 'South America (São Paulo)'), place('ca-central-1', 'Canada (Central)')];
const image = (name: string, location: string | null = null) => ({ id: name, name, location });
const type = (id: string, memoryMb: number, monthly: number | null, location = 'fsn1') => ({ id, name: id, cores: 2, memoryMb, diskGb: 40, prices: [{ location, hourly: null, monthly }] });
const offer = (more: Partial<Options>): Options => ({ currency: 'EUR', locations: HETZNER, types: [], images: [image('Ubuntu 24.04')], sshKeys: [], ...more });

describe('the values that a new server starts with (CVM-035)', () => {
  it.each([
    ['Europe/Paris', 1, 'fsn1'], ['America/New_York', -5, 'ash'], ['America/Los_Angeles', -8, 'hil'], ['Asia/Calcutta', 5.5, 'sin'],
    ['America/Boise', -7, 'hil'], ['Europe/Tallinn', 2, 'hel1'], ['UTC', 0, 'fsn1'],
  ])('is near a person in %s', (zone, hours, expected) => {
    expect(byDistance(HETZNER, pointOf(zone, hours))[0]?.id).toBe(expected);
  });

  it('names no region that a new account must turn on first, and keeps the first of names that it does not know', () => {
    expect(byDistance(AWS, pointOf('Europe/Zurich', 1))[0]?.id).toBe('eu-central-1');
    expect(byDistance(AWS, pointOf('America/Sao_Paulo', -3))[0]?.id).toBe('sa-east-1');
    expect(byDistance(AWS, pointOf('America/Toronto', -5))[0]?.id).toBe('ca-central-1');
    expect(byDistance([place('pve1', 'pve1'), place('pve2', 'pve2')], pointOf('Europe/Paris', 1))[0]?.id).toBe('pve1');
  });

  it('takes a near place only when it sells a server now', () => {
    const options = offer({ types: [type('a', 4096, 4, 'sin')] });
    expect(firstPlace(options, false, pointOf('Europe/Paris', 1))).toBe('sin');
    expect(firstPlace(offer({ images: [image('debian', 'hel1')] }), true, null), 'the node that has a template').toBe('hel1');
  });

  it('takes the cheapest size with 2 GB, and the smallest when no price is known', () => {
    const first = (types: Options['types']) => firstSize(sizesIn(offer({ types }), 'fsn1'))?.id;
    expect(first([type('nano', 512, 2), type('large', 8192, 20), type('small', 2048, 6)])).toBe('small');
    expect(first([type('a-large', 65_536, null), type('b-small', 4096, null)])).toBe('b-small');
    expect(first([type('nano', 512, 2)])).toBe('nano');
  });

  it('shows three sizes of twice the memory each, and fewer when there are no larger ones', () => {
    const first = (types: Options['types']) => firstSizes(sizesIn(offer({ types }), 'fsn1')).map((size) => size.id);
    expect(first([type('nano', 512, 2), type('s', 2048, 4), type('s-more-cores', 2048, 5), type('m', 4096, 8), type('l', 8192, 16), type('xl', 16_384, 32)])).toEqual(['s', 'm', 'l']);
    expect(first([type('s', 2048, 4), type('l', 16_384, 32)])).toEqual(['s', 'l']);
    expect(first([])).toEqual([]);
  });

  it('takes the newest Ubuntu with long support, then the newest Debian', () => {
    const names = ['Debian 12 x64', 'Ubuntu 25.04 x64', 'Ubuntu 24.04 (LTS) x64', 'Ubuntu 26.04 (LTS) x64', 'Ubuntu 25.10 x64', 'Debian 13 x64'];
    expect(firstImages(names.map((name) => image(name)))[0]?.name).toBe('Ubuntu 26.04 (LTS) x64');
    expect(firstImages(names.filter((name) => name.startsWith('Debian')).map((name) => image(name)))[0]?.name).toBe('Debian 13 x64');
    expect(firstImages([image('my-template')])[0]?.name).toBe('my-template');
  });
});

describe('the last choices (CVM-035)', () => {
  const stored = (start: Record<string, string> = {}) => {
    const kept = new Map(Object.entries(start));
    return () => ({ getItem: (key: string) => kept.get(key) ?? null, setItem: (key: string, value: string) => { kept.set(key, value); } });
  };

  it('are kept for each account, and broken or blocked storage gives the start values', () => {
    const storage = stored();
    const choice = { place: 'ash', size: 'cx23', image: 'debian', sshKey: 'k1', hand: { cores: 4, memoryMb: 4096, diskGb: 40 } };
    keepChoice('a1', choice, storage);
    expect(lastChoice('a1', storage)).toEqual(choice);
    expect(lastChoice('a2', storage)).toEqual(START);
    expect(lastAccount(storage)).toBe('a1');
    for (const text of ['{', 'null', '7', '{"place":4,"hand":{"cores":-1}}']) expect(lastChoice('a1', stored({ 'anima.cloud.last.a1': text }))).toEqual(START);
    const blocked = () => { throw new Error('blocked'); };
    expect(() => { keepChoice('a1', choice, blocked); }).not.toThrow();
    expect(lastChoice('a1', blocked)).toEqual(START);
  });
});
