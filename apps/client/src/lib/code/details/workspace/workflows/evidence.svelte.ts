import type { Workflow } from '$lib/agent-threads/workspace/execution/workflows';
import type { TerminalScriptContext } from '../../../panel/terminal/local/script-context';
import { workflowEvidence, workflowTerminalStatus } from './workflow-terminal';

interface EvidenceScope {
  readonly terminal: () => TerminalScriptContext;
  readonly owner: () => { thread: string; worktree: string };
  readonly workflows: () => readonly Workflow[];
  readonly selected: () => Workflow | undefined;
  readonly mounted: () => boolean;
}

export function trackEvidence({ terminal, owner, workflows, selected, mounted }: EvidenceScope) {
  let sessions = $state.raw<ReadonlySet<string>>();
  let closed = $state.raw<readonly string[]>([]);
  let request = 0;
  const attemptKey = $derived(workflows().flatMap(({ steps }) =>
    steps.flatMap(({ state }) => state.state === 'pending' ? [] : [`${state.state}/${state.attempt}`]))
    .join(' '));
  const unconfirmed = $derived(selected()?.steps.flatMap(({ state }) => state.state === 'effects_unconfirmed' ? [state.attempt] : []).join(' ') ?? '');

  $effect(() => {
    if (attemptKey === '') return;
    void refresh(owner().thread);
  });

  $effect(() => {
    const attempts = unconfirmed.split(' ').filter(Boolean);
    const target = owner();
    const calls = terminal().calls;
    let current = true;
    void Promise.all(attempts.map(async (session) => {
      const status = await workflowTerminalStatus(calls, { ...target, session });
      return status?.kind === 'closed' ? [session] : [];
    })).then((matches) => { if (current) closed = matches.flat(); });
    return () => { current = false; };
  });

  async function refresh(thread: string): Promise<ReadonlySet<string> | undefined> {
    const issued = ++request;
    const current = await workflowEvidence(terminal().calls, thread);
    if (!mounted() || issued !== request) return undefined;
    sessions = current;
    return current;
  }

  async function open(session: string): Promise<void> {
    const { thread, worktree } = owner();
    const current = await refresh(thread);
    if (mounted() && current?.has(session)) terminal().attach(thread, worktree, session);
  }

  return { get sessions() { return sessions; }, get closed() { return closed; }, open };
}
