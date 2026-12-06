import { tunnelUrl } from '$lib/sessions/tunnel/url';
import { ScreenPlayback } from './playback';

const PATH = '/device-screen';
const PROTOCOL = 'anima-device-screen-v1';
const NO_PICTURE_MS = 6000;

interface Ticket {
  readonly tunnelPath: string;
  readonly token: string;
}

export type Status = 'connecting' | 'live' | 'ended' | 'unavailable';

export function viewScreen(
  origin: string, ticket: Ticket, generation: number,
  { canvas, changed }: { canvas: HTMLCanvasElement; changed: (status: Status) => void },
): (() => void) | undefined {
  const url = socketUrl(origin, ticket);
  const context = canvas.getContext('2d');
  if (url === undefined || context === null || typeof VideoDecoder === 'undefined') return;
  const opened = openSocket(url);
  if (opened === undefined) return;
  const socket = opened;
  let closed = false;
  let timer = setTimeout(() => finish('unavailable'), NO_PICTURE_MS);
  let playback: ScreenPlayback;
  try {
    playback = new ScreenPlayback(canvas, context, generation, (drawn) => {
      if (!drawn) { finish('unavailable'); return; }
      clearTimeout(timer);
      timer = setTimeout(() => finish('unavailable'), NO_PICTURE_MS);
      changed('live');
    });
  } catch {
    clearTimeout(timer);
    socket.close();
    return;
  }

  function finish(status: Status): void {
    if (closed) return;
    closed = true;
    clearTimeout(timer);
    socket.close();
    playback.close();
    changed(status);
  }

  socket.onclose = () => finish('ended');
  socket.onerror = () => finish('unavailable');
  socket.onmessage = (event: MessageEvent<unknown>) => {
    if (closed) return;
    try { if (!playback.receive(event.data)) finish('unavailable'); } catch { finish('unavailable'); }
  };
  return () => { finish('ended'); };
}

function openSocket(url: URL, Socket = globalThis.WebSocket): WebSocket | undefined {
  try {
    const socket = new Socket(url, PROTOCOL);
    socket.binaryType = 'arraybuffer';
    return socket;
  } catch {
    return undefined;
  }
}

function socketUrl(origin: string, ticket: Ticket): URL | undefined {
  if (ticket.tunnelPath !== PATH || !/^[\w-]{43}$/.test(ticket.token)) return;
  const url = tunnelUrl(origin, PATH);
  if (url === undefined) return;
  const socket = new URL(url);
  socket.searchParams.set('token', ticket.token);
  return socket;
}
