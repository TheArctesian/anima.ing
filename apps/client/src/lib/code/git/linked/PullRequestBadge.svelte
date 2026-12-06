<script lang="ts">
  import { CHECKS_RUNNING, type LinkedPullRequest } from '$lib/projects/work/linked-pull-request';
  import { usePullRequestChecks } from './context';
  import { checkCounts, checkLabel } from './labels';

  const { thread, branch }: { thread: string; branch: string | null } = $props();
  const checks = usePullRequestChecks();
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
    if (!visible || !front || checks?.available(thread) !== true) return;
    let active = true;
    let next: ReturnType<typeof setTimeout> | undefined;
    request = null;

    async function read(): Promise<void> {
      if (!active || !visible || !front || checks === undefined) return;
      const found = await checks.state(thread, { pr: 'read', only_if_linked: true });
      if (!active || !visible || document.visibilityState !== 'visible') return;
      if (found.ok && found.value?.linked != null) {
        const checked = await checks.checks(found.value);
        if (!active || !visible || document.visibilityState !== 'visible') return;
        request = checked;
      } else {
        request = null;
        if (found.ok) return;
      }
      next = setTimeout(() => { void read(); }, CHECKS_RUNNING);
    }

    void read();
    return () => { active = false; clearTimeout(next); };
  });
</script>

<svelte:document onvisibilitychange={() => { front = document.visibilityState === 'visible'; }} />
{#if checks?.available(thread) === true}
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
