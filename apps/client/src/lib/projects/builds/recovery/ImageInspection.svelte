<script lang="ts">
  import CopyText from '$lib/forms/copy/CopyText.svelte';

  const { job, attempt }: { job: string; attempt: number } = $props();
</script>

{#key `${job}/${attempt}`}
  <section aria-label="Inspect retained image">
    <h4>Inspect retained image</h4>
    <p>Use a direct operator login to this Hub on a permitted network. Linked sessions and agent keys cannot inspect images. This read-only check shows the digest and platforms.
      The source commit remains unverified.</p>
    <CopyText label="Anima CLI" buttonLabel="Copy command" text={`anima project build inspect-image ${job} ${attempt}`} />
    <p>Publishing to a private registry needs separate confirmation. The target machine needs pull access.
      Review and approve the Compose deployment separately in Hosting.</p>
  </section>
{/key}

<style>
  section {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
    min-inline-size: 0;
    margin-block-start: var(--space-3);
    padding-block-start: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }
  section :global(button) { flex-shrink: 0; }
  section :global(.copy code) { word-break: normal; overflow-wrap: anywhere; }
  h4 { margin: 0; font-size: var(--text-md); font-weight: var(--weight-medium); }
  @container (width < 32rem) {
    section :global(.copy .row) { flex-direction: column; }
  }
  p { max-inline-size: var(--content-form); margin: 0; font-size: var(--text-sm); color: var(--text-secondary); line-height: var(--leading-normal); }
</style>
