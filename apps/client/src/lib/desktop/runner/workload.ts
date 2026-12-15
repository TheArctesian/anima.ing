import { invoke } from '@tauri-apps/api/core';

export type Recipe = 'caddy' | 'valkey';
type Workload = Recipe | 'store' | 'sha256' | 'linux' | 'remote';
export type Action = Exclude<Workload, Recipe> | `${'start' | 'stop' | 'remove' | 'deploy'}-${Recipe}` | 'stop-linux' | 'apps' | 'status' | 'stop';
export interface Run {
  state: 'running' | 'paused' | 'starting' | 'stopping' | 'stopped' | 'failed';
  name: Workload | '';
  bundled?: Recipe[];
  installed?: Recipe[];
  remoteAvailable?: boolean;
  running?: Recipe[];
  changeFailed?: boolean;
  completed: number;
  linuxAvailable: boolean;
  linuxEnabled?: boolean;
}

export function androidWorkload(origin: string, action: Action): Promise<Run> {
  return invoke<Run>('android_workload', { origin, action });
}

export function iosJobs(origin: string, action: 'status' | 'start' | 'stop', device?: string): Promise<boolean> {
  return invoke<boolean>('ios_jobs', { origin, action, device });
}
