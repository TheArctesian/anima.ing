<script lang="ts">
  import { untrack } from 'svelte';
  import type { LinkedPullRequest } from '$lib/projects/work/linked-pull-request';
  import { usePullRequestChecks } from './context';
  import { checkCounts, checkLabel } from './labels';

  const { thread, branch, open }: { thread: string; branch: string | null; open: boolean } = $props();
  const checks = usePullRequestChecks();
  const badgeScope = $derived(checks?.badgeScope(thread) ?? null);
  let visible = $state(false);
  let front = $state(document.visibilityState === 'visible');
  let request = $state<LinkedPullRequest | null>(null);

  function track(node: HTMLElement): (() => void) | undefined {
    if (checks === undefined || typeof IntersectionObserver === 'undefined') return undefined;
    const observer = new IntersectionObserver(([entry]) => { visible = entry?.isIntersecting === true; });
    observer.observe(node);
    return () => observer.disconnect();
  }

  $effect(() => {
    void checks?.versions.get(thread);
    void branch;
    const current = open;
    if (!visible || !front || badgeScope === null || checks === undefined) return;
    const source = checks;
    const scope = badgeScope;
    let active = true;
    const watching = (): boolean => active && visible && document.visibilityState === 'visible';
    let next: ReturnType<typeof setTimeout> | undefined;
    request = null;

    async function read(): Promise<void> {
      if (!watching()) return;
      const result = await source.readBadge(thread, scope, current);
      if (!watching()) return;
      request = result.request;
      if (result.again !== null) next = setTimeout(() => { void read(); }, result.again);
    }

    untrack(() => { void read(); });
    return () => { active = false; clearTimeout(next); };
  });
</script>

<svelte:document onvisibilitychange={() => { front = document.visibilityState === 'visible'; }} />
{#if badgeScope !== null}
  <span class="pr-checks" {@attach track}>
    {#if request?.state === 'OPEN'}
      <span title={checkCounts(request)}>PR #{request.number} · {checkLabel(request)}</span>
    {/if}
  </span>
{/if}

<style>
  .pr-checks { flex: none; font-size: var(--code-text-meta); color: var(--code-quiet-text); }
  .pr-checks:empty { inline-size: 1px; block-size: 1px; }
</style>
