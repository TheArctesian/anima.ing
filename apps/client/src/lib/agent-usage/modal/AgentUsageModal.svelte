<script lang="ts">
  import { daemonHere, daemonHereLine } from '$lib/desktop/daemon/state.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import { hubIsHosted } from '$lib/hosted/mark';
  import { useHub } from '$lib/hub/context';
  import { LiveCharges } from '$lib/metrics/battery/charges.svelte';
  import { agentUsageApi } from '../api';
  import AgentUsageScreen from '../AgentUsageScreen.svelte';
  import { usageRequest } from '../query';
  import { UsageStore } from '../store.svelte';
  import { usageDialog } from './dialog.svelte';

  const hub = useHub();
  const store = new UsageStore(agentUsageApi(hub).read);
  /** The device rows show the charge of a battery from the batches of its daemon (MET-032). */
  const charges = new LiveCharges();
  /** On a hosted hub the dialog says where the daemon of this computer stands; elsewhere it says where to install one. */
  const hostedLine = $derived(hubIsHosted(hub.address.origin) ? daemonHereLine(daemonHere.current) : undefined);
  const query = $derived(usageDialog.query);
  const reload = (): void => void store.load(usageRequest(query, new Date()));

  /** Each opening and each change of a choice reads the use again; the days end today by the clock of this computer. */
  $effect(() => {
    if (!usageDialog.open) return;
    void store.load(usageRequest(query, new Date()));
  });

  $effect(() => {
    if (!usageDialog.open) return;
    charges.start(hub);
    return () => {
      charges.stop();
    };
  });
</script>

<!-- Agent usage as a dialog over the page, not a page of the bar (AU-14). It closes with its button, Escape and a press on the
     scrim, and gives the focus back to what opened it. -->
<Modal open={usageDialog.open} title="Agent usage" size="screen" solid dismissible onClose={() => { usageDialog.hide(); }}>
  {#snippet headerActions()}
    <FormButton size="sm" tone="ghost" icon="carbon:renew" label="Refresh" busy={store.status === 'loading'} onclick={reload} />
  {/snippet}
  <AgentUsageScreen {store} {query} {hostedLine} {charges} onQueryChange={(next) => { usageDialog.choose(next); }} onRetry={reload} />
</Modal>
