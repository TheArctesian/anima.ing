<script lang="ts">
  import '../disclosure/summary.css';
  import { useHub } from '$lib/hub/context';
  import { botsApi, type HubRunner, type HubSignIn } from '../../bots/api';
  import { runnerWords } from '../../bots/runner/runner';
  import { sessionsApi } from '../../sessions/api';
  import { HUB_LOAD_COPY } from '../../sessions/start/start';
  import { programName } from '$lib/agent-threads/thread';
  import AccountFold from '../../accounts/AccountFold.svelte';
  import { accountField, accountFor, type Wanted } from '../../accounts/choice';
  import { AccountMenu } from '../../accounts/menu.svelte';
  import HubSignInPanel from './HubSignIn.svelte';
  import { refusalWords } from '../../bots/bots.svelte';
  import { canKeepWorkspace, type HubStart, type StartTarget } from '../api';
  import CodeIcon from '../../icons/CodeIcon.svelte';

  type Program = StartTarget['program'];
  const { onnodes, choose, disabled }: {
    onnodes?: (() => void) | undefined;
    choose: (start: HubStart) => void;
    disabled: boolean;
  } = $props();
  const hub = useHub();
  const agents: readonly Program[] = ['claude_code', 'codex'];
  let runner = $state.raw<HubRunner>();
  let copies = $state.raw<readonly HubSignIn[]>([]);
  let nodes = $state.raw<ReadonlyMap<string, string>>(new Map());
  let accountError = $state('');
  let projects = $state.raw<readonly string[]>([]);
  let projectError = $state('');
  let project = $state('');
  let program = $state<Program>();
  let accepted = $state(false);
  let supported = $state(false);
  let keep = $state(false);
  let loading = $state(false);
  let busy = $state(false);
  const blocked = $derived(disabled || loading || busy);
  const words = $derived(runner && runnerWords(runner));
  const free = $derived(runner ? Math.max(0, runner.slots - runner.activeRuns) : 0);
  const copy = $derived(copies.find((item) => item.program === program));
  const menu = new AccountMenu(hub);
  let wanted = $state<Wanted>(null);
  const held = $derived(program === undefined ? [] : menu.of(program));
  const account = $derived(accountFor(held, wanted));
  // The one sign-in of a program stays as it was. An API key is an account only.
  const several = $derived(held.length > 1 || account?.kind === 'API_KEY');
  const offered = $derived(runner?.programs.some((item) => item.program === program));

  function firstAgent(): Program {
    return runner?.programs.find((item) => copies.some((signIn) => signIn.program === item.program))?.program
      ?? runner?.programs[0]?.program ?? 'claude_code';
  }

  function use(): void {
    const given = accountField(held, wanted);
    if (program === undefined || given === null) return;
    choose({ project, program, ...(keep && supported && { persistWorkspace: true }), ...(several && given), ...(held.length > 1 && account && { accountName: account.label }) });
  }

  async function load(): Promise<void> {
    if (loading || busy) return;
    loading = true;
    try {
      const api = botsApi(hub);
      const [info, accounts, choices, persistent] = await Promise.all([
        api.runner(), api.signIns(), sessionsApi(hub).choices(), canKeepWorkspace(hub), menu.load(),
      ]);
      runner = info.ok ? info.value : undefined;
      copies = accounts.ok ? accounts.value : [];
      accountError = accounts.ok ? '' : refusalWords(accounts);
      program ??= firstAgent();
      nodes = new Map(choices.ok ? choices.value.devices.map((node) => [node.id, node.name]) : []);
      projects = choices.ok ? choices.value.hubProjects : [];
      projectError = choices.ok ? 'No active GitHub repositories connected to this hub.' : 'Could not load repositories.';
      if (!projects.includes(project)) project = '';
      supported = persistent;
      if (!supported || !project) keep = false;
    } finally {
      loading = false;
    }
  }
</script>

