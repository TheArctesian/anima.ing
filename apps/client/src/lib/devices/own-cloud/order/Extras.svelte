<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { Options } from '../api';
  import { KEEP, type Ending } from '../ending';
  import EndingField from '../EndingField.svelte';
  import Tile from './Tile.svelte';

  interface Props {
    ending: Ending;
    sshKey: string;
    sshKeys: Options['sshKeys'];
  }

  /** What most orders leave as it is: one button for each, which says its value and opens its choices. */
  let { ending = $bindable(), sshKey = $bindable(), sshKeys }: Props = $props();
  const group = $props.id();
  let open = $state<'none' | 'end' | 'key'>('none');
  const turn = (next: 'end' | 'key') => () => { open = open === next ? 'none' : next; };
  const keyName = $derived(sshKeys.find((key) => key.id === sshKey)?.name ?? 'No SSH key');
</script>

<div class="extras">
  <FormButton reflow icon="carbon:timer" aria-expanded={open === 'end'} aria-label="Automatic delete: {ending.words}" onclick={turn('end')}>{ending === KEEP ? 'Automatic delete: Never' : ending.words}</FormButton>
  {#if sshKeys.length > 0}<FormButton reflow icon="carbon:password" aria-expanded={open === 'key'} aria-label="SSH key: {keyName}" onclick={turn('key')}>{keyName}</FormButton>{/if}
</div>
{#if open === 'end' || ending !== KEEP}<EndingField bind:ending />{/if}
{#if open === 'key'}
  <div class="extras" role="radiogroup" aria-label="SSH key">
    {#each [{ id: '', name: 'No SSH key' }, ...sshKeys] as key (key.id)}
      <Tile {group} value={key.id} chosen={key.id === sshKey} onchoose={() => { sshKey = key.id; }}><Icon name={key.id === '' ? 'carbon:subtract-alt' : 'carbon:password'} size="sm" />{key.name}</Tile>
    {/each}
  </div>
{/if}

<style>
  .extras {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }
</style>
