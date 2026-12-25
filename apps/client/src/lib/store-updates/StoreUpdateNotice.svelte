<script lang="ts">
  import Toast from '$lib/nav/notices/Toast.svelte';
  import { StoreUpdates } from './store-updates.svelte';
  import { phoneStore, storeTarget } from '$lib/desktop/store-updates/store';

  const updates = new StoreUpdates(phoneStore(storeTarget()));

  $effect(() => {
    void updates.checkIfDue();
    const onShow = (): void => {
      if (document.visibilityState === 'visible') void updates.checkIfDue();
    };
    document.addEventListener('visibilitychange', onShow);
    return () => {
      document.removeEventListener('visibilitychange', onShow);
    };
  });
</script>

<Toast
  tone="update"
  title={updates.notice ? `Anima ${updates.notice.version} is available` : null}
  action={{ label: 'Update', run: () => updates.update() }}
  dismiss={() => { updates.close(); }}
  problem={updates.problem}
>
  {#if updates.asksAutomaticUpdates}
    <span>Turn on automatic updates in your store, and Anima updates by itself.</span>
  {/if}
</Toast>
