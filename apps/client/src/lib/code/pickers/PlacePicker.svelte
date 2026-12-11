<script lang="ts">
  import OsIcon from '$lib/devices/os/OsIcon.svelte';
  import CodeIcon from '../icons/CodeIcon.svelte';
  import ChipPicker from './ChipPicker.svelte';
  import { isNode, type NodeFolder, type PlaceEntry } from './places';
  import './options.css';

  interface Props {
    entries: readonly PlaceEntry[];
    /** The chosen place: any, hub, here or a device ID. */
    value: string;
    /** The chosen folder of a node, shown after its name. */
    folder?: string;
    /** For a node: the folders that it offered, each with its repository when the list mixes them. With it, choosing a node asks for its folder in the picker. */
    folders?: ((device: string) => readonly NodeFolder[]) | undefined;
    onChoose: (id: string, folder: string) => void;
    /** The words when a node offers no folder: what to do first. */
    noFolder?: string | undefined;
    invalid?: boolean;
    /** Why the list is short: the nodes were not read. */
    problem?: string | null;
    open?: boolean;
  }

  let { entries, value, folder = '', folders, onChoose, noFolder = 'It offers no folder for this program. Turn on "Threads may start here" for a folder on that node.', invalid = false, problem = null, open = $bindable(false) }: Props = $props();
  const id = $props.id();
  /** The node whose folder the picker asks for; null on the list of places. */
  let asking = $state<PlaceEntry | null>(null);
  const chosen = $derived(entries.find((entry) => entry.id === value));
  const words = $derived(chosen === undefined ? '' : isNode(value) && folder !== '' ? `${chosen.name} · ${folder.slice(folder.lastIndexOf('/') + 1)}` : chosen.name);
  const offered = $derived(asking === null || folders === undefined ? [] : folders(asking.id));

  $effect(() => {
    if (!open) asking = null;
  });

  function pick(entry: PlaceEntry, close: (back: boolean) => void): void {
    if (!entry.choosable) return;
    if (entry.kind === 'node' && folders !== undefined) {
      asking = entry;
      return;
    }
    onChoose(entry.id, '');
    close(true);
  }

  /** A step of the picker drew a new list in place of the one that had focus: the chosen row, or the first, takes it. */
  function keepFocus(list: HTMLElement): void {
    if (document.activeElement !== null && document.activeElement !== document.body) return;
    const row = list.querySelector<HTMLElement>('[role="option"][aria-selected="true"]') ?? list.querySelector<HTMLElement>('[role="option"]:not([aria-disabled="true"])');
    (row ?? list.parentElement)?.focus();
  }
</script>

{#snippet mark(entry: PlaceEntry)}
  {#if entry.os !== null}<span class="pick-mark"><OsIcon os={entry.os} size="sm" decorative /></span>
  {:else}<span class="pick-mark"><CodeIcon name={entry.kind === 'any' ? 'sparkles' : 'server'} /></span>{/if}
{/snippet}

{#snippet lead()}
  {#if chosen?.os != null}<OsIcon os={chosen.os} size="sm" decorative />{:else}<CodeIcon name={chosen?.kind === 'hub' ? 'server' : chosen?.kind === 'any' ? 'sparkles' : 'monitor'} />{/if}
{/snippet}

<!-- "Runs on" (THR-264, THR-291): any device, the hub, this computer or a node; a node that is down is grey; a node then asks for its folder. -->
<ChipPicker label="Runs on" value={words} empty="Choose where" prefix="on" {invalid} {lead} width={5} bind:open>
  {#snippet panel(close)}
    {#if asking === null}
      <div class="pick-list" role="listbox" id="{id}-places" aria-label="Runs on" {@attach keepFocus}>
        {#each entries as entry, index (entry.id)}
          {#if index === 1}<div class="pick-line" role="separator"></div>{/if}
          <button type="button" class="pick-option" role="option" tabindex="-1" aria-selected={entry.id === value} aria-disabled={!entry.choosable || undefined} onclick={() => pick(entry, close)}>
            {@render mark(entry)}
            {#if entry.kind === 'any'}
              <span class="pick-two"><span class="pick-name">{entry.name}</span><span class="pick-sub">{entry.note}</span></span>
            {:else}
              <span class="pick-name">{entry.name}</span>
              {#if entry.note !== ''}<span class="pick-end">{#if entry.kind === 'node' || entry.kind === 'hub'}<span class="pick-dot" class:down={!entry.up} aria-hidden="true"></span>{/if}{entry.note}</span>{/if}
            {/if}
            {#if entry.id === value}<span class="pick-check"><CodeIcon name="check" /></span>{/if}
          </button>
        {/each}
      </div>
      {#if problem !== null}<p class="pick-quiet" role="alert">The nodes are not listed: {problem}</p>{/if}
    {:else}
      <button type="button" class="pick-back" onclick={() => (asking = null)}><CodeIcon name="chevron-left" />Folder on {asking.name}</button>
      <div class="pick-list" role="listbox" aria-label="Folder on {asking.name}" {@attach keepFocus}>
        {#each offered as offer (offer.path)}
          <button type="button" class="pick-option" role="option" tabindex="-1" aria-selected={asking.id === value && offer.path === folder} onclick={() => { if (asking !== null) onChoose(asking.id, offer.path); close(true); }}>
            <span class="pick-mark"><CodeIcon name="folder" /></span>
            <span class="pick-two"><span class="pick-name pick-mono" title={offer.path}>{offer.path}</span>{#if offer.note !== undefined}<span class="pick-sub">{offer.note}</span>{/if}</span>
          </button>
        {/each}
      </div>
      {#if offered.length === 0}<p class="pick-quiet">{noFolder}</p>{/if}
    {/if}
  {/snippet}
</ChipPicker>
