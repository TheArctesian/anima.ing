<script lang="ts">
  import CommandLineRow from '$lib/updates/CommandLineRow.svelte';
  import type { CommandLineShell } from '$lib/updates/command-line.svelte';
  import { provideCommandLineAdoption } from './adoption.svelte';
  import Sync from './Sync.svelte';

  const shell: CommandLineShell = {
    read: () => Promise.resolve({ ok: true, status: { state: 'installed', path: '/fixture/bin/anima' } }),
    install: () => Promise.reject(new Error('unexpected installation')),
    remove: () => Promise.reject(new Error('unexpected removal')),
  };

  provideCommandLineAdoption();
</script>

<Sync />
<CommandLineRow {shell} />
