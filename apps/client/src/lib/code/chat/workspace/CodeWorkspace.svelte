<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { RunRow } from '$lib/agent-threads/live/run';
  import type { DetailsShown } from '../../aside/shown.svelte';
  import ThreadAside from '../../aside/ThreadAside.svelte';
  import type { Related } from '../../details/model';
  import ThreadChanges from '../../git/changes/ThreadChanges.svelte';
  import PanelToggles from '../../panel/PanelToggles.svelte';
  import ChatColumn from '../ChatColumn.svelte';

  interface Props {
    live: LiveThreads | null;
    thread: string | null;
    detailed: RunRow | undefined;
    details: DetailsShown;
    related?: readonly Related[];
    onRelated?: ((row: Related, other: boolean) => void) | undefined;
    mac: boolean;
    changes: boolean;
    onDetails: () => void;
    header: Snippet<[Snippet | undefined]>;
    notice: Snippet;
    composer: Snippet;
    children: Snippet;
  }

  let { live, thread, detailed, details, related = [], onRelated, mac, changes = $bindable(), onDetails, header: band, notice, composer, children }: Props = $props();
  const available = $derived(live !== null && thread !== null);
  const open = $derived(available && changes);
  const parts = $derived([
    ...(detailed === undefined ? [] : ['details'] as const),
    ...(available ? ['panel'] as const : []),
  ]);
</script>

{#snippet toggles()}
  <span data-details-toggle><PanelToggles {parts} panelLabel="Toggle changes" open={{ details: !open && detailed !== undefined && details.open(detailed.id), terminal: false, panel: open }}
    keys={{ details: mac ? '⇧⌘B' : 'Ctrl+Shift+B' }} ontoggle={(part) => { if (part === 'panel') changes = !changes; else onDetails(); }} /></span>
{/snippet}

{#snippet diff()}
  {#if live !== null && thread !== null}
    {#key thread}<ThreadChanges {live} {thread} />{/key}
  {/if}
{/snippet}

<ChatColumn {notice} {composer} {children} room={open || detailed === undefined ? 0 : details.room} changes={open ? diff : undefined}>
  {#snippet header()}{@render band(parts.length > 0 ? toggles : undefined)}{/snippet}
  {#snippet aside()}{#if !open && detailed !== undefined}<ThreadAside row={detailed} shown={details} {related} onOpen={onRelated} />{/if}{/snippet}
</ChatColumn>
