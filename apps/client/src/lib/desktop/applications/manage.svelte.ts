import type { ThisComputerShell } from '$lib/desktop/daemon/shell';
import { readManageApplications, turnManageApplications, type ApplicationsState, type ApplicationsTurn } from './applications';

export interface ApplicationsCalls {
  readonly read: () => Promise<ApplicationsState | null>;
  readonly turn: (on: boolean) => Promise<ApplicationsTurn>;
}

const SHELL_CALLS: ApplicationsCalls = { read: readManageApplications, turn: turnManageApplications };

/** The switch of the device's Settings, shown only for this computer on Linux, where the applications program runs (task H32). */
export class ManageApplications {
  /** `null` while it is not known, and for each other device. */
  state = $state<ApplicationsState | null>(null);
  busy = $state(false);
  message = $state<string | null>(null);

  /** Counts disposals, so an answer that arrives after the section closed changes nothing. */
  private epoch = 0;

  constructor(
    private readonly shell: Pick<ThisComputerShell, 'ownsHost'> | null,
    private readonly device: { readonly host: string; readonly os: string },
    private readonly calls: ApplicationsCalls = SHELL_CALLS,
  ) {}

  async check(): Promise<void> {
    if (this.shell === null || this.device.os !== 'LINUX') return;
    const epoch = this.epoch;
    const here = await this.shell.ownsHost(this.device.host);
    if (epoch !== this.epoch || !here) return;
    const state = await this.calls.read();
    if (epoch === this.epoch) this.state = state;
  }

  /** True when the switch now has the asked value. */
  async turn(on: boolean): Promise<boolean> {
    if ((this.state !== 'on' && this.state !== 'off') || this.busy) return false;
    const epoch = this.epoch;
    this.busy = true;
    this.message = null;
    const done = await this.calls.turn(on);
    if (epoch !== this.epoch) return false;
    this.busy = false;
    if (!done.ok) {
      this.message = done.message;
      return false;
    }
    this.state = done.on ? 'on' : 'off';
    return done.on === on;
  }

  dispose(): void {
    this.epoch += 1;
  }
}
