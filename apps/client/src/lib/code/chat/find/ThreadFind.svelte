<script lang="ts">
  import { onMount, tick } from 'svelte';
  import FindBar, { type FindState } from '../../details/FindBar.svelte';
  import { matchesIn, type FindMatch } from './matches';

  const { root, onClose }: { root: HTMLElement | undefined; onClose: () => void } = $props();
  const highlight = 'code-find-current';
  let field = $state<HTMLInputElement>();
  let panel = $state<HTMLDivElement>();
  let query = $state('');
  let current = $state(0);
  let limited = $state(false);
  let matches = $state.raw<FindMatch[]>([]);
  const find = $derived<FindState>(query === '' ? { kind: 'idle' } : {
    kind: 'matches', index: matches.length === 0 ? 0 : current + 1, total: matches.length, limited,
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
    const prior = reset ? undefined : matches[current];
    const next = root === undefined ? { matches: [], limited: false } : matchesIn(root, query);
    const kept = prior === undefined ? -1 : retainedIndex(prior, next.matches);
    matches = next.matches;
    limited = next.limited;
    current = reset ? 0 : (kept >= 0 ? kept : Math.max(0, Math.min(current, matches.length - 1)));
    show(reset);
  }

  function retainedIndex(prior: FindMatch, next: readonly FindMatch[]): number {
    const sameNode = next.findIndex(({ range }) => range.startContainer === prior.range.startContainer && range.startOffset === prior.range.startOffset);
    if (sameNode >= 0) return sameNode;
    return next.findIndex((match) => match.occurrence === prior.occurrence &&
      (prior.reply === null ? match.reply === null && match.turn === prior.turn : match.reply === prior.reply));
  }

  function show(scroll: boolean): void {
    const range = matches[current]?.range;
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
    if (clue.top < frame.top + (panel?.offsetHeight ?? 0) || clue.bottom > frame.bottom) {
      list.scrollTop += clue.top - frame.top - list.clientHeight * 0.35;
    }
  }

  function setQuery(value: string): void {
    query = value;
    rescan(true);
  }

  function step(by: -1 | 1): void {
    if (matches.length === 0) return;
    current = (current + by + matches.length) % matches.length;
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

<div class="search" bind:this={panel}>
  <FindBar {query} {find} onQuery={setQuery} onNext={() => step(1)} onPrevious={() => step(-1)} onRetry={() => rescan(true)} {onClose} bind:input={field} />
  <p>Searches visible text in loaded turns.</p>
</div>

<style>
  .search {
    position: absolute;
    inset-block-start: var(--space-3);
    inset-inline-end: var(--space-3);
    z-index: var(--layer-popover);
    inline-size: min(var(--details-card), calc(100% - var(--space-3) * 2));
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
    background-color: var(--status-warning);
  }
</style>
