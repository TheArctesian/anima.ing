<script lang="ts">
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import type { LinkDevice, LinkRelay } from '../api';
  import { nextRelay, pathCounts, relayNote, relayTitle } from './words';

  /** The relay of the hub's link (HMD-083, HMD-087). It reads only: no row changes a relay. */
  const { link, devices, hosted }: { link: LinkRelay; devices: readonly LinkDevice[]; hosted: boolean } = $props();
  const next = $derived(nextRelay(link, hosted));
  const counts = $derived(pathCounts(devices));
</script>

{#snippet nodes(list: readonly string[])}
  <ul>
    {#each list as node (node)}
      <li>{node}</li>
    {/each}
  </ul>
{/snippet}

<div data-relay>
  <SettingRow label="Relay">
    {#snippet hint()}<p class="hint">{relayNote(link.relay.kind, hosted)}</p>{/snippet}
    <span>{relayTitle(link.relay.kind, hosted)}</span>
  </SettingRow>
  <SettingRow label="Nodes">{@render nodes(link.relay.nodes)}</SettingRow>
  {#if next !== null}
    <SettingRow label="Next relay">
      {#snippet hint()}<p class="hint">{next.note}</p>{/snippet}
      <div class="next">
        <span>{next.title}</span>
        {@render nodes(next.nodes)}
      </div>
    </SettingRow>
  {/if}
  {#if counts !== null}
    <SettingRow label="Device paths">
      {#snippet hint()}<p class="hint">A device on a direct path does not use the relay.</p>{/snippet}
      <span>{counts}</span>
    </SettingRow>
  {/if}
</div>

<style>
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    font-family: var(--font-mono);
    font-size: var(--text-sm);
    overflow-wrap: anywhere;
  }

  p {
    margin: 0;
  }

  .next {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    gap: var(--space-1);
  }
</style>
