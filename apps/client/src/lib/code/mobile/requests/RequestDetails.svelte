<script lang="ts">
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import SourceCode from '../../syntax/SourceCode.svelte';

  const { subject, details }: { subject: string; details: string } = $props();
</script>

<details>
  <summary>
    <span class="chevron" aria-hidden="true"><CodeIcon name="chevron-right" /></span>
    View details
  </summary>
  <!-- The remote offer repeats a command verbatim as its details. Only infer unified patches for distinct content. -->
  <pre>{#if subject === details}{details}{:else}<SourceCode text={details} language="" />{/if}</pre>
</details>

<style>
  summary {
    display: flex;
    align-items: center;
    gap: var(--space-1);
    min-block-size: var(--target-min-touch);
    list-style: none;
    cursor: pointer;
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  summary::-webkit-details-marker { display: none; }

  summary:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: calc(-1 * var(--border-focus));
    border-radius: var(--radius-md);
  }

  .chevron {
    display: inline-flex;
    flex: none;
    color: var(--text-secondary);
    pointer-events: none;
    transition: transform var(--spring-snappy);
  }

  .chevron :global(.code-icon) {
    inline-size: min(var(--icon-sm), 24px);
    block-size: min(var(--icon-sm), 24px);
  }

  details[open] .chevron { transform: rotate(90deg); }
</style>
