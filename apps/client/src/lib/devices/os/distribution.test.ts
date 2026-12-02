import { expect, it } from 'vitest';
import { distribution } from './distribution';

it('Pop!_OS, Ubuntu and Arch each get their own logo and name from the os-release ID', () => {
  expect(distribution('pop')).toEqual({ icon: 'simple-icons:popos', label: 'Pop!_OS' });
  expect(distribution('ubuntu')?.icon).toBe('simple-icons:ubuntu');
  expect(distribution('arch')?.label).toBe('Arch Linux');
  expect(distribution('opensuse-tumbleweed')?.icon).toBe('simple-icons:opensuse');
});

it('an unknown, missing or inherited ID has no logo of its own, so the plain Linux logo stays', () => {
  expect(distribution('someos')).toBeNull();
  expect(distribution(null)).toBeNull();
  expect(distribution(undefined)).toBeNull();
  expect(distribution('constructor')).toBeNull();
  expect(distribution('toString')).toBeNull();
});

it('the distributions of the distro.watch rankings and Anima OS get their own name, and a logo where a source has one', () => {
  expect(distribution('anima')).toEqual({ icon: 'anima:os', label: 'Anima OS' });
  expect(distribution('omarchy')).toEqual({ icon: 'simple-icons:omarchy', label: 'Omarchy' });
  expect(distribution('steamos')?.icon).toBe('simple-icons:steam');
  expect(distribution('bazzite')).toEqual({ icon: 'simple-icons:linux', label: 'Bazzite' });
});
