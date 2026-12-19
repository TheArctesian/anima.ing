import type { HubResult } from '$lib/hub/hub';
import type { Machine, MachineUpdate, MachineUpdatesApi, Rollout, RolloutPlan, UpdateAutomatically, UpdateSetting, Updates, UpdateWindowInput } from './api';
import { afterEnd } from './rollout/rollout';

/**
 * What the hub says about the updates of its machines, as the Settings section and the banner read it (U7 of
 * daemon-and-hub-update-plan.md). The hub's `rollout` is null after the end, so the last one that this view saw is kept (ROL-039).
 */
export class MachineUpdates {
  updates = $state.raw<Updates | null>(null);
  machines = $state.raw<readonly Machine[]>([]);
  loadFailed = $state(false);
  /** The rollout that this view saw last and the hub no longer returns. */
  ended = $state.raw<Rollout | null>(null);
  #seen: Rollout | null = null;
  readonly #api: MachineUpdatesApi;

  constructor(api: MachineUpdatesApi) {
    this.#api = api;
  }

  /** The open rollout, or the one that ended. */
  readonly rollout = $derived(this.updates?.rollout ?? this.ended);
  readonly open = $derived(this.updates?.rollout ?? null);

  async load(): Promise<void> {
    const result = await this.#api.read();
    if (!result.ok) {
      this.loadFailed = true;
      return;
    }
    this.loadFailed = false;
    this.updates = result.value.updates;
    this.machines = result.value.machines;
    const open = result.value.updates.rollout;
    if (open !== null) {
      this.#seen = open;
      this.ended = null;
    } else if (this.#seen !== null) this.ended = afterEnd(this.#seen);
  }

  async #refreshAfter<T>(result: HubResult<T>): Promise<HubResult<T>> {
    if (result.ok) await this.load();
    return result;
  }

  async #changeRollout(result: HubResult<Rollout>): Promise<HubResult<Rollout>> {
    if (result.ok) {
      this.#seen = result.value;
      this.ended = null;
    }
    return this.#refreshAfter(result);
  }

  /** The steps that a start would keep now; a read, so it changes nothing here (OD-W72). */
  plan = async (version: string, firstDeviceId: string | null): Promise<HubResult<RolloutPlan>> => this.#api.plan(version, firstDeviceId);
  start = async (version: string, firstDeviceId: string | null): Promise<HubResult<Rollout>> => this.#changeRollout(await this.#api.start(version, firstDeviceId));
  pause = async (id: string, paused: boolean): Promise<HubResult<Rollout>> => this.#changeRollout(await this.#api.pause(id, paused));
  stop = async (id: string): Promise<HubResult<Rollout>> => this.#changeRollout(await this.#api.stop(id));
  rollBack = async (id: string): Promise<HubResult<Rollout>> => this.#changeRollout(await this.#api.rollBack(id));
  hold = async (deviceId: string, held: boolean): Promise<HubResult<MachineUpdate>> => this.#refreshAfter(await this.#api.hold(deviceId, held));
  tryAgain = async (deviceId: string): Promise<HubResult<MachineUpdate>> => this.#refreshAfter(await this.#api.tryAgain(deviceId));
  setSetting = async (automatically: UpdateAutomatically, window: UpdateWindowInput | null): Promise<HubResult<UpdateSetting>> =>
    this.#refreshAfter(await this.#api.setSetting(automatically, window));
}
