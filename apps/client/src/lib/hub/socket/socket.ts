import type { TypedDocumentNode } from '@graphql-typed-document-node/core';
import { print } from 'graphql';
import { createClient, type Client, type Sink as ClientSink } from 'graphql-ws';
import type { HubAddress } from '../address';
import { MALFORMED, noAnswer, parseErrors, parseResponse, TOKEN_UNREADABLE, type HubError } from '../error';
import { readToken, type TokenProvider } from '../request';
import type { StatusSignal } from '../status/status';
import { backoffDelay, type Backoff } from './backoff';

/** After `error` or `complete`, nothing more arrives. */
export interface Sink<T> {
  next(value: T): void;
  error(error: HubError): void;
  complete(): void;
}

export type Visibility = Pick<Document, 'visibilityState' | 'addEventListener' | 'removeEventListener'>;

/** Every part is injected so that tests need no network (CQ-021). */
interface SocketTransport {
  readonly address: HubAddress;
  readonly WebSocket: typeof WebSocket;
  readonly token: TokenProvider;
  readonly signal: (signal: StatusSignal) => void;
  /** The wait for `connection_ack` before closing and retrying (NET-004). */
  readonly timeoutMs: number;
  /** The page; a socket that waits to retry retries at once when the page shows again (MOB-036). */
  readonly visibility?: Visibility | undefined;
  /** A number in [0, 1) for the jitter of each wait (RA-054). */
  readonly random: () => number;
}

export interface Socket {
  subscribe<TResult, TVariables extends Record<string, unknown>>(
    document: TypedDocumentNode<TResult, TVariables>,
    variables: TVariables,
    sink: Sink<TResult>,
    options?: { retry?: boolean },
  ): () => void;
  /** Completes every subscription, also later ones; rejects only when an open socket could not be closed. */
  close(): Promise<void>;
}

/** The hub closes with 4403 when the token is missing or invalid (graphql-transport-ws `Forbidden`). */
const REFUSED_CLOSE_CODE = 4403;
const NORMAL_CLOSE_CODE = 1000;
/** graphql-transport-ws `InternalClientError`: the client closed its own socket. */
const CLIENT_CLOSE_CODE = 4005;
const SERVER_ERROR_CLOSE_CODE = 4500;
const REFUSED: HubError = { code: 'UNAUTHENTICATED', message: 'The hub refused the access token. Log in again.' };
/** 1 s, doubled at each retry up to 30 s, each wait spread by 20 % so that clients do not retry together (RA-054). */
const HUB_BACKOFF: Backoff = { steps: [1000, 2000, 4000, 8000, 16_000], steady: 30_000, jitter: 0.2 };

function closeCode(value: unknown): number | undefined {
  if (typeof value !== 'object' || value === null || !('code' in value)) return undefined;
  return typeof value.code === 'number' ? value.code : undefined;
}

function closeSignal(event: unknown): StatusSignal | undefined {
  const code = closeCode(event);
  if (code === NORMAL_CLOSE_CODE || code === CLIENT_CLOSE_CODE) return undefined;
  return code === REFUSED_CLOSE_CODE ? 'refused' : 'closed';
}

function subscriptionError(reason: unknown, tokenUnreadable: boolean, origin: string): HubError {
  if (tokenUnreadable) return TOKEN_UNREADABLE;
  if (Array.isArray(reason)) return parseErrors(reason);
  const code = closeCode(reason);
  if (code === undefined) return noAnswer(origin);
  if (code === REFUSED_CLOSE_CODE) return REFUSED;
  if (code === SERVER_ERROR_CLOSE_CODE || code === CLIENT_CLOSE_CODE) {
    return { code: 'INTERNAL', message: 'The live connection to the hub failed.' };
  }
  return code >= 4000 && code <= 4999 ? MALFORMED : noAnswer(origin);
}

type Phase = 'opening' | 'live' | 'waiting';

interface SocketState {
  phase: Phase;
  closed: boolean;
  tokenUnreadable: boolean;
  /** Fires `failed` when a connection attempt has no `connection_ack` within the timeout, even if it never opens. */
  deadline: ReturnType<typeof setTimeout> | undefined;
  retryTimer: ReturnType<typeof setTimeout> | undefined;
  /** Ends the wait for the next retry; set only while the socket waits. */
  retryNow: (() => void) | undefined;
  /** The retry of the current wait, and the retry from which the backoff counts again after the page showed. */
  retries: number;
  shownAt: number;
}

/** After a time in the background the backoff is long, and the link of a phone is back at once (MOB-036). */
function retryWhenShown(state: SocketState): void {
  if (state.retryNow === undefined) return;
  state.shownAt = state.retries + 1;
  state.retryNow();
}

function waitToRetry(state: SocketState, retries: number, random: () => number): Promise<void> {
  return new Promise((resolve) => {
    state.retries = retries;
    const retry = (): void => {
      clearTimeout(state.retryTimer);
      state.retryNow = undefined;
      resolve();
    };
    state.retryNow = retry;
    state.retryTimer = setTimeout(retry, backoffDelay(HUB_BACKOFF, retries - state.shownAt, random()));
  });
}

function clearDeadline(state: SocketState): void {
  clearTimeout(state.deadline);
  state.deadline = undefined;
}

function isHubCloseCode(code: number | undefined): boolean {
  return code !== undefined && code >= 4000 && code <= 4999;
}

