<script lang="ts">
  import { afterNavigate, beforeNavigate, goto } from '$app/navigation';
  import { page } from '$app/state';
  import { untrack } from 'svelte';
  import { SvelteURL } from 'svelte/reactivity';
  import { providePage, type Entry } from './context';

  const { entry, active, discard }: { entry: Entry; active: boolean; discard: () => void } = $props();
  const params = untrack(() => page.params);
  let url = $state.raw<URL>(untrack(() => page.url));
  let navigationState = $state.raw(untrack(() => page.state));
  let scroll = 0;
  providePage({
    get active() { return active; },
    get url() { return url; },
    get state() { return navigationState; },
    params,
    discard: () => discard(),
  });

  function isPlain(target: URL): boolean {
    return !target.search && !target.hash;
  }

  function isReturn(previous: URL | null | undefined, type: string): boolean {
    return !!previous && previous.pathname !== entry.path && type !== 'popstate';
  }

  beforeNavigate(({ from, to }) => {
    if (from?.url?.pathname !== entry.path || to?.url?.pathname === entry.path) return;
    scroll = window.scrollY;
    // Shallow history entries (e.g. Settings sections) can change the hash without a router navigation.
    if (location.pathname === entry.path && location.hash !== url.hash) url = new SvelteURL(location.href);
  });
  afterNavigate(({ from, to, type }) => {
    if (to?.url?.pathname !== entry.path) return;
    const returning = isReturn(from?.url, type);
    const plain = isPlain(to.url);
    const sameView = plain || to.url.href === url.href;
    if (returning && plain && !isPlain(url)) {
      // eslint-disable-next-line svelte/no-navigation-without-resolve -- the saved URL came from this same router path
      void goto(url, { replaceState: true, noScroll: true, keepFocus: true });
    } else if (url.href !== to.url.href) {
      url = to.url;
    }
    navigationState = page.state;
    if (returning && sameView && scroll && !to.url.hash) window.scrollTo(0, scroll);
  });
</script>

<div data-workspace={entry.path} hidden={!active} inert={!active}>
  {#if entry.frame}
    <entry.frame><entry.content /></entry.frame>
  {:else}
    <entry.content />
  {/if}
</div>

<style>
  div { min-inline-size: 0; grid-area: 1 / 1; }
</style>
