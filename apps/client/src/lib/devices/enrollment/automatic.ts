import { computerEnrollment } from '$lib/desktop/daemon/shell';

const listeners = new Set<(origin: string) => void>();
const pending = new Map<string, Promise<boolean>>();
const key = (origin: string) => 'anima.enrollment.off:' + origin;

export function automatic(origin: string): boolean {
  try {
    return typeof window === 'undefined' || window.localStorage.getItem(key(origin)) !== '1';
  } catch {
    return false;
  }
}

function cache(origin: string, enabled: boolean) {
  const before = automatic(origin);
  if (enabled) window.localStorage.removeItem(key(origin));
  else window.localStorage.setItem(key(origin), '1');
  if (enabled !== before) for (const listener of listeners) listener(origin);
}

// Serialize migrations and explicit choices. An opt-out aborts any in-flight
// startup immediately. An opt-in waits for the private preference to be saved.
function reconcile(origin: string, choice?: boolean): Promise<boolean> {
  const previous = pending.get(origin);
  const run = async (): Promise<boolean> => {
    await Promise.resolve();
    if (previous) await previous.catch(() => false);
    const requested = choice ?? (automatic(origin) ? undefined : false);
    const result = computerEnrollment(origin, requested);
    const enabled = result ? await result : requested ?? true;
    if (choice !== undefined && enabled !== choice) throw new Error('Could not save enrollment preference.');
    if (pending.get(origin) !== work) return false;
    if (!enabled || choice === true) cache(origin, enabled);
    return enabled && automatic(origin);
  };
  const work = run().finally(() => {
    if (pending.get(origin) === work) pending.delete(origin);
  });
  pending.set(origin, work);
  return work;
}

export async function setAutomatic(origin: string, enabled: boolean): Promise<void> {
  if (!enabled) cache(origin, false);
  await reconcile(origin, enabled);
}

export function enrollmentReady(origin: string): Promise<boolean> {
  return (pending.get(origin) ?? reconcile(origin)).catch(() => false);
}

export function watchAutomatic(origin: string, update: (enabled: boolean) => void) {
  let last: boolean | undefined;
  let active = true;
  function report(enabled: boolean) {
    if (!active || enabled === last || (enabled && !automatic(origin))) return;
    last = enabled;
    update(enabled);
  }
  const changed = (address: string) => {
    if (origin !== address) return;
    if (!automatic(origin)) report(false);
    else void enrollmentReady(origin).then(report);
  };
  const storage = (event: StorageEvent) => {
    if (event.key === key(origin) || event.key === null) changed(origin);
  };
  listeners.add(changed);
  window.addEventListener('storage', storage);
  if (!automatic(origin)) report(false);
  void enrollmentReady(origin).then(report);
  return () => {
    active = false;
    listeners.delete(changed);
    window.removeEventListener('storage', storage);
  };
}
