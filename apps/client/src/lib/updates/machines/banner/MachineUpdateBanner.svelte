<script lang="ts">
  import Toast from '$lib/nav/notices/Toast.svelte';
  import { goto } from '$app/navigation';
  import { resolve } from '$app/paths';
  import { useHub } from '$lib/hub/context';
  import { machineUpdatesApi } from '../api';
  import { MachineUpdates } from '../machines.svelte';
  import { MACHINE_UPDATES_SECTION } from '../section';
  import { bannerLine } from './banner';

  /** The banner reads the hub again each 5 minutes: it is a pointer, and the section holds the live view. */
  const REREAD_MS = 300_000;

  const fleet = new MachineUpdates(machineUpdatesApi(useHub()));
  /** The version that the person closed; a newer release shows the banner again. */
  let closedFor = $state<string | null>(null);
  const line = $derived(fleet.updates === null ? null : bannerLine(fleet.machines, fleet.open, closedFor));

  $effect(() => {
    void fleet.load();
    const timer = setInterval(() => { void fleet.load(); }, REREAD_MS);
    return () => { clearInterval(timer); };
  });

  // eslint-disable-next-line svelte/no-navigation-without-resolve -- the path comes from resolve(); only the section anchor is added
  const review = (): Promise<void> => goto(`${resolve('/settings')}#${MACHINE_UPDATES_SECTION}`);
</script>

<Toast
  tone="update"
  title={line?.text ?? null}
  action={{ label: 'Review update', run: review }}
  dismiss={() => { if (line) closedFor = line.version; }}
/>
