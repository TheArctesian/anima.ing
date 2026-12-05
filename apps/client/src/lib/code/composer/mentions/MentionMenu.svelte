<script lang="ts">
  import { untrack } from 'svelte';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import { menuKey, movedActive } from './keys';
  import { mentionEntries } from './lists/entries';
  import { providerCommands, readCommands, type CommandReading } from './lists/provider-commands';
  import { emptyWords, FILE_SEARCH_DELAY_MS, FILE_SEARCH_LIMIT, keptInPlace, listLabel, optionId, type ListState } from './menu';
  import type { CommandSearch, FoundPath, MentionEntry, MentionSources } from './sources';
  import type { Trigger } from './trigger';

  interface Props {
    /** The id of the list: the editor names it in `aria-controls`. */
    id: string;
    trigger: Trigger;
    /** The composer's card: the popup hangs over it. Without one (the specimen) the popup opens above `anchor`. */
    body?: HTMLElement | undefined;
    /** The caret's place on screen. */
    anchor: DOMRect | null;
    sources: MentionSources;
    /** The index of the highlighted row. */
    active?: number;
    /** The id of the highlighted row, for the editor's `aria-activedescendant`; undefined while the list is empty. */
    activeOption?: string | undefined;
    onChoose: (choice: MentionEntry) => void;
    onClose: () => void;
  }

  let { id, trigger, body, anchor, sources, active = $bindable(0), activeOption = $bindable(), onChoose, onClose }: Props = $props();

  let found = $state<{ readonly query: string; readonly paths: readonly FoundPath[] }>();
  let search = $state<'idle' | 'running' | 'failed'>('idle');
  let provider = $state<{ owner: CommandSearch; reading: CommandReading }>();
  let chosenThisFrame = false;
  /** The lit row was moved by a key: only then is it said, not at each move of the pointer. */
  let keyed = $state(false);

  const pathQuery = $derived(trigger.kind === 'path' ? trigger.query.trim() : undefined);
  const lookup = $derived(trigger.kind === 'slash-command' && trigger.start === 0 ? sources.onCommands : undefined);
  const reading = $derived(provider?.owner === lookup ? provider?.reading : undefined);
  const offered = $derived(reading?.state === 'ready' ? { ...sources, commands: providerCommands(sources.commands, reading.commands) } : sources);
  const entries = $derived(mentionEntries(trigger, offered, trigger.kind === 'path' ? (found?.paths ?? []) : []));
  const current = $derived(Math.min(Math.max(active, 0), entries.length - 1));
  const listState = $derived.by((): ListState => {
    if (trigger.kind === 'path') return search === 'idle' ? 'empty' : search === 'running' ? 'loading' : 'failed';
    if (lookup !== undefined) return reading?.state === 'ready' ? 'empty' : reading?.state ?? 'loading';
    return trigger.kind !== 'pull-request' && sources.scanning === true ? 'loading' : 'empty';
  });
  // A runner with no search of the workspace: the list says so and asks nothing.
  const noSearch = $derived(trigger.kind === 'path' && sources.search?.can === false ? sources.search.reason : null);
  const words = $derived(noSearch ?? emptyWords(trigger.kind, listState));
  // Said as the arrows move: not every screen reader follows `aria-activedescendant` on an editable text box.
  const spoken = $derived.by(() => {
    const entry = entries[current];
    if (entry === undefined) return '';
    const why = entry.available.can ? '' : `, cannot be chosen: ${entry.available.reason}`;
    return `${entry.label}${entry.description === '' ? '' : `, ${entry.description}`}${why}, ${String(current + 1)} of ${String(entries.length)}`;
  });

  $effect(() => {
    const owner = lookup;
    if (owner === undefined) return;
    return readCommands(owner, (reading) => (provider = { owner, reading }));
  });

  // The workspace search of the `@` list: asked 120 ms after the last key; the rows of the query before stay meanwhile.
  $effect(() => {
    const query = pathQuery;
    if (query === undefined || noSearch !== null) {
      search = 'idle';
      return;
    }
    search = 'running';
    let stale = false;
    const files = untrack(() => sources.files);
    const settle = (paths: readonly FoundPath[], state: 'idle' | 'failed'): void => {
      if (stale) return;
      found = { query, paths };
      search = state;
    };
    const timer = setTimeout(() => {
      files(query, FILE_SEARCH_LIMIT).then(
        (paths) => {
          settle(paths, 'idle');
        },
        () => {
          settle([], 'failed');
        },
      );
    }, FILE_SEARCH_DELAY_MS);
    return () => {
      stale = true;
      clearTimeout(timer);
    };
  });

  // The highlight goes back to the first row whenever the search changes (03 "Keyboard and mouse").
  /**
   * No row was lit by a key or the pointer yet: the first row only looks lit, so the first ArrowDown lands on it and
   * ArrowUp goes to the last (T3 Code `ChatComposer.tsx:2150-2160`).
   */
  let moved = false;
  let searched = untrack(() => `${trigger.kind} ${trigger.query}`);
  $effect(() => {
    const asked = `${trigger.kind} ${trigger.query}`;
    if (asked === searched) return;
    searched = asked;
    active = 0;
    moved = false;
  });

  $effect(() => {
    const entry = entries[current];
    activeOption = entry === undefined ? undefined : optionId(id, entry.id);
    if (activeOption !== undefined) document.getElementById(activeOption)?.scrollIntoView({ block: 'nearest' });
  });

  function choose(entry: MentionEntry): void {
    // A second choice in the same frame is the same press; a file row of an older search is not what the words ask for.
    if (chosenThisFrame || !entry.available.can) return;
    if (entry.kind === 'path' && found?.query !== pathQuery) return;
    chosenThisFrame = true;
    requestAnimationFrame(() => {
      chosenThisFrame = false;
    });
    onChoose(entry);
  }

  /**
   * The composer hands each keydown of the editor here first while this menu is open. True: the key was the menu's.
   * `otherSend`: the key is one of the composer's send shortcuts other than plain Enter.
   */
  export function key(event: KeyboardEvent, otherSend = false): boolean {
    const action = menuKey(event, { count: entries.length, otherSend });
    if (action === 'pass') return false;
    keyed = true;
    const entry = entries[current];
    // A row that cannot be chosen does not hold the key: Enter then sends, as with no list.
    if (action === 'choose' && (entry === undefined || !entry.available.can || (entry.kind === 'path' && found?.query !== pathQuery))) return false;
    event.preventDefault();
    if (action === 'close') onClose();
    else if (action === 'choose') {
      if (entry !== undefined) choose(entry);
    } else {
      active = movedActive(moved ? current : -1, entries.length, action);
      moved = true;
    }
    return true;
  }

  /** In place over the card, or above the caret; placed again when the list grows, since it then stands higher. */
  function place(layer: HTMLElement): () => void {
    void entries.length;
    return keptInPlace(layer, body, anchor);
  }

  /** The tip of a description shows only when the row cuts it off (03 "Popup design", row). */
  function tipIfCut(event: MouseEvent & { currentTarget: HTMLElement }): void {
    const description = event.currentTarget;
    description.title = description.scrollWidth > description.clientWidth ? (description.textContent ?? '') : '';
  }
