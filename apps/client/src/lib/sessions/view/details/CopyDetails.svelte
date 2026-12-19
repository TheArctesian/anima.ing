<script lang="ts">
  import Icon from '$lib/icons/Icon.svelte';
  import { press } from '$lib/motion/roles/press';

  interface Props {
    /** The text of `detailsText`, read at the click, so that its time is the time of the copy (TRL-009). */
    text: () => string;
  }

  const { text }: Props = $props();
  const SHOWN_MS = 2000;
  let result: 'copied' | 'failed' | undefined = $state();
  let timer: ReturnType<typeof setTimeout> | undefined;

  function copy() {
    clearTimeout(timer);
    navigator.clipboard.writeText(text()).then(
      () => (result = 'copied'),
      () => (result = 'failed'),
    );
    timer = setTimeout(() => (result = undefined), SHOWN_MS);
  }

  $effect(() => () => {
    clearTimeout(timer);
  });
</script>

<button type="button" class="copy" onclick={copy} {@attach press()}>
  <Icon name={result === 'copied' ? 'carbon:checkmark' : 'carbon:copy'} />
  <span role="status">{result === 'copied' ? 'Copied' : result === 'failed' ? 'Could not copy' : 'Copy details'}</span>
</button>

<style>
  .copy {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    min-block-size: var(--target-min-desktop);
    padding: 0 var(--space-4);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-overlay);
    color: var(--text);
    font: inherit;
  }

  @media (pointer: coarse) {
    .copy {
      min-block-size: var(--target-min-touch);
    }
  }

  .copy:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }
</style>
