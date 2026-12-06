export function previewAddress(current: string, typed: string): string | null {
  const value = typed.trim();
  if (value === '' || value.length > 8_192) return null;
  try {
    const base = new URL(current);
    const next = new URL(value, base);
    return next.origin === base.origin && next.username === '' && next.password === '' ? next.href : null;
  } catch {
    return null;
  }
}

export function fitViewport(width: number, height: number, frame: { width: number; height: number }): number {
  return Math.min(1, width / frame.width, height / frame.height);
}
