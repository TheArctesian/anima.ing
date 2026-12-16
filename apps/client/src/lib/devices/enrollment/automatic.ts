/** This installation's choice survives sign-out. Never enroll if preference storage fails. */
export function automatic(origin: string): boolean {
  try {
    return typeof window === 'undefined' || window.localStorage.getItem('anima.enrollment.off:' + origin) !== '1';
  } catch {
    return false;
  }
}

export function setAutomatic(origin: string, enabled: boolean): void {
  const key = 'anima.enrollment.off:' + origin;
  if (enabled) window.localStorage.removeItem(key);
  else window.localStorage.setItem(key, '1');
}
