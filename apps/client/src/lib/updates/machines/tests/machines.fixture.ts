import type { TypedDocumentNode } from '@graphql-typed-document-node/core';
import { print } from 'graphql';
import { flushSync } from 'svelte';
import type { Hub, HubError, HubResult } from '$lib/hub/hub';
import type { Machine, MachineUpdate, Rollout, RolloutPlan, Updates } from '../api';

export const NOW = new Date('2026-12-18T10:00:00Z');

export function update(state: MachineUpdate['state'], extra: Partial<MachineUpdate> = {}): MachineUpdate {
  return { state, cause: null, told: null, available: null, tries: null, held: false, ...extra };
}

/** `more` changes the update of the machine; spread the result to change another field. */
export function machine(id: string, name: string, state: MachineUpdate['state'], more: Partial<MachineUpdate> = {}): Machine {
  const available = state === 'AVAILABLE' ? '0.2.5' : null;
  return {
    id,
    name,
    kind: 'server',
    metricsSource: 'DAEMON',
    metricsStale: false,
    daemonVersion: '0.2.4',
    daemonBuild: { versionKnown: true, updater: 'UNIT' },
    update: update(state, { available, ...more }),
  };
}

export function rollout(extra: Partial<Rollout> = {}): Rollout {
  return {
    id: 'r1',
    version: '0.2.5',
    startedAt: '2026-12-18T09:00:00Z',
    automatic: false,
    state: 'RUNNING',
    firstDeviceId: 'a',
    stoppedFor: null,
    steps: [
      { devices: ['a'], startedAt: '2026-12-18T09:00:00Z', goodAt: '2026-12-18T09:05:00Z' },
      { devices: ['b', 'c'], startedAt: null, goodAt: null },
    ],
    ...extra,
  };
}

export const FIXTURE_UPDATES: Updates = {
  hubVersion: '0.2.5',
  releases: [{ version: '0.2.5', target: 'linux-x86_64', restoreNeeded: false }],
  versionsInUse: [
    { version: '0.2.4', machines: 5 },
    { version: '0.2.3', machines: 2 },
  ],
  rollout: null,
  setting: { automatically: 'MACHINES_AND_HUB', window: null },
  releaseHost: { at: '2026-12-18T08:00:00Z', fault: null, missing: [] },
};

export const FIXTURE_MACHINES: readonly Machine[] = [
  machine('a', 'alpha', 'AVAILABLE'),
  machine('b', 'bravo', 'AVAILABLE'),
  { ...machine('c', 'charlie', 'AVAILABLE'), metricsStale: true },
  { ...machine('h', 'hub-box', 'AVAILABLE'), kind: 'hub' },
  machine('d', 'delta', 'UP_TO_DATE'),
  { ...machine('x', 'no-daemon', 'UP_TO_DATE'), update: null },
];

export type Operation =
  | 'MachineUpdates'
  | 'RolloutPlan'
  | 'StartRollout'
  | 'PauseRollout'
  | 'StopRollout'
  | 'RollBackRollout'
  | 'HoldDeviceUpdate'
  | 'TryDeviceUpdateAgain'
  | 'SetUpdateSetting';

export interface SentRequest {
  readonly operation: string;
  readonly variables: unknown;
}

export const ok = <T>(value: T): HubResult<T> => ({ ok: true, value });

export function failure(code: HubError['code'], message = 'hub text'): HubResult<never> {
  return { ok: false, error: { code, message, fields: [] } as HubError };
}

/** The read: the Updates group and the devices in one answer. */
export const read = (updates: Partial<Updates> = {}, machines: readonly Machine[] = FIXTURE_MACHINES) =>
  ok({ updates: { ...FIXTURE_UPDATES, ...updates }, devices: { edges: machines.map((node) => ({ node })) } });

/** An answer, or one made from the variables of the request, now or later. */
export type Answer = HubResult<unknown> | ((variables: Readonly<Record<string, unknown>>) => HubResult<unknown> | Promise<HubResult<unknown>>);

export function fakeHub(answers: Partial<Record<Operation, Answer>>): { hub: Hub; sent: SentRequest[] } {
  const sent: SentRequest[] = [];
  const hub = {
    request: (document: TypedDocumentNode, variables: Readonly<Record<string, unknown>>) => {
      const operation = /(?:mutation|query) (\w+)/.exec(print(document))?.[1] ?? '';
      sent.push({ operation, variables });
      const answer = answers[operation as Operation] ?? failure('unreachable');
      return Promise.resolve(typeof answer === 'function' ? answer(variables) : answer);
    },
  } as unknown as Hub;
  return { hub, sent };
}

type PlannedMachine = RolloutPlan['steps'][number]['machines'][number];

/** A machine of a planned step; `extra` sets `connected: false` or `hubComputer: true`. */
export const planned = (id: string, name: string, extra: Partial<PlannedMachine> = {}): PlannedMachine => ({
  deviceId: id,
  deviceName: name,
  connected: true,
  hubComputer: false,
  ...extra,
});

/** The hub's plan of 0.2.5: each step with its machines. */
export const plan = (steps: readonly (readonly PlannedMachine[])[], refusal: RolloutPlan['refusal'] = null) =>
  ok({ rolloutPlan: { version: '0.2.5', refusal, steps: steps.map((machines) => ({ machines })) } });

export async function settled(): Promise<void> {
  await new Promise((resolve) => setTimeout(resolve, 0));
  flushSync();
}
