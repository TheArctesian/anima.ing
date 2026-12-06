<script lang="ts">
  import { onMount } from 'svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { ProjectScript } from '$lib/agent-threads/workspace/execution/project-scripts';
  import type { StepDraft, Workflow, WorkflowAction, WorkflowReply, WorkflowStep } from '$lib/agent-threads/workspace/execution/workflows';
  import Select from '$lib/forms/input/Select.svelte';
  import CodeIcon from '../../../icons/CodeIcon.svelte';
  import type { TerminalScriptContext } from '../../../panel/terminal/local/script-context';
  import Control from '../../row/Control.svelte';
  import { trackEvidence } from './evidence.svelte';
  import WorkflowAttention from './WorkflowAttention.svelte';
  import WorkflowConfirmDialog, { type WorkflowConfirmation } from './WorkflowConfirmDialog.svelte';
  import WorkflowDraftDialog from './WorkflowDraftDialog.svelte';
  import WorkflowSteps from './WorkflowSteps.svelte';
  import { cancelWorkflowTerminal } from './workflow-terminal';

  interface Props {
    thread: string;
    worktree: string;
    live: LiveThreads;
    terminal: TerminalScriptContext;
  }

  const { thread, worktree, live, terminal }: Props = $props();
  const region = $props.id();
  let mounted = false;
  let trigger = $state<HTMLButtonElement>();
  let open = $state(false);
  let capable = $state(false);
  let busy = $state(false);
  let problem = $state('');
  let unconfirmedPause = $state<string>();
  let flows = $state.raw<readonly Workflow[]>([]);
  let selected = $state<string>();
  let confirmation = $state.raw<WorkflowConfirmation>();
  let add = $state.raw<{ readonly id: string; readonly scripts: readonly ProjectScript[] }>();
  let awaiting = $state.raw<{ readonly id: string; readonly step: string; readonly session: string }>();
  let cancellationProblem = $state.raw<{ readonly session: string; readonly words: string }>();
  const flow = $derived(flows.find(({ id }) => id === selected));
  const running = $derived(flow?.steps.find(({ state }) => state.state === 'reserved')?.state);
  const active = $derived(running?.state === 'reserved');
  const pauseUnknown = $derived(flow !== undefined && unconfirmedPause === flow.id);
  const canPause = $derived(flow?.control !== undefined && flow.steps.some(({ state }) => state.state === 'pending'));
  const evidence = trackEvidence({ terminal: () => terminal, owner: () => ({ thread, worktree }), workflows: () => flows, selected: () => flow, mounted: () => mounted });

  onMount(() => {
    mounted = true;
    void load();
    const timer = setInterval(() => {
      if (!busy && (active || awaiting !== undefined) && selected !== undefined) void read(selected, true);
    }, 1_000);
    return () => { mounted = false; clearInterval(timer); };
  });

  function request(workflow: WorkflowAction['workflow']): Promise<Awaited<ReturnType<LiveThreads['call']>>> {
    return live.call({ call: 'local_workflow', workflow });
  }

  function put(saved: Workflow): void {
    flows = flows.some(({ id }) => id === saved.id)
      ? flows.map((row) => row.id === saved.id ? saved : row) : [...flows, saved];
    const pending = awaiting;
    if (pending?.id === saved.id && saved.steps.some(({ id, state }) => id === pending.step && state.state !== 'pending' && state.attempt === pending.session)) {
      awaiting = undefined;
      problem = '';
    }
  }

  function words(result: Awaited<ReturnType<LiveThreads['call']>>): string {
    if (!result.ok) return result.words;
    const reply = result.outcome.outcome === 'local_workflow' ? result.outcome.workflow : undefined;
    return reply?.kind === 'refused' ? reply.words : 'The runner could not confirm the workflow response.';
  }

  async function load(): Promise<void> {
    busy = true;
    problem = '';
    const version = await live.call({ call: 'version' });
    if (!mounted) return;
    capable = version.ok && version.outcome.outcome === 'version' && version.outcome.workflowRuns === true;
    if (!capable) {
      busy = false;
      problem = version.ok ? 'Workflows require a newer thread runner.' : version.words;
      return;
    }
    const result = await request({ kind: 'list', thread });
    if (!mounted) return;
    busy = false;
    if (result.ok && result.outcome.outcome === 'local_workflow' && result.outcome.workflow.kind === 'listed') {
      flows = result.outcome.workflow.workflows;
      selected = flows.find(({ id }) => id === selected)?.id ?? flows[0]?.id;
      if (selected !== undefined) await read(selected);
    } else {
      problem = words(result);
    }
  }

  async function read(id: string, quiet = false): Promise<void> {
    if (busy) return;
    busy = true;
    const result = await request({ kind: 'read', id, thread });
    if (!mounted) return;
    busy = false;
    if (result.ok && result.outcome.outcome === 'local_workflow' && result.outcome.workflow.kind === 'saved' && result.outcome.workflow.state.id === id) {
      const saved = result.outcome.workflow.state;
      put(saved);
      if (!quiet) acceptRefresh(saved);
    } else if (!quiet) {
      problem = words(result);
    }
  }

  function acceptRefresh(saved: Workflow): void {
    if (unconfirmedPause === saved.id) unconfirmedPause = undefined;
    if (awaiting === undefined) {
      problem = '';
      return;
    }
    const pending = awaiting;
    const current = saved.id === pending.id ? saved.steps.find(({ id }) => id === pending.step) : undefined;
    if (current === undefined) return;
    awaiting = undefined;
    problem = current.state.state === 'pending'
      ? 'The runner has no recorded attempt for this step. Review the command before running it.'
      : 'The runner recorded a different session for this step.';
  }

  function toggle(): void {
    open = !open;
    if (open && !busy) void load();
  }

  function reviewAttention(id: string): void {
    open = true;
    selected = id;
    void read(id);
  }

  async function setPaused(): Promise<void> {
    if (busy || pauseUnknown || flow?.control === undefined) return;
    const { id, control } = flow;
    const paused = !control.paused;
    busy = true;
    problem = '';
    const result = await request({ kind: 'set_paused', id, thread, paused, expected: control.revision });
    if (!mounted) return;
    busy = false;
    const reply = result.ok && result.outcome.outcome === 'local_workflow' ? result.outcome.workflow : undefined;
    if (reply?.kind === 'saved' && reply.state.id === id && reply.state.control?.paused === paused
      && reply.state.control.revision === control.revision + 1) {
      put(reply.state);
    } else {
      unconfirmedPause = id;
      problem = 'The pause change could not be confirmed. Refresh the workflow before trying again.';
    }
  }

  async function newWorkflow(): Promise<void> {
    if (busy) return;
    busy = true;
    problem = '';
    const scripts = await terminal.calls.call({ kind: 'project_scripts', thread, worktree, action: { kind: 'list' } });
    if (!mounted) return;
    busy = false;
    if (scripts.kind === 'project_scripts' && scripts.worktree === worktree) {
      if (scripts.scripts.length === 0) problem = 'Create a project script before adding a workflow.';
      else add = { id: crypto.randomUUID(), scripts: scripts.scripts };
    } else {
      problem = scripts.kind === 'refused' ? scripts.words : 'Project scripts are unavailable.';
    }
  }

  async function save(name: string, steps: readonly StepDraft[]): Promise<void> {
    if (busy || add === undefined) return;
    const { id } = add;
    busy = true;
    problem = '';
    const result = await request({ kind: 'create', thread, id, name, steps });
    if (!mounted) return;
    busy = false;
    if (result.ok && result.outcome.outcome === 'local_workflow' && result.outcome.workflow.kind === 'saved' && result.outcome.workflow.state.id === id) {
      put(result.outcome.workflow.state);
      selected = id;
      add = undefined;
    } else {
      problem = words(result);
    }
  }

  async function prepare(step: WorkflowStep): Promise<void> {
    const id = selected;
    if (busy || pauseUnknown || awaiting !== undefined || id === undefined) return;
    busy = true;
    problem = '';
    const result = await request({ kind: 'prepare', id, thread, step: step.id });
    if (!mounted) return;
    busy = false;
    const prepared = result.ok && result.outcome.outcome === 'local_workflow' ? result.outcome.workflow : undefined;
    if (prepared?.kind === 'prepared' && prepared.step === step.id
      && prepared.script.id === step.draft.script && prepared.script.revision === step.draft.revision) {
      confirmation = { kind: 'run', id, step, session: prepared.session, script: prepared.script };
    } else {
      problem = words(result);
    }
  }

  async function cancelStep(step: WorkflowStep): Promise<void> {
    const id = selected;
    if (busy || awaiting !== undefined || id === undefined || step.state.state !== 'reserved') return;
    const session = step.state.attempt;
    busy = true;
    cancellationProblem = undefined;
    const cancelled = await cancelWorkflowTerminal(terminal.calls, { thread, worktree, session }, () => mounted);
    if (!mounted) return;
    busy = false;
    if (cancelled !== '') cancellationProblem = { session, words: cancelled };
    await read(id, true);
  }

  function reviewUncertain(step: WorkflowStep): void {
    if (busy || selected === undefined || step.state.state !== 'effects_unconfirmed') return;
    problem = '';
    confirmation = { kind: 'continue', id: selected, step, session: step.state.attempt };
  }

  async function confirm(): Promise<void> {
    const choice = confirmation;
    if (busy || choice === undefined) return;
    busy = true;
    problem = '';
    const { id, session } = choice;
    const step = choice.step.id;
    const action = choice.kind === 'run' ? { kind: 'run', session } as const : { kind: 'acknowledge', attempt: session } as const;
    const result = await request({ ...action, id, thread, step });
    if (!mounted) return;
    busy = false;
    confirmation = undefined;
    const saved = result.ok && result.outcome.outcome === 'local_workflow' ? result.outcome.workflow : undefined;
    if (acceptConfirmation(choice, saved)) return;
    if (choice.kind === 'run' && saved?.kind !== 'refused') {
      awaiting = { id, step, session };
      problem = 'The runner did not confirm this step. Check its session and refresh the workflow.';
    } else {
      problem = words(result);
    }
  }

  function acceptConfirmation(choice: WorkflowConfirmation, reply: WorkflowReply | undefined): boolean {
    if (reply?.kind !== 'saved' || reply.state.id !== choice.id) return false;
    const attempt = reply.state.steps.find((item) => item.id === choice.step.id)?.state;
    if (attempt === undefined || attempt.state === 'pending' || attempt.attempt !== choice.session) return false;
    put(reply.state);
    if (choice.kind === 'run' && attempt.state === 'reserved') terminal.attach(thread, worktree, choice.session);
    return true;
  }
