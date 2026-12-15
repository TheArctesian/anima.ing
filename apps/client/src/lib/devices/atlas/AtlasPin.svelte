<script lang="ts">
  import type { CardDevice } from '../api';
  import type { Attachment } from 'svelte/attachments';
  import { healthCounts } from './health';
  import type { MapPin } from './placements';

  interface Props {
    readonly pin: MapPin;
    readonly label: string;
    readonly attach: Attachment<HTMLDivElement>;
    readonly current: boolean;
    readonly selected: boolean;
    readonly devices: ReadonlyMap<string, CardDevice>;
    readonly choose: (pin: MapPin) => void;
  }

  let { pin, label, attach, current, selected, devices, choose }: Props = $props();
  const counts = $derived(healthCounts(pin.ids.map((id) => devices.get(id))));
  const announced = $derived([`${label}, ${pin.ids.length} ${pin.ids.length === 1 ? 'device' : 'devices'}`,
    ...counts.map((part) => part.label), ...(current ? ['includes this computer'] : [])].join(', '));
</script>

<div class="atlas-anchor" {@attach attach}>
  <button type="button" tabindex="0" class="atlas-pin" class:current aria-label={announced}
    aria-pressed={selected} title={announced} onclick={() => { choose(pin); }}>
    <span class="atlas-counts">
      {#each counts as part (part.health)}
        <span class={['atlas-count', part.health]}>{part.count}</span>
      {/each}
    </span>
    <span>{label}</span>
  </button>
</div>
