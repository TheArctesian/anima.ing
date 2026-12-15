import { invoke, isTauri } from '@tauri-apps/api/core';
import { isMobile } from '$lib/platform/mobile';

export interface ExitStatus {
  action: 'connect' | 'stop';
  value: string;
}

export function supportsExit(): boolean {
  return isTauri() && !isMobile(navigator) && /Macintosh|Linux/.test(navigator.userAgent);
}

export async function changeExit(action: ExitStatus['action'] | 'status', value = '', node = ''): Promise<ExitStatus> {
  return invoke<ExitStatus>('link_exit', { action, value, node });
}

export interface Region { id: string; country: string; city: string }
export interface ExitHost { id: string; region: string; plan: string; main_ip: string; status: string }

export function cloud<T>(request: Record<string, string>): Promise<T> {
  return invoke<T>('exit_cloud', { request: JSON.stringify(request) });
}
