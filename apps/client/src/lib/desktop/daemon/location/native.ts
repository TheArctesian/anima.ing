import { sendPosition } from './position';
import { Channel, invoke } from '@tauri-apps/api/core';

export type Reading = { readonly sent: number } | 'denied' | 'disabled' | 'enrollment' | 'unavailable' | 'disconnected';

export async function enrolledComputer(origin: string): Promise<string | null> {
  try {
    const id: unknown = await invoke('daemon_location', { origin, device: null, update: 'identity' });
    return typeof id === 'string' && /^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$/i.test(id) ? id : null;
  } catch {
    return null;
  }
}

// Keep stop ahead of a subsequent start, even while the previous IPC call is pending.
let pending = Promise.resolve();

export function withdrawPosition(origin: string, device: string): Promise<void> {
  const sent = pending.then(() => sendPosition(origin, device, null));
  pending = sent.catch(() => undefined);
  return sent;
}

export function watchPosition(origin: string, device: string, ask: boolean, receive: (state: Reading) => void): () => void {
  const session = crypto.randomUUID();
  const events = new Channel<Reading>();
  let active = true;
  events.onmessage = (state) => { if (active) receive(state); };
  const command = (update: unknown): Promise<void> => invoke('daemon_location', { origin, device, update });
  const wake = (): void => {
    if (active && !document.hidden) {
      void command({ wake: { session } }).catch(() => { if (active) receive('disconnected'); });
    }
  };
  pending = pending.then(async () => {
    if (!active) return;
    await command({ watch: { session, ask, events } });
  }).catch(() => { if (active) receive('enrollment'); });
  window.addEventListener('pageshow', wake);
  window.addEventListener('focus', wake);
  document.addEventListener('visibilitychange', wake);
  const stop = (): void => {
    if (!active) return;
    active = false;
    window.removeEventListener('pagehide', stop);
    window.removeEventListener('pageshow', wake);
    window.removeEventListener('focus', wake);
    document.removeEventListener('visibilitychange', wake);
    pending = pending.then(() => command({ stop: { session } })).catch(() => {
      console.warn('Could not confirm location stop with the desktop shell.');
    });
  };
  window.addEventListener('pagehide', stop);
  return stop;
}
