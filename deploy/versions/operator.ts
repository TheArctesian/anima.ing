// The operator of the gate: a random password and a TOTP secret, made by the hub of one version
// (FRN-004). Both stay in memory and go to the hub on standard input only (LOG-007).
import { signIn, type Session } from "./api.ts";
import type { Setup } from "./database.ts";
import { hubCommand } from "./hub.ts";
import { SYSTEM_CLOCK, type Clock } from "./processes.ts";
import type { Programs } from "./programs.ts";
import { base32, nextStep, STEP_MS, totpCode } from "./totp.ts";

export interface Operator {
  username: string;
  password: string;
  secret: Uint8Array;
  /** The last step whose code a hub took: the hub takes no step twice (SEC-002). */
  lastStep?: number;
}

function randomPassword(): string {
  return Buffer.from(crypto.getRandomValues(new Uint8Array(24))).toString("base64url");
}

/** `anima-hub operator totp <name> --new`, then `operator create` with the password, the secret and a code. */
export async function createOperator(programs: Programs, setup: Setup, username: string, clock: Clock = SYSTEM_CLOCK): Promise<Operator> {
  const made = await hubCommand(programs, setup, ["operator", "totp", username, "--new"]);
  if (made.code !== 0) throw new Error(`anima-hub ${programs.version} operator totp --new failed: ${made.stderr.trim()}`);
  let secretText: unknown;
  try {
    secretText = (JSON.parse(made.stdout) as { secret?: unknown }).secret;
  } catch {
    // The output holds the secret: it is never part of a message.
    throw new Error(`anima-hub ${programs.version} operator totp --new gave no JSON`);
  }
  if (typeof secretText !== "string") throw new Error(`anima-hub ${programs.version} operator totp --new gave no secret`);
  const operator: Operator = { username, password: randomPassword(), secret: base32(secretText) };
  const code = await nextCode(operator, clock);
  const created = await hubCommand(programs, setup, ["operator", "create", username], `${operator.password}\n${secretText}\n${code}\n`);
  if (created.code !== 0) throw new Error(`anima-hub ${programs.version} operator create failed: ${created.stderr.trim()}`);
  return operator;
}

/** The code of the next step that the hub takes; it waits for that step when it must. */
async function nextCode(operator: Operator, clock: Clock): Promise<string> {
  for (;;) {
    const step = nextStep(clock.now(), operator.lastStep);
    if (step !== undefined) {
      operator.lastStep = step;
      return totpCode(operator.secret, step);
    }
    await clock.sleep(STEP_MS - (clock.now() % STEP_MS) + 50);
  }
}

export async function signInAs(listen: string, operator: Operator, clock: Clock = SYSTEM_CLOCK): Promise<Session> {
  return signIn(listen, operator.username, operator.password, await nextCode(operator, clock));
}
