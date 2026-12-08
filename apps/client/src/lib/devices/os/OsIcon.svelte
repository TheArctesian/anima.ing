<script lang="ts">
  import type { OperatingSystem } from '$lib/hub/generated/graphql';
  import Icon from '$lib/icons/Icon.svelte';
  import { osIcon, osLabel } from './os';

  interface Props {
    os: OperatingSystem;
    size?: 'sm' | 'md' | 'lg';
    /** True where the system's name is already written beside the logo, so a screen reader does not hear it twice. */
    decorative?: boolean;
    /** The distribution or appliance ID the hub detected for a Linux device. */
    distribution?: string | null;
  }

  const { os, size = 'md', decorative = false, distribution = null }: Props = $props();
  const icon = $derived(osIcon(os, distribution));
  const label = $derived(osLabel(os, distribution));
</script>

<!-- The logo has the system's name as its accessible name and tooltip unless the name is written beside it (UI-015). -->
<span
  class="os"
  role={decorative ? undefined : 'img'}
  aria-label={decorative ? undefined : label}
  title={decorative ? undefined : label}
>
  <Icon name={icon} {size} monochrome />
</span>

<style>
  .os {
    flex: none;
    display: inline-flex;
    align-items: center;
    color: var(--text-secondary);
  }
</style>
