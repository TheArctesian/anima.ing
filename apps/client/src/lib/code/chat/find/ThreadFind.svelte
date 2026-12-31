<script lang="ts">
  import { onMount, tick } from 'svelte';
  import FindBar, { type FindState } from '../../details/FindBar.svelte';
  import { matchesIn } from './matches';

  const { root, onClose }: { root: HTMLElement | undefined; onClose: () => void } = $props();
  const highlight = 'code-find-current';
  let field = $state<HTMLInputElement>();
  let query = $state('');
  let current = $state(0);
  let limited = $state(false);
  let ranges = $state.raw<Range[]>([]);
  const find = $derived<FindState>(query === '' ? { kind: 'idle' } : {
    kind: 'matches', index: ranges.length === 0 ? 0 : current + 1, total: ranges.length, limited,
  });

  export function focus(): void {
    field?.focus();
    field?.select();
  }

  onMount(() => {
    void tick().then(focus);
    return () => { globalThis.CSS?.highlights?.delete(highlight); };
  });

  function rescan(reset = false): void {
    const prior = ranges[current];
    const next = root === undefined ? { ranges: [], limited: false } : matchesIn(root, query);
    const kept = next.ranges.findIndex((range) => prior !== undefined && range.startContainer === prior.startContainer && range.startOffset === prior.startOffset);
    ranges = next.ranges;
    limited = next.limited;
    current = reset ? 0 : (kept >= 0 ? kept : Math.max(0, Math.min(current, ranges.length - 1)));
    show(reset);
  }

  function show(scroll: boolean): void {
    const range = ranges[current];
    if (range === undefined) {
      globalThis.CSS?.highlights?.delete(highlight);
      return;
    }
    if (typeof Highlight === 'function') globalThis.CSS?.highlights?.set(highlight, new Highlight(range));
    if (scroll) reveal(range);
  }

  function reveal(range: Range): void {
    const node = range.startContainer.parentElement;
    const list = node?.closest<HTMLElement>('[data-code-conversation]');
    if (list === undefined || list === null) return;
    const clue = range.getBoundingClientRect?.();
    if (clue === undefined) return;
    const frame = list.getBoundingClientRect();
    list.dispatchEvent(new Event('code-find-match'));
    if (clue.top < frame.top || clue.bottom > frame.bottom) {
      list.scrollTop += clue.top - frame.top - list.clientHeight * 0.35;
    }
  }

  function setQuery(value: string): void {
    query = value;
    rescan(true);
  }

  function step(by: -1 | 1): void {
    if (ranges.length === 0) return;
    current = (current + by + ranges.length) % ranges.length;
    show(true);
  }

  $effect(() => {
    if (root === undefined) return;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const refresh = (): void => {
      if (timer !== undefined) return;
      timer = setTimeout(() => {
        timer = undefined;
        rescan();
      }, 120);
    };
    const observer = new MutationObserver(refresh);
    observer.observe(root, { childList: true, characterData: true, subtree: true, attributeFilter: ['open', 'hidden', 'aria-hidden'] });
    refresh();
    return () => {
      clearTimeout(timer);
      observer.disconnect();
    };
  });
</script>

<div class="search" data-thread-find>
  <FindBar {query} {find} onQuery={setQuery} onNext={() => step(1)} onPrevious={() => step(-1)} onRetry={() => rescan(true)} {onClose} bind:input={field} />
  <p>Searches visible text in loaded turns.</p>
</div>

<style>
  .search {
    /* Reserve room for Find so the first match stays visible at the top of the thread. */
    flex: none;
    order: -1;
    align-self: flex-end;
    margin-block-start: var(--space-3);
    margin-inline-end: var(--space-3);
    inline-size: min(var(--details-card), calc(100% - var(--space-3) * 2));
  }

  @container code-workspace (width < 40rem) {
    .search {
      --code-control-dense: var(--target-min-touch);
      inline-size: min(26rem, calc(100% - var(--space-3) * 2));
    }

    .search :global(.find) {
      min-block-size: calc(var(--target-min-touch) + var(--space-1));
    }

    .search :global(input) { min-block-size: var(--target-min-touch); }
  }

  @container code-workspace (width < 22rem) {
    .search {
      margin-inline-end: var(--space-1);
      inline-size: calc(100% - var(--space-1) * 2);
    }

    /* Keep the field usable even when the result count reaches 1000/1000+. */
    .search :global(.find) {
      display: grid;
      grid-template-columns: minmax(0, 1fr) repeat(3, var(--code-control-dense));
      block-size: auto;
      padding: var(--space-1);
    }

    .search :global(input) {
      grid-column: 1 / -1;
      padding-inline: var(--space-2);
      border-block-end: var(--border-thin) solid var(--border-subtle);
    }
  }

  p {
    margin: var(--space-1) 0 0;
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-sm);
    background: var(--surface-overlay);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  :global(::highlight(code-find-current)) {
    color: var(--surface-base);
    background-color: var(--status-warning-text);
  }
</style>
