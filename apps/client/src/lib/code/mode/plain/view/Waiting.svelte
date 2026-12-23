<script lang="ts">
  import Shine from '../../../status/Shine.svelte';

  const { text }: { text: string } = $props();
</script>

<!-- What the model does now, while its reply is not complete. New words get a new shine, which measures their width. -->
<p role="status">{#key text}<Shine {text} />{/key}</p>

<style>
  p {
    margin: 0;
    color: var(--code-quiet-text);
    font-size: var(--code-text-small);
  }

  /* These lines can be long sentences: on a narrow screen they wrap, and are not cut as the line of a tool is. */
  p :global(.shine),
  p :global(.copy) {
    white-space: normal;
  }

  /* The shine measures whole pixels; the spare one keeps the last word of its copy on the same line. */
  p :global(.shine) { padding-inline-end: 1px; }
</style>
