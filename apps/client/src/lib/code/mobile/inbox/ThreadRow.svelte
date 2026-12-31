<script lang="ts">
  import type { Snippet } from 'svelte';
  import { resolve } from '$app/paths';
  import type { MarkChange } from '$lib/agent-threads/listing/shelf';
  import { ago, isProgram, programName } from '$lib/agent-threads/thread';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import ProgramMark from '../../icons/ProgramMark.svelte';
  import { threadPlace } from '../../inbox/nodes/place';
  import { shortAge } from '../../status/status';
  import type { ThreadSummary } from '../api';
  import { threadShelf } from '../order';
  import { keepsMarks } from '$lib/agent-threads/hub/marks.svelte';
  import ThreadState from '../ThreadState.svelte';
  import { threadTitle } from '../transcript.svelte';
  import MarkButtons from './MarkButtons.svelte';
  import '../requests/swipe.css';
  import './rows.css';

  interface Props {
    thread: ThreadSummary;
    /** The place in a folded group of sessions with one title; 0 shows the title. */
    position?: number;
    machines: ReadonlyMap<string, string>;
    now: Date;
    pinned: boolean;
    /** The state shows, also where the heading of the list says it. */
    stated: boolean;
    onopen?: (() => void) | undefined;
    /** What the person who is signed in can do from the row; none shows the row alone. */
    acts?: { readonly pin: () => void; readonly mark: (change: MarkChange) => void } | undefined;
    question?: Snippet;
  }

  const { thread, position = 0, machines, now, pinned, stated, onopen, acts, question }: Props = $props();
  const title = $derived(threadTitle(thread));
  const shelf = $derived(threadShelf(thread, now, pinned));
  const wakes = $derived(shelf.shelf === 'snoozed' ? shortAge(now.getTime(), shelf.until.getTime()) : null);
</script>

<li>
  <div class="thread-swipe">
    <a class="thread-line" href={resolve(`/code?thread=${encodeURIComponent(thread.id)}`)} onclick={onopen}>
      <span class="mark">{#if isProgram(thread.program)}<ProgramMark program={thread.program} />{/if}</span>
      <span class="labels">
        <strong>{position ? `Session ${String(position)}` : title}</strong>
        <span class="meta">
          {threadPlace(thread, machines)}{thread.repository ? ` · ${thread.repository}` : ''}
          {isProgram(thread.program) ? ` · ${programName(thread.program)}` : ''}
        </span>
      </span>
      <span class="activity">
        {#if stated}<ThreadState state={thread.state} />{/if}
        {#if wakes === null}<time datetime={thread.activityAt}>{ago(new Date(thread.activityAt), now)}</time>
        {:else}<time datetime={thread.marks?.snoozedUntil}>{wakes === 'now' ? 'Wakes now' : `Wakes in ${wakes}`}</time>{/if}
      </span>
    </a>
    {#if acts}
      {#if keepsMarks(thread)}<MarkButtons {title} shelf={shelf.shelf} asks={thread.state === 'needs_you'} onmark={acts.mark} />{/if}
      <button type="button" aria-label={`${pinned ? 'Unpin' : 'Pin'} ${title}`} onclick={acts.pin}>
        <CodeIcon name={pinned ? 'pin-off' : 'pin'} />
      </button>
    {/if}
  </div>
  {@render question?.()}
</li>
