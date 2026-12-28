<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { CommandReceipt, RemoteCodeApi } from '../api';
  import type { RecoveryScope } from '../remote/recovery';
  import { watchRemote } from '../remote/receipt.svelte';
  import { commandMessage, commandWaiting } from '../remote/status';
  const { api, scope, id }: { api: RemoteCodeApi; scope: RecoveryScope; id: string } = $props();
  let first = $state.raw<CommandReceipt | null>(null);
  let retry = $state<(() => void) | null>(null);
  let busy = $state(false);
  $effect(() => {
    const command = id;
    first = null;
    retry = null;
    let active = true;
    let checking = false;
    let settled = false;
    async function readFirst(id: string): Promise<void> {
      if (settled || checking) return;
      checking = true;
      busy = true;
      const authorized = await scope.authorize();
      if (!active) return;
      const result = authorized.ok ? await api.command(id) : authorized;
      checking = false;
      if (!active) return;
      busy = false;
      retry = result.ok ? null : () => { void readFirst(id); };
      first = result.ok ? result.value : null;
      settled = result.ok && !commandWaiting(result.value);
    }
    void readFirst(command);
    const remove = watchRemote(() => { void readFirst(command); });
    return () => {
      active = false;
      remove();
    };
  });
</script>

{#if retry}
  <p role="status">The hub could not confirm whether the first prompt arrived.</p>
  <FormButton size="lg" {busy} onclick={retry}>Check first prompt</FormButton>
{:else if first !== null}
  <p role="status">First prompt · {commandMessage(first)}</p>
{/if}
