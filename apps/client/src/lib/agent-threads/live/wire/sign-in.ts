import type { Program } from '../../thread';

/** What the person signs a program of this computer in with (THR-358). */
export type SignInWith = 'github_copilot' | 'opencode_account' | ProviderKey;
/** An API key that the person types, for a provider with no sign-in in a browser. */
export type ProviderKey = 'anthropic_key' | 'gemini_key' | 'openrouter_key';
export type SignInProgram = Extract<Program, 'copilot' | 'opencode'>;

export const SIGN_INS: Readonly<Record<SignInProgram, readonly SignInWith[]>> = {
  copilot: ['github_copilot'],
  opencode: ['opencode_account', 'github_copilot', 'anthropic_key', 'gemini_key', 'openrouter_key'],
};

const ENDS = ['signed_in', 'already_signed_in', 'no_models', 'cancelled', 'expired', 'refused', 'failed'] as const;
export type SignInEnd = (typeof ENDS)[number];

export type SignInStep =
  | { readonly phase: 'starting' | 'checking' | SignInEnd }
  /** `page` and `code` are one-time: never logged, kept or announced (LOG-007). */
  | { readonly phase: 'waiting'; readonly page: string; readonly code: string | null };

export type SignIn = { readonly program: SignInProgram; readonly with: SignInWith } & SignInStep;

export type SignInAction =
  | { readonly call: 'sign_in'; readonly program: SignInProgram; readonly with: SignInWith; readonly again?: true; readonly key?: string }
  | { readonly call: 'sign_in_state' | 'cancel_sign_in' }
  /** The prompt that did not go because nobody was signed in, in a new thread that takes the place of `thread`. */
  | { readonly call: 'send_again'; readonly thread: string };

export interface SignInOutcome {
  readonly outcome: 'sign_in';
  /** Null when no sign-in started since the runner did. */
  readonly signIn: SignIn | null;
}

const PHASES: readonly string[] = ['starting', 'checking', ...ENDS];
const COPILOT_CLIENT = 'Ov23ctDVkRmgkPke0Mmm';

export function signsIn(program: Program): program is SignInProgram {
  return Object.hasOwn(SIGN_INS, program);
}

export function isSignInEnd(phase: SignInStep['phase']): phase is SignInEnd {
  return (ENDS as readonly string[]).includes(phase);
}

/** The same rule as the runner. The provider says later if the key works. */
export function isProviderKey(key: string): boolean {
  return /^[\x21-\x7e]{8,512}$/u.test(key);
}

function plainAddress(page: string): URL | null {
  if (page.length > 2048 || !/^https:\/\/[\x21-\x7e]+$/u.test(page) || page.includes('#')) return null;
  const url = URL.parse(page);
  return url !== null && url.username === '' && url.password === '' && url.port === '' ? url : null;
}

function copilotPage(url: URL): boolean {
  const query = url.searchParams;
  const names = [...query.keys()];
  const back = /^http:\/\/127\.0\.0\.1:([1-9]\d{0,4})\/callback$/u.exec(query.get('redirect_uri') ?? '');
  return (
    url.host === 'github.com' &&
    url.pathname === '/login/oauth/authorize' &&
    new Set(names).size === names.length &&
    query.get('client_id') === COPILOT_CLIENT &&
    query.get('code_challenge_method') === 'S256' &&
    (query.get('state') ?? '') !== '' &&
    (query.get('code_challenge') ?? '') !== '' &&
    Number(back?.[1] ?? 65_536) < 65_536
  );
}

/** The same rule as the runner (`control/programs/sign_in/pages.rs`): no other page goes to the browser. */
export function signInPage(program: SignInProgram, way: SignInWith, page: string): boolean {
  const url = plainAddress(page);
  if (url === null) return false;
  if (program === 'copilot') return way === 'github_copilot' && copilotPage(url);
  if (way === 'github_copilot') return page === 'https://github.com/login/device';
  if (way !== 'opencode_account') return false;
  return url.host === 'opencode.ai';
}

function stepFrom(program: SignInProgram, way: SignInWith, { phase, page, code }: Readonly<Record<string, unknown>>): SignInStep | null {
  if (typeof phase !== 'string') return null;
  if (phase !== 'waiting') return PHASES.includes(phase) ? { phase: phase as 'starting' | 'checking' | SignInEnd } : null;
  if (typeof page !== 'string' || !signInPage(program, way, page)) return null;
  if (code === undefined || code === null) return { phase, page, code: null };
  return typeof code === 'string' && /^[A-Z\d]{4}-[A-Z\d]{4}$/u.test(code) ? { phase, page, code } : null;
}

export function signInFrom(value: unknown): SignInOutcome | null {
  if (value === undefined || value === null) return { outcome: 'sign_in', signIn: null };
  if (typeof value !== 'object') return null;
  const row = value as Readonly<Record<string, unknown>>;
  const program = (Object.keys(SIGN_INS) as SignInProgram[]).find((each) => each === row.program);
  const way = program === undefined ? undefined : SIGN_INS[program].find((each) => each === row.with);
  if (program === undefined || way === undefined) return null;
  const step = stepFrom(program, way, row);
  return step === null ? null : { outcome: 'sign_in', signIn: { program, with: way, ...step } };
}
