import type { TypedDocumentNode } from '@graphql-typed-document-node/core';
import { getOperationAST, OperationTypeNode, print, type DocumentNode } from 'graphql';
import type { HubAddress } from './address';
import { gatewayCode, gatewayError, hubDidNotAnswer } from './gateway/gateway';
import { isGraphQLResponse, MALFORMED, noAnswer, parseResponse, TOKEN_UNREADABLE, type HubResult } from './error';
import type { StatusSignal } from './status/status';

/**
 * The token is read per call, never stored here; the address binds a provider to the hub it is sent to (CLI-002, CLI-003).
 */
export type TokenProvider = (address: HubAddress) => Promise<string | null>;

/** Every part is injected so that tests need no network (CQ-021). */
interface HttpTransport {
  readonly address: HubAddress;
  readonly fetch: typeof fetch;
  readonly token: TokenProvider;
  readonly signal: (signal: StatusSignal) => void;
  /** The wait for a complete answer before the hub counts as unreachable (NET-004). */
  readonly timeoutMs: number;
}

/** The token, or `TOKEN_UNREADABLE` when the provider rejects; nothing from the rejection is kept (LOG-007). */
export async function readToken(token: TokenProvider, address: HubAddress): Promise<HubResult<string | null>> {
  try {
    return { ok: true, value: await token(address) };
  } catch {
    // The reason may describe the key store; the operator only needs to know the token is missing.
    return { ok: false, error: TOKEN_UNREADABLE };
  }
}

function headersFor(token: string | null): Record<string, string> {
  const headers: Record<string, string> = {
    'content-type': 'application/json',
    accept: 'application/graphql-response+json, application/json',
  };
  if (token !== null) headers.authorization = `Bearer ${token}`;
  return headers;
}

/** `lost`: the connection ended before an answer; `late`: no answer within the timeout. */
type Attempt = { readonly kind: 'answered'; readonly text: string } | { readonly kind: 'lost' | 'late' };

async function attempt(transport: HttpTransport, token: string | null, body: string): Promise<Attempt> {
  const abort = new AbortController();
  const timer = setTimeout(() => abort.abort(), transport.timeoutMs);
  try {
    const init = { method: 'POST', headers: headersFor(token), body, signal: abort.signal };
    const response = await transport.fetch(transport.address.http, init);
    return { kind: 'answered', text: await response.text() };
  } catch {
    // fetch rejects only when no answer arrived (network, TLS, reset, timeout); the reason is the same for the operator.
    return { kind: abort.signal.aborted ? 'late' : 'lost' };
  } finally {
    clearTimeout(timer);
  }
}

/**
 * A query whose connection was lost goes once more: Apple's network stack sends a POST on a kept-alive
 * connection that the hub closes at that moment, and does not send it again itself (NET-004).
 * A mutation goes only once, because the hub may have run it; a late answer is not asked again.
 */
async function answerText(transport: HttpTransport, token: string | null, document: DocumentNode, body: string): Promise<string | undefined> {
  const operation = getOperationAST(document);
  const query = operation?.operation === OperationTypeNode.QUERY;
  // The browser may replace its HttpOnly cookie while the first request is pending.
  const cookieHistory = token === null && operation?.name?.value === 'HostingApplicationWork';
  const first = await attempt(transport, token, body);
  const last = first.kind === 'lost' && query && !cookieHistory ? await attempt(transport, token, body) : first;
  return last.kind === 'answered' ? last.text : undefined;
}

function parseJson(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    return undefined;
  }
}

/** The HTTP status is ignored and the GraphQL body decides; always resolves with a typed result. */
export async function sendRequest<TResult, TVariables>(
  transport: HttpTransport,
  document: TypedDocumentNode<TResult, TVariables>,
  variables: TVariables,
  /** Told the length of the answer text, so a caller can decide on it before it reads the value. */
  answerLength: (characters: number) => void = () => undefined,
): Promise<HubResult<TResult>> {
  const token = await readToken(transport.token, transport.address);
  if (!token.ok) return token;
  const text = await answerText(transport, token.value, document, JSON.stringify({ query: print(document), variables }));
  if (text === undefined) {
    transport.signal('failed');
    return { ok: false, error: noAnswer(transport.address.origin) };
  }
  answerLength(text.length);
  const body = parseJson(text);
  // The gateway of the hosted hubs answered in place of the hub (HMD-059): its code decides.
  const refusal = gatewayCode(body);
  if (refusal !== null) {
    transport.signal(hubDidNotAnswer(refusal) ? 'failed' : 'answered');
    return { ok: false, error: gatewayError(refusal) };
  }
  if (!isGraphQLResponse(body)) return { ok: false, error: MALFORMED };
  transport.signal('answered');
  const result = parseResponse(body);
  // The document was checked against the schema at build time (API-008); the hub answers in that shape.
  return result.ok ? { ok: true, value: result.value as TResult } : result;
}
