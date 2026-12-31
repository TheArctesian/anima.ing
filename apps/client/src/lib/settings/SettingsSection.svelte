<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { IconName } from '$lib/icons/icons';
  import SectionLabel from '$lib/page/SectionLabel.svelte';

  interface Props {
    id: string;
    title: string;
    icon: IconName;
    /** The device's Settings tab has none (D17). */
    description?: string | undefined;
    /** The content draws its own panels, so the section draws none around it. */
    open?: boolean;
    /** None while the content is not made yet: the title stays for the list of sections. */
    children?: Snippet;
  }

  const { id, title, icon, description, open = false, children }: Props = $props();
</script>

<section aria-labelledby={id} aria-describedby={description === undefined ? undefined : `${id}-about`} data-section={id}>
  <SectionLabel text={title} {icon} level={2} {id} />
  {#if description !== undefined}<p id="{id}-about">{description}</p>{/if}
  <div class="rows" class:open>{@render children?.()}</div>
</section>

<style>
  section {
    container-type: inline-size;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    scroll-margin-block-start: var(--space-6);
  }

  /* Each line is reserved from tokens, so nothing below moves when the font arrives (MOT-007). */
  p {
    margin: 0 0 var(--space-3);
    min-block-size: calc(var(--text-sm) * var(--leading-tight));
    color: var(--text-secondary);
    font-size: var(--text-sm);
    line-height: var(--leading-tight);
  }

  .rows {
    display: flex;
    flex-direction: column;
    min-inline-size: 0;
    padding-inline: var(--space-5);
    background: var(--surface-raised);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-panel);
  }

  .rows.open {
    padding: 0;
    border: 0;
    background: none;
  }

  .rows > :global(.row:first-child) {
    border-block-start: 0;
  }

  @container (max-inline-size: 32rem) {
    .rows { padding-inline: var(--space-3); }
  }
</style>
