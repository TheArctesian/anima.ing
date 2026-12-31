<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';

  interface Props {
    host: string;
    /** The hub does not answer: the slot says so and offers another try (MOB-018, MOB-037). */
    unreachable: boolean;
    /** Open the hub address field. */
    onchange: () => void;
    onretry: () => void;
  }

  const { host, unreachable, onchange, onretry }: Props = $props();
</script>

<!-- Keep address editing available even when the configured hub cannot be reached (MOB-018). -->
<div class={['slot', unreachable && 'bad']}>
  <Icon name={unreachable ? 'carbon:unlink' : 'carbon:network-3'} size="lg" />
  <p role="status"><b>{unreachable ? `Can't reach ${host}` : host}</b>{unreachable ? "Check this device's network." : 'Hub address'}</p>
  <!-- tabindex="0": WebKit skips plain buttons when Tab is pressed unless they are focusable (NAV-005). -->
  <div class="actions">
    <button type="button" tabindex="0" data-change-hub-address onclick={onchange} {@attach press()}>Change hub address</button>
    {#if unreachable}<button type="button" tabindex="0" class="retry" onclick={onretry} {@attach press()}>Retry</button>{/if}
  </div>
</div>

<style>
  .slot {
    box-sizing: border-box;
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: start;
    gap: var(--space-2);
    padding: min(var(--space-3), 4vw);
    container: hub-slot / inline-size;
    border-radius: var(--radius-md);
    color: var(--text-secondary);
    font-size: var(--text-md);
    line-height: 1.35;
  }

  .bad {
    background: var(--status-down-tint);
  }

  .bad :global(.icon) {
    color: var(--status-down-text);
  }

  p {
    min-inline-size: 0;
    margin: 0;
  }

  b {
    display: block;
    overflow-wrap: anywhere;
    color: var(--text);
    font-weight: var(--weight-medium);
    text-wrap: balance;
  }

  .actions {
    grid-column: 2;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-1) var(--space-2);
  }

  button {
    max-inline-size: 100%;
    overflow-wrap: anywhere;
    min-block-size: var(--target-min-touch);
    padding: 0;
    border: 0;
    background: none;
    color: var(--text);
    font: inherit;
    font-weight: var(--weight-medium);
    text-decoration: underline;
    text-underline-offset: 3px;
    cursor: pointer;
  }

  .retry {
    padding-inline: var(--space-3);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    background: var(--surface-raised);
    text-decoration: none;
  }

  @container hub-slot (width < 16rem) {
    .actions {
      grid-column: 1 / -1;
      display: grid;
      grid-template-columns: minmax(0, 1fr);
    }
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }
</style>
