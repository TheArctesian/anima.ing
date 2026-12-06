import { graphql } from '$lib/hub/generated';
import type { CodeTestPhoneReceiptQuery } from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

const RECEIPT = graphql(`
  query CodeTestPhoneReceipt($id: ID!, $generation: Int!) {
    deviceLeasePhoneCleanupReceipt(id: $id, generation: $generation) {
      id
      removed { kind label }
    }
  }
`);

const CONFIRM = graphql(`
  mutation CodeConfirmTestPhoneReceipt($id: ID!, $generation: Int!, $receipt: ID!) {
    confirmDeviceLeasePhoneCleanup(id: $id, generation: $generation, receiptId: $receipt) { id generation }
  }
`);

interface Scope {
  readonly id: string;
  readonly generation: number;
}
export type TestPhoneReceipt = NonNullable<CodeTestPhoneReceiptQuery['deviceLeasePhoneCleanupReceipt']>;

export function phoneReceiptApi(hub: Hub) {
  return {
    read: ({ id, generation }: Scope) => hub.request(RECEIPT, { id, generation }),
    confirm: ({ id, generation }: Scope, receipt: string) => hub.request(CONFIRM, { id, generation, receipt }),
  };
}
