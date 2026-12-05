<script lang="ts">
  import MarkParts from './MarkParts.svelte';
  import { iconShape, type IconName } from './icons';

  interface Props {
    name: IconName;
    size?: 'sm' | 'md' | 'lg';
    monochrome?: boolean;
  }

  const { name, size = 'md', monochrome = false }: Props = $props();
  const mark = $derived(iconShape(name));
  const shape = $derived(monochrome ? (mark.monochrome ?? mark) : mark);
</script>

<!-- A Carbon icon or a mark in the text colour inherits `fill`; a colour mark names its own fill on each part (UI-014). -->
<svg aria-hidden="true" class="icon icon-{size}" viewBox="0 0 {shape.width} {shape.height}" focusable="false">
  <MarkParts {shape} />
</svg>

<style>
  .icon {
    display: inline-block;
    flex: none;
    vertical-align: -0.125em;
    fill: currentColor;
  }

  .icon-sm {
    inline-size: var(--icon-sm);
    block-size: var(--icon-sm);
  }

  .icon-md {
    inline-size: var(--icon-md);
    block-size: var(--icon-md);
  }

  .icon-lg {
    inline-size: var(--icon-lg);
    block-size: var(--icon-lg);
  }
</style>
