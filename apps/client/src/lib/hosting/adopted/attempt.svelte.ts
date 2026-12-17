import type { AdoptedStatus } from './api';

/** Only the current inventory keeps a receipt, never the approval dialog or a new action. */
export class AdoptedAttempt {
  status = $state.raw<AdoptedStatus | null>(null);
  problem = $state('');
  sending = $state(false);
  reading = $state(false);
}
