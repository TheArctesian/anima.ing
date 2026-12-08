import { openSharingSettings } from '$lib/desktop/system-settings';
import { readThisMachine } from '$lib/desktop/this-machine';
import { devicesApi } from '$lib/devices/client';
import type { Hub } from '$lib/hub/hub';
import { capabilities } from '$lib/platform/platform';
import { sessionsApi } from '$lib/sessions/api';
import { RETEST_INTERVAL_MS, type ScreenSharingCalls } from './setup';

/** The calls of the screen sharing flow (R-079). */
export function screenSharingCalls(hub: Hub): ScreenSharingCalls {
  const devices = devicesApi(hub);
  return {
    test: sessionsApi(hub).testConnection,
    update: devices.update,
    setUp: devices.setUpScreenSharing,
    setupOf: devices.screenSharingSetup,
    device: devices.get,
    thisMachine: () => (capabilities().thisMachine ? readThisMachine(hub) : Promise.resolve(null)),
    sharingAvailable: () => capabilities().systemSettings,
    openSharing: openSharingSettings,
    after: (ms, run) => {
      const timer = setTimeout(run, ms);
      return () => {
        clearTimeout(timer);
      };
    },
    intervalMs: RETEST_INTERVAL_MS,
  };
}
