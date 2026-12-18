<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { MapPin } from '../placements';
  import type { Cluster } from './groups';

  import type { SharedMap } from './shared.svelte';
  import { words } from './evidence/words';

  let { shared, pins, select, edit, deviceName }: {
    shared: SharedMap;
    pins: readonly Cluster[];
    select: (pin: MapPin, multiple?: boolean) => void;
    edit: () => void;
    deviceName: (id: string) => string;
  } = $props();
  let menu: HTMLDetailsElement;

  function choose(pin: MapPin, multiple = false): void {
    menu.open = false;
    select(pin, multiple);
  }
</script>

<details class="atlas-locations" bind:this={menu}>
  <summary>Locations</summary>
  <div>
    <FormButton size="sm" tone="ghost" onclick={() => { menu.open = false; edit(); }}>Edit groups</FormButton>
    {#each pins as pin (pin.ids[0])}
      <FormButton size="sm" tone="ghost" onclick={() => { choose(pin, pin.groups.length > 1); }}>{pin.name}{#if pin.lastKnown} · {words.lastMember}{/if} · {pin.ids.length}</FormButton>
      {#if pin.groups.length > 1}
        {#each pin.groups as group (group.ids[0])}
          <FormButton size="sm" tone="ghost" onclick={() => { choose(group); }}>↳ {group.name} · {deviceName(group.ids[0] ?? '')}{group.ids.length > 1 ? ' +' + (group.ids.length - 1) : ''}</FormButton>
        {/each}
      {/if}
    {:else}
      <p>{shared.loading ? words.loading : shared.unavailable ? words.offline : words.noDevices}</p>
    {/each}
  </div>
</details>
