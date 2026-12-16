import type { HubError, HubResult } from '$lib/hub/hub';
import type { CopyCalls, FoundModel, KeepJob, ModelCopy, ModelScan, PullChoices, RuntimeCombination } from '../api';
import { copy, COPIES, GIB } from '../fixtures/copies';

export { copy, COPIES } from '../fixtures/copies';

// Test support: copies in the hub's shape, and calls that answer with them and record what the section asked.

export function found(change: Partial<FoundModel> & Pick<FoundModel, 'found'>): FoundModel {
  return {
    place: { kind: 'MACHINE', id: 'm-pop', name: 'pop-os' },
    tool: 'OLLAMA',
    name: 'qwen3:8b',
    format: 'GGUF',
    fileCount: 1,
    sizeBytes: 5 * GIB, speed: null,
    usable: true,
    readAt: '2026-11-23T10:00:00Z',
    ...change,
  };
}

export const FOUND: readonly FoundModel[] = [
  found({ found: 'a'.repeat(64) }),
  found({ found: 'b'.repeat(64), tool: 'HUGGINGFACE', name: 'Qwen/Qwen3-8B/model.safetensors', format: 'SAFETENSORS', usable: false }),
];

export const CHOICES: PullChoices = {
  machines: [
    { id: 'm-nas', name: 'nas', stop: 'QUIET_HOURS' },
    { id: 'm-new', name: 'new', stop: 'NO_SWITCH' },
    { id: 'm-pop', name: 'pop-os', stop: null },
  ],
  variants: [{ address: 'qwen3:8b-q4_k_m', sizeBytes: 5 * GIB }],
};

const ok = <T>(value: T): Promise<HubResult<T>> => Promise.resolve({ ok: true, value });
const refused = <T>(error: HubError): Promise<HubResult<T>> => Promise.resolve({ ok: false, error });

export interface FakeCopies extends CopyCalls {
  copies: ModelCopy[];
  foundModels: FoundModel[];
  readonly finds: string[];
  readonly scansRead: string[];
  readonly scanStates: Record<string, ModelScan['state']>;
  readonly uses: [string, string][];
  readonly pulls: [string, string][];
  readonly removals: string[];
  readonly keeps: [string, boolean, number | null][];
  readonly validations: string[];
  combinations: RuntimeCombination[];
  /** The answer of the next Pin or Unpin; the default is a job. */
  keepJobResult: KeepJob | null;
  keepJobError: HubError | null;
  readonly keepJobs: string[];
  keepFails: HubError | null;
  listAsked: number;
  /** The answer of the next pull and removal; the default is a new copy and REMOVING. */
  pullFails: HubError | null;
  removeAnswer: HubResult<ModelCopy | null> | null;
}

function useFound(fake: FakeCopies, deviceId: string, key: string): Promise<HubResult<ModelCopy>> {
  fake.uses.push([deviceId, key]);
  const model = fake.foundModels.find((each) => each.found === key);
  if (model === undefined) return refused({ code: 'NOT_FOUND', message: 'The last model report of that machine lists no such model.' });
  return ok(copy({ id: `c-${key.slice(0, 4)}`, place: model.place, address: model.name, origin: 'FOUND', quantisation: '', repository: 'ollama', state: 'QUEUED' }));
}

export function fakeCopies(): FakeCopies {
  const fake: FakeCopies = {
    copies: [...COPIES],
    foundModels: [...FOUND],
    finds: [],
    scansRead: [],
    scanStates: {},
    uses: [],
    pulls: [],
    removals: [],
    keeps: [],
    validations: [],
    combinations: [],
    keepFails: null,
    keepJobResult: null,
    keepJobError: null,
    keepJobs: [],
    listAsked: 0,
    pullFails: null,
    removeAnswer: null,
    list: () => {
      fake.listAsked += 1;
      return ok(fake.copies);
    },
    choices: () => ok(CHOICES),
    pull: (deviceId, address) => {
      fake.pulls.push([deviceId, address]);
      if (fake.pullFails !== null) return refused(fake.pullFails);
      return ok(copy({ id: `c-${deviceId}-new`, place: { kind: 'MACHINE', id: deviceId, name: deviceId }, address, state: 'QUEUED' }));
    },
    found: () => ok(fake.foundModels),
    find: (deviceId) => {
      fake.finds.push(deviceId);
      return ok(`job-${deviceId}`);
    },
    scanTargets: () => ok(CHOICES.machines.filter((machine) => machine.stop !== 'NO_SWITCH')),
    scan: (id) => {
      fake.scansRead.push(id);
      const state = fake.scanStates[id] ?? 'QUEUED';
      return ok({ id, state, type: 'model_report', endedAt: state === 'DONE' ? '2026-12-11T00:00:00Z' : null });
    },
    use: (deviceId, key) => useFound(fake, deviceId, key),
    validate: (id) => {
      fake.validations.push(id);
      return ok({ id, state: 'VALIDATING' as const, reason: null });
    },
    combination: (id, deviceId) => ok(fake.combinations.find((value) => value.copyId === id && value.deviceId === deviceId) ?? null),
    keep: (id, pinned, idleSeconds) => {
      fake.keeps.push([id, pinned, idleSeconds]);
      return fake.keepFails === null ? ok(`job-keep-${id}`) : refused(fake.keepFails);
    },
    keepJob: (id) => {
      fake.keepJobs.push(id);
      return fake.keepJobError === null ? ok(fake.keepJobResult) : refused(fake.keepJobError);
    },
    remove: (id) => removeCopy(fake, id),
  };
  return fake;
}

function removeCopy(fake: FakeCopies, id: string): Promise<HubResult<ModelCopy | null>> {
  fake.removals.push(id);
  if (fake.removeAnswer !== null) return Promise.resolve(fake.removeAnswer);
  const found = fake.copies.find((each) => each.id === id);
  return found === undefined ? refused({ code: 'NOT_FOUND', message: 'No such model copy.' }) : ok({ ...found, state: 'REMOVING' as const, progress: null });
}
