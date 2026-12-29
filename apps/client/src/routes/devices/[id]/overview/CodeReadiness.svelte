<script lang="ts">
  import { usePage } from '$lib/page/workspace/context';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { runnerStatus, type readiness } from '$lib/code/mobile/setup/readiness';

  const { read, offline, daemon, stale, sample, manage, windows, updating }: {
    read: () => ReturnType<typeof readiness>;
    offline: boolean;
    windows: boolean;
    updating: boolean;
    daemon: boolean;
    stale: boolean;
    sample: string | undefined;
    manage: () => void;
  } = $props();
  const page = usePage();
  let result = $state.raw<ReturnType<typeof readiness>>();
  $effect(() => {
    if (!result) return;
    const refresh = () => { if (page.active && !document.hidden) result = read(); };
    const timer = setInterval(refresh, 60000);
    document.addEventListener('visibilitychange', refresh);
    window.addEventListener('online', refresh);
    return () => {
      clearInterval(timer);
      document.removeEventListener('visibilitychange', refresh);
      window.removeEventListener('online', refresh);
    };
  });
</script>

<section class="overview-card" aria-label="Remote Code">
  <h2 class="overview-card-title">Remote Code</h2>
  {#if daemon}
    <p>{stale ? 'Enrollment needs checking. Reports are out of date.' : 'Enrolled · Reporting'}
      {#if sample && Number.isFinite(Date.parse(sample))}
        <br />Last report · <time datetime={sample}>{new Date(sample).toLocaleString([], { dateStyle: 'medium', timeStyle: 'short' })}</time>
      {/if}
    </p>
  {:else}
    <p>Enrollment unconfirmed. Check access on this computer.</p>
  {/if}
  {#if offline}<p>Device checks are down. Check power and network if Code is unavailable.</p>{/if}
  {#if result}
    {#await result}
      <p role="status">Checking projects and sign-ins…</p>
    {:then state}
      <p role="status">{runnerStatus(state, { offline, daemon, stale, windows, updating })}</p>
      {#if state.renewals}<p>Shared access needs renewal in {state.renewals} {state.renewals === 1 ? 'session' : 'sessions'}. Open the project in Code to reconnect.</p>{/if}
      {#if state.channel}
        <p>{state.channel.fresh ? 'Code connected' : 'Code check-in overdue'} ·
          <time datetime={state.channel.lastPollAt}>{new Date(state.channel.lastPollAt).toLocaleString([], { dateStyle: 'medium', timeStyle: 'short' })}</time>
        </p>
        {#if !state.channel.fresh}
          <p>Check that Anima is running and remote Code is enabled, then refresh.</p>
        {:else if !state.channel.files}
          <p>Update Anima on this computer to accept native file attachments.</p>
        {:else}
          <p>Native file attachments supported</p>
        {/if}
      {:else if state.folders}
        <p>The hub has no recent Code connection details for this computer.</p>
      {/if}
      <p>{state.folders} shared folders{#if state.running !== undefined} · {state.running} running workspaces{/if}</p>
      {#if state.managed && state.sessions !== undefined}<p>Active sessions · {state.sessions}</p>{/if}
      {#if state.projects.length}<details><summary>Projects ({state.projects.length})</summary>
        {#each state.projects as project, index (index)}<p>{project}</p>{/each}
      </details>{/if}
      {#each state.programs as program (program.name)}
        <p><strong>{program.name}</strong>{program.offered ? ' · Native start available' : ''}<br />{program.signIn}
          {#if state.managed && program.sources}<br />Authorized sources · {program.sources}{/if}
        </p>
      {/each}
      {#if state.capacity}
        <p>Workspace capacity · {(state.capacity.cpuMillis / 1000).toFixed(1)} CPUs · {(state.capacity.memoryBytes / 2 ** 30).toFixed(1)} GiB memory · {(state.capacity.storageBytes / 2 ** 30).toFixed(1)} GiB storage</p>
      {/if}
    {:catch}
      <p role="alert">Could not reach Code. Check your connection and try again.</p>
    {/await}
  {/if}
  <div class="actions">
    <FormButton tone="secondary" onclick={() => { result = read(); }}>{result ? 'Refresh Code status' : 'Check Code status'}</FormButton>
    <FormButton tone="ghost" onclick={manage}>{daemon ? 'Manage enrollment' : 'Set up enrollment'}</FormButton>
  </div>
</section>

<style>
  .actions { display: flex; flex-wrap: wrap; gap: var(--space-2); }
  .actions :global(button) { block-size: auto; padding-block: var(--space-2); max-inline-size: 100%; white-space: normal; overflow-wrap: anywhere; min-block-size: var(--target-min-touch); }
  p { overflow-wrap: anywhere; }
  summary { cursor: pointer; min-block-size: var(--target-min-touch); align-content: center; }
</style>
