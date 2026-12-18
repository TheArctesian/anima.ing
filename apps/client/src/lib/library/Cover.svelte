<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import type { Book } from './catalogue';
  import { loadCover } from './art/images';
  import Illustration from './art/Illustration.svelte';
  let { book, number, illustrated = false }: { illustrated?: boolean; book: Book; number: number } = $props();
  const hub = useHub();
  const lettering = $derived(book.title.length > 44 ? 'small' : book.title.length > 22 ? 'medium' : 'large');
  let element: HTMLSpanElement;
  let src = $state('');
  $effect(() => {
    src = '';
    const edition = book.editionId;
    const revision = book.revision;
    if (illustrated || !revision || !hub.attachment) return;
    let active = true;
    let url = '';
    const observer = new IntersectionObserver((entries) => {
      if (!entries.some((entry) => entry.isIntersecting)) return;
      observer.disconnect();
      void loadCover(hub, edition)
        .then((blob) => {
          if (!active || !blob) return;
          url = URL.createObjectURL(blob);
          src = url;
        })
        .catch(() => {
          /* The print remains visible while Files is offline. */
        });
    });
    observer.observe(element);
    return () => {
      active = false;
      observer.disconnect();
      if (url) URL.revokeObjectURL(url);
    };
  });
</script>

<span class="jacket" bind:this={element} aria-hidden="true" data-ink={number % 6}>
  {#if src}
    <img {src} alt="" onerror={() => (src = '')} />
  {:else}
    <i>{book.author}</i>
    <b data-size={lettering}>{book.title}</b>
    <Illustration scene={(number + Math.floor(number / 6)) % 6} />
  {/if}
</span>
