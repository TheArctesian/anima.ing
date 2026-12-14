import { graphql } from '$lib/hub/generated';
import type { HostingModelEndpointQuery } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

const MACHINES = graphql(`
  query HostingModelEndpointMachines {
    devicePolicies { device { id name } }
  }
`);

const ENDPOINT = graphql(`
  query HostingModelEndpoint($device: ID!, $target: String!) {
    device(id: $device) { id name os }
    libraryModel(name: $target) { name aliases variants { tag address } }
    modelAddressModels {
      id
      anima {
        alias
        variants { tag copies { node { id } load } }
      }
    }
  }
`);

export interface EndpointMachine {
  readonly id: string;
  readonly name: string;
}
export interface EndpointReading {
  readonly device: NonNullable<HostingModelEndpointQuery['device']>;
  readonly model: string;
  readonly aliases: readonly string[];
  readonly catalogueLoads: readonly (string | null)[];
}

export interface EndpointCalls {
  machines(): Promise<HubResult<readonly EndpointMachine[]>>;
  read(device: string, address: string): Promise<HubResult<EndpointReading>>;
}

export function endpointApi(hub: Pick<Hub, 'request'>): EndpointCalls {
  return {
    machines: async () => {
      const result = await hub.request(MACHINES, {});
      if (!result.ok) return result;
      const machines = result.value.devicePolicies.map(({ device }) => device);
      return { ok: true, value: machines.toSorted((a, b) => a.name.localeCompare(b.name) || a.id.localeCompare(b.id)) };
    },
    read: async (deviceId, address) => {
      const result = await hub.request(ENDPOINT, { device: deviceId, target: address });
      if (!result.ok) return result;
      const { device, libraryModel, modelAddressModels } = result.value;
      const variant = libraryModel?.variants.find((item) => item.address === address);
      if (device?.id !== deviceId || libraryModel === null || variant === undefined) {
        return { ok: false, error: { code: 'NOT_FOUND', message: 'The selected machine or variant is unavailable.' } };
      }
      const entry = modelAddressModels.find((item) => item.id === libraryModel.name && item.anima.alias === null);
      const copies = entry?.anima.variants.find((item) => item.tag === variant.tag)?.copies ?? [];
      const catalogueLoads = copies.filter((copy) => copy.node.id === deviceId).map((copy) => copy.load);
      return { ok: true, value: { device, model: libraryModel.name, aliases: libraryModel.aliases, catalogueLoads } };
    },
  };
}
