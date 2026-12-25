<script lang="ts">
  import { page } from '$app/state';
  import { untrack, type Snippet } from 'svelte';
  import { SvelteMap } from 'svelte/reactivity';
  import { provideWorkspace, type Entry } from './context';
  import RetainedPage from './RetainedPage.svelte';

  const { children, projectsOn, copyEnds }: { copyEnds: number; children: Snippet<[boolean]>; projectsOn: boolean } = $props();
  // One instance per route component, including just the latest resource on detail routes.
  // The signed-in layout owns the map and drops it on sign-out.
  const entries = new SvelteMap<Entry['content'], Entry>();
  const active = $derived(page.error ? undefined : [...entries.values()].find((entry) => entry.path === page.url.pathname));
  // A cached offline answer has no age after reconnection (FND-007).
  // Devices refreshes its own inventory without losing the list controls.
  let generation = untrack(() => copyEnds);
  $effect.pre(() => {
    if (generation === copyEnds) return;
    generation = copyEnds;
    untrack(() => {
      for (const entry of entries.values()) if (entry.path !== '/devices') discard(entry);
    });
  });

  function discard(entry: Entry): void {
    if (entries.get(entry.content) === entry) entries.delete(entry.content);
  }

  provideWorkspace((entry) => {
    if (entries.get(entry.content)?.path !== entry.path) entries.set(entry.content, entry);
  });
  $effect(() => {
    if (!projectsOn) {
      for (const [key, entry] of entries) {
        if (entry.path === '/projects' || entry.path.startsWith('/projects/')) entries.delete(key);
      }
    }
  });
</script>

{#each entries.values() as entry (entry.path)}
  <RetainedPage {entry} active={entry === active} discard={() => discard(entry)} />
{/each}
{@render children(active !== undefined)}
