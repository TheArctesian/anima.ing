<script lang="ts">
  import { resolve } from '$app/paths';
  import { streetsDisclosure, worldwideStreets } from '$lib/devices/atlas/streets/streets.svelte';
  import Switch from '$lib/forms/switch/Switch.svelte';
  import { useHub } from '$lib/hub/context';
  import { capabilities } from '$lib/platform/platform';
  import SettingRow from '$lib/settings/SettingRow.svelte';
  import { SECTIONS } from './index';

  const { onselect }: { onselect: (id: string) => void } = $props();
  const id = $props.id();
  const streets = worldwideStreets(useHub().address.origin);
  const others = [SECTIONS.integrations, SECTIONS.notifications];
</script>

<SettingRow label="Worldwide streets and 3D buildings" for="{id}-streets">
  {#snippet hint()}
    <p class="hint" id="{id}-streets-hint">
      For the <a href={resolve('/devices')}>device map</a>. While on, {streetsDisclosure(capabilities().thisMachine)}
    </p>
  {/snippet}
  <Switch id="{id}-streets" checked={streets.on} describedby="{id}-streets-hint" onchange={(on) => { streets.set(on); }} />
</SettingRow>
<SettingRow label="Other connections">
  {#snippet hint()}<p class="hint">Set in their own sections. This page does not list every address that the hub contacts.</p>{/snippet}
  {#each others as section (section.id)}
    <a class="section" href="#{section.id}" onclick={(event) => { event.preventDefault(); onselect(section.id); }}>{section.title}</a>
  {/each}
</SettingRow>

<style>
  a { color: var(--accent); }

  .section {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--target-min-desktop);
    font-size: var(--text-md);
    text-decoration: none;
  }

  .section:hover { text-decoration: underline; }

  a:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  @media (pointer: coarse) {
    .section { min-block-size: var(--target-min-touch); }
  }
</style>