/** An unreadable token says nothing about the network; a 4xxx close means the hub answered. */
function stoppedSignal(reason: unknown, state: SocketState): StatusSignal | undefined {
  if (state.tokenUnreadable) return undefined;
  return isHubCloseCode(closeCode(reason)) ? 'answered' : 'failed';
}

function lifecycle(transport: SocketTransport, state: SocketState, refuse: (event: unknown) => void) {
  const signal = (value: StatusSignal | undefined): void => {
    if (value !== undefined && !state.closed) transport.signal(value);
  };
  return {
    connecting: () => {
      state.phase = 'opening';
      state.tokenUnreadable = false;
      clearDeadline(state);
      state.deadline = setTimeout(() => signal('failed'), transport.timeoutMs);
    },
    connected: () => {
      state.phase = 'live';
      // graphql-ws counts the retries from zero again after `connection_ack`.
      state.shownAt = 0;
      clearDeadline(state);
      signal('acknowledged');
    },
    closed: (event: unknown) => {
      state.phase = 'waiting';
      clearDeadline(state);
      // The socket keeps probing after a refusal; the subscriptions end, so they are not sent again.
      refuse(event);
      signal(closeSignal(event));
    },
    stopped: (reason: unknown) => signal(stoppedSignal(reason, state)),
  };
}

function connect(transport: SocketTransport, state: SocketState, refuse: (event: unknown) => void): Client {
  const events = lifecycle(transport, state, refuse);
  return createClient({
    url: transport.address.socket,
    webSocketImpl: transport.WebSocket,
    // Connect at once and stay connected, so the status is true without any subscription (NAV-003, NET-004).
    lazy: false,
    onNonLazyError: events.stopped,
    // Read per connection, so a new login applies at the next reconnect; never a query parameter (LOG-007).
    connectionParams: async () => {
      const read = await readToken(transport.token, transport.address);
      if (!read.ok) {
        state.tokenUnreadable = true;
        // graphql-ws closes with 4005; the message is ours, never the provider's.
        throw new Error(read.error.message);
      }
      return read.value === null ? {} : { authorization: `Bearer ${read.value}` };
    },
    connectionAckWaitTimeout: transport.timeoutMs,
    retryAttempts: Number.POSITIVE_INFINITY,
    retryWait: (retries) => waitToRetry(state, retries, transport.random),
    // A refused token retries on the backoff, which resets only on `connection_ack`; each probe rereads the token (NET-004).
    shouldRetry: () => !state.tokenUnreadable,
    on: { connecting: events.connecting, connected: events.connected, closed: events.closed },
  });
}

function deliverTo<T>(sink: Sink<T>, tokenUnreadable: () => boolean, origin: string): ClientSink {
  return {
    next: (payload) => {
      const result = parseResponse(payload);
      // The document was checked against the schema at build time (API-008); the hub answers in that shape.
      if (result.ok) sink.next(result.value as T);
      else sink.error(result.error);
    },
    error: (reason) => sink.error(subscriptionError(reason, tokenUnreadable(), origin)),
    complete: () => sink.complete(),
  };
}

/** The single graphql-transport-ws socket of one hub (API-002). */
export function createSocket(transport: SocketTransport): Socket {
  const state: SocketState = {
    phase: 'opening', closed: false, tokenUnreadable: false, deadline: undefined, retryTimer: undefined, retryNow: undefined, retries: 0, shownAt: 0,
  };
  const live = new Set<(error?: HubError) => void>();
  const transient = new Set<(error?: HubError) => void>();
  const client = connect(transport, state, (event) => {
    const refused = closeCode(event) === REFUSED_CLOSE_CODE;
    for (const finish of [...(refused ? live : transient)]) finish(refused ? REFUSED : noAnswer(transport.address.origin));
  });
  const { visibility } = transport;
  const shown = (): void => {
    if (visibility?.visibilityState === 'visible') retryWhenShown(state);
  };
  visibility?.addEventListener('visibilitychange', shown);
  return {
    subscribe(document, variables, sink, options) {
      if (state.closed) {
        sink.complete();
        return () => undefined;
      }
      let ended = false;
      let stop = (): void => undefined;
      const end = (deliver: () => void): void => {
        if (ended) return;
        ended = true;
        live.delete(finish);
        transient.delete(finish);
        stop();
        deliver();
      };
      const finish = (error?: HubError): void => end(() => (error === undefined ? sink.complete() : sink.error(error)));
      const guarded: typeof sink = {
        next: (value) => {
          if (!ended) sink.next(value);
        },
        error: finish,
        complete: () => finish(),
      };
      live.add(finish);
      if (options?.retry === false) transient.add(finish);
      stop = client.subscribe({ query: print(document), variables }, deliverTo(guarded, () => state.tokenUnreadable, transport.address.origin));
      return () => end(() => undefined);
    },
    close() {
      const { phase } = state;
      state.closed = true;
      visibility?.removeEventListener('visibilitychange', shown);
      clearDeadline(state);
      clearTimeout(state.retryTimer);
      for (const finish of [...live]) finish();
      // dispose waits for a pending attempt, so an opening one is terminated and a parked one is not awaited (CQ-024).
      if (phase === 'opening') client.terminate();
      const disposing = Promise.resolve(client.dispose());
      return phase === 'waiting' ? Promise.resolve() : disposing;
    },
  };
}
