<script lang="ts">
  import { categories, isHub } from './category';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { CardDevice } from '../../api';
  import type { MapPin } from '../placements';
  import type { SharedMap } from './shared.svelte';

  interface Props {
    shared: SharedMap;
    groups: readonly MapPin[];
    devices: readonly CardDevice[];
    close: () => void;
    apply: () => void;
  }

  let { shared, groups, devices, close, apply }: Props = $props();
  let selected = $state<string[]>([]);
  let name = $state('');
  const rules = $derived(shared.rules);
  let saving = $state(false);
  let error = $state(false);
  const labels = $derived(new Map(groups.flatMap((group) => group.ids.map((id) => [id, group.name] as const))));

  async function save(value?: string): Promise<void> {
    if (saving) return;
    saving = true;
    error = !await shared.save(selected, value);
    saving = false;
    if (!error) apply();
  }
</script>

<section class="atlas-location" aria-label="Device grouping">
  <p>Devices within 50 m group automatically. A named group can span up to 1 km. Changes apply on every client of this hub.</p>
  <div class="atlas-members">
    {#each devices as device (device.id)}
      {@const rule = rules.get(device.id)}
      <label>
        <input type="checkbox" value={device.id} bind:group={selected} />
        <span>{device.name}</span>
        <small>{isHub(device) ? 'Hub · ' : ''}{categories[shared.category(device)].label} · {rule === undefined ? 'Automatic' : rule || 'Separate'} · {labels.get(device.id) ?? 'Unmapped'}</small>
      </label>
    {/each}
  </div>
  <div class="atlas-form-actions">
    <input aria-label="Group name" placeholder="Group name" maxlength="48" list="atlas-names" bind:value={name} />
    <datalist id="atlas-names">
      {#each [...new Set(rules.values())].filter(Boolean) as option (option)}
        <option value={option}></option>
      {/each}
    </datalist>
    <FormButton size="sm" aria-disabled={saving || !selected.length || !name.trim()} onclick={() => { void save(name.trim()); }}>Group together</FormButton>
    <FormButton size="sm" aria-disabled={saving || !selected.length} onclick={() => { void save(''); }}>Keep separate</FormButton>
    <FormButton size="sm" aria-disabled={saving || !selected.length} onclick={() => { void save(); }}>Use automatic</FormButton>
    <FormButton size="sm" tone="ghost" aria-disabled={saving} onclick={close}>Cancel</FormButton>
  </div>
  {#if error}<p role="alert">The hub could not save these changes.</p>{/if}
</section>
