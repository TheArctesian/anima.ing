import { graphql } from '$lib/hub/generated';
import type { CodeEnrolledTestPhonesQuery } from '$lib/hub/generated/graphql';
import type { Hub } from '$lib/hub/hub';

const INDEX = graphql(`
  query CodeEnrolledTestPhones {
    enrolledTestPhones { id nodeId platform }
  }
`);

const ENROLL = graphql(`
  mutation CodeEnrollTestPhone($input: EnrollTestPhoneInput!) {
    enrollTestPhone(input: $input) { id nodeId platform }
  }
`);

const REMOVE = graphql(`
  mutation CodeRemoveTestPhone($id: ID!) {
    removeTestPhone(id: $id)
  }
`);

export type TestPhone = CodeEnrolledTestPhonesQuery['enrolledTestPhones'][number];

export function enrolledTestPhones(hub: Hub) {
  return {
    read: () => hub.request(INDEX, {}),
    enroll: (nodeId: string, selection: string, requestId: string) =>
      hub.request(ENROLL, { input: { nodeId, selection, requestId } }),
    remove: (id: string) => hub.request(REMOVE, { id }),
  };
}
