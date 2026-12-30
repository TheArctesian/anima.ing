import type { TypedDocumentNode } from '@graphql-typed-document-node/core';
import { getOperationAST, OperationTypeNode, parse, print, visit, type DocumentNode } from 'graphql';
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
  /** Whether a person uses the page now (K7 `Anima-Attended`); absent where no session ends without use. */
  readonly attended?: (() => boolean) | undefined;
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

function headersFor(token: string | null, attended: boolean | undefined): Record<string, string> {
  const headers: Record<string, string> = {
    'content-type': 'application/json',
    accept: 'application/graphql-response+json, application/json',
  };
  if (token !== null) headers.authorization = `Bearer ${token}`;
  if (attended !== undefined) headers['anima-attended'] = attended ? 'yes' : 'no';
  return headers;
}

/** `lost`: the connection ended before an answer; `late`: no answer within the timeout. */
type Attempt = { readonly kind: 'answered'; readonly text: string; readonly status: number } | { readonly kind: 'lost' | 'late' };

async function attempt(transport: HttpTransport, token: string | null, body: string): Promise<Attempt> {
  const abort = new AbortController();
  const timer = setTimeout(() => abort.abort(), transport.timeoutMs);
  try {
    const init = { method: 'POST', headers: headersFor(token, transport.attended?.()), body, signal: abort.signal };
    const response = await transport.fetch(transport.address.http, init);
    return { kind: 'answered', text: await response.text(), status: response.status };
  } catch {
    // fetch rejects only when no answer arrived (network, TLS, reset, timeout); the reason is the same for the operator.
    return { kind: abort.signal.aborted ? 'late' : 'lost' };
  } finally {
    clearTimeout(timer);
  }
}

const HISTORY_WITHOUT_BACK = Symbol('older application history');

function rollbackArgumentRejected(answer: Extract<Attempt, { kind: 'answered' }>): boolean {
  return (answer.status === 200 || answer.status === 400) && olderHistorySchema(parseJson(answer.text));
}

/**
 * A query whose connection was lost goes once more: Apple's network stack sends a POST on a kept-alive
 * connection that the hub closes at that moment, and does not send it again itself (NET-004).
 * A mutation goes only once, because the hub may have run it; a late answer is not asked again.
 */
async function answerText(transport: HttpTransport, token: string | null, document: DocumentNode, variables: unknown): Promise<string | undefined | typeof HISTORY_WITHOUT_BACK> {
  const body = JSON.stringify({ query: print(document), variables });
  const operation = getOperationAST(document);
  const query = operation?.operation === OperationTypeNode.QUERY;
  const name = operation?.name?.value;
  const history = query && name === 'HostingApplicationWork';
  // A browser can change the HttpOnly session between two requests. Only a captured bearer pins a retry.
  const cookieHistory = token === null && (history || name === 'HostingApplicationWorkLegacy');
  const first = await attempt(transport, token, body);
  const last = first.kind === 'lost' && query && !cookieHistory ? await attempt(transport, token, body) : first;
  if (last.kind !== 'answered') return;
  if (history && rollbackArgumentRejected(last)) {
    if (cookieHistory) return HISTORY_WITHOUT_BACK;
    // Retry the original wire request. The caller may have changed its selection while awaiting the Hub.
    const original = JSON.parse(body) as { query: string; variables?: unknown };
    const legacy = visit(parse(original.query), {
      Argument: (argument) => argument.name.value === 'includeBack' ? null : undefined,
    });
    const retry = await attempt(transport, token, JSON.stringify({ ...original, query: print(legacy) }));
    return retry.kind === 'answered' ? retry.text : undefined;
  }
  return last.text;
}

function parseJson(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    return undefined;
  }
}

/** The GraphQL body decides the result. The HTTP status can restrict schema negotiation. Always resolves with a typed result. */
export async function sendRequest<TResult, TVariables>(
  transport: HttpTransport,
  document: TypedDocumentNode<TResult, TVariables>,
  variables: TVariables,
  /** Told the length of the answer text, so a caller can decide on it before it reads the value. */
  answerLength: (characters: number) => void = () => undefined,
): Promise<HubResult<TResult>> {
  const token = await readToken(transport.token, transport.address);
  if (!token.ok) return token;
  const text = await answerText(transport, token.value, document, variables);
  if (text === undefined) {
    transport.signal('failed');
    return { ok: false, error: noAnswer(transport.address.origin) };
  }
  if (text === HISTORY_WITHOUT_BACK) {
    transport.signal('answered');
    return { ok: false, error: { code: 'unserved', legacyHistory: true, message: 'This Hub cannot show rollbacks in history.' } };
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

const OLD_HUB = 'Unknown argument "includeBack" on field "applicationWork" of type "Query".';

function record(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** H128. Only the older schema's single validation error permits the same read without the new argument. */
function olderHistorySchema(body: unknown): boolean {
  if (!record(body) || body.data != null || !Array.isArray(body.errors) || body.errors.length !== 1) return false;
  if (Object.keys(body).some((key) => !['data', 'errors', 'extensions'].includes(key))) return false;
  const error: unknown = body.errors[0];
  if (!record(error) || error.message !== OLD_HUB || error.path != null) return false;
  if ('extensions' in body && !uncoded(body.extensions)) return false;
  if (error.extensions != null && !uncoded(error.extensions)) return false;
  if ('locations' in error && !validLocations(error.locations)) return false;
  return true;
}

function uncoded(value: unknown): boolean {
  return record(value) && !('code' in value);
}

function validLocations(value: unknown): boolean {
  const coordinate = (part: unknown) => typeof part === 'number' && Number.isInteger(part) && part > 0 && part <= 0xffffffff;
  return Array.isArray(value) && value.length > 0 && value.every((entry: unknown) =>
    record(entry) && coordinate(entry.line) && coordinate(entry.column));
}