{#if onnodes}
  <button type="button" class="managed" {disabled} onclick={onnodes}>
    <CodeIcon name="server" size="lg" />
    <span>Managed workspace<small>Create or reopen a persistent checkout on an Anima OS computer.</small></span>
    <CodeIcon name="chevron-right" />
  </button>
{/if}
<details ontoggle={(event) => { if (event.currentTarget.open) void load(); }}>
  <summary class="code-phone-disclosure"><CodeIcon name="folder-tree" /><span>Run on the hub</span><CodeIcon name="chevron-down" /></summary>
  {#if loading}
    <p role="status">Checking the hub…</p>
  {:else if program}
    <div class="fields">
      <div class="status">
        <span role="status">
          {#if words?.ready && runner}
            {free ? 'Ready' : 'Busy'} · {free} of {runner.slots} {runner.slots === 1 ? 'slot' : 'slots'} free
          {:else}
            {words?.title ?? 'Could not check the hub runner.'}
          {/if}
          {#if words?.detail}<small>{words.detail}</small>{/if}
        </span>
        <button type="button" aria-label="Refresh hub" disabled={blocked} onclick={load}><CodeIcon name="refresh-cw" /></button>
      </div>
      <div class="agents">
        {#each agents as id (id)}
          {@const agent = runner?.programs.find((item) => item.program === id)}
          <button type="button" aria-pressed={id === program} aria-label={programName(id)} disabled={blocked}
            onclick={() => { if (program !== id) { keep = false; wanted = null; menu.open = false; menu.leave(); } program = id; }}>
            {programName(id)}
            <small>{!agent ? 'Unavailable' : agent.installed ? 'Installed · ' + agent.version : 'Installs on first run'}</small>
          </button>
        {/each}
      </div>
      {#if accountError}
        <p role="alert">{accountError}</p>
      {:else if several}
        <AccountFold {menu} {program} {held} {wanted} {nodes} {disabled} onpick={(next) => { wanted = next; }} />
      {:else}
        {#key program}
          <HubSignInPanel {program} {nodes} {copy} refresh={load} disabled={disabled} bind:busy />
        {/key}
      {/if}
      {#if projects.length && offered && words?.ready}
        <label>Repository<select bind:value={project} disabled={blocked} onchange={() => { keep = false; accepted = false; }}>
          <option value="">Choose a repository</option>
          {#each projects as name (name)}<option value={name}>{name}</option>{/each}
        </select></label>
        <div>
          {#if supported}
            <label class="remote-choice"><input type="checkbox" bind:checked={keep} disabled={blocked || !project} />Keep workspace on hub</label>
          {/if}
          <p>{keep ? 'Both agents share this workspace, one session at a time. The hub tries to save it when the session ends. The 512 MiB limit includes Git history. Push important changes.' : 'Fresh checkout. Push changes before the run ends to keep them.'}</p>
        </div>
        <label class="remote-choice"><input type="checkbox" bind:checked={accepted} disabled={blocked} />{HUB_LOAD_COPY}</label>
        <button type="button" class="submit" disabled={blocked || !free || !(several ? account : copy) || !accepted || !project}
          onclick={use}>Use hub · Supervised</button>
      {:else if !projects.length}
        <p>{projectError}</p>
      {/if}
    </div>
  {/if}
</details>

<style>
  button, summary { display: flex; align-items: center; gap: var(--space-3); min-block-size: var(--target-min-touch); cursor: pointer; font: inherit; color: var(--text); border: 0; background: transparent; text-align: start; padding: 0; }
  .managed { padding-block: var(--space-2); }
  span { flex: 1; }
  small, p { display: block; color: var(--text-secondary); line-height: var(--leading-normal); }
  .fields { display: grid; gap: var(--space-3); grid-template-columns: minmax(0, 1fr); }
  .status { display: flex; align-items: center; }
  .status button { min-inline-size: var(--target-min-touch); justify-content: center; }
  .agents { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: var(--space-2); }
  .agents button { display: grid; gap: var(--space-1); padding: var(--space-2) var(--space-3); border-radius: var(--space-3); border: var(--border-thin) solid var(--border-subtle); }
  .agents [aria-pressed="true"] { border-color: var(--text); background: var(--surface-sunken); }
  .submit { justify-content: center; border-radius: var(--radius-pill); background: var(--text); color: var(--surface-base); }
  .remote-choice { display: flex; align-items: center; gap: var(--space-2); min-block-size: var(--target-min-touch); }
  button:disabled { opacity: var(--opacity-disabled); }
  select { inline-size: 100%; min-inline-size: 0; }
</style>
