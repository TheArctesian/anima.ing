import { goto } from '$app/navigation';
import { resolve } from '$app/paths';
import { usePullRequestChecks } from './context';

export function pullRequestList(selected: () => string | null, say: (words: string) => void) {
  const checks = usePullRequestChecks();
  let pending = false;

  function available(thread: string | null): boolean {
    return thread !== null && checks?.canList(thread) === true;
  }

  async function open(): Promise<void> {
    const thread = selected();
    if (checks === undefined || thread === null || !available(thread) || pending) return;
    const page = location.href;
    pending = true;
    try {
      const result = await checks.listDestination(thread);
      if (selected() !== thread || location.href !== page || !available(thread)) return;
      if (!result.ok) {
        say(result.words);
        return;
      }
      const path = resolve('/projects/[slug]', { slug: result.value.project });
      const search = new URLSearchParams({ tab: 'work', repository: result.value.repository });
      // eslint-disable-next-line svelte/no-navigation-without-resolve -- the search and anchor refine the resolved Projects route
      await goto(`${path}?${search.toString()}#pull-requests`);
    } finally {
      pending = false;
    }
  }

  return { available, open: () => void open() };
}
