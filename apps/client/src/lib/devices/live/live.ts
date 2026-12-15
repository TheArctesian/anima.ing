import { checksApi, type NewHeartbeat } from '$lib/checks/api';
import type { Hub, HubError } from '$lib/hub/hub';
import type { ReadingsChange, StatusChange } from '../api';
import { devicesApi } from '../client';
import type { DeviceWrite } from './api';

export interface LiveListeners {
  onStatus: (change: StatusChange) => void;
  onReadings?: (change: ReadingsChange) => void;
  onBeat: (added: NewHeartbeat) => void;
  onWrite?: (write: DeviceWrite) => void;
  onError: (error: HubError) => void;
}

export function watchLive(hub: Hub, listeners: LiveListeners): () => void {
  const { onReadings, onWrite } = listeners;
  const stops = [
    devicesApi(hub).watchStatus({
      next: listeners.onStatus,
      error: listeners.onError,
      complete: () => undefined,
    }),
    ...(onReadings === undefined
      ? []
      : [devicesApi(hub).watchReadings({ next: onReadings, error: listeners.onError, complete: () => undefined })]),
    ...(onWrite === undefined ? [] : [devicesApi(hub).watchWrites({ next: onWrite, error: listeners.onError, complete: () => undefined })]),
    checksApi(hub).watchHeartbeats({
      next: listeners.onBeat,
      error: listeners.onError,
      complete: () => undefined,
    }),
  ];
  return () => {
    for (const stop of stops) stop();
  };
}
