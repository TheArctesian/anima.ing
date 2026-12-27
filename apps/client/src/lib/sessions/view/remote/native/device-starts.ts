import { openSessionPort, sessionKey } from '$lib/desktop/link/session';
import { nativeScreens } from '$lib/desktop/remote-display/remote-display';
import type { Hub } from '$lib/hub/hub';
import { capabilities } from '$lib/platform/platform';
import type { SessionsApi } from '../../../api';
import { askDirect } from '../../../direct/api';
import { findRoutes } from '../../../direct/way';
import type { SocketConstructor } from '../../../tunnel/state';
import { sessionStart, type DeviceStarts } from '../../start';
import { nativeStarts } from './start';

/**
 * The starts of each device of `hub`, which go straight to the device when they can (DRS-008). The iPhone app shows a
 * Mac on its native screen (RA-084).
 */
export function deviceStarts(api: SessionsApi, hub: Pick<Hub, 'address' | 'request'>): (deviceId: string) => DeviceStarts {
  const { origin } = hub.address;
  const findRoute = findRoutes({ hubOrigin: origin, ask: askDirect(hub), link: { key: sessionKey, open: openSessionPort } });
  const starts = (deviceId: string, WebSocket?: SocketConstructor) => sessionStart(api, deviceId, { origin, findRoute }, WebSocket);
  return capabilities().remoteDisplay ? nativeStarts({ shell: nativeScreens, api, starts }) : (deviceId) => starts(deviceId);
}
