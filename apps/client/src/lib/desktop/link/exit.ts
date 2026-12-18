import { listen } from '@tauri-apps/api/event';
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
  dns: string;
  apps: string[];
}

export interface Traffic {
  latency?: number;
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
  return isTauri() && !isMobile(navigator) && /Macintosh|Linux|Windows NT/.test(navigator.userAgent);
}

export async function changeExit(action: 'connect' | 'retry' | 'stop' | 'status' | 'wifi' | 'diagnostics' | 'measure', value = '', options?: ExitOptions): Promise<ExitStatus> {
  return invoke<ExitStatus>('link_exit', { action, value, options });
}

export interface Region { id: string; country: string; city: string }
export interface ExitHost { id: string; region: string; plan: string; main_ip: string; status: string }

export function cloud<T>(request: Record<string, string>): Promise<T> {
  return invoke<T>('exit_cloud', { request: JSON.stringify(request) });
}

export function notify(words: string): void {
  void invoke('link_exit', { action: 'notify', value: words }).catch(() => undefined);
}

export function trayCommands(command: (value: string) => Promise<void>) {
  const off = listen<string>('vpn-control', (e) => {
    void command(e.payload).catch(() => notify('VPN action failed. Check the System VPN panel.'));
  }).catch(() => undefined);
  return () => { void off.then((remove) => remove?.()); };
}

/** Read the signed-in account's managed VPN eligibility. Never accepts a hub or account ID. */
export interface VpnOffer {
  id: string;
  region: string;
  model: 'managed' | 'owned' | 'byoc';
  cpu: number;
  memory_mib: number;
  disk_gib: number;
  stock: 'available' | 'unavailable' | 'unknown';
  monthly_usd_cents: number | null;
}
export function managedVpnAvailability(): Promise<{
  version: number; reason: string; offers: VpnOffer[]; expires_at: number; can_order: false;
}> {
  return invoke('cloud_hub_vpn');
}
