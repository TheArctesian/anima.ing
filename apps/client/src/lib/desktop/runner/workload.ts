import { invoke } from '@tauri-apps/api/core';

export type Recipe = 'caddy' | 'valkey';
type Workload = Recipe | 'store' | 'sha256' | 'linux' | 'remote';
export type Action = Exclude<Workload, Recipe> | `${'start' | 'remove' | 'deploy'}-${Recipe}` | 'apps' | 'status' | 'stop';
export interface Run {
  state: 'running' | 'paused' | 'starting' | 'stopping' | 'stopped' | 'failed';
  name: Workload | '';
  bundled?: Recipe[];
  installed?: Recipe[];
  remoteAvailable?: boolean;
  remoteApp?: Recipe | '';
  completed: number;
  linuxAvailable: boolean;
}

export function androidWorkload(origin: string, action: Action): Promise<Run> {
  return invoke<Run>('android_workload', { origin, action });
}
