// Only an invalidation crosses windows. No credential, account, Hub or draft is shared.
const CHANNEL = 'anima-session-reset';
const changes = new EventTarget();

function openChannel(): BroadcastChannel | null {
  try {
    return typeof BroadcastChannel === 'undefined' ? null : new BroadcastChannel(CHANNEL);
  } catch {
    return null;
  }
}

export function invalidateSession(): void {
  changes.dispatchEvent(new Event('reset'));
  const channel = openChannel();
  channel?.postMessage(null);
  channel?.close();
}

export function watchSessionReset(clear: () => void): () => void {
  const channel = openChannel();
  channel?.addEventListener('message', clear);
  changes.addEventListener('reset', clear);
  window.addEventListener('pagehide', clear);
  return () => {
    window.removeEventListener('pagehide', clear);
    changes.removeEventListener('reset', clear);
    channel?.close();
  };
}
