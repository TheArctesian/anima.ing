import { graphql } from '$lib/hub/generated';
import type { Hub } from '$lib/hub/hub';

// A separate request keeps Account working against earlier hubs.
const read = graphql(`
  query AccountMacTestBuilders {
    macTestBuilders { enabled excluded }
    capabilities(buildTarget: "aarch64-apple-darwin") {
      os architecture
      device { id name status maintenance metricsStale work { onAtMachine onInHub heldOffUntil excluded } }
    }
  }
`);

const change = graphql(`
  mutation ChangeMacTestBuilders($enabled: Boolean!, $deviceId: ID) {
    setMacTestBuilders(enabled: $enabled, deviceId: $deviceId)
  }
`);

export async function readBuilders(hub: Pick<Hub, 'request'>) {
  const result = await hub.request(read, {});
  if (!result.ok) return null;
  const { macTestBuilders, capabilities } = result.value;
  const machines = capabilities.filter((c) => c.os === 'macos' && c.architecture === 'aarch64').map(({ device }) => {
    const work = device.work;
    let reason = 'Available when a test worker is ready';
    if (device.status !== 'UP') reason = 'Offline';
    else if (device.maintenance) reason = 'In maintenance';
    else if (device.metricsStale) reason = 'Waiting for a device update';
    else if (!work?.onAtMachine || !work.onInHub || work.excluded || work.heldOffUntil) reason = 'Work is paused or disabled';
    return { id: device.id, name: device.name, included: !macTestBuilders.excluded.includes(device.id), reason };
  });
  return { enabled: macTestBuilders.enabled, machines };
}

export async function changeBuilders(hub: Pick<Hub, 'request'>, enabled: boolean, deviceId: string | null) {
  const result = await hub.request(change, { enabled, deviceId });
  return result.ok && result.value.setMacTestBuilders;
}
