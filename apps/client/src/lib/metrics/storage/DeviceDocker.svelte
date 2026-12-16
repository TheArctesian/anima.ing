<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import { containersApi } from '$lib/containers/api';
  import DockerUsage from '$lib/hosting/storage/DockerUsage.svelte';

  const { deviceId }: { deviceId: string } = $props();
  const hub = useHub();
  let revision = $state(0);
  function read(id: string) {
    void revision;
    return containersApi(hub, id).storage();
  }
  const result = $derived(read(deviceId));
</script>

<button tabindex="0" type="button" onclick={() => revision++}>Refresh Docker</button>
{#await result}
  <p role="status">Reading Docker storage…</p>
{:then response}
  {#if response.ok}
    <DockerUsage usage={response.value.usage} images={response.value.images} expanded />
    {#each response.value.volumes as volume (volume.name)}
      <details>
        <summary>{volume.name} · {volume.size}</summary>
        {volume.driver} · {volume.containers.join(', ') || 'No consumers reported'}
      </details>
    {/each}
  {:else}
    <p role="alert">{response.error.message}</p>
  {/if}
{:catch}
  <p role="alert">Docker storage unavailable</p>
{/await}
<style>
  button { background: transparent; border: none; font: inherit; cursor: pointer; }
  button { color: var(--accent); }
  details { overflow-wrap: anywhere; padding-block: var(--space-2); }
</style>
