import { SvelteMap } from 'svelte/reactivity';
import type { ApplyStatus, BackStatus } from '../api';

/** The receipt and any outstanding request live as long as the Compose launcher, even when its modal closes. */
export class RollbackAttempt {
  sending = $state(false);
  reading = $state(false);
  uncertain = $state(false);
  back = $state.raw<BackStatus | null>(null);
  problem = $state('');
  active = true;
}

export class Rollbacks {
  private readonly attempts = new SvelteMap<string, RollbackAttempt>();

  forApply(apply: ApplyStatus): RollbackAttempt {
    const key = JSON.stringify([apply.deviceId, apply.applicationId, apply.id]);
    let attempt = this.attempts.get(key);
    if (!attempt) {
      attempt = new RollbackAttempt();
      this.attempts.set(key, attempt);
    }
    return attempt;
  }

  clear(): void {
    for (const attempt of this.attempts.values()) attempt.active = false;
    this.attempts.clear();
  }
}
