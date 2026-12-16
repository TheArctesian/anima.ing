<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { readiness } from '$lib/code/mobile/setup/readiness';

  const { read, offline }: { read: () => ReturnType<typeof readiness>; offline: boolean } = $props();
  let result = $state.raw<ReturnType<typeof readiness>>();
</script>

<section class="overview-card" aria-label="Remote Code">
  <h2 class="overview-card-title">Remote Code</h2>
  {#if offline}
    <p>Device checks are down. Reconnect the computer to refresh Code availability.</p>
  {:else if result}
    {#await result}
      <p role="status">Checking projects and sign-ins…</p>
    {:then state}
      <p role="status">{state.ready ? 'Runner available' : state.managed ? 'Connected. Check workspace capacity and permissions.' : state.unknown ? 'Could not verify access. Check your Anima sign-in.' : 'No runner available. Check remote Code access and the installed app version.'}</p>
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
  {#if !offline}<FormButton tone="ghost" onclick={() => { result = read(); }}>{result ? 'Refresh Code status' : 'Check projects and sign-ins'}</FormButton>{/if}
</section>

<style>
  p { overflow-wrap: anywhere; }
  summary { cursor: pointer; min-block-size: var(--target-min-touch); align-content: center; }
</style>
