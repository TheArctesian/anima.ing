/** This installation's choice survives sign-out. Never enroll if preference storage fails. */
export function automatic(origin: string): boolean {
  try {
    return typeof window === 'undefined' || window.localStorage.getItem('anima.enrollment.off:' + origin) !== '1';
  } catch {
    return false;
  }
}

export function setAutomatic(origin: string, enabled: boolean): void {
  const before = automatic(origin);
  const key = 'anima.enrollment.off:' + origin;
  if (enabled) window.localStorage.removeItem(key);
  else window.localStorage.setItem(key, '1');
  if (enabled !== before) for (const listener of listeners) listener(origin);
}

const listeners = new Set<(origin: string) => void>();

export function watchAutomatic(origin: string, update: (enabled: boolean) => void) {
  const changed = (address: string) => {
    if (origin === address) update(automatic(origin));
  };
  const storage = (event: StorageEvent) => {
    if (event.key === 'anima.enrollment.off:' + origin) changed(origin);
  };
  listeners.add(changed);
  window.addEventListener('storage', storage);
  update(automatic(origin));
  return () => {
    listeners.delete(changed);
    window.removeEventListener('storage', storage);
  };
}