</script>

<Control bind:element={trigger} aria-expanded={open} aria-controls={region} onclick={toggle}>
  <CodeIcon name="list-checks" />
  <span class="details-label">Workflows</span>
</Control>
<WorkflowAttention workflows={flows} evidence={evidence.sessions} {busy} onReview={reviewAttention} onOutput={(session) => void evidence.open(session)} />
<div id={region} hidden={!open} class="workflows" aria-busy={busy}>
  {#if capable}
    <div class="actions">
      <Control part="meta" blocked={busy || flows.length >= 8} onclick={() => void newWorkflow()}>New workflow</Control>
      <Control part="meta" tone="muted" blocked={busy} onclick={() => { if (selected === undefined) void load(); else void read(selected); }}>Refresh</Control>
    </div>
    {#if flows.length > 0}
      <label for={`${region}-selected`}>Workflow</label>
      <div class="selector">
        <Select id={`${region}-selected`} value={selected} disabled={busy} onchange={(event) => {
          selected = event.currentTarget.value;
          void read(selected);
        }}>
          {#each flows as item (item.id)}<option value={item.id}>{item.name}</option>{/each}
        </Select>
      </div>
    {:else if !busy}
      <p>No workflows for this worktree.</p>
    {/if}
    {#if flow !== undefined}
      {#if canPause}
        <Control part="meta" blocked={busy || pauseUnknown || awaiting !== undefined} onclick={() => void setPaused()}>
          {flow.control?.paused === true ? 'Resume workflow' : 'Pause workflow'}
        </Control>
      {/if}
      {#if flow.control?.paused === true}<p role="status">Paused. {active ? 'The running step can finish.' : 'Resume to start the next step.'}</p>{/if}
      <WorkflowSteps {flow} closedSessions={evidence.closed} evidence={evidence.sessions} busy={busy || awaiting !== undefined} runBlocked={pauseUnknown} onPrepare={(step) => void prepare(step)} onCancel={(step) => void cancelStep(step)}
        onConfirmContinue={reviewUncertain} onOutput={(session) => void evidence.open(session)} />
    {/if}
  {/if}
  {#if problem !== '' && add === undefined}<p role="alert">{problem}</p>{/if}
  {#if running?.state === 'reserved' && cancellationProblem?.session === running.attempt}<p role="alert">{cancellationProblem.words}</p>{/if}
  {#if awaiting !== undefined && awaiting.id === selected}<p>Session <code>{awaiting.session}</code></p>{/if}
</div>

{#if add !== undefined}
  <WorkflowDraftDialog scripts={add.scripts} {busy} {problem} onClose={() => { if (!busy) add = undefined; }} onSave={(name, steps) => void save(name, steps)} />
{/if}

<WorkflowConfirmDialog {confirmation} {busy} {worktree} returnTo={() => trigger}
  onClose={() => { if (!busy) confirmation = undefined; }} onConfirm={() => void confirm()} />

<style>
  .workflows {
    padding-inline: var(--details-row-pad);
    font-size: var(--code-text-small);
  }

  .actions {
    display: flex;
    justify-content: space-between;
  }

  .selector {
    display: grid;
    margin-block-start: var(--space-1);
  }

  code,
  p {
    overflow-wrap: anywhere;
  }
</style>
