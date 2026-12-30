import { expect, it } from 'vitest';
import { parseCategories, segments, shareText } from './categories';

it('HM-T72: gives one row for each kind in a fixed order, the further hubs as one and a kind of a newer pool as Other', () => {
  const parts = [
    { part: 'inference', always_on: false, percent: 0 },
    { part: 'storage', always_on: true, percent: 3 },
    { part: 'compute', always_on: false, percent: 12 },
    { part: 'hub', hub: 'h2', always_on: true, percent: 20 },
    { part: 'hub', hub: 'h3', always_on: true, percent: 5 },
  ];
  expect(parseCategories(parts).map(({ label, percent }) => `${label} ${shareText(percent)}`)).toEqual(['Extra hubs 25%', 'Compute 12%', 'AI inference Less than 1%', 'Other 3%']);
});

it('HM-T72: leaves out a part of another form, and has no category without parts', () => {
  expect(parseCategories([null, 'compute', { part: 'compute' }, { part: 'compute', percent: -1 }, { part: 'compute', percent: 1.5 }, { part: 4, percent: 2 }])).toEqual([]);
  expect(parseCategories(undefined)).toEqual([]);
});

it('HM-T72: draws each category against the whole plan, and never more than the bar once the plan is used up', () => {
  const widths = (...percents: number[]) => segments(percents.map((percent, at) => ({ kind: at === 0 ? 'hub' : 'compute', label: '', percent }))).map(({ width }) => width);
  expect(widths(30, 10)).toEqual([30, 10]);
  expect(widths(150, 50)).toEqual([75, 25]);
});
