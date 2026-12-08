<script lang="ts">
  import { onMount } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { connectionWords, type ConnectionReport } from './connection';
  import { checkConnection } from '$lib/desktop/mcp/connection-shell';

  const { check = checkConnection }: { check?: () => Promise<ConnectionReport> } = $props();
  let busy = $state(false);
  let result = $state<ConnectionReport | null>(null);
  let failed = $state(false);

  async function run(): Promise<void> {
    if (busy) return;
    busy = true;
    failed = false;
    result = null;
    try {
      result = await check();
    } catch {
      failed = true;
    } finally {
      busy = false;
    }
  }

  onMount(() => { void run(); });
</script>

<div class="connection" aria-busy={busy}>
  <p role="status">{busy ? 'Checking MCP connection…' : failed ? 'The MCP check could not run. Check that the command line tool is installed, then try again.' : result === null ? 'MCP connection not checked.' : connectionWords(result)}</p>
  <FormButton size="sm" aria-disabled={busy} onclick={() => void run()}>Check connection</FormButton>
  <p class="scope">This checks Anima with the stored sign-in and a reduced environment. It does not confirm that a coding agent connected.</p>
</div>

<style>
  .connection { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-2); font-size: var(--text-sm); }
  p { margin: 0; }
  .scope { flex-basis: 100%; color: var(--text-secondary); }
</style>
