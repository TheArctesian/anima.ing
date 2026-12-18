<script lang="ts">
  import type { CardDevice } from '../api';
  import type { Attachment } from 'svelte/attachments';
  import { healthCounts } from './health';
  import type { MapPin } from './placements';

  import { words } from './location/evidence/words';
  import Icon from '$lib/icons/Icon.svelte';
  import type { SharedMap } from './location/shared.svelte';
  import { categories, isHub } from './location/category';

  interface Props {
    readonly shared: SharedMap;
    readonly pin: MapPin;
    readonly label: string;
    readonly attach: Attachment<HTMLDivElement>;
    readonly current: boolean;
    readonly selected: boolean;
    readonly devices: ReadonlyMap<string, CardDevice>;
    readonly choose: (pin: MapPin) => void;
  }

  let { pin, label, attach, current, selected, devices, shared, choose }: Props = $props();
  const counts = $derived(healthCounts(pin.ids.map((id) => devices.get(id))));
  const members = $derived(pin.ids.flatMap((id) => devices.get(id) ?? []));
  const hub = $derived(members.some(isHub));
  const kinds = $derived([...new Set(members.map((device) => shared.category(device)))]);
  const single = $derived(kinds.length === 1 ? kinds[0] : undefined);
  const announced = $derived([`${label}, ${pin.ids.length} ${pin.ids.length === 1 ? 'device' : 'devices'}`,
    ...kinds.map((kind) => categories[kind].label), ...(hub ? ['Hub'] : []),
    ...(pin.approximate ? [words.approximate] : []), ...(pin.lastKnown ? [words.lastMember] : []), ...counts.map((part) => part.label), ...(current ? ['includes this computer'] : [])].join(', '));
</script>

<div class="atlas-anchor" {@attach attach}>
  <button type="button" tabindex="0" class="atlas-pin" class:current aria-label={announced}
    aria-pressed={selected} title={announced} onclick={() => { choose(pin); }}>
    <span class="atlas-counts">
      {#each counts as part (part.health)}
        <span class={['atlas-count', part.health]}>{part.count}</span>
      {/each}
    </span>
    {#if hub}<span class="hub">Hub</span>{:else if single}
      <span class={single}><Icon name={categories[single].icon} size="sm" /></span>
    {/if}
    <span>{pin.approximate ? '≈ ' : ''}{label}{#if pin.lastKnown} · {pin.ids.length === 1 ? words.last : words.lastMember}{/if}</span>
  </button>
</div>
