<script lang="ts">
  import TopBand from '../shell/TopBand.svelte';
  import IconButton from '../kit/IconButton.svelte';
  import Tooltip from '../kit/Tooltip.svelte';
  import CodeIcon from '../icons/CodeIcon.svelte';

  let { phone, onlocal, returnLabel, showSettings = $bindable(), machineName, loading, refresh }: {
    phone: boolean;
    onlocal: (() => void) | undefined;
    returnLabel: string;
    showSettings: boolean;
    machineName: string | undefined;
    loading: boolean;
    refresh: () => void;
  } = $props();
</script>

<TopBand clearsWindowControls clearsWindowButtons>
  {#snippet start()}
    {#if onlocal}<Tooltip text={returnLabel} side="below"><IconButton label={returnLabel} icon={phone ? 'chevron-left' : 'laptop'} onclick={onlocal} /></Tooltip>{/if}
    {#if !phone}<CodeIcon name="server" />{/if}
  {/snippet}
  {#if phone}
    <button type="button" class="node-secondary node-settings" aria-expanded={showSettings} onclick={() => { showSettings = !showSettings; }}>
      <CodeIcon name="settings-2" />
      <span>{showSettings ? 'Close settings' : machineName ?? 'Node settings'}</span>
      <CodeIcon name={showSettings ? 'chevron-up' : 'chevron-down'} />
    </button>
  {:else}<span>Code · Nodes</span>{/if}
  {#snippet end()}<Tooltip text="Refresh nodes" side="below"><IconButton label="Refresh nodes" icon="refresh-cw" disabled={loading} onclick={refresh} /></Tooltip>{/snippet}
</TopBand>
