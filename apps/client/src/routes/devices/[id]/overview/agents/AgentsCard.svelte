<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { AgentTerms, AgentTermsApi } from '$lib/code/terms/api';
  import { AGENT_NAMES, VERDICTS, checkedOn } from '$lib/code/terms/copy';
  import { askTerms } from '$lib/code/terms/gate.svelte';
  import '../geometry.css';

  const { terms, deviceId }: { terms: AgentTermsApi; deviceId: string } = $props();
  let rows = $state.raw<readonly AgentTerms[]>([]);
  let name = $state('');
  let phase = $state<'loading' | 'ready' | 'failed' | 'unserved'>('loading');
  let problem = $state('');
  const refusalId = $props.id();
  let refusal = $state<{ program: AgentTerms['program']; message: string } | null>(null);
  const failedRow = $derived(rows.find(row => row.program === refusal?.program));
  let busy = $state(false);

  async function load(): Promise<void> {
    const result = await terms.read(deviceId);
    if (result.ok) {
      rows = result.value.rows;
      name = result.value.name ?? '';
      phase = 'ready';
      problem = '';
      return;
    }
    if (result.error.code === 'unserved') phase = 'unserved';
    else {
      if (phase === 'loading') phase = 'failed';
      problem = result.error.message;
    }
  }

  $effect(() => {
    void load();
  });

  async function change(row: AgentTerms): Promise<void> {
    if (busy) return;
    busy = true;
    refusal = null;
    const at = { device: deviceId, program: row.program };
    if (row.confirmedAt == null) {
      await askTerms(terms, at, row, name);
      await load();
    } else {
      const result = await terms.answer(at, row.revision, 'withdraw');
      await load();
      if (!result.ok) refusal = { program: row.program, message: result.error.message };
    }
    busy = false;
  }
</script>

<!-- The agents of the device and the confirmation of their vendor terms (BOT-038, THR-233). An older hub has none. -->
{#if phase !== 'unserved'}
  <section class="overview-card" aria-labelledby="overview-agents" aria-busy={phase === 'loading' || busy}>
    <h2 id="overview-agents" class="overview-card-title"><Icon name="carbon:terminal" />Agents</h2>
    <p class="lead">Threads of an agent start here after you confirm its terms once.</p>
    <ul>
      {#each rows as row (row.program)}
        <li>
          <span class="what">
            <span class="name">{AGENT_NAMES[row.program]}<span class="state">{row.confirmedAt == null ? 'Not confirmed' : 'Confirmed'}</span></span>
            <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the page of the vendor's terms, not a route of this app -->
            <span class="detail">{VERDICTS[row.verdict]} by its terms · <a href={row.url} target="_blank" rel="noreferrer">{row.vendor}’s terms</a>, checked {checkedOn(row.checkedOn)}</span>
          </span>
          <FormButton size="sm" reflow aria-disabled={busy} aria-describedby={row === failedRow ? refusalId : undefined}
            aria-label="{row.confirmedAt == null ? 'Confirm' : 'Withdraw'} {AGENT_NAMES[row.program]}" onclick={() => void change(row)}>{row.confirmedAt == null ? 'Confirm' : 'Withdraw'}</FormButton>
          {#if row === failedRow && refusal}
            <p id={refusalId} class="message" role="status">{refusal.message}</p>
          {/if}
        </li>
      {/each}
    </ul>
    {#if refusal && !failedRow}
      <p class="message" role="status">{refusal.message}</p>
    {/if}
    {#if problem}
      <p class="message" role="status">
        {problem}
        {#if phase === 'failed'}<FormButton size="sm" onclick={() => void load()}>Retry</FormButton>{/if}
      </p>
    {/if}
  </section>
{/if}

<style>
  .overview-card {
    container-type: inline-size;
    grid-template-columns: minmax(0, 1fr);
    overflow-wrap: anywhere;
  }

  .lead,
  .message {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .message {
    flex-basis: 100%;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  ul {
    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    min-block-size: var(--space-12);
    padding-block: var(--space-2);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  li:first-child {
    border-block-start: 0;
  }

  .what {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-1);
    min-inline-size: 0;
  }

  @container (width < 18rem) {
    .what { flex-basis: 100%; }
    li :global(button) { inline-size: 100%; }
  }

  .name {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    color: var(--text);
    font-size: var(--text-sm);
  }

  .state,
  .detail {
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }

  a {
    color: var(--accent);
  }
</style>
