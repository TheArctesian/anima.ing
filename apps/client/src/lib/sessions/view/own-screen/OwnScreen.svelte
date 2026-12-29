<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';

  interface Props {
    /** Plain text (R-035). */
    deviceName: string;
    onconnect: () => void;
  }

  const { deviceName, onconnect }: Props = $props();
</script>

<!-- In place of the connection steps: nothing is connected until the person agrees (TRL-008). -->
<div class="own" role="group" aria-label="{deviceName} is this computer" data-own-screen>
  <p class="title"><Icon name="carbon:warning" /><span>{deviceName} is this computer</span></p>
  <p>The session shows the screen of this computer inside itself, as a mirror with no end.</p>
  <button type="button" onclick={onconnect} {@attach press()}>
    <Icon name="carbon:screen" />
    <span>Connect anyway</span>
  </button>
</div>

<style>
  .own {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-3);
    padding: var(--space-6);
    background: var(--surface-base);
    color: var(--text);
    text-align: center;
  }

  p {
    margin: 0;
    max-inline-size: 40rem;
    font-size: var(--text-md);
    line-height: var(--leading-normal);
  }

  .title {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-lg);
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

  button:active {
    background: var(--accent-pressed);
  }

  button:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }
</style>
