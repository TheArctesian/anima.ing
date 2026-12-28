import { cloud } from '$lib/desktop/link/exit';
import { read, write } from '../runtime/preferences';
import { rentals } from '../runtime/rentals';

/** The key that rents VPN exits. It is in the keychain of this computer, never on the hub, and no page can read it back. */
export class ExitKey {
  saved = $state(false);
  busy = $state(false);
  problem = $state('');

  constructor(private readonly origin: string) {
    this.saved = read(origin, '.vault') === 'yes';
  }

  /** An order that Anima must delete by itself needs the key until then. */
  get needed(): boolean {
    return rentals(this.origin).some((order) => order.onDisconnect || order.expiry > 0);
  }

  save(token: string): Promise<boolean> {
    return this.#change({ action: 'save-key', token }, true);
  }

  async forget(): Promise<boolean> {
    return !this.needed && this.#change({ action: 'forget-key' }, false);
  }

  async #change(request: Record<string, string>, saved: boolean): Promise<boolean> {
    this.busy = true;
    this.problem = '';
    try {
      await cloud({ ...request, vault: this.origin });
      this.saved = saved;
      write(this.origin, '.vault', saved ? 'yes' : '');
      return true;
    } catch {
      this.problem = 'Could not update the system credential store.';
      return false;
    } finally {
      this.busy = false;
    }
  }
}

const keys: Record<string, ExitKey> = {};

/** One for each hub, so that the VPN page and Integrations agree. */
export function exitKeyOf(origin: string): ExitKey {
  return (keys[origin] ??= new ExitKey(origin));
}
