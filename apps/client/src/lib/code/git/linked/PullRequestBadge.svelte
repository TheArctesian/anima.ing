<script lang="ts">
  import { untrack } from 'svelte';
  import { rowChecksDelay, type LinkedPullRequest } from '$lib/projects/work/linked-pull-request';
  import { usePullRequestChecks } from './context';
  import { checkCounts, checkLabel } from './labels';

  const { thread, branch, open }: { thread: string; branch: string | null; open: boolean } = $props();
  const checks = usePullRequestChecks();
  const available = $derived(checks?.available(thread) === true);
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
    if (!visible || !front || !available || checks === undefined) return;
    const source = checks;
    let active = true;
    const watching = (): boolean => active && visible && document.visibilityState === 'visible';
    let next: ReturnType<typeof setTimeout> | undefined;
    let failures = 0;
    request = null;

    async function read(): Promise<void> {
      if (!watching()) return;
      const found = await source.state(thread, { pr: 'read', only_if_linked: true });
      if (!watching()) return;
      if (found.ok && found.value?.linked != null) {
        const checked = await source.checks(found.value);
        if (!watching()) return;
        request = checked;
        failures = checked === null ? failures + 1 : 0;
      } else {
        request = null;
        if (found.ok) return;
        failures += 1;
      }
      next = setTimeout(() => { void read(); }, rowChecksDelay(current, failures));
    }

    untrack(() => { void read(); });
    return () => { active = false; clearTimeout(next); };
  });
</script>

<svelte:document onvisibilitychange={() => { front = document.visibilityState === 'visible'; }} />
{#if available}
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
