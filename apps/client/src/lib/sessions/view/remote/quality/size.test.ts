import { expect, it, vi } from 'vitest';
import type { SessionTunnel } from '../../../tunnel/guacamole/tunnel';
import type { QualityFeed } from '../../../tunnel/quality/watch';
import { sizeRequest } from './size';

function asked(protocol: 'RDP' | 'VNC', gatewayRoundTripMs?: number) {
  const sendSize = vi.fn();
  const quality = { numbers: () => ({ gatewayRoundTripMs }) } as unknown as QualityFeed;
  sizeRequest({ sendSize } as unknown as SessionTunnel['client'], protocol, quality)({ width: 700, height: 390 });
  return sendSize.mock.calls;
}

it("a turned pane sends its new size to an RDP device and to Anima's gateway, and none to guacd over VNC, which gives no lag", () => {
  expect(asked('RDP')).toEqual([[700, 390]]);
  expect(asked('VNC', 40)).toEqual([[700, 390]]);
  expect(asked('VNC')).toEqual([]);
});
