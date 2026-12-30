<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { IconName } from '$lib/icons/icons';
  import SectionLabel from './SectionLabel.svelte';
  import { pageTitle } from './title';
  import { usePage } from './workspace/context';

  interface Props {
    /** The page's name: the visible `h1`, and the window title "<title> – Anima.ing" (NAV-010). */
    title: string;
    detail?: string;
    /** A short label over the title, led by an icon: where the page sits (UR-7). */
    eyebrow?: { readonly text: string; readonly icon: IconName } | undefined;
    actions?: Snippet | undefined;
  }

  const { title, detail, eyebrow, actions }: Props = $props();
  const page = usePage();
</script>

<!-- A retained page that is hidden leaves the window title to the page in view, and sets it again when it returns. -->
<svelte:head>{#if page.active}<title>{pageTitle(title)}</title>{/if}</svelte:head>

<header>
  <div class="heading">
    {#if eyebrow !== undefined}<SectionLabel text={eyebrow.text} icon={eyebrow.icon} />{/if}
    <h1>{title}</h1>
    {#if detail !== undefined}<p>{detail}</p>{/if}
  </div>
  {#if actions}<div class="actions">{@render actions()}</div>{/if}
</header>

<style>
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3) var(--space-6);
  }

  .heading {
    display: flex;
    flex: 1 1 0;
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: min(100%, 12ch);
  }

  h1 {
    margin: 0;
    overflow-wrap: anywhere;
    /* One compact line: the bar already says which page this is, so the title does not need the room of a display title. */
    font-size: var(--text-xl);
    font-weight: var(--weight-medium);
    line-height: var(--leading-tight);
  }

  p {
    margin: 0;
    color: var(--text-tertiary);
    line-height: var(--leading-normal);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
</style>
