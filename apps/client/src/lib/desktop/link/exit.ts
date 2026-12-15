import { invoke, isTauri } from '@tauri-apps/api/core';
import { isMobile } from '$lib/platform/mobile';

export interface ExitOptions {
  node: string;
  target: string;
  hub: string;
  caller: string;
  session: string;
  killSwitch: boolean;
  autoReconnect: boolean;
  publicIp: boolean;
  bypass: string[];
}

export interface Traffic {
  seconds: number;
  download: number;
  upload: number;
  address: string;
}

export interface ExitStatus {
  action: 'connect' | 'stop' | 'lost' | 'blocked';
  options?: ExitOptions | null;
  traffic?: Traffic | null;
  value: string;
}

export function supportsExit(): boolean {
  return isTauri() && !isMobile(navigator) && /Macintosh|Linux/.test(navigator.userAgent);
}

export async function changeExit(action: 'connect' | 'retry' | 'stop' | 'status', value = '', options?: ExitOptions): Promise<ExitStatus> {
  return invoke<ExitStatus>('link_exit', { action, value, options });
}

export interface Region { id: string; country: string; city: string }
export interface ExitHost { id: string; region: string; plan: string; main_ip: string; status: string }

export function cloud<T>(request: Record<string, string>): Promise<T> {
  return invoke<T>('exit_cloud', { request: JSON.stringify(request) });
}
