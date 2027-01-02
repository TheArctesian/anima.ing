<script lang="ts">
  import { onDestroy, untrack } from 'svelte';
  import type { Program } from '$lib/agent-threads/thread';
  import { providerTools, type ProviderPackage } from '$lib/desktop/daemon/shell';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { signsIn } from '$lib/agent-threads/live/wire/sign-in';
  import { threadsStore } from '$lib/agent-threads/watch.svelte';
  import { LocalAgents } from '$lib/code/sign-in/local-agents.svelte';
  import ToolSignIn from './ToolSignIn.svelte';
  import Tile from '../installed/Tile.svelte';

  interface Props {
    owns: () => Promise<boolean>;
    /** Shows this one tool, open, with no tile. */
    only?: ProviderPackage['name'];
    /** After an install. */
    onchanged?: () => void;
  }
  const { owns, only, onchanged }: Props = $props();
  const id = $props.id();
  const TOOLS: Readonly<Record<ProviderPackage['name'], { program: Program; label: string; vendor: string; terms: string; reviewed: string }>> = {
    codex: { program: 'codex', label: 'Codex', vendor: 'OpenAI', terms: 'https://openai.com/policies/terms-of-use/', reviewed: 'November 29, 2026' },
    claude: { program: 'claude_code', label: 'Claude Code', vendor: 'Anthropic', terms: 'https://www.anthropic.com/legal/consumer-terms', reviewed: 'November 29, 2026' },
    copilot: { program: 'copilot', label: 'GitHub Copilot', vendor: 'GitHub', terms: 'https://docs.github.com/en/site-policy/github-terms/github-terms-for-additional-products-and-features', reviewed: 'January 1, 2027' },
    opencode: { program: 'opencode', label: 'OpenCode', vendor: 'OpenCode', terms: 'https://opencode.ai/legal/terms-of-service', reviewed: 'January 1, 2027' },
  };
  const { live } = threadsStore();
  const agents = live === null ? null : new LocalAgents((action) => live.call(action));
  let open = $state(untrack(() => only !== undefined));
  let rows = $state<ProviderPackage[] | null>(null);
  let busy = $state('');
  let error = $state('');
  untrack(() => { if (open) void review(); });
  onDestroy(() => agents?.stop());
  async function review(request = 'review') {
    if (busy) return;
    busy = request;
    error = '';
    try {
      if (!await owns()) {
        rows = null;
        error = 'This computer has changed. Reopen its device settings to continue.';
        return;
      }
      if (request !== 'review') await providerTools(request);
      rows = (await providerTools('review')).filter((row) => only === undefined || row.name === only);
      void agents?.load();
      if (request !== 'review') onchanged?.();
    } catch {
      rows = null;
      error = 'Could not verify Code tools. Check the connection and Anima version, then review again.';
    } finally {
      busy = '';
    }
  }
</script>

{#if only === undefined}<Tile label="Code tools" value="Codex, Claude Code, Copilot, OpenCode" detail="For Code sessions">
  <FormButton size="sm" aria-expanded={open} aria-controls={id} onclick={() => { open = !open; if (open && !rows) void review(); }}>
    {open ? 'Hide' : 'Review'}
  </FormButton>
</Tile>{/if}
<div {id} class="tools" hidden={!open}>
  {#if busy}
    <p role="status">{busy === 'review' ? 'Checking tools…' : busy.startsWith('disable-') ? 'Turning off repair…' : 'Downloading and verifying the package…'}</p>
  {/if}
  {#if error}
    <p role="alert">{error}</p>
    <FormButton onclick={() => void review()}>Review again</FormButton>
  {:else if rows?.length === 0}
    <p>There are no verified packages for this system yet.</p>
  {/if}
  {#each rows ?? [] as row (row.name)}
    {@const tool = TOOLS[row.name]}
    {@const stands = row.available && agents !== null && signsIn(tool.program) ? agents.standings[tool.program] : undefined}
    <section>
      <strong>{tool.label}</strong>
      <span>{row.available ? 'Installed' : 'Missing'}{stands === 'signed_in' ? ', signed in' : stands === 'signed_out' ? ', not signed in' : ''}{row.approved ? ' · Automatic repair on' : ''}</span>
      {#if !row.available}
        <p>Install {row.version} from npm for your account. Anima checks at startup and every 5 minutes to restore a missing copy.</p>
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the page of the vendor, not a route of this app -->
        <a href={tool.terms} target="_blank" rel="noreferrer">{tool.vendor} terms</a>
        <details>
          <summary>Installation details</summary>
          <p>Private user folder. No administrator access, open port or login service. Use your own account on your own computer. Terms reviewed {tool.reviewed}.</p>
          <code>{row.source}</code>
          <code>SHA-256 {row.sha256}</code>
        </details>
        <FormButton disabled={!!busy} onclick={() => void review(row.sha256)}>{row.approved ? 'Retry installation' : 'Install and repair'}</FormButton>
      {/if}
      {#if stands === 'signed_out' && agents !== null && signsIn(tool.program)}<ToolSignIn {agents} program={tool.program} />{/if}
      {#if row.approved}
        <FormButton disabled={!!busy} onclick={() => void review('disable-' + row.sha256)}>Turn off repair</FormButton>
      {/if}
    </section>
  {/each}
</div>

<style>
  .tools { grid-column: 1 / -1; padding: var(--space-3) var(--space-4); background: var(--surface-raised); font-size: var(--text-sm); }
  .tools, details, section { min-inline-size: 0; overflow-wrap: anywhere; }
  summary { display: list-item; cursor: pointer; padding-block: 0.75rem; min-block-size: 44px; }
  section { display: grid; grid-template-columns: minmax(0, 1fr); gap: 0.625rem; padding-block: 1rem; border-block-start: var(--border-thin) solid var(--border-subtle); }
  p, code { margin: 0; line-height: 1.5; }
  p[role="alert"] { margin-block-end: var(--space-2); }
  code { display: block; font-size: 0.875rem; user-select: text; margin-block: 0.5rem; }
</style>
