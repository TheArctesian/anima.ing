import type { HubError, HubResult } from '$lib/hub/hub';
import type { LinkDevice } from '$lib/link/api';

function advice(code: HubError['code']): string {
  switch (code) {
    case 'UNAVAILABLE': return 'Link is unavailable on this hub. Check Link in Settings.';
    case 'unserved': return 'This hub cannot list paired devices. Check the hub version in Settings.';
    case 'UNAUTHENTICATED': return 'Sign in to the hub to read paired devices.';
    case 'FORBIDDEN': return 'This account cannot list paired devices. Check your access to the hub.';
    default: return 'Could not read paired devices. Check Link in Settings and refresh.';
  }
}

/** Never reuse a previous device list or display raw transport errors after a failed read. */
export async function pairedDevices(read: () => Promise<HubResult<readonly LinkDevice[]>>) {
  try {
    const result = await read();
    if (!result.ok) return { devices: [], message: advice(result.error.code) };
    return {
      devices: result.value,
      message: result.value.length ? '' : 'No paired devices. Invite a device in Settings → Devices on the link.',
    };
  } catch {
    return { devices: [], message: advice('unreachable') };
  }
}
