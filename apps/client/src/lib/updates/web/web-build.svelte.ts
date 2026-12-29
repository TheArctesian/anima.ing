import { buildChanged, hiddenCheckDue, mayReloadByItself, noticeText } from './reload-rule';
import type { TypedText } from './typed-text';

/** Everything outside the page that the watch touches, so a test gives its own (UPD-016). */
export interface WebBuildPorts {
  /** The name of the build of this page. */
  readonly own: string;
  readonly served: () => Promise<string | null>;
  readonly document: Document;
  readonly window: Window;
  readonly typed: TypedText;
  readonly liveSessions: () => boolean;
  readonly now: () => number;
  /** Opens the same address again, so the page loads the new build. */
  readonly reload: () => void;
  readonly repeat: (run: () => void, ms: number) => () => void;
}

const SELF_RELOAD_CHECK_MS = 60 * 1000;

/** Offers the new build to a web page and, when the person does nothing, reloads a hidden idle page (UPD-016, R-895). */
export class WebBuild {
  /** The build the hub serves when it differs from this page's build. */
  offered = $state<string | null>(null);
  #closedFor = $state<string | null>(null);
  readonly #ports: WebBuildPorts;
  #hiddenSince: number | null = null;
  #checking = false;
  #lastCheckAt: number | null = null;

  constructor(ports: WebBuildPorts) {
    this.#ports = ports;
  }

  get notice(): string | null {
    return this.offered === null || this.offered === this.#closedFor ? null : noticeText(this.offered);
  }

  /** Hiding the offer leaves the idle reload safeguards unchanged. */
  close(): void {
    this.#closedFor = this.offered;
  }

  reload(): void {
    this.#ports.reload();
  }

  /** Checks when the page comes to the front, when the network comes back, when a file of the page does not load and every 15 minutes while hidden. */
  start(): () => void {
    const { document, window } = this.#ports;
    this.#hiddenSince = document.hidden ? this.#ports.now() : null;
    const onVisibility = (): void => {
      if (document.hidden) {
        this.#hiddenSince ??= this.#ports.now();
      } else {
        this.#hiddenSince = null;
        void this.check();
      }
    };
    const onOnline = (): void => void this.check();
    const onFileFailure = (event: Event): void => {
      if (event.target instanceof HTMLScriptElement || event.target instanceof HTMLLinkElement) void this.check();
    };
    document.addEventListener('visibilitychange', onVisibility);
    window.addEventListener('online', onOnline);
    window.addEventListener('error', onFileFailure, true);
    window.addEventListener('vite:preloadError', onOnline);
    const stopRepeat = this.#ports.repeat(() => {
      void this.#whileHidden();
    }, SELF_RELOAD_CHECK_MS);
    return () => {
      document.removeEventListener('visibilitychange', onVisibility);
      window.removeEventListener('online', onOnline);
      window.removeEventListener('error', onFileFailure, true);
      window.removeEventListener('vite:preloadError', onOnline);
      stopRepeat();
    };
  }

  async check(): Promise<void> {
    if (this.#checking) return;
    this.#checking = true;
    this.#lastCheckAt = this.#ports.now();
    try {
      const served = await this.#ports.served();
      this.offered = buildChanged(this.#ports.own, served) ? served : null;
    } finally {
      this.#checking = false;
    }
  }

  /** Each minute of a hidden page: ask for the build every 15 minutes (R-896), then reload when the rule allows. */
  async #whileHidden(): Promise<void> {
    if (hiddenCheckDue(this.#hiddenSince, this.#lastCheckAt, this.#ports.now())) await this.check();
    this.#reloadWhenIdle();
  }

  #reloadWhenIdle(): void {
    const facts = {
      offered: this.offered,
      hiddenSince: this.#hiddenSince,
      liveSessions: this.#ports.liveSessions(),
      unsavedText: this.#ports.typed.held(),
    };
    if (mayReloadByItself(facts, this.#ports.now())) this.#ports.reload();
  }
}
