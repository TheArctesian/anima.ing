<script lang="ts">
  import { page } from '$app/state';
  import IngressPanel from '$lib/hosting/domain-ingress/IngressPanel.svelte';
</script>

<IngressPanel connection={page.params.request ?? ''} request={page.params.proposal ?? null} />
