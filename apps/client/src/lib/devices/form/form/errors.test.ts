import { expect, it } from 'vitest';
import { describedBy } from './errors';

it('D-7, WCAG 1.3.1: a control is described by its hint, then its error, and by nothing when it has neither', () => {
  expect(describedBy('ssh.port', true, true)).toBe('device-ssh-port-hint device-ssh-port-error');
  expect(describedBy('ssh.port', false, true)).toBe('device-ssh-port-error');
  expect(describedBy('ssh.port', true, false)).toBe('device-ssh-port-hint');
  expect(describedBy('ssh.port', false, false)).toBeUndefined();
});
