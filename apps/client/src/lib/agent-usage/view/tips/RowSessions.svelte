<script lang="ts">
  import { untrack } from 'svelte';
  import { placeInside } from '$lib/overlay/helptip/placement';
  import { popover } from '$lib/motion/roles/transitions';
  import type { SessionRow } from '../../api';
  import { tokens, whole } from '../../report/units';
  import { costText, sourceName } from '../../report/words';
  import { isRecent, lastUseText, repositoryName } from '../sessions';
  import { totalTokens } from '../shape';

  interface Props {
    /** The name of the line, for the reader of the tip. */
    name: string;
    /** The sessions of the line, newest use first. */
    sessions: readonly SessionRow[];
    /** How many sessions the hub did not send at all: the counts of the line are whole, this list is not. */
    leftOut: number;
    host: string;
    now: number;
    anchor: HTMLElement;
    onenter: () => void;
    onleave: () => void;
  }

  const { name, sessions, leftOut, host, now, anchor, onenter, onleave }: Props = $props();
  /** The newest few; the table above has the counts of all. */
  const SHOWN = 8;
  const shown = $derived(sessions.slice(0, SHOWN));

  // A settled outro reads its parameters after the table has cleared its selected row.
  // Remember the last positioned anchor so closing never dereferences that cleared row.
  let origin = $state.raw(untrack(() => anchor));

  /** Appended to the body, as the dialogs are, so no scrolling or masked parent clips it; above the dialog (AU-14). */
  function toBody(panel: HTMLElement): () => void {
    origin = anchor;
    document.body.append(panel);
    const reposition = () => {
      const size = { width: panel.offsetWidth, height: panel.offsetHeight };
      const viewport = { width: document.documentElement.clientWidth, height: document.documentElement.clientHeight };
      // Start at the counts so the tip leaves row names and split tabs available.
      const row = origin.getBoundingClientRect();
      // A device without readings has a single spanning header and no cells of its own.
      const counts = origin.closest('table')?.querySelector('thead th:nth-child(2)')?.getBoundingClientRect();
      const at = placeInside({ top: row.top, height: row.height, width: row.width, left: counts?.left ?? row.left }, size, viewport);
      panel.style.left = `${String(at.left)}px`;
      panel.style.top = `${String(at.top)}px`;
    };
    reposition();
    addEventListener('scroll', reposition, true);
    addEventListener('resize', reposition);
    return () => {
      removeEventListener('scroll', reposition, true);
      removeEventListener('resize', reposition);
      panel.remove();
    };
  }
</script>

<!-- The single sessions of one line (AIS-025): a tip, not a section. Counts only; no text of a session is here. -->
<div class="anchor" role="presentation" data-row-sessions {@attach toBody} onpointerenter={onenter} onpointerleave={onleave}>
  <section class="panel material-overlay" data-solid role="status" transition:popover={{ from: origin }} aria-label="Sessions of {name}">
    <h3>Sessions of {name}</h3>
    {#if shown.length === 0}
      <p class="none">{leftOut > 0 ? 'None of the newest sessions.' : 'No session in these days.'}</p>
    {:else}
      <ul>
        {#each shown as session (session.id)}
          <li>
            <span class="what"><b>{repositoryName(session.repository, host)}</b> {session.model ?? 'No model'}</span>
            <span class="facts">
              {sourceName(session.source)} on {session.device.name} · {lastUseText(session.lastUseAt, now)}{#if isRecent(session, now)} <span class="recent">Recent</span>{/if} · {whole(session.prompts)} prompts ·
              {tokens(totalTokens({ ...session, sessions: 1 }))} tokens · {costText(session)}
            </span>
          </li>
        {/each}
      </ul>
      {#if sessions.length > shown.length}<p class="none">{sessions.length - shown.length} more of the newest sessions are not listed.</p>{/if}
    {/if}
    {#if leftOut > 0}<p class="none">The page reads only the newest sessions; {leftOut} older {leftOut === 1 ? 'session is' : 'sessions are'} left out.</p>{/if}
  </section>
</div>

<style>
  /* Fixed and above the dialog. Its padding is a gap that the pointer crosses without closing the tip. */
  .anchor {
    position: fixed;
    z-index: var(--layer-toast);
    padding: var(--space-2);
  }

  .panel {
    box-sizing: border-box;
    inline-size: max-content;
    max-inline-size: min(calc(var(--space-16) * 7), 100vw - 2 * var(--space-2));
    overflow-wrap: anywhere;
    max-block-size: min(calc(var(--space-16) * 6), 100dvh - 2 * var(--space-2));
    overflow-y: auto;
    padding: var(--space-3);
    border-radius: var(--radius-md);
    color: var(--text);
    font-size: var(--text-sm);
    line-height: var(--leading-normal);
  }

  h3 {
    margin: 0 0 var(--space-2);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  ul {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .what,
  .facts {
    display: block;
  }

  .facts,
  .none {
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }

  .recent {
    margin-inline-start: var(--space-1);
    color: var(--status-up-text);
  }

  .none {
    margin: var(--space-2) 0 0;
  }
</style>
