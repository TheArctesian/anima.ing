import { describe, expect, it } from 'vitest';
import type { Options } from './api';
import { imagesIn, nameProblem, priceOf, sizesIn } from './offer';

const SIZE = { cores: 2, memoryMb: 4096, diskGb: 40 };
const OPTIONS: Options = {
  currency: 'EUR',
  locations: [{ id: 'fsn1', name: 'Falkenstein' }, { id: 'ash', name: 'Ashburn' }],
  types: [
    { ...SIZE, id: 'big', name: 'big', prices: [{ location: 'fsn1', hourly: 0.1, monthly: 60 }] },
    { ...SIZE, id: 'cx23', name: 'CX23', prices: [{ location: 'fsn1', hourly: 0.0066, monthly: 4 }, { location: 'ash', hourly: null, monthly: null }] },
  ],
  images: [{ id: 'ubuntu', name: 'Ubuntu 24.04', location: null }, { id: 'debian', name: 'Debian 13', location: 'ash' }],
  sshKeys: [],
};

describe('what a person can order (CVM-030)', () => {
  it('shows the cheapest type first, only the images of the place, and the name rule of the hub', () => {
    expect(sizesIn(OPTIONS, 'fsn1').map((size) => size.id)).toEqual(['cx23', 'big']);
    expect(sizesIn(OPTIONS, 'ash').map((size) => priceOf(size, 'EUR'))).toEqual([null]);
    expect(imagesIn(OPTIONS, 'fsn1').map((image) => image.id)).toEqual(['ubuntu']);
    for (const name of ['web-1', 'a', '7']) expect(nameProblem(name)).toBeNull();
    for (const name of ['', '-a', 'a-', 'A', 'a.b', 'a'.repeat(64)]) expect(nameProblem(name)).not.toBeNull();
  });
});
