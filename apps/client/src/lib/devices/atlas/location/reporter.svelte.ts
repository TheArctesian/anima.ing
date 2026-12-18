import { isMobile } from '$lib/platform/mobile';
import { capabilities } from '$lib/platform/platform';
import type { Hub } from '$lib/hub/hub';
import { watchMobileMetrics } from '$lib/metrics/mobile/report';
import { mobileSharing } from '$lib/desktop/daemon/location/position';
import { watchPosition, withdrawPosition, type Reading } from '$lib/desktop/daemon/location/native';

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
      if (id) this.enable(origin, id, false);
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
    if (id && !isMobile(navigator)) void withdrawPosition(origin, id).catch(() => {
      if (!this.device) this.status = 'Local sharing stopped. The hub could not confirm deletion. Disable automatic location to remove the last report.';
    });
  }

  enable(origin: string, id: string, ask = true): void {
    this.#cancel();
    this.device = id;
    this.status = 'Waiting for system location…';
    if (isMobile(navigator)) {
      let active = true;
      let retry: ReturnType<typeof setTimeout> | undefined;
      this.#stop = () => {
        active = false;
        clearTimeout(retry);
        void mobileSharing(origin, id, false).catch(() => {
          if (!this.device) this.status = 'Could not confirm stop. Check system location settings.';
        });
      };
      const resume = (): void => {
        void mobileSharing(origin, id, true).then(() => {
          if (!active) return;
          try { localStorage.setItem(key(origin), id); } catch { /* Session only. */ }
          this.status = 'Sharing while the system allows background updates.';
        }, (error: unknown) => {
          if (!active) return;
          if (error === 'Location policy unavailable') {
            this.status = 'Waiting for hub location policy. Retrying in one minute.';
            retry = setTimeout(resume, 60_000);
            return;
          }
          this.disable(origin);
          this.status = 'Check location permission and device enrollment.';
        });
      };
      resume();
      return;
    }
    this.#stop = watchPosition(origin, id, ask, (state) => { this.#reading(origin, id, state); });
  }

  #reading(origin: string, id: string, state: Reading): void {
    if (state === 'disabled') {
      this.disable(origin);
      this.status = 'Automatic location is off on this hub.';
      return;
    }
    if (state === 'denied' || state === 'enrollment') {
      this.#cancel();
      this.device = null;
      this.status = state === 'denied'
        ? 'Allow location in system settings, then turn sharing on again.'
        : 'Check this computer’s daemon enrollment, then turn sharing on again.';
      try { localStorage.removeItem(key(origin)); } catch { this.status += ' Could not clear the saved preference.'; }
      return;
    }
    if (state === 'unavailable') {
      this.status = 'System location unavailable. Retrying in one minute.';
      return;
    }
    this.status = state === 'disconnected'
      ? 'Local daemon unavailable. Retrying in one minute.'
      : 'Sent to local daemon · ±' + Math.ceil(state.sent) + ' m';
    try { localStorage.setItem(key(origin), id); } catch { this.status += ' Sharing for this session only.'; }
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
