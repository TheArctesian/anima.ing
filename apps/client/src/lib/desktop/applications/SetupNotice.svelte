<script lang="ts">
  import Toast from '$lib/nav/notices/Toast.svelte';
  import { hostingSetup, setUpHosting, settleHostingSetup } from './setup.svelte';
</script>

<Toast
  tone="warning"
  title={hostingSetup.problem === null ? null : 'This computer does not host applications yet'}
  action={{ label: 'Set up hosting', run: async () => { await setUpHosting(); } }}
  dismiss={settleHostingSetup}
>
  <span>{hostingSetup.problem}</span>
</Toast>
