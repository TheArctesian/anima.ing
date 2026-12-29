<script lang="ts">
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import '../disclosure/summary.css';
  import { onDestroy } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { remoteCodeApi, toolList, installTool } from '../api';

  const { device, name, refresh }: { device: string; name: string; refresh: () => Promise<void> } = $props();
  const hub = useHub();
  interface Tool { name: string; version: string; source: string; sha256: string }
  let rows = $state.raw<readonly Tool[]>();
  let note = $state('');
  let busy = $state(false);
  let alive = true;
  onDestroy(() => { alive = false; });

  async function review() {
    if (busy) return;
    busy = true;
    note = 'Checking available tools…';
    try {
      const response = await hub.request(toolList, { device });
      if (!response.ok) { note = 'Remote installation is unavailable on this computer.'; return; }
      rows = response.value.agentThreadTools;
      note = rows.length ? '' : 'No missing tools offered for installation.';
    } finally { busy = false; }
  }

  async function approve(row: Tool) {
    if (busy || !rows?.includes(row)) return;
    busy = true;
    note = 'Sending approval…';
    try {
      const result = await hub.request(installTool, { device, sha256: row.sha256 });
      if (!result.ok || !result.value.installAgentThreadTool) {
        note = 'Installation was not confirmed. Check tools again before retrying.';
        rows = undefined;
        return;
      }
      note = 'Waiting for ' + name + ' to offer the new tool…';
      const program = row.name === 'claude' ? 'claude_code' : 'codex';
      for (let attempt = 0; attempt < 24 && alive; attempt++) {
        await new Promise((resolve) => setTimeout(resolve, 4000));
        if (!alive) return;
        const reply = await remoteCodeApi(hub).targets();
        if (alive && reply.ok && reply.value.some((item) => item.device === device && item.program === program)) {
          await refresh();
          return;
        }
      }
      rows = undefined;
      note = 'Approval sent. Refresh to check whether this computer is ready.';
    } finally { busy = false; }
  }
</script>

<details ontoggle={(event) => { if (event.currentTarget.open && !rows) void review(); }}>
  <summary class="code-phone-disclosure"><span>Install Code tools</span><CodeIcon name="chevron-down" /></summary>
  {#if note}<small role="status">{note}</small>{/if}
  {#each rows ?? [] as row (row.sha256)}
    {@const claude = row.name === 'claude'}
    <section>
      <strong>{claude ? 'Claude Code' : 'Codex'} {row.version}</strong>
      <p>Download from npm to your private folder on {name}. Anima will repair this version if it goes missing.</p>
      <a href={claude ? 'https://www.anthropic.com/legal/consumer-terms' : 'https://openai.com/policies/terms-of-use/'} target="_blank" rel="noreferrer">Provider terms</a>
      <details>
        <summary class="code-phone-disclosure"><span>Package details</span><CodeIcon name="chevron-down" /></summary>
        <p>No administrator access, new service or open port. Use your own account on your own computer. Turn off repair in Code tools on that computer.</p>
        <code>{row.source}</code>
        <code>SHA-256 {row.sha256}</code>
      </details>
      <FormButton disabled={busy} onclick={() => void approve(row)}>Install {claude ? 'Claude Code' : 'Codex'}</FormButton>
    </section>
  {/each}
</details>

<style>
  details, section { min-inline-size: 0; overflow-wrap: anywhere; }
  section { display: grid; gap: var(--space-2); grid-template-columns: minmax(0, 1fr); padding-block: var(--space-2); }
  a { min-block-size: var(--target-min-touch); align-content: center; cursor: pointer; }
  section :global(button) { inline-size: 100%; white-space: normal; min-block-size: var(--target-min-touch); block-size: auto; padding: var(--space-2); overflow-wrap: anywhere; }
  p { margin: 0; }
  code { display: block; white-space: normal; font-size: var(--text-sm); }
</style>
