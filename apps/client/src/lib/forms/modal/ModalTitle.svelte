<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { IconName } from '$lib/icons/icons';
  import { press } from '$lib/motion/roles/press';

  interface Props {
    /** The id that the dialog names itself by. */
    id: string;
    title: string;
    warning: boolean;
    icon: IconName | undefined;
    dismissible: boolean;
    onClose: () => void;
    /** Controls on the title row, between the title and the close button. */
    actions: Snippet | undefined;
  }

  const { id, title, warning, icon, dismissible, onClose, actions }: Props = $props();
  const marked = $derived(icon !== undefined && !warning);
</script>

<!-- The title row of a dialog: its title, an icon mark or a warning sign, controls, and a close button. The mark and the
     button stand in the corners of the surface, which is their positioned parent. -->
{#if actions}
  <div class="head">
    <h2 {id}>{title}</h2>
    <div class="head-actions">{@render actions()}</div>
  </div>
{:else}
  <h2 {id} class:marked class:dismissible>{#if warning}<Icon name="carbon:warning-alt" />{/if}{title}</h2>
{/if}
{#if icon !== undefined && !warning}
  <!-- Beside the title, not in it: the heading's text stays the title alone. -->
  <span class="mark" class:caution={icon === 'carbon:warning'}><Icon name={icon} /></span>
{/if}
{#if dismissible}
  <button type="button" class="close" data-dismiss aria-label="Close" title="Close" onclick={onClose} {@attach press()}>
    <Icon name="carbon:close" />
  </button>
{/if}

<style>
  h2 {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
    line-height: var(--leading-tight);
  }

  h2 :global(.icon) {
    color: var(--status-warning);
  }

  .marked,
  .dismissible {
    min-block-size: var(--space-8);
  }

  .marked {
    padding-inline-start: calc(var(--space-8) + var(--space-3));
  }

  .dismissible {
    padding-inline-end: var(--space-10);
  }

  /* A title row with controls: the close button keeps its corner, so the controls end before it. */
  .head {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3) var(--space-5);
    min-block-size: var(--space-8);
    padding-inline-end: var(--space-10);
  }

  .head h2 {
    flex: none;
  }

  .head-actions {
    display: flex;
    flex: 1 1 auto;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-2);
    min-inline-size: 0;
  }

  .mark {
    position: absolute;
    inset-block-start: var(--space-5);
    inset-inline-start: var(--space-5);
    display: grid;
    place-items: center;
    block-size: var(--space-8);
    inline-size: var(--space-8);
    border-radius: var(--radius-pill);
    background: var(--accent-tint);
    color: var(--accent);
  }

  .caution {
    background: var(--status-degraded-tint);
    color: var(--status-degraded-text);
  }

  .close {
    position: absolute;
    inset-block-start: var(--space-5);
    inset-inline-end: var(--space-4);
    display: grid;
    place-items: center;
    box-sizing: border-box;
    inline-size: var(--space-8);
    block-size: var(--space-8);
    padding: 0;
    background: none;
    border: 0;
    border-radius: var(--radius-pill);
    color: var(--text-secondary);
    font: inherit;
    transition: background-color var(--duration-fast) var(--ease-enter);
  }

  @media (max-width: 767.98px) {
    .close {
      min-inline-size: var(--target-min-touch);
      min-block-size: var(--target-min-touch);
      inset-block-start: var(--space-2);
      inset-inline-end: var(--space-2);
    }
  }

  .close:hover {
    background: var(--surface-hover);
    color: var(--text);
  }

  .close:active {
    transition-duration: var(--duration-press);
    background: var(--accent-tint);
  }

  .close:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: calc(var(--border-focus) * -1);
  }
</style>
