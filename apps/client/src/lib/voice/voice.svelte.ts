import type { Pane, TalkKey, VoiceResult, VoiceShell, VoiceStatus } from '$lib/desktop/voice/shell';
import type { HubResult } from '$lib/hub/hub';
import type { ModelCopy } from '$lib/model-copies/api';
import type { SpeechModel } from './api';
import { canTurnOn, hearingOf, problemText } from './voice';

const EVERY_MS = 2_000;
const NOT_HERE = 'This Mac is not a device of this hub yet. Add it on the Devices page first.';

/** "Talk from this Mac": the state of the shell and of the speech model, with one change at a time (VOC-046). */
export class VoiceControl {
  status = $state<VoiceStatus | null>(null);
  copy = $state.raw<ModelCopy | null>(null);
  device = $state<string | null>(null);
  busy = $state(false);
  problem = $state<string | null>(null);

  readonly hearing = $derived(hearingOf(this.copy));
  readonly ready = $derived(canTurnOn(this.status, this.hearing));

  constructor(
    private readonly shell: VoiceShell,
    private readonly model: SpeechModel,
  ) {}

  private take(result: VoiceResult): boolean {
    if (result.ok) this.status = result.status;
    else this.problem = problemText(result.problem);
    return result.ok;
  }

  private async find(): Promise<void> {
    const found = await this.model.find();
    if (!found.ok) {
      this.problem = found.error.message;
      return;
    }
    this.device = found.value.device;
    this.copy = found.value.copy;
  }

  private async change(work: () => Promise<unknown>): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    this.problem = null;
    try {
      await work();
    } finally {
      this.busy = false;
    }
  }

  async load(): Promise<void> {
    await Promise.all([this.shell.read().then((result) => this.take(result)), this.find()]);
  }

  /** Reads now, when the person comes back from System Settings, and while something moves. */
  watch(): () => void {
    void this.load();
    const back = (): void => {
      if (!this.busy) void this.load();
    };
    const timer = setInterval(() => {
      if (this.hearing.kind === 'moving' || this.status?.models?.speech.state === 'loading') back();
    }, EVERY_MS);
    window.addEventListener('focus', back);
    return () => {
      clearInterval(timer);
      window.removeEventListener('focus', back);
    };
  }

  download(): Promise<void> {
    return this.change(async () => {
      if (this.device === null) {
        this.problem = NOT_HERE;
        return;
      }
      this.taken(await this.model.download(this.device));
    });
  }

  private taken(result: HubResult<ModelCopy>): void {
    if (result.ok) this.copy = result.value;
    else this.problem = result.error.message;
  }

  askMicrophone(): Promise<void> {
    return this.change(async () => this.take(await this.shell.askMicrophone()));
  }

  turnOn(): Promise<void> {
    return this.change(async () => {
      const { copy, status } = this;
      if (copy === null || status === null) return;
      if (this.take(await this.shell.speechOn(copy.id))) this.take(await this.shell.talk(true, status.key));
    });
  }

  turnOff(): Promise<void> {
    return this.change(async () => this.take(await this.shell.talk(false, this.status?.key ?? 'option_space')));
  }

  chooseKey(key: TalkKey): Promise<void> {
    return this.change(async () => this.take(await this.shell.talk(this.status?.talk ?? false, key)));
  }

  /** Voice goes off first, because the daemon keeps a model that is in use. */
  removeModel(): Promise<void> {
    return this.change(async () => {
      const { copy, status } = this;
      if (copy === null) return;
      if (status?.talk === true && !this.take(await this.shell.talk(false, status.key))) return;
      const removed = await this.model.remove(copy.id);
      if (removed.ok) await this.find();
      else this.problem = removed.error.message;
    });
  }

  openSettings(pane: Pane): Promise<void> {
    return this.change(async () => {
      const problem = await this.shell.openSettings(pane);
      if (problem !== null) this.problem = problemText(problem);
    });
  }
}
