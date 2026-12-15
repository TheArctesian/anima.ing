import { expect, it } from 'vitest';
import { classify, isHub } from '../category';

it('uses hosting evidence, keeps the hub role independent and lets the operator override hardware', () => {
  const machine = { kind: 'server', os: 'LINUX' as const, host: 'localhost', tags: [], batteries: [] };
  expect(classify(machine)).toBe('server');
  expect(classify(machine, 'cloud')).toBe('cloud');
  expect(isHub(machine)).toBe(true);
  expect(classify({ ...machine, kind: 'laptop' })).toBe('workstation');
  expect(classify({ ...machine, os: 'IPADOS' }, null, 'server')).toBe('server');
  expect(classify({ ...machine, os: 'ANDROID' })).toBe('mobile');
});
