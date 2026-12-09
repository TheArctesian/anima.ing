<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { StartTarget } from '../api';
  import type { SessionsState } from '../sessions.svelte';
  import { programWords } from '../words';
  import { startFolders, startInput, startNodes, startProjects, type StartDraft } from './start';

  interface Props {
    sessions: SessionsState;
  }

  const { sessions }: Props = $props();
  let targets = $state.raw<readonly StartTarget[]>([]);
  let draft = $state<StartDraft>({ device: '', program: 'claude_code', project: '', folder: '', prompt: '' });
  let problem = $state<string | null>(null);
  let done = $state<string | null>(null);
  let busy = $state(false);
  /** One launch ID for one start, kept for each retry of it (K10 Section 6.5 B); a change of the draft makes a new one. */
  let launch = $state(crypto.randomUUID());
  const nodes = $derived(startNodes(targets, sessions.nodes));
  const projects = $derived(startProjects(targets, draft.device, draft.program));
  const folders = $derived(startFolders(targets, draft.device, draft.program, draft.project));

  // Each opening reads the folders that the nodes offer now (TH33).
  $effect(() => {
    if (sessions.dialog !== 'start') return;
    problem = null;
    done = null;
    void sessions.api.targets().then((result) => {
      if (result.ok) targets = result.value;
      else problem = result.error.message;
    });
  });

  function changed(): void {
    launch = crypto.randomUUID();
    done = null;
  }

  async function start(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const read = startInput(draft, launch);
    if (!read.ok) {
      problem = read.words;
      return;
    }
    busy = true;
    const result = await sessions.api.start(read.input);
    busy = false;
    if (!result.ok) {
      problem = result.error.message;
      return;
    }
    problem = result.value.state === 'refused' || result.value.state === 'failed' ? `The computer did not start it: ${result.value.cause ?? result.value.state}.` : null;
    done = problem === null ? 'The session starts on the computer. It shows in Code as a thread of that computer.' : null;
  }
</script>

<!-- The start of a new session on a computer that the person chooses (THR-289, R-770); the hub as a place waits for TH210. -->
<Modal open={sessions.dialog === 'start'} title="Start a session on a computer" onClose={() => (sessions.dialog = null)} preset="md">
  <form id="session-start" class="form" onsubmit={start} oninput={changed} novalidate>
    <Field label="Computer" constraint="A computer shows here when it offers a folder for a program.">
      {#snippet children(link)}
        <Select {...link} bind:value={draft.device} onchange={() => ((draft.project = ''), (draft.folder = ''))}>
          <option value="">Choose a computer</option>
          {#each nodes as node (node.id)}<option value={node.id}>{node.name}</option>{/each}
        </Select>
      {/snippet}
    </Field>
    <Field label="Program">
      {#snippet children(link)}
        <Select {...link} bind:value={draft.program} onchange={() => ((draft.project = ''), (draft.folder = ''))}>
          {#each ['claude_code', 'codex'] as const as program (program)}<option value={program}>{programWords(program)}</option>{/each}
        </Select>
      {/snippet}
    </Field>
    <Field label="Project">
      {#snippet children(link)}
        <Select {...link} bind:value={draft.project} mono onchange={() => (draft.folder = '')}>
          <option value="">Choose a project</option>
          {#each projects as project (project)}<option value={project}>{project}</option>{/each}
        </Select>
      {/snippet}
    </Field>
    <Field label="Folder">
      {#snippet children(link)}
        <Select {...link} bind:value={draft.folder} mono>
          <option value="">Choose a folder</option>
          {#each folders as folder (folder)}<option value={folder}>{folder}</option>{/each}
        </Select>
      {/snippet}
    </Field>
    <Field label="First prompt">
      {#snippet children(link)}<textarea {...link} class="prompt" rows="4" bind:value={draft.prompt}></textarea>{/snippet}
    </Field>
    {#if problem !== null}<p class="problem" role="alert">{problem}</p>{/if}
    {#if done !== null}<p class="done" role="status">{done}</p>{/if}
  </form>
  {#snippet footer()}
    <FormButton tone="secondary" onclick={() => (sessions.dialog = null)}>Close</FormButton>
    <FormButton tone="primary" type="submit" form="session-start" disabled={busy}>Start</FormButton>
  {/snippet}
</Modal>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .prompt {
    box-sizing: border-box;
    inline-size: 100%;
    padding: var(--space-2) var(--space-3);
    background: var(--surface-base);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    color: var(--text);
    font: inherit;
    resize: vertical;
  }

  .prompt:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  .problem,
  .done {
    margin: 0;
    font-size: var(--text-sm);
  }

  .problem {
    color: var(--status-down-text);
  }

  .done {
    color: var(--code-quiet-text);
  }
</style>
