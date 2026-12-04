<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { RunRow } from '$lib/agent-threads/live/run';
  import type { DetailsShown } from '../../aside/shown.svelte';
  import ThreadAside from '../../aside/ThreadAside.svelte';
  import ThreadChanges from '../../git/changes/ThreadChanges.svelte';
  import IconButton from '../../kit/IconButton.svelte';
  import Tooltip from '../../kit/Tooltip.svelte';
  import PanelToggles from '../../panel/PanelToggles.svelte';
  import ChatColumn from '../ChatColumn.svelte';
  import ThreadFind from '../find/ThreadFind.svelte';
  import type { ThreadSearch } from '../find/shown.svelte';

  interface Props {
    live: LiveThreads | null;
    thread: string | null;
    detailed: RunRow | undefined;
    details: DetailsShown;
    mac: boolean;
    changes: boolean;
    onDetails: () => void;
    find: ThreadSearch;
    searchable: string | null;
    header: Snippet<[Snippet | undefined]>;
    notice: Snippet;
    composer: Snippet;
    children: Snippet;
  }

  let { live, thread, detailed, details, mac, changes = $bindable(), onDetails, find, searchable, header: band, notice, composer, children }: Props = $props();
  const finding = $derived(find.shown(searchable));
  const available = $derived(live !== null && thread !== null);
  const open = $derived(available && changes);
  const parts = $derived([
    ...(detailed === undefined ? [] : ['details'] as const),
    ...(available ? ['panel'] as const : []),
  ]);
</script>

{#snippet toggles()}
  {#if searchable !== null}
    <Tooltip text={mac ? 'Find in thread (⌘F)' : 'Find in thread (Ctrl+F)'} side="below">
      <IconButton label="Find in thread" icon="text-search" pressed={finding} onclick={() => { if (searchable !== null) void find.open(searchable, document.activeElement); }} />
    </Tooltip>
  {/if}
  <span data-details-toggle><PanelToggles {parts} panelLabel="Toggle changes" open={{ details: !finding && !open && detailed !== undefined && details.open(detailed.id), terminal: false, panel: open }}
    keys={{ details: mac ? '⇧⌘B' : 'Ctrl+Shift+B' }} ontoggle={(part) => { if (part === 'panel') changes = !changes; else onDetails(); }} /></span>
{/snippet}

{#snippet diff()}
  {#if live !== null && thread !== null}
    {#key thread}<ThreadChanges {live} {thread} />{/key}
  {/if}
{/snippet}

<ChatColumn {notice} {composer} {children} room={finding || open || detailed === undefined ? 0 : details.room} changes={open ? diff : undefined}>
  {#snippet header()}{@render band(parts.length > 0 || searchable !== null ? toggles : undefined)}{/snippet}
  {#snippet aside()}{#if finding}<ThreadFind root={find.root} onClose={() => find.close()} bind:this={find.field} />{:else if !open && detailed !== undefined}<ThreadAside row={detailed} shown={details} />{/if}{/snippet}
</ChatColumn>
