<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import { botsApi } from '../../bots/api';
  import { runnerWords } from '../../bots/runner/runner';
  import { sessionsApi } from '../../sessions/api';
  import { HUB_LOAD_COPY } from '../../sessions/start/start';
  import { programName } from '$lib/agent-threads/thread';
  import type { StartTarget } from '../api';
  import CodeIcon from '../../icons/CodeIcon.svelte';

  type Program = StartTarget['program'];
  const { onnodes, choose, disabled }: {
    onnodes?: (() => void) | undefined;
    choose: (project: string, program: Program) => void;
    disabled: boolean;
  } = $props();
  const hub = useHub();
  let message = $state('Checking the hub runner…');
  let projects = $state.raw<readonly string[]>([]);
  let programs = $state.raw<readonly Program[]>([]);
  let project = $state('');
  let program = $state<Program>('codex');
  let accepted = $state(false);
  let loading = $state(false);

  async function load(): Promise<void> {
    if (loading || projects.length) return;
    loading = true;
    try {
      const runner = await botsApi(hub).runner();
      if (!runner.ok) { message = 'Could not check the hub runner.'; return; }
      const words = runnerWords(runner.value);
      if (!words.ready) { message = words.title; return; }
      const choices = await sessionsApi(hub).choices();
      if (!choices.ok) { message = 'Could not load repositories.'; return; }
      programs = runner.value.programs.map((item) => item.program);
      const first = programs[0];
      if (!first) { message = 'No agents available on the hub.'; return; }
      program = first;
      projects = choices.value.hubProjects;
      message = 'No active GitHub repositories connected to this hub.';
    } finally {
      loading = false;
    }
  }
</script>

{#if onnodes}
  <button type="button" class="managed" {disabled} onclick={onnodes}>
    <CodeIcon name="server" size="lg" />
    <span>Managed workspace<small>Create or reopen a persistent checkout on an AnimaOS node.</small></span>
    <CodeIcon name="chevron-right" />
  </button>
{/if}
<details ontoggle={(event) => { if (event.currentTarget.open) void load(); }}>
  <summary><CodeIcon name="folder-tree" />Run on the hub</summary>
  {#if projects.length}
    <div class="fields">
      <p>Each run gets a fresh checkout. Push changes before the run ends to keep them.</p>
      <label>Repository<select bind:value={project} {disabled}>
        <option value="">Choose a repository</option>
        {#each projects as name (name)}<option value={name}>{name}</option>{/each}
      </select></label>
      <label>Agent<select bind:value={program} {disabled}>
        {#each programs as id (id)}<option value={id}>{programName(id)}</option>{/each}
      </select></label>
      <label class="warning"><input type="checkbox" bind:checked={accepted} {disabled} />{HUB_LOAD_COPY}</label>
      <button type="button" disabled={disabled || !accepted || !project} onclick={() => choose(project, program)}>Use hub · Supervised</button>
    </div>
  {:else}
    <p role="status">{message}</p>
  {/if}
</details>

<style>
  button, summary { display: flex; align-items: center; gap: var(--space-3); min-block-size: var(--target-min-touch); cursor: pointer; font: inherit; color: var(--text); border: 0; background: transparent; text-align: start; padding: 0; }
  .managed { padding-block: var(--space-2); }
  span { flex: 1; }
  small, p { display: block; color: var(--text-secondary); line-height: var(--leading-normal); }
  summary::after { content: '+'; margin-inline-start: auto; }
  details[open] summary::after { content: '−'; }
  .fields { display: grid; gap: var(--space-3); grid-template-columns: minmax(0, 1fr); }
  .fields button { justify-content: center; border-radius: var(--radius-pill); background: var(--text); color: var(--surface-base); }
  .fields .warning { display: flex; align-items: start; }
  button:disabled { opacity: var(--opacity-disabled); }
  select { min-inline-size: 0; }
</style>
