// The reads and writes of the version gates through the hub API (K1), as the operator.
// The sign-in token and the enrolment codes stay in memory; no message of the gate holds one (LOG-007).

export interface Session {
  listen: string;
  token: string;
}

interface Answer {
  data?: Record<string, unknown>;
  errors?: { message?: string }[];
}

/** Only the messages of the errors: a variable can hold a password. */
async function ask(listen: string, token: string | undefined, query: string, variables: Record<string, unknown>): Promise<Record<string, unknown>> {
  const headers: Record<string, string> = { "content-type": "application/json" };
  if (token !== undefined) headers["authorization"] = `Bearer ${token}`;
  const response = await fetch(`http://${listen}/graphql`, { method: "POST", headers, body: JSON.stringify({ query, variables }) });
  const text = await response.text();
  let answer: Answer;
  try {
    answer = JSON.parse(text) as Answer;
  } catch {
    throw new Error(`the hub at ${listen} gave ${response.status} and no JSON`);
  }
  if (answer.errors !== undefined && answer.errors.length > 0) {
    throw new Error(`the hub at ${listen} refused: ${answer.errors.map((error) => error.message ?? "?").join("; ")}`);
  }
  if (answer.data === undefined) throw new Error(`the hub at ${listen} gave no data`);
  return answer.data;
}

function field<T>(data: Record<string, unknown>, ...path: string[]): T {
  let value: unknown = data;
  for (const key of path) value = (value as Record<string, unknown> | null)?.[key];
  return value as T;
}

export async function signIn(listen: string, username: string, password: string, totpCode: string): Promise<Session> {
  const data = await ask(listen, undefined, "mutation($input: LoginInput!) { login(input: $input) { token } }", {
    input: { username, password, totpCode },
  });
  return { listen, token: field<string>(data, "login", "token") };
}

/** The same token on a different hub of the same database: a sign-in is a row, not a process. */
export function at(session: Session, listen: string): Session {
  return { listen, token: session.token };
}

export async function addSite(session: Session): Promise<string> {
  const data = await ask(session.listen, session.token, "mutation($name: String!, $subnet: Cidr!) { createSite(name: $name, subnet: $subnet) { id } }", {
    name: "Version gates",
    subnet: "192.0.2.0/24",
  });
  return field<string>(data, "createSite", "id");
}

/** A device with no check, so the hub probes nothing; its daemon gives its figures. */
export async function addDevice(session: Session, siteId: string, name: string): Promise<string> {
  const data = await ask(session.listen, session.token, "mutation($input: CreateDeviceInput!) { createDevice(input: $input) { id } }", {
    input: { siteId, name, host: "192.0.2.10", addDefaultCheck: false },
  });
  return field<string>(data, "createDevice", "id");
}

/** An enrolment code (MET-012): a secret of one use, given only to the daemon on its standard input. */
export async function enrolmentCode(session: Session, deviceId: string): Promise<string> {
  const data = await ask(session.listen, session.token, "mutation($id: ID!) { enrolDaemon(deviceId: $id) { code } }", { id: deviceId });
  return field<string>(data, "enrolDaemon", "code");
}

export interface Pushes {
  /** The version from the last batch that the hub accepted from the device's daemon (R-122, ROL-051). */
  version: string | null;
  /** True when no batch came in the last 30 seconds (MET-018). */
  stale: boolean;
}

export async function pushes(session: Session, deviceId: string): Promise<Pushes> {
  const data = await ask(session.listen, session.token, "query($id: ID!) { device(id: $id) { daemonVersion metricsStale } }", { id: deviceId });
  return { version: field<string | null>(data, "device", "daemonVersion") ?? null, stale: field<boolean>(data, "device", "metricsStale") };
}

/** A basic read of each device (DEV-001), as the client makes it first. */
export async function deviceNames(session: Session): Promise<string[]> {
  const data = await ask(session.listen, session.token, "query { devices(first: 50) { edges { node { name } } } }", {});
  return field<{ node: { name: string } }[]>(data, "devices", "edges").map((edge) => edge.node.name);
}
