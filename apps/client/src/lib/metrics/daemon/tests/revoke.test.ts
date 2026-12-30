import { expect, it } from 'vitest';
import { revokeWarning } from '../revoke';

it('R-222: on a hub that Anima.ing hosts the warning names no VPN and no Headscale', () => {
  expect(revokeWarning(true)).toBe('The daemon stops sending metrics. The device keeps the Daemon source, shown as stale, until you change it.');
});
