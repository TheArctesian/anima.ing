<script lang="ts">
  import { useHub } from '$lib/hub/context';
  import { hubApi } from '$lib/model-hub/api';
  import HubView from '$lib/model-hub/HubView.svelte';
  import { HubStore } from '$lib/model-hub/store.svelte';
  import { libraryApi } from '$lib/model-library/api';
  import { LibraryStore } from '$lib/model-library/store.svelte';

  // Hugging Face below Models (task L1-NEW-browse of compute-plan.md): the search that the hub makes, as Frame 14 of the
  // hosting mockup draws it; a repository in the library shows the Library's variants, fit and Pull.
  const hub = useHub();
  const store = new HubStore(hubApi(hub));
  const library = new LibraryStore(libraryApi(hub));

  $effect(() => {
    void store.load();
    void library.load();
  });
</script>

<HubView {store} {library} />
