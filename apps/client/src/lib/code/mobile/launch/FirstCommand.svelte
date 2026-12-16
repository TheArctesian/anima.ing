<script lang="ts">
  import type { CommandReceipt, RemoteCodeApi } from '../api';
  import type { RecoveryScope } from '../remote/recovery';
  import { watchRemote } from '../remote/receipt.svelte';
  import { commandMessage, commandWaiting } from '../remote/status';
  const { api, scope, id }: { api: RemoteCodeApi; scope: RecoveryScope; id: string } = $props();
  let first = $state.raw<CommandReceipt | null>(null);
  $effect(() => {
    const command = id;
    first = null;
    let active = true;
    let checking = false;
    let settled = false;
    async function readFirst(id: string): Promise<void> {
      if (checking || settled) return;
      checking = true;
      const authorized = await scope.authorize();
      const result = authorized.ok ? await api.command(id) : authorized;
      checking = false;
      if (!active) return;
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

{#if first !== null}<p role="status">First prompt · {commandMessage(first)}</p>{/if}
