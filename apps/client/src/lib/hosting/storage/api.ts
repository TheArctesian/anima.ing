import { graphql } from '$lib/hub/generated';
import type { HostingVolumeDetailQuery } from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

const VolumeDetail = graphql(`
  query HostingVolumeDetail($deviceId: ID!) {
    containerStorage(deviceId: $deviceId) {
      volumes {
        name
        driver
        size
        containerCount
        containers
        observedConsumers { containerId name }
      }
    }
  }
`);

export type ObservedVolume = HostingVolumeDetailQuery['containerStorage']['volumes'][number];

export function volumeDetailApi(hub: Pick<Hub, 'request'>) {
  return (deviceId: string) => hub.request(VolumeDetail, { deviceId });
}

export type VolumeReport = Pick<ObservedVolume, 'containerCount' | 'containers'>;

export function reportedUnused(report: VolumeReport): boolean {
  return report.containerCount === 0 && report.containers.length === 0;
}

export function volumeEvidence(volume: ObservedVolume): { state: string; note: string; unidentified: readonly string[] } {
  const names = new Set(volume.containers);
  for (const consumer of volume.observedConsumers) names.delete(consumer.name);
  const known = Math.max(new Set(volume.containers).size, volume.observedConsumers.length);
  const count = volume.containerCount;
  const note = count === null ? 'Docker did not report a reference count.'
    : count < known ? 'The reported reference count and the observed consumers disagree.'
    : volume.observedConsumers.length < count ? 'Some consumer identities are unavailable.'
    : '';
  const state = reportedUnused(volume) && known === 0 ? 'Reported unused'
    : count === 0 || count === null && known === 0 ? 'Use unknown'
    : 'Attached';
  return { state, note, unidentified: [...names] };
}
