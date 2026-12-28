import type { Hub as WholeHub, HubError, HubResult } from '$lib/hub/hub';
import { agentTermsApi, type AgentTerms, type AgentTermsApi } from './api';
import { AGENT_NAMES } from './copy';
import type { AgentPlace } from './place';

type Hub = Pick<WholeHub, 'request'>;

/** What the open dialog asks. */
export interface TermsQuestion {
  readonly terms: AgentTerms;
  /** The name of the place: a device, the hub, or this computer. */
  readonly place: string;
  /** Records the answer; an error stays in the dialog. */
  readonly answer: (confirm: boolean) => Promise<HubError | null>;
  readonly done: (confirmed: boolean) => void;
}

/** The one dialog of the window: `TermsDialog` in the layout shows it over any page. */
export const asking = $state<{ question: TermsQuestion | null }>({ question: null });

const ALLOWED: HubResult<true> = { ok: true, value: true };

function notNow({ program }: AgentPlace): HubResult<never> {
  return { ok: false, error: { code: 'FORBIDDEN', message: `Nothing was sent. Confirm the terms of ${AGENT_NAMES[program]} to use it here.` } };
}

function ask(question: Omit<TermsQuestion, 'done'>): Promise<boolean> {
  if (asking.question !== null) return Promise.resolve(false);
  return new Promise((resolve) => {
    asking.question = {
      ...question,
      done: (confirmed) => {
        asking.question = null;
        resolve(confirmed);
      },
    };
  });
}

/** Opens the dialog for `terms` on a device or on the hub; true after Confirm (THR-233). */
export function askTerms(api: AgentTermsApi, at: AgentPlace, terms: AgentTerms, name: string | null): Promise<boolean> {
  return ask({
    terms,
    place: name ?? 'the hub',
    answer: async (confirm) => {
      const result = await api.answer(at, terms.revision, confirm ? 'confirm' : 'not_now');
      return result.ok ? null : result.error;
    },
  });
}

/** Lets a first use of the agent go on only once its terms are confirmed there; asks when they are not. */
export async function confirmTerms(hub: Hub, at: AgentPlace): Promise<HubResult<true>> {
  const api = agentTermsApi(hub);
  const read = await api.read(at.device);
  // An older hub has no confirmation and refuses nothing.
  if (!read.ok) return read.error.code === 'unserved' ? ALLOWED : read;
  const terms = read.value.rows.find((row) => row.program === at.program);
  if (terms === undefined || (terms.confirmedAt ?? null) !== null) return ALLOWED;
  return (await askTerms(api, at, terms, read.value.name)) ? ALLOWED : notNow(at);
}

/** Sends a start, and sends the same start again after each confirmation that the hub asks for (THR-234). */
export async function afterTerms<T>(hub: Hub, send: () => Promise<HubResult<T>>): Promise<HubResult<T>> {
  for (;;) {
    const result = await send();
    if (result.ok || result.error.code !== 'INTERNAL' || result.error.terms === undefined) return result;
    const confirmed = await confirmTerms(hub, result.error.terms);
    if (!confirmed.ok) return confirmed;
  }
}

const KEPT = 'anima-agent-terms';

function kept(storage: Storage | null): Record<string, string> {
  try {
    const value: unknown = JSON.parse(storage?.getItem(KEPT) ?? '{}');
    return typeof value === 'object' && value !== null ? { ...value } as Record<string, string> : {};
  } catch {
    return {};
  }
}

/**
 * The same question before a start by the runner of this computer, which the hub does not see. `device` is this
 * computer in the hub; when it is not enrolled there, or the hub does not answer, the revision that this window kept counts.
 */
export async function confirmHere(hub: Hub, at: AgentPlace, storage: Storage | null): Promise<HubResult<true>> {
  const api = agentTermsApi(hub);
  const read = await api.read(at.device);
  const known = kept(storage)[at.program];
  if (!read.ok) return read.error.code === 'unserved' || (read.error.code === 'unreachable' && known !== undefined) ? ALLOWED : read;
  const terms = read.value.rows.find((row) => row.program === at.program);
  if (terms === undefined) return ALLOWED;
  const enrolled = at.device !== null;
  if (!(enrolled ? (terms.confirmedAt ?? null) !== null : known === terms.revision)) {
    const confirmed = enrolled
      ? await askTerms(api, at, terms, read.value.name)
      : await ask({ terms, place: 'this computer', answer: () => Promise.resolve(null) });
    if (!confirmed) return notNow(at);
  }
  try {
    storage?.setItem(KEPT, JSON.stringify({ ...kept(storage), [at.program]: terms.revision }));
  } catch {
    // A full or refused storage only means that the question comes again.
  }
  return ALLOWED;
}
