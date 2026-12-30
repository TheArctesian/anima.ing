import type { HubError, HubResult } from '$lib/hub/hub';
import type { DaemonEnrolment, DaemonStatusView, metricsApi } from '$lib/metrics/api';
import { clearTime, secondsLeft } from './countdown';

export type DaemonCalls = Pick<ReturnType<typeof metricsApi>, 'daemonStatus' | 'enrolDaemon' | 'revokeDaemonToken' | 'watch'>;

export interface ClipboardSink {
  writeText: (text: string) => Promise<void>;
}

export interface PanelEnv {
  readonly now: () => Date;
  readonly clipboard: ClipboardSink;
  readonly later: (run: () => void, milliseconds: number) => () => void;
}

const COPIED_MS = 4000;
/** One second past the time after which the hub calls the metrics stale (MET-018). */
const QUIET_MS = 31_000;

/** `count` makes each copy a new announcement. */
export interface CopyOutcome {
  readonly text: string;
  readonly ok: boolean;
  readonly count: number;
}

/** MET-018, MET-019: the enrolment code lives only in this object and never reaches storage, the URL or a log (LOG-007). */
export class DaemonInstall {
  code = $state<string | null>(null);
  left = $state(0);
  expired = $state(false);
  busy = $state(false);
  error = $state<HubError | null>(null);
  copied = $state<CopyOutcome | null>(null);
  status = $state<DaemonStatusView | null>(null);
  statusError = $state<HubError | null>(null);
  /** The source stays DAEMON, stale, until it enrols again (R-092 D-7). */
  revoked = $state(false);
  /** From an install on this computer until its first readings (MET-024). */
  waiting = $state(false);

  private expiresAt: string | null = null;
  private epoch = 0;
  private statusEpoch = 0;
  private copies = 0;
  private cancelCopied: () => void = () => undefined;
  private cancelQuiet: () => void = () => undefined;
  private following = false;

  constructor(
    private readonly calls: DaemonCalls,
    private readonly deviceId: string,
    private readonly env: PanelEnv,
  ) {}

  /** Asks the hub for a fresh code (MET-012). */
  async makeCode(): Promise<void> {
    // A second code voids the first (K8 Section 3), so a request in flight is never doubled.
    if (this.busy) return;
    this.clear();
    const epoch = this.epoch;
    this.busy = true;
    const result = await this.calls.enrolDaemon(this.deviceId);
    if (epoch !== this.epoch) return;
    this.busy = false;
    if (!result.ok) {
      this.error = result.error;
      return;
    }
    this.revoked = false;
    this.show(result.value);
  }

  private show({ code, expiresAt }: DaemonEnrolment): void {
    this.expiresAt = clearTime(expiresAt, this.env.now());
    this.code = code;
    this.tick();
  }

  tick(): void {
    if (this.expiresAt === null) return;
    this.left = secondsLeft(this.expiresAt, this.env.now());
    if (this.left > 0) return;
    this.clear();
    this.expired = true;
    void this.loadStatus();
  }

  /** The code may have been used, so the daemon state is read again. */
  close(): void {
    this.clear();
    void this.loadStatus();
  }

  clear(): void {
    this.epoch += 1;
    this.code = null;
    this.expiresAt = null;
    this.left = 0;
    this.expired = false;
    this.busy = false;
    this.error = null;
    this.forgetCopy();
  }

  async copy(text: string): Promise<void> {
    let ok = true;
    try {
      await this.env.clipboard.writeText(text);
    } catch {
      ok = false;
    }
    this.copies += 1;
    this.copied = { text, ok, count: this.copies };
    this.cancelCopied();
    this.cancelCopied = this.env.later(() => {
      this.copied = null;
    }, COPIED_MS);
  }

  private forgetCopy(): void {
    this.cancelCopied();
    this.copied = null;
  }

  /** The readings themselves keep the state current, with no polling (MET-024). Returns what stops it. */
  follow(): () => void {
    this.following = true;
    this.awaitQuiet();
    const stop = this.calls.watch(this.deviceId, {
      next: ({ at }) => { this.heard(at); },
      error: () => undefined,
      complete: () => undefined,
    });
    return () => {
      this.following = false;
      stop();
      this.cancelQuiet();
    };
  }

  private heard(at: string): void {
    const came = this.waiting || this.status === null || this.status.metricsStale;
    this.waiting = false;
    this.revoked = false;
    if (this.status !== null) this.status = { ...this.status, metricsStale: false, lastAt: at };
    this.awaitQuiet();
    // A daemon that came back can be a different version (R-122).
    if (came) void this.loadStatus();
  }

  /** After a silence the hub says whether the metrics are stale: a lost connection of this page is silent too. */
  private awaitQuiet(): void {
    this.cancelQuiet();
    if (!this.following) return;
    this.cancelQuiet = this.env.later(() => void this.loadStatus(), QUIET_MS);
  }

  /** The shell installed the daemon; its first readings are on their way. */
  installedHere(): void {
    this.waiting = true;
    void this.loadStatus();
  }

  async loadStatus(): Promise<void> {
    this.statusEpoch += 1;
    const epoch = this.statusEpoch;
    const result = await this.calls.daemonStatus(this.deviceId);
    if (epoch !== this.statusEpoch) return;
    this.statusError = result.ok ? null : result.error;
    this.status = result.ok ? result.value : null;
    if (!result.ok || result.value === null) return;
    if (result.value.metricsStale) {
      this.waiting = false;
      return;
    }
    this.revoked = false;
    this.awaitQuiet();
  }

  /** Revokes the token once the operator confirmed. */
  async revoke(): Promise<HubResult<DaemonStatusView>> {
    const result = await this.calls.revokeDaemonToken(this.deviceId);
    if (result.ok) {
      this.statusEpoch += 1;
      this.status = result.value;
      this.statusError = null;
      this.revoked = true;
      this.waiting = false;
    }
    return result;
  }
}
