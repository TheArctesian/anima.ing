import type { HubResult } from '$lib/hub/hub';

/** What a form sends to the hub: busy until the answer comes, and then the words of a refusal. */
export class Sending {
  busy = $state(false);
  failure = $state('');

  /** A second press before the answer sends nothing. */
  async run(send: () => Promise<HubResult<unknown>>): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    this.failure = '';
    const answer = await send();
    this.busy = false;
    if (!answer.ok) this.failure = answer.error.message;
  }
}
