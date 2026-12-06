import type { ApplicationRouteInput } from '$lib/hub/generated/graphql';
import type { HubError, HubResult } from '$lib/hub/hub';
import { route } from '../../tests/routes.fixture';
import type { AddCalls, Added, RouteTargets } from '../api';
import type { RouteTarget } from '../targets';

export const WIKI: RouteTarget = { key: 'app-wiki@device-nas', applicationId: 'app-wiki', deviceId: 'device-nas', machine: 'nas', name: 'Wiki.js', ports: [{ port: 3000, transport: 'tcp' }] };
export const MAIL: RouteTarget = {
  key: 'app-mail@device-atlas',
  applicationId: 'app-mail',
  deviceId: 'device-atlas',
  machine: 'atlas',
  name: 'Stalwart Mail',
  ports: [
    { port: 993, transport: 'tcp' },
    { port: 8080, transport: 'tcp' },
  ],
};
export const VPN: RouteTarget = { key: 'app-vpn@device-atlas', applicationId: 'app-vpn', deviceId: 'device-atlas', machine: 'atlas', name: 'WireGuard', ports: [{ port: 51820, transport: 'udp' }] };

export interface FakeAdd extends AddCalls {
  sent: ApplicationRouteInput[];
  targetsAnswer: RouteTargets;
  targetsFail?: HubError;
  addFails?: HubError;
  sameSiteAsHub: boolean;
}

export function fakeAdd(): FakeAdd {
  const calls: FakeAdd = {
    sent: [],
    targetsAnswer: { targets: [MAIL, WIKI, VPN], unread: [] },
    sameSiteAsHub: false,
    targets(): Promise<HubResult<RouteTargets>> {
      return Promise.resolve(calls.targetsFail === undefined ? { ok: true, value: calls.targetsAnswer } : { ok: false, error: calls.targetsFail });
    },
    add(input: ApplicationRouteInput): Promise<HubResult<Added>> {
      calls.sent.push(input);
      if (calls.addFails !== undefined) return Promise.resolve({ ok: false, error: calls.addFails });
      const added = route({ id: 'route-new', name: input.name, kind: input.kind ?? 'WEB', access: input.access ?? 'PRIVATE', applicationId: input.applicationId, deviceId: input.deviceId, port: input.port ?? null, listenPort: input.listenPort ?? null, protocol: input.protocol ?? null, redirectTo: input.redirectTo ?? null, proof: 'WAITING', waitsFor: 'PROOF', certificateNotAfter: null });
      return Promise.resolve({ ok: true, value: { route: added, sameSiteAsHub: calls.sameSiteAsHub } });
    },
  };
  return calls;
}
