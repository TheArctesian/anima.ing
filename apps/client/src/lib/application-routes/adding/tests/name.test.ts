import { expect, it } from 'vitest';
import { fullName, partsOf } from '../name';

const DOMAINS = ['example.com', 'lab.example.com'];

it('HOST-076: a name splits at the longest domain that holds it, and joins to the same name', () => {
  for (const name of ['wiki.example.com', 'wiki.lab.example.com', 'example.com', 'wiki.example.net']) {
    expect(fullName(partsOf(name, DOMAINS))).toBe(name);
  }
  expect(partsOf('wiki.lab.example.com', DOMAINS)).toEqual({ host: 'wiki', domain: 'lab.example.com' });
  expect(partsOf('notexample.com', DOMAINS).domain).toBe('');
});

it('HOST-076: a whole name in the first field is not joined a second time', () => {
  expect(fullName({ host: 'Wiki.example.com', domain: 'example.com' })).toBe('wiki.example.com');
});
