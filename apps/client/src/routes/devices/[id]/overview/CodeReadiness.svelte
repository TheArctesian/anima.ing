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
      <p role="status">{state.ready ? 'Ready for Code' : state.unknown ? 'Could not verify access. Check your Anima sign-in.' : 'No runner available. Check remote Code access and the installed app version.'}</p>
      <p>{state.folders} shared folders{#if state.running !== undefined} · {state.running} running workspaces{/if}</p>
      {#each state.programs as program (program.name)}
        <p><strong>{program.name}</strong>{program.offered ? ' · Native start available' : ''}<br />{program.signIn}</p>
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
