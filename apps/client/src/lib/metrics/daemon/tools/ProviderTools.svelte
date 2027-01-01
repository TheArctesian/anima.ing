<script lang="ts">
  import { providerTools, type ProviderPackage } from '$lib/desktop/daemon/shell';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Tile from '../installed/Tile.svelte';

  const { owns }: { owns: () => Promise<boolean> } = $props();
  const id = $props.id();
  const TOOLS: Readonly<Record<ProviderPackage['name'], { label: string; vendor: string; terms: string; reviewed: string }>> = {
    codex: { label: 'Codex', vendor: 'OpenAI', terms: 'https://openai.com/policies/terms-of-use/', reviewed: 'November 29, 2026' },
    claude: { label: 'Claude Code', vendor: 'Anthropic', terms: 'https://www.anthropic.com/legal/consumer-terms', reviewed: 'November 29, 2026' },
    copilot: { label: 'GitHub Copilot', vendor: 'GitHub', terms: 'https://docs.github.com/en/site-policy/github-terms/github-terms-for-additional-products-and-features', reviewed: 'January 1, 2027' },
    opencode: { label: 'OpenCode', vendor: 'OpenCode', terms: 'https://opencode.ai/legal/terms-of-service', reviewed: 'January 1, 2027' },
  };
  let open = $state(false);
  let rows = $state<ProviderPackage[] | null>(null);
  let busy = $state('');
  let error = $state('');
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
      rows = await providerTools('review');
    } catch {
      rows = null;
      error = 'Could not verify Code tools. Check the connection and Anima version, then review again.';
    } finally {
      busy = '';
    }
  }
</script>

<Tile label="Code tools" value="Codex, Claude Code, Copilot, OpenCode" detail="For Code sessions">
  <FormButton size="sm" aria-expanded={open} aria-controls={id} onclick={() => { open = !open; if (open && !rows) void review(); }}>
    {open ? 'Hide' : 'Review'}
  </FormButton>
</Tile>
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
    <section>
      <strong>{tool.label}</strong>
      <span>{row.available ? 'Installed' : 'Missing'}{row.approved ? ' · Automatic repair on' : ''}</span>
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