</script>

<!--
  The list of a trigger (03 "Popup design"): it hangs over the composer's card, tucked under its top edge, on our opaque
  popup surface. The editor keeps the focus and names the active row; the keys come through `key`.
-->
<div class="layer" class:free={body === undefined} {@attach place}>
  <!-- A press on the list's padding must not take the focus from the editor: the list would close. -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="drawer"
    onmousedown={(event) => {
      event.preventDefault();
    }}
  >
    {#if entries.length > 0}
      <div class="scroll">
        <!-- Not the kit's scroll area: that one is a Tab stop, and Shift+Tab from the editor would land in it and close the list. The arrow keys scroll it. -->
        <div class="area" tabindex="-1">
          <div class="list" {id} role="listbox" aria-label={listLabel(trigger.kind)}>
            {#each entries as entry, index (entry.id)}
              <!-- The row takes no focus and no key of its own: the editor holds both (aria-activedescendant). -->
              <!-- svelte-ignore a11y_click_events_have_key_events, a11y_interactive_supports_focus -->
              <div
                class="row"
                class:active={index === current}
                id={optionId(id, entry.id)}
                role="option"
                aria-selected={index === current}
                aria-disabled={entry.available.can ? undefined : 'true'}
                onmousemove={() => {
                  if (index !== current) active = index;
                  moved = true;
                  keyed = false;
                }}
                onmousedown={(event) => {
                  event.preventDefault();
                }}
                onclick={() => {
                  choose(entry);
                }}
              >
                {#if entry.icon !== undefined}<CodeIcon name={entry.icon} />{/if}
                <span class="label">
                  {#if entry.quiet !== undefined}<span class="quiet">{entry.quiet}</span>{/if}{entry.label.slice(entry.quiet?.length ?? 0)}
                </span>
                <!-- svelte-ignore a11y_no_static_element_interactions -->
                <span class="description" onmouseenter={tipIfCut}>{entry.description}</span>
                {#if entry.kind === 'skill'}
                  <span class="badge"><CodeIcon name={entry.badge.icon} />{entry.badge.label}</span>
                {/if}
              </div>
            {/each}
          </div>
        </div>
      </div>
    {:else}
      <p class="empty">{words}</p>
    {/if}
  </div>
  <div class="status" role="status" aria-atomic="true">{entries.length === 0 ? words : keyed ? spoken : ''}</div>
</div>

<style>
  .layer {
    display: flex;
    position: fixed;
    flex-direction: column;

    /* The two distances the placing reads: the inset from the card's sides, the gap above the caret. */
    scroll-margin-block-end: var(--code-offset);
    scroll-margin-inline-start: var(--code-composer-mention-inset);
  }

  .layer.free {
    z-index: var(--layer-popover);
    inline-size: min(var(--code-composer-mention-free), calc(100vw - var(--space-8)));
  }

  .drawer {
    display: flex;
    flex-direction: column;
    min-block-size: 0;
    padding-block-end: var(--code-composer-mention-overlap);
    overflow: hidden;
    border: var(--border-thin) solid var(--border-subtle);
    border-block-end: 0;
    border-radius: var(--radius-md) var(--radius-md) 0 0;
    background: var(--code-composer-popup);
    box-shadow: var(--elevation-2);
    color: var(--text);
    font-size: var(--code-text-meta);
    font-family: var(--font-ui);
  }

  .free .drawer {
    padding-block-end: 0;
    border-block-end: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
  }

  .scroll {
    display: flex;
    flex-direction: column;
    min-block-size: 0;
    max-block-size: var(--code-composer-mention-list-max);
  }

  .area {
    overflow-y: auto;
    overscroll-behavior: contain;
    scrollbar-width: thin;
    scrollbar-color: var(--border-strong) transparent;
    scroll-padding-block: var(--code-composer-mention-list-pad) var(--code-composer-mention-scroll-end);
  }

  .list {
    padding: var(--code-composer-mention-list-pad);
  }

  .row {
    display: flex;
    align-items: center;
    gap: var(--code-composer-mention-row-gap);
    min-block-size: var(--code-composer-mention-row);
    padding: var(--code-composer-mention-row-pad-block) var(--code-composer-mention-row-pad-inline);
    border-radius: var(--radius-sm);
    cursor: pointer;
    user-select: none;
  }

  .row.active {
    background: var(--surface-selected);
  }

  .row :global(.code-icon) {
    color: var(--text-secondary);
  }

  .label {
    flex: none;
    min-inline-size: 0;
    max-inline-size: var(--code-composer-mention-label-max);
    overflow: hidden;
    font-weight: var(--weight-medium);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .quiet,
  .row[aria-disabled='true'] .label {
    color: var(--text-secondary);
  }

  .description {
    flex: 1;
    min-inline-size: 0;
    overflow: hidden;
    color: var(--text-secondary);
    text-align: start;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  /* The lit row shows its description in full: a keyboard cannot hover for the cut-off part. */
  .row.active .description {
    overflow: visible;
    overflow-wrap: anywhere;
    white-space: normal;
  }

  .badge {
    display: inline-flex;
    flex: none;
    align-items: center;
    gap: var(--space-1);
    block-size: var(--code-composer-mention-badge);
    margin-inline-start: auto;
    padding: 0 var(--code-composer-mention-badge-pad);
    border-radius: var(--radius-sm);
    background: var(--surface-sunken);
    color: var(--text-secondary);
    font-weight: var(--weight-medium);
    white-space: nowrap;
  }

  .badge :global(.code-icon) {
    inline-size: var(--code-composer-mention-badge-icon);
    block-size: var(--code-composer-mention-badge-icon);
  }

  .empty {
    margin: 0;
    padding: var(--code-composer-mention-empty-pad);
    color: var(--text-secondary);
  }

  .status {
    position: absolute;
    inline-size: 1px;
    block-size: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  @media (width >= 40rem) {
    .row {
      min-block-size: var(--code-composer-mention-row-wide);
    }

    .badge {
      block-size: var(--code-composer-mention-badge-wide);
    }
  }
</style>
