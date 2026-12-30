<script lang="ts">
  import type { MarkChange, Shelf } from '$lib/agent-threads/listing/shelf';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import type { CodeIconName } from '../../icons/icons';
  import SnoozeSheet from './SnoozeSheet.svelte';

  interface Props {
    /** The title of the thread, for the spoken name of each button. */
    title: string;
    shelf: Shelf['shelf'];
    /** The thread asks the person: it cannot snooze, as on the desktop. */
    asks: boolean;
    /** Words beside the icons, where the buttons have the room of a line. */
    words?: boolean;
    /** Only Settle, or its way back, where one button fits. */
    single?: boolean;
    onmark: (change: MarkChange) => void;
  }

  const { title, shelf, asks, words = false, single = false, onmark }: Props = $props();
  let picking = $state(false);
  /** The sheet is made at its first use: a list has one of these for each row. */
  let picked = $state(false);

  const main = $derived.by((): { readonly word: string; readonly icon: CodeIconName; readonly change: MarkChange } => {
    if (shelf === 'settled') return { word: 'Un-settle', icon: 'undo-2', change: { change: 'settle', on: false } };
    if (shelf === 'snoozed') return { word: 'Wake', icon: 'alarm-clock', change: { change: 'wake' } };
    return { word: 'Settle', icon: 'circle-check', change: { change: 'settle', on: true } };
  });
</script>

<button type="button" class="icon-button" aria-label={`${main.word} ${title}`} onclick={() => { onmark(main.change); }}>
  <CodeIcon name={main.icon} size="md" />{#if words}{main.word}{/if}
</button>
{#if shelf === 'active' && !asks && !single}
  <button type="button" class="icon-button" aria-label={`Snooze ${title}`} onclick={() => { picked = true; picking = true; }}>
    <CodeIcon name="clock" size="md" />{#if words}Snooze{/if}
  </button>
{/if}
{#if picked}
  <SnoozeSheet open={picking} onClose={() => { picking = false; }} onPick={(until) => { picking = false; onmark({ change: 'snooze', until }); }} />
{/if}
