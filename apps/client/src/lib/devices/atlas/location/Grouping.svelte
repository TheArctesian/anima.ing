<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { CardDevice } from '../../api';
  import type { MapPin } from '../placements';
  import { editRules, writeRules, type Rules } from './groups';

  interface Props {
    storageKey: string;
    rules: Rules;
    groups: readonly MapPin[];
    devices: readonly CardDevice[];
    close: () => void;
    apply: (next: Rules) => void;
  }

  let { storageKey, rules, groups, devices, close, apply }: Props = $props();
  let selected = $state<string[]>([]);
  let name = $state('');
  let error = $state(false);
  const labels = $derived(new Map(groups.flatMap((group) => group.ids.map((id) => [id, group.name] as const))));

  function save(value?: string): void {
    const next = editRules(rules, selected, value);
    error = !writeRules(storageKey, next);
    if (!error) apply(next);
  }
</script>

<section class="atlas-location" aria-label="Device grouping">
  <p>Devices within 50 m group automatically. A named group can span up to 1 km. Changes apply on this computer.</p>
  <div class="atlas-members">
    {#each devices as device (device.id)}
      {@const rule = rules.get(device.id)}
      <label>
        <input type="checkbox" value={device.id} bind:group={selected} />
        <span>{device.name}</span>
        <small>{rule === undefined ? 'Automatic' : rule || 'Separate'} · {labels.get(device.id) ?? 'Unmapped'}</small>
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
    <FormButton size="sm" aria-disabled={!selected.length || !name.trim()} onclick={() => { save(name.trim()); }}>Group together</FormButton>
    <FormButton size="sm" aria-disabled={!selected.length} onclick={() => { save(''); }}>Keep separate</FormButton>
    <FormButton size="sm" aria-disabled={!selected.length} onclick={() => { save(); }}>Use automatic</FormButton>
    <FormButton size="sm" tone="ghost" onclick={close}>Cancel</FormButton>
  </div>
  {#if error}<p role="alert">Could not save grouping on this computer.</p>{/if}
</section>
