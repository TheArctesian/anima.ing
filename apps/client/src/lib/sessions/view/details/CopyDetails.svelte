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

  const failure = 'Could not copy';
  const label = $derived(result === 'copied' ? 'Copied' : result === 'failed' ? failure : 'Copy details');
  let attempt = 0;

  async function copy() {
    const current = ++attempt;
    clearTimeout(timer);
    try {
      await navigator.clipboard.writeText(text());
      if (current === attempt) result = 'copied';
    } catch {
      if (current === attempt) result = 'failed';
    }
    if (current === attempt) timer = setTimeout(() => (result = undefined), SHOWN_MS);
  }

  $effect(() => () => {
    attempt++;
    clearTimeout(timer);
  });
</script>

<button type="button" class="copy" aria-label={label} onclick={copy} {@attach press()}>
  <Icon name={result === 'copied' ? 'carbon:checkmark' : 'carbon:copy'} />
  <span class="label" data-reserve={failure}><span role="status">{label}</span></span>
</button>

<style>
  .copy {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    justify-content: center;
    max-inline-size: 100%;
    overflow-wrap: anywhere;
    min-block-size: var(--target-min-desktop);
    padding: var(--space-1) min(3cqi, var(--space-4));
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-control);
    background: var(--surface-overlay);
    color: var(--text);
    font: inherit;
  }

  /* Keep the retry target in view when the failure message wraps. */
  .label {
    display: grid;
    align-items: center;
  }

  .label::after,
  .label > span {
    grid-area: 1 / 1;
  }

  .label::after {
    visibility: hidden;
    content: attr(data-reserve);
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
