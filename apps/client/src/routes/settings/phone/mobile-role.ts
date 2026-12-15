import type { Hub } from '$lib/hub/hub';
import { devicesApi } from '$lib/devices/client';
import { currentMobileHost, enableMobileMetrics } from '$lib/metrics/mobile/report';
import { comparable } from '$lib/hosted/this-computer';
import { hasMobileReporter } from '$lib/desktop/metrics/mobile';

export async function mobileDevice(hub: Hub, android: boolean) {
  const host = await currentMobileHost(hub);
  if (!host) return;
  const api = devicesApi(hub);
  const list = await api.deviceHosts();
  if (!list.ok) return;
  const matches = list.value.filter((row) => comparable(row.host) === comparable(host));
  const [match] = matches;
  if (matches.length !== 1 || !match) return;
  const result = await api.get(match.id);
  if (!result.ok || !result.value) return;
  const device = result.value;
  if (comparable(device.host) !== comparable(host) || device.ssh.enabled) return;
  if (android ? device.os !== 'ANDROID' : !['IPADOS', 'OTHER'].includes(device.os)) return;
  if (!['workstation', 'phone', 'tablet', 'local-server'].includes(device.kind)) return;
  return device;
}

export async function changeRole(hub: Hub, android: boolean, id: string, server: boolean) {
  const device = await mobileDevice(hub, android);
  if (!device || device.id !== id) return false;
  if (server && !await enableMobileMetrics(hub, device.host)) return false;
  if (!await hasMobileReporter(hub.address.origin, id)) return false;
  const kind = server ? 'local-server' : 'workstation';
  const tag = !android && device.os === 'OTHER' && !device.tags.includes('ios');
  const updated = await devicesApi(hub).update(id, { kind, ...(tag ? { tags: [...device.tags, 'ios'] } : {}) });
  return updated.ok && updated.value.kind === kind;
}
