import type { Hub } from '$lib/hub/hub';
import { runningWorkApi, type RunningJob } from './api';

/** K1 has no subscription for work items, so the bar asks again at this pace while the window shows. */
export const RUNNING_REFRESH_MS = 10_000;

/**
 * The work items that wait or run, for Running now (PRO-026, PRO-052). A failed answer keeps the last list: the hub
 * status row already says when the hub cannot be reached (NET-004).
 */
export function watchRunningWork(hub: Hub) {
  const api = runningWorkApi(hub);
  let jobs = $state<readonly RunningJob[]>([]);
  let asked = 0;

  async function refresh(): Promise<void> {
    asked += 1;
    const mine = asked;
    const result = await api.list();
    if (mine === asked && result.ok) jobs = result.value;
  }

  /** Asks now, then on each beat while the window shows and when it shows again; returns the function that stops. */
  function start(): () => void {
    void refresh();
    const timer = setInterval(() => {
      if (document.visibilityState === 'visible') void refresh();
    }, RUNNING_REFRESH_MS);
    const shown = (): void => {
      if (document.visibilityState === 'visible') void refresh();
    };
    document.addEventListener('visibilitychange', shown);
    return () => {
      clearInterval(timer);
      document.removeEventListener('visibilitychange', shown);
    };
  }

  return {
    get jobs() {
      return jobs;
    },
    refresh,
    start,
  };
}
