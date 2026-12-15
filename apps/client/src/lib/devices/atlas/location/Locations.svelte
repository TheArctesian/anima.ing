<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { MapPin } from '../placements';
  import type { Cluster } from './groups';

  let { pins, select, edit, deviceName }: {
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
      <FormButton size="sm" tone="ghost" onclick={() => { choose(pin, pin.groups.length > 1); }}>{pin.name} · {pin.ids.length}</FormButton>
      {#if pin.groups.length > 1}
        {#each pin.groups as group (group.ids[0])}
          <FormButton size="sm" tone="ghost" onclick={() => { choose(group); }}>↳ {group.name} · {deviceName(group.ids[0] ?? '')}{group.ids.length > 1 ? ' +' + (group.ids.length - 1) : ''}</FormButton>
        {/each}
      {/if}
    {:else}
      <p>No mapped devices</p>
    {/each}
  </div>
</details>
