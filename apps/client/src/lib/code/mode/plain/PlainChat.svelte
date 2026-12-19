<script lang="ts">
  import { accessApi } from '$lib/access/api';
  import { useHub } from '$lib/hub/context';
  import { catalog } from '../api';
  import Library from '../library/Library.svelte';
  import Conversation from './Conversation.svelte';
  import { chatKey } from './record';

  const { selection }: { selection?: { model: string } | undefined } = $props();
  const hub = useHub();
  const origin = hub.address.origin;
  const access = accessApi(hub);
  let account = $state<string | null>();
  const key = $derived(account == null ? null : chatKey(origin, account));

  $effect(() => {
    let current = true;
    account = undefined;
    void access.me().then((result) => {
      if (!current) return;
      const id = result.ok ? result.value.id : undefined;
      account = typeof id === 'string' && id.trim() !== '' && id.length <= 128 ? id : null;
    });
    return () => { current = false; };
  });
</script>

{#if account === undefined}
  <p class="checking" role="status">Opening local chat…</p>
{:else if key === null}
  <Conversation {selection} {origin} {key} discover={() => catalog(hub)} />
{:else}
  {#key key}<Library base={key} {selection} {origin} discover={() => catalog(hub)} />{/key}
{/if}

<style>
  .checking {
    margin: auto;
    color: var(--text-secondary);
  }
</style>
