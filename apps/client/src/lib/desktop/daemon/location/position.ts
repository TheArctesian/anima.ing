import { invoke } from '@tauri-apps/api/core';

export function sendPosition(origin: string, device: string, position: GeolocationPosition | null): Promise<void> {
  const coords = position?.coords;
  const fix = coords ? { latitude: coords.latitude, longitude: coords.longitude, accuracy: coords.accuracy } : null;
  const at = new Date(position?.timestamp ?? Date.now()).toISOString();
  return invoke('daemon_location', { origin, device, update: { report: { at, fix } } });
}

export function backgroundConsent(origin: string, device: string, background?: boolean): Promise<boolean> {
  return invoke('daemon_location', { origin, device, update: background === undefined ? null : { background } });
}

export function mobileSharing(origin: string, device: string, enabled: boolean): Promise<void> {
  return invoke('mobile_metrics_push', { origin, sharing: [device, enabled] });
}
