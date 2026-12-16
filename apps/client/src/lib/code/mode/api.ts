import { graphql } from '$lib/hub/generated';
import type { Hub } from '$lib/hub/hub';

const CATALOG = graphql(`
  query ChatCatalog {
    modelAddressModels { id }
  }
`);

export async function catalog(hub: Pick<Hub, 'request'>): Promise<readonly { id: string }[]> {
  const result = await hub.request(CATALOG, {});
  return result.ok ? result.value.modelAddressModels : [];
}
