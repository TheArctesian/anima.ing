import { devicesApi } from '$lib/devices/client';
import { graphql } from '$lib/hub/generated';
import type { Hub, HubResult } from '$lib/hub/hub';
import { linkApi, type LinkDevice } from '../api';

const CREATE_COMPUTER_INSTALL = graphql(`
  mutation CreateComputerInstall($name: String!) {
    createComputerInstall(name: $name) {
      invite
      claim
      expiresAt
    }
  }
`);

/** Shown once, works once, ends after ten minutes. Both parts are secrets: never logged, stored or announced (LOG-007). */
export interface ComputerInstall {
  /** Null when a computer with the name is on the link already. */
  readonly invite?: string | null;
  readonly claim: string;
  readonly expiresAt: string;
}

export interface CommandCalls {
  install(name: string): Promise<HubResult<ComputerInstall>>;
  linked(): Promise<HubResult<readonly LinkDevice[]>>;
  hosts(): Promise<HubResult<readonly string[]>>;
}

export function commandCalls(hub: Hub): CommandCalls {
  return {
    install: async (name) => {
      const made = await hub.request(CREATE_COMPUTER_INSTALL, { name });
      return made.ok ? { ok: true, value: made.value.createComputerInstall } : made;
    },
    linked: linkApi(hub).devices,
    hosts: devicesApi(hub).hosts,
  };
}
