import { isMobile } from '$lib/platform/mobile';
import { capabilities } from '$lib/platform/platform';
import type { Hub } from '$lib/hub/hub';
import { watchMobileMetrics } from '$lib/metrics/mobile/report';
import { mobileSharing, sendPosition } from '$lib/desktop/daemon/location/position';

const interval = 60_000;
const key = (origin: string): string => 'anima.share-machine-position.' + origin;

// Only consent and the enrolled ID persist. The fix travels over the local daemon socket.
export class PositionReporter {
  device = $state<string | null>(null);
  status = $state('');
  #stop?: () => void;

  #cancel(): void {
    const stop = this.#stop;
    this.#stop = undefined;
    stop?.();
  }

  start(origin: string): () => void {
    try {
      const id = localStorage.getItem(key(origin));
      if (id) this.enable(origin, id);
    } catch { /* No remembered permission. */ }
    return () => {
      this.#cancel();
      this.device = null;
      this.status = '';
    };
  }

  disable(origin: string): void {
    const id = this.device;
    this.#cancel();
    this.device = null;
    this.status = '';
    try { localStorage.removeItem(key(origin)); } catch { this.status = 'Could not clear the saved preference.'; }
    if (id && !isMobile(navigator)) void sendPosition(origin, id, null).catch(() => {
      if (!this.device) this.status = 'Sharing stopped. The last report expires within five minutes.';
    });
  }

  enable(origin: string, id: string): void {
    this.#cancel();
    this.device = id;
    this.status = 'Waiting for system location…';
    let active = true;
    if (isMobile(navigator)) {
      this.#stop = () => {
        active = false;
        void mobileSharing(origin, id, false).catch(() => {
          if (!this.device) this.status = 'Could not confirm stop. Check system location settings.';
        });
      };
      void mobileSharing(origin, id, true).then(() => {
        if (!active) return;
        try { localStorage.setItem(key(origin), id); } catch { /* Session only. */ }
        this.status = 'Sharing while the system allows background updates.';
      }, () => {
        if (!active) return;
        this.disable(origin);
        this.status = 'Check location permission and device enrollment.';
      });
      return;
    }
    let timer: number | undefined;
    this.#stop = () => { active = false; window.clearTimeout(timer); };
    const retry = (): void => { if (active) timer = window.setTimeout(sample, interval); };
    const failed = (): void => {
      if (!active) return;
      this.status = 'Location unavailable. Retrying in one minute.';
      retry();
    };
    const sample = (): void => {
      if (!active) return;
      if (!navigator.geolocation) { failed(); return; }
      navigator.geolocation.getCurrentPosition((position) => {
        if (!active) return;
        try { localStorage.setItem(key(origin), id); } catch { /* Session only. */ }
        void sendPosition(origin, id, position).then(() => {
          if (active) this.status = 'Sent to local daemon · ±' + Math.ceil(position.coords.accuracy) + ' m';
        }, () => {
          if (active) this.status = 'Could not send the location report. Retrying in one minute.';
        }).finally(retry);
      }, (error) => {
        if (!active) return;
        if (error.code !== 1) { failed(); return; }
        this.disable(origin);
        this.status = 'Location permission denied.';
      }, { enableHighAccuracy: true, maximumAge: 15_000, timeout: 25_000 });
    };
    sample();
  }
}

export const reporter = new PositionReporter();

export function watchReports(hub: Hub): () => void {
  const mobile = capabilities().deviceLink && isMobile(navigator);
  const metrics = mobile ? watchMobileMetrics(hub) : undefined;
  const stop = mobile || capabilities().daemonLocation
    ? reporter.start(hub.address.origin) : undefined;
  return () => { metrics?.(); stop?.(); };
}
