import { containersApi } from '$lib/containers/api';
import { graphql } from '$lib/hub/generated';
import type { ApplicationRouteInput } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';
import type { ApplicationRoute } from '../api';
import { routeTargets, type MachineContainers, type RouteTarget } from './targets';

const ROUTE_MACHINES = graphql(`
  query RouteMachines {
    devices(first: 200) {
      edges {
        node {
          id
          name
          ssh {
            enabled
          }
        }
      }
    }
  }
`);

const ADD_APPLICATION_ROUTE = graphql(`
  mutation AddApplicationRoute($input: ApplicationRouteInput!) {
    addApplicationRoute(input: $input) {
      route {
        ...RouteFields
      }
      sameSiteAsHub
    }
  }
`);

export interface RouteTargets {
  readonly targets: readonly RouteTarget[];
  /** The machines whose containers the hub could not read now. */
  readonly unread: readonly string[];
}

export interface Added {
  readonly route: ApplicationRoute;
  /** The name and the hub share a domain (SF-227). */
  readonly sameSiteAsHub: boolean;
}

export interface AddCalls {
  /** The applications that Anima installed, from the containers of each machine with SSH on (task H6). */
  targets(): Promise<HubResult<RouteTargets>>;
  /** A person with a login or browser token; the second factor of the account on a hub that a person hosts (SF-232, R-430). */
  add(input: ApplicationRouteInput): Promise<HubResult<Added>>;
}

export function addApi(hub: Pick<Hub, 'request'>): AddCalls {
  return {
    targets: async () => {
      const machines = await hub.request(ROUTE_MACHINES, {});
      if (!machines.ok) return machines;
      const read = await Promise.all(
        machines.value.devices.edges
          .filter(({ node }) => node.ssh.enabled)
          .map(async ({ node }) => ({ node, result: await containersApi(hub, node.id).list() })),
      );
      const found: MachineContainers[] = read.flatMap(({ node, result }) => (result.ok ? [{ id: node.id, name: node.name, containers: result.value }] : []));
      const unread = read.filter(({ result }) => !result.ok).map(({ node }) => node.name);
      return { ok: true, value: { targets: routeTargets(found), unread } };
    },
    add: async (input) => {
      const result = await hub.request(ADD_APPLICATION_ROUTE, { input });
      return result.ok ? { ok: true, value: result.value.addApplicationRoute } : result;
    },
  };
}
