import { nativeScreens } from '$lib/desktop/remote-display/remote-display';
import { capabilities } from '$lib/platform/platform';
import type { SessionsApi } from '../../../api';
import type { SocketConstructor } from '../../../tunnel/state';
import { sessionStart, type DeviceStarts } from '../../start';
import { nativeStarts } from './start';

/** The starts of each device of the hub at `origin`; the iPhone app shows a Mac on its native screen (RA-084). */
export function deviceStarts(api: SessionsApi, origin: string): (deviceId: string) => DeviceStarts {
  const starts = (deviceId: string, WebSocket?: SocketConstructor) => sessionStart(api, deviceId, origin, WebSocket);
  return capabilities().remoteDisplay ? nativeStarts({ shell: nativeScreens, api, starts }) : (deviceId) => starts(deviceId);
}
