// Verdicts on hub refusals (SEC-002, API-003, D-3, D-4, D-23, D-24, R-100): `undefined` when refused as it should.
// A reason names a status or a K7 error code, never a value or body the hub sent (A-2).

import { QUERY_ROOTS, SUBSCRIPTION_ROOTS } from "./refused-roots.ts";

/** A copy of `CLIENT_ORIGINS` in `crates/hub/src/fleet/access/origin.rs`. */
export const CLIENT_ORIGINS: readonly string[] = ["tauri://localhost", "http://tauri.localhost"];

export const FOREIGN_ORIGIN = "https://evil.example";

/** No field has this argument, so the document never reaches a resolver; the guard refuses by root name first. */
const NO_SUCH_ARGUMENT = "animaProbeOnly: true";

const NO_SUCH_CHECK = "00000000-0000-7000-8000-000000000000";

export function operationOf(root: string): "query" | "mutation" | "subscription" {
  if (SUBSCRIPTION_ROOTS.includes(root)) {
    return "subscription";
  }
  return QUERY_ROOTS.includes(root) ? "query" : "mutation";
}

export function refusedRootDocument(root: string): string {
  return `${operationOf(root)} { ${root}(${NO_SUCH_ARGUMENT}) }`;
}

export const ORDINARY_MUTATION = `mutation { setCheckPaused(id: "${NO_SUCH_CHECK}", paused: true, ${NO_SUCH_ARGUMENT}) { id } }`;

export const IDENTITY_QUERY = "{ me { __typename } }";

/** The text of `access::Error::ReadOnly`. */
export const READ_ONLY_MESSAGE = "This token may only read.";

const K7_CODES = new Set(["UNAUTHENTICATED", "FORBIDDEN", "NOT_FOUND", "VALIDATION", "CONFLICT", "UNAVAILABLE", "INTERNAL"]);

interface GraphqlAnswer {
  data: unknown;
  errors: { code: unknown; message: unknown }[];
}

function graphqlAnswer(body: string): GraphqlAnswer | undefined {
  let parsed: unknown;
  try {
    parsed = JSON.parse(body);
  } catch {
    return undefined;
  }
  if (typeof parsed !== "object" || parsed === null) {
    return undefined;
  }
  const { data, errors } = parsed as { data?: unknown; errors?: unknown };
  const list = Array.isArray(errors) ? (errors as unknown[]) : [];
  return {
    data: data ?? null,
    errors: list.map((error) => {
      const { message, extensions } = (error ?? {}) as { message?: unknown; extensions?: { code?: unknown } };
      return { code: extensions?.code, message };
    }),
  };
}

function firstCode(answer: GraphqlAnswer): string {
  const code = answer.errors[0]?.code;
  if (code === undefined) {
    return answer.errors.length === 0 ? "no error" : "an error without a code";
  }
  return typeof code === "string" && K7_CODES.has(code) ? code : "an unknown code";
}

function refusedWith(status: number, body: string, code: string): { answer?: GraphqlAnswer; reason?: string } {
  const answer = graphqlAnswer(body);
  if (status !== 200 || answer === undefined) {
    return { reason: `answered status ${String(status)}, not a GraphQL answer` };
  }
  if (answer.errors[0]?.code !== code) {
    return { answer, reason: `answered ${firstCode(answer)}, not ${code}` };
  }
  return answer.data === null ? { answer } : { answer, reason: `answered ${code} but with data` };
}

export function foreignCookieVerdict(status: number, headers: Headers, body: string): string | undefined {
  const allowed = headers.get("access-control-allow-origin");
  if (allowed === "*" || allowed === FOREIGN_ORIGIN) {
    return "the foreign origin got CORS permission";
  }
  if (headers.has("set-cookie")) {
    return "the hub set a cookie for the foreign origin";
  }
  if (status === 401 || status === 403) {
    return undefined;
  }
  return refusedWith(status, body, "UNAUTHENTICATED").reason;
}

export function keyAcceptedVerdict(status: number, body: string): string | undefined {
  const answer = graphqlAnswer(body);
  const me = (answer?.data as { me?: { __typename?: unknown } } | null)?.me;
  if (status === 200 && me?.__typename === "Operator") {
    return undefined;
  }
  return answer === undefined ? `answered status ${String(status)}` : `the hub did not take the key (${firstCode(answer)})`;
}

export function readOnlyVerdict(status: number, body: string): string | undefined {
  const { answer, reason } = refusedWith(status, body, "FORBIDDEN");
  const code = answer?.errors[0]?.code;
  if (reason === undefined || answer === undefined || code === "FORBIDDEN" || code === "UNAUTHENTICATED") {
    return reason;
  }
  return `not refused (${firstCode(answer)}): the key is a WRITE key, or the hub lets a READ key write; use a READ key`;
}

export function refusedRootVerdict(status: number, body: string): string | undefined {
  const { answer, reason } = refusedWith(status, body, "FORBIDDEN");
  if (reason !== undefined) {
    return reason;
  }
  return answer?.errors[0]?.message === READ_ONLY_MESSAGE ? "refused only as a read, not by the key-kind rule" : undefined;
}

export function clientPreflightVerdict(headers: Headers, origin: string): string | undefined {
  if (headers.get("access-control-allow-origin") !== origin) {
    return `the preflight from ${origin} is not allowed for that origin`;
  }
  const methods = (headers.get("access-control-allow-methods") ?? "").split(",").map((method) => method.trim());
  return methods.includes("POST") ? undefined : `the preflight from ${origin} does not allow POST`;
}

export function foreignPreflightVerdict(headers: Headers): string | undefined {
  const allowed = headers.get("access-control-allow-origin");
  if (allowed === "*" || allowed === FOREIGN_ORIGIN) {
    return "the foreign origin is allowed";
  }
  return headers.get("access-control-allow-credentials") === "true" ? "the foreign origin may send credentials" : undefined;
}

export function metricsRefusedVerdict(status: number): string | undefined {
  return status === 401 ? undefined : `answered status ${String(status)}, not 401`;
}

export type SocketOutcome =
  | { kind: "not-opened" }
  | { kind: "closed"; code: number }
  | { kind: "message"; acknowledged: boolean }
  | { kind: "silent" };

/** A foreign-origin socket is closed with 4403 at `connection_init` (D-3). */
export function socketVerdict(outcome: SocketOutcome): string | undefined {
  switch (outcome.kind) {
    case "not-opened":
      return "the socket never opened, so no 4403 at connection_init";
    case "closed":
      return outcome.code === 4403 ? undefined : `closed with ${String(outcome.code)}, not 4403`;
    case "message":
      return outcome.acknowledged ? "connection_init was acknowledged" : "answered connection_init with a message, not 4403";
    case "silent":
      return "no answer to connection_init";
  }
}
