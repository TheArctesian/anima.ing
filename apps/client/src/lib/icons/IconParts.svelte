<svelte:options namespace="svg" />

<script lang="ts">
  import { scopedParts, type IconPart } from './icons';

  interface Props {
    parts: readonly IconPart[];
  }

  const { parts }: Props = $props();
  // One scope for each drawn copy, so the gradients and clips of two copies of one mark keep apart.
  const scope = $props.id();
  const scoped = $derived(scopedParts(parts, scope));
</script>

<!-- The elements of one icon inside its svg: a part with children is a group, a gradient or a clip. -->
{#snippet element([tag, attributes, children = []]: IconPart)}
  <svelte:element this={tag} {...attributes}>
    {#each children as child, index (index)}
      {@render element(child)}
    {/each}
  </svelte:element>
{/snippet}

{#each scoped as part, index (index)}
  {@render element(part)}
{/each}
