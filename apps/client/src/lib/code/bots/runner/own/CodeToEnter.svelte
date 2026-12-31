<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import { writeNow } from './visit';

  interface Props {
    /** One-time: never logged, put in an attribute or announced (LOG-007). */
    code: string;
    vendor: string;
    /** The click that started the sign-in put it on the clipboard. */
    copied: boolean;
    oncopied: () => void;
  }

  const { code, vendor, copied, oncopied }: Props = $props();
  const id = $props.id();
  let failed = $state(false);

  async function copy(): Promise<void> {
    failed = !(await writeNow(code));
    if (!failed) oncopied();
  }
</script>

<div class="code" role="group" aria-labelledby="{id}-label">
  <span id="{id}-label">Paste this code at {vendor}</span>
  <div>
    <!-- Not a live region: a screen reader reads the code only when the person moves to it. -->
    <code>{code}</code>
    <FormButton size="sm" icon="carbon:copy" onclick={() => void copy()}>Copy the code</FormButton>
    <span class="outcome" role="status">{failed ? 'Could not copy. Select the code and copy it.' : copied ? 'Copied' : ''}</span>
  </div>
</div>

<style>
  .code {
    display: grid;
    gap: var(--space-2);
  }

  .code > span {
    font-weight: var(--weight-medium);
  }

  .code > div {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
  }

  code {
    font-family: var(--font-mono);
    font-size: var(--text-xl);
    font-weight: var(--weight-medium);
    letter-spacing: 0.06em;
    user-select: all;
  }

  .outcome {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }
</style>
