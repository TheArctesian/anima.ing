import { graphql } from '$lib/hub/generated';

export const pending = graphql(`
    query PhoneCodeAttention {
      agentThreads(state: "needs_you", first: 10) {
        nodes { id }
      }
    }
  `);
