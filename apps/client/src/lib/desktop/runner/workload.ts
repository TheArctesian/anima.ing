import { invoke } from '@tauri-apps/api/core';

type Workload = 'store' | 'sha256' | 'linux';
export type Action = Workload | 'status' | 'stop';
export interface Run {
  state: 'running' | 'paused' | 'starting' | 'stopped' | 'failed';
  name: Workload | '';
  completed: number;
  linuxAvailable: boolean;
}

export function androidWorkload(origin: string, action: Action): Promise<Run> {
  return invoke<Run>('android_workload', { origin, action });
}
