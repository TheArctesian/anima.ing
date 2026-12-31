<script lang="ts">
  import { untrack } from 'svelte';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import { usageDialog } from '$lib/agent-usage/modal/dialog.svelte';
  import { parseUsageQuery } from '$lib/agent-usage/query';

  /**
   * Agent usage is a dialog, not a page (AU-14). An address of the old page, such as a copied link, opens the dialog with the
   * choices of its query over Devices, which stands in the address bar in its place.
   */
  $effect(() => {
    const search = page.url.searchParams;
    untrack(() => {
      usageDialog.show(search.size === 0 ? undefined : parseUsageQuery(search));
      // The dialog can already have keyboard focus while the Devices route loads.
      void goto(resolve('/devices'), { replaceState: true, keepFocus: true });
    });
  });
</script>
