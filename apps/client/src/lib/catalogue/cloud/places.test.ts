import { describe, expect, it } from 'vitest';
import { NOT_ALLOWED, NOT_READ, cloudNeeds, place, price, type CloudOffer } from './places';

const offer = (id: string, model: CloudOffer['model'], change: Partial<CloudOffer> = {}): CloudOffer => ({
  id, model, region: 'west', arch: 'amd64', cpu: 4, memory_mib: 8192, disk_gib: 40, stock: 'available', capabilities: [], monthly_usd_cents: null, ...change,
});
const allowed = { license: 'MIT', allowed: true, note: null, read: '2026-12-18' };
const ids = (result: ReturnType<typeof place>) => result.groups.map((group) => [group.label, group.offers.map((each) => each.id)]);

describe('place (HOST-061)', () => {
  it('orders your hardware, then a connected cloud, then Anima Cloud', () => {
    const offers = [offer('anima', 'managed'), offer('mine', 'byoc'), offer('home', 'owned')];
    expect(ids(place({ needs: null, paidHosting: allowed }, offers))).toEqual([
      ['Your hardware', ['home']], ['Connected cloud', ['mine']], ['Anima Cloud', ['anima']],
    ]);
  });

  it('offers Anima Cloud only when the licence allows paid hosting', () => {
    const offers = [offer('anima', 'managed'), offer('mine', 'byoc')];
    for (const [paidHosting, reason] of [[{ ...allowed, allowed: false }, NOT_ALLOWED], [null, NOT_READ]] as const) {
      const result = place({ needs: null, paidHosting }, offers);
      expect(ids(result)).toEqual([['Connected cloud', ['mine']]]);
      expect(result.leftOut).toEqual([{ id: 'anima', label: 'Anima Cloud', reason }]);
    }
  });

  it('leaves out an offer with no stock, too little memory or disk, or no GPU, with its reason', () => {
    const needs = { memoryMib: 16384, diskGib: 20, gpu: 'REQUIRED' as const, gpuMemoryMib: null };
    const offers = [
      offer('gone', 'owned', { stock: 'unavailable', memory_mib: 32768, capabilities: ['gpu'] }),
      offer('unsure', 'owned', { stock: 'unknown' }),
      offer('small', 'owned'),
      offer('tiny', 'owned', { memory_mib: 32768, disk_gib: 10 }),
      offer('plain', 'owned', { memory_mib: 32768 }),
      offer('gpu', 'byoc', { memory_mib: 32768, capabilities: ['gpu'] }),
    ];
    const result = place({ needs, paidHosting: allowed }, offers);
    expect(ids(result)).toEqual([['Connected cloud', ['gpu']]]);
    expect(result.leftOut.map((out) => out.reason)).toEqual(['Out of stock.', 'Stock unknown.', 'Too little memory.', 'Too little disk.', 'No GPU.']);
  });
});

describe('cloudNeeds and price', () => {
  it('asks for the needs of the entry, and the capability gpu only when it is required', () => {
    expect(cloudNeeds({ needs: null, paidHosting: null })).toEqual({ gpu: false });
    expect(cloudNeeds({ needs: { memoryMib: 2048, diskGib: null, gpu: 'OPTIONAL', gpuMemoryMib: null }, paidHosting: null })).toEqual({ min_memory_mib: 2048, gpu: false });
    expect(cloudNeeds({ needs: { memoryMib: 8192, diskGib: 20, gpu: 'REQUIRED', gpuMemoryMib: 8192 }, paidHosting: null })).toEqual({ min_memory_mib: 8192, min_disk_gib: 20, gpu: true });
  });

  it('gives the monthly estimate, or says that the price is unknown', () => {
    expect(price({ monthly_usd_cents: 1250 })).toBe('USD 12.50/month estimated');
    expect(price({ monthly_usd_cents: null })).toBe('Price unknown');
  });
});
