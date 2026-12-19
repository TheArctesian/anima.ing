import { graphql } from '$lib/hub/generated';
import type { MachineUpdatesQuery, RolloutPlanQuery, UpdateAutomatically, UpdateWindowInput } from '$lib/hub/generated/graphql';
import type { Hub, HubResult } from '$lib/hub/hub';

// The fragment is only read by codegen, which inlines it into the documents that spread it.
void graphql(`
  fragment RolloutFields on Rollout {
    id
    version
    startedAt
    automatic
    state
    firstDeviceId
    stoppedFor
    steps {
      devices
      startedAt
      goodAt
    }
  }
`);

// Own documents (U7 of daemon-and-hub-update-plan.md): the Updates group and the machines come in one read, so the list and the
// counts agree. 200 is the hub's page size.
const MACHINE_UPDATES = graphql(`
  query MachineUpdates {
    updates {
      hubVersion
      releases {
        version
        target
        restoreNeeded
      }
      versionsInUse {
        version
        machines
      }
      rollout {
        ...RolloutFields
      }
      setting {
        automatically
        window {
          days
          start
          hours
          timeZone
        }
      }
      releaseHost {
        at
        fault
        missing {
          version
          target
        }
      }
    }
    devices(first: 200) {
      edges {
        node {
          id
          name
          kind
          metricsSource
          metricsStale
          daemonVersion
          daemonBuild {
            versionKnown
            updater
          }
          update {
            state
            cause
            told
            available
            tries
            held
          }
        }
      }
    }
  }
`);

// The steps that a start would keep now, planned by the hub with the rule of startRollout (OD-W72 of daemon-and-hub-update-plan.md).
const ROLLOUT_PLAN = graphql(`
  query RolloutPlan($version: String!, $firstDeviceId: ID) {
    rolloutPlan(version: $version, firstDeviceId: $firstDeviceId) {
      version
      refusal
      steps {
        machines {
          deviceId
          deviceName
          connected
          hubComputer
        }
      }
    }
  }
`);

const START_ROLLOUT = graphql(`
  mutation StartRollout($version: String!, $firstDeviceId: ID) {
    startRollout(version: $version, firstDeviceId: $firstDeviceId) {
      ...RolloutFields
    }
  }
`);

const PAUSE_ROLLOUT = graphql(`
  mutation PauseRollout($id: ID!, $paused: Boolean!) {
    pauseRollout(id: $id, paused: $paused) {
      ...RolloutFields
    }
  }
`);

const STOP_ROLLOUT = graphql(`
  mutation StopRollout($id: ID!) {
    stopRollout(id: $id) {
      ...RolloutFields
    }
  }
`);

const ROLL_BACK_ROLLOUT = graphql(`
  mutation RollBackRollout($id: ID!) {
    rollBackRollout(id: $id) {
      ...RolloutFields
    }
  }
`);

const HOLD_DEVICE_UPDATE = graphql(`
  mutation HoldDeviceUpdate($deviceId: ID!, $held: Boolean!) {
    holdDeviceUpdate(deviceId: $deviceId, held: $held) {
      state
      cause
      told
      available
      tries
      held
    }
  }
`);

const TRY_DEVICE_UPDATE_AGAIN = graphql(`
  mutation TryDeviceUpdateAgain($deviceId: ID!) {
    tryDeviceUpdateAgain(deviceId: $deviceId) {
      state
      cause
      told
      available
      tries
      held
    }
  }
`);

const SET_UPDATE_SETTING = graphql(`
  mutation SetUpdateSetting($automatically: UpdateAutomatically!, $window: UpdateWindowInput) {
    setUpdateSetting(automatically: $automatically, window: $window) {
      automatically
      window {
        days
        start
        hours
        timeZone
      }
    }
  }
`);

export type Updates = MachineUpdatesQuery['updates'];
export type Rollout = NonNullable<Updates['rollout']>;
export type Machine = MachineUpdatesQuery['devices']['edges'][number]['node'];
export type MachineUpdate = NonNullable<Machine['update']>;
export type UpdateSetting = Updates['setting'];
export type UpdateWindow = NonNullable<UpdateSetting['window']>;
export type RolloutPlan = RolloutPlanQuery['rolloutPlan'];
export type { UpdateAutomatically, UpdateWindowInput };

export interface MachineUpdatesRead {
  readonly updates: Updates;
  readonly machines: readonly Machine[];
}

export interface MachineUpdatesApi {
  read(): Promise<HubResult<MachineUpdatesRead>>;
  plan(version: string, firstDeviceId: string | null): Promise<HubResult<RolloutPlan>>;
  start(version: string, firstDeviceId: string | null): Promise<HubResult<Rollout>>;
  pause(id: string, paused: boolean): Promise<HubResult<Rollout>>;
  stop(id: string): Promise<HubResult<Rollout>>;
  rollBack(id: string): Promise<HubResult<Rollout>>;
  hold(deviceId: string, held: boolean): Promise<HubResult<MachineUpdate>>;
  tryAgain(deviceId: string): Promise<HubResult<MachineUpdate>>;
  setSetting(automatically: UpdateAutomatically, window: UpdateWindowInput | null): Promise<HubResult<UpdateSetting>>;
}

function mapValue<T, U>(result: HubResult<T>, pick: (value: T) => U): HubResult<U> {
  return result.ok ? { ok: true, value: pick(result.value) } : result;
}

export function machineUpdatesApi(hub: Hub): MachineUpdatesApi {
  return {
    read: async () =>
      mapValue(await hub.request(MACHINE_UPDATES, {}), (value) => ({ updates: value.updates, machines: value.devices.edges.map((edge) => edge.node) })),
    plan: async (version, firstDeviceId) => mapValue(await hub.request(ROLLOUT_PLAN, { version, firstDeviceId }), (value) => value.rolloutPlan),
    start: async (version, firstDeviceId) => mapValue(await hub.request(START_ROLLOUT, { version, firstDeviceId }), (value) => value.startRollout),
    pause: async (id, paused) => mapValue(await hub.request(PAUSE_ROLLOUT, { id, paused }), (value) => value.pauseRollout),
    stop: async (id) => mapValue(await hub.request(STOP_ROLLOUT, { id }), (value) => value.stopRollout),
    rollBack: async (id) => mapValue(await hub.request(ROLL_BACK_ROLLOUT, { id }), (value) => value.rollBackRollout),
    hold: async (deviceId, held) => mapValue(await hub.request(HOLD_DEVICE_UPDATE, { deviceId, held }), (value) => value.holdDeviceUpdate),
    tryAgain: async (deviceId) => mapValue(await hub.request(TRY_DEVICE_UPDATE_AGAIN, { deviceId }), (value) => value.tryDeviceUpdateAgain),
    setSetting: async (automatically, window) =>
      mapValue(await hub.request(SET_UPDATE_SETTING, { automatically, window }), (value) => value.setUpdateSetting),
  };
}
