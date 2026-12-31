import type { LiveSession } from './api';

/** The control's name: the count is part of it, so a screen reader hears it (RA-034). */
export function liveLabel(count: number): string {
  return `Live sessions, ${String(count)}`;
}

/** Only add seconds when the device, details and start minute would look the same. */
export function matchingStarts(sessions: readonly LiveSession[]): ReadonlySet<LiveSession> {
  const first = new Map<string, LiveSession>();
  const matching = new Set<LiveSession>();
  for (const session of sessions) {
    const minute = Math.floor(Date.parse(session.startedAt) / 60_000);
    const key = JSON.stringify([session.deviceName, session.protocol, session.operatorName, session.clientAddr, minute]);
    const other = first.get(key);
    if (other === undefined) first.set(key, session);
    else {
      matching.add(other);
      matching.add(session);
    }
  }
  return matching;
}

export function startedTime(session: LiveSession, seconds: boolean): string {
  return new Date(session.startedAt).toLocaleTimeString([], {
    hour: '2-digit', minute: '2-digit', ...(seconds ? { second: '2-digit' } : {}),
  });
}

/** The Stop buttons form a ring, and the control is before the first (C-3). */
export type TabStop = { readonly in: number } | { readonly to: 'control' };

export function nextTabStop(at: number, count: number, back: boolean): TabStop {
  if (count === 0) return { to: 'control' };
  if (back) return at <= 0 ? { to: 'control' } : { in: at - 1 };
  return { in: at + 1 >= count ? 0 : at + 1 };
}

/**
 * Moves the panel out of the bar to the body, whose blur the bar's own backdrop filter would otherwise hide
 * (MAT-002), and places it at the bar's outer edge, level with the control; it still grows from the control (MOT-005).
 */
export function placeBesideBar(node: HTMLElement, control: () => HTMLButtonElement | undefined): () => void {
  document.body.append(node);
  const rail = control()?.closest('nav');
  // The panel lives outside the rail. Follow the control as a short rail scrolls.
  const place = (): void => {
    const button = control();
    const edge = (rail ?? button)?.getBoundingClientRect().right ?? 0;
    const top = button?.getBoundingClientRect().top ?? 0;
    const room = document.documentElement.clientHeight - node.offsetHeight;
    node.style.setProperty('--rail-edge', `${String(edge)}px`);
    node.style.insetBlockStart = `clamp(var(--safe-block-start), ${String(top)}px, ${String(room)}px - var(--safe-block-end) - var(--space-2))`;
  };
  place();
  const watch = typeof ResizeObserver === 'function' ? new ResizeObserver(place) : undefined;
  watch?.observe(node);
  if (rail) watch?.observe(rail);
  rail?.addEventListener('scroll', place);
  window.addEventListener('resize', place);
  return () => {
    rail?.removeEventListener('scroll', place);
    window.removeEventListener('resize', place);
    watch?.disconnect();
    // The phone layout can unmount the entire rail while the panel is still in the body.
    node.remove();
  };
}
