<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLAnchorAttributes } from 'svelte/elements';
  import Icon from '$lib/icons/Icon.svelte';
  import type { IconName } from '$lib/icons/icons';

  interface Props extends Omit<HTMLAnchorAttributes, 'class' | 'children'> {
    icon: IconName;
    primary?: boolean;
    size?: 'sm' | 'md';
    children: Snippet;
  }

  /** A link that looks like the button beside it: it goes to a page, so it stays a link for a screen reader. */
  const { icon, primary = false, size = 'md', children, ...rest }: Props = $props();
</script>

<!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the caller resolves its route, or gives a page outside this app -->
<a class={[size, primary && 'primary']} {...rest}><Icon name={icon} size="sm" />{@render children()}</a>

<style>
  a {
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    min-block-size: var(--control-md);
    max-inline-size: 100%;
    padding: var(--space-1) var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-control);
    background: var(--surface-raised);
    color: var(--text);
    text-decoration: none;
    overflow-wrap: anywhere;
    transition: background-color var(--duration-fast) var(--ease-enter);
  }

  .sm {
    min-block-size: var(--control-sm);
    padding-inline: var(--space-2);
    font-size: var(--text-sm);
  }

  a:hover {
    background: var(--surface-overlay);
  }

  a:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  .primary {
    border-color: transparent;
    background: var(--accent);
    color: var(--on-accent);
    font-weight: var(--weight-medium);
  }

  .primary:hover {
    background: var(--accent-hover);
  }

  @media (pointer: coarse) {
    a, .sm { min-block-size: var(--target-min-touch); }
  }
</style>
