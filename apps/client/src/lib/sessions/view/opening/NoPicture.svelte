<script lang="ts">
  import type { Snippet } from 'svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';

  interface Props {
    deviceName: string;
    /** Ends this opening and starts a new one with a new ticket. */
    onreconnect: () => void;
    /**
     * TRL-006: the offer of the Low preset of RA-069, on Anima's gateway only. The work of RA-069 passes it; with no
     * offer, Reconnect is the one action.
     */
    presetOffer?: Snippet | undefined;
  }

  const { deviceName, onreconnect, presetOffer }: Props = $props();
</script>

<!-- Under the steps, so nothing above it moves (MV-004); the device name is plain text (R-035). -->
<div class="no-picture" role="status" data-no-picture>
  <p>The gateway is ready, but no picture came from {deviceName}.</p>
  <div class="actions">
    <button type="button" onclick={onreconnect} {@attach press()}>
      <Icon name="carbon:renew" />
      <span>Reconnect</span>
    </button>
    {@render presetOffer?.()}
  </div>
</div>

<style>
  .no-picture {
    display: flex;
    flex-direction: column;
    align-self: center;
    align-items: center;
    gap: var(--space-3);
    color: var(--text);
    text-align: center;
  }

  p {
    margin: 0;
    font-size: var(--text-md);
    line-height: var(--leading-normal);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: var(--space-2);
  }

  button {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--target-min-desktop);
    padding: 0 var(--space-4);
    border: var(--border-thin) solid var(--accent);
    border-radius: var(--radius-md);
    background: var(--accent);
    color: var(--surface-base);
    font: inherit;
    transition: background-color var(--duration-press) var(--ease-enter);
  }

  @media (pointer: coarse) {
    button {
      min-block-size: var(--target-min-touch);
    }
  }

  button:active {
    background: var(--accent-pressed);
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }
</style>
