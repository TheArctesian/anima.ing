<script lang="ts">
  import { tick } from 'svelte';
  import { resolve } from '$app/paths';
  import { page } from '$app/state';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { overrideApi, type Plan, type Recipe, type Review } from '$lib/catalogue/overrides/api';
  import PlanDetails from '$lib/catalogue/overrides/PlanDetails.svelte';
  import { exactPlan, initialValue, preparedAnswer, setting } from '$lib/catalogue/overrides/values';
  import { composeApplyApi, type ApplyTarget } from '$lib/hosting/compose/api';
  import type { CatalogueOverrideProposalInput } from '$lib/hub/generated/graphql';
  import { useHub } from '$lib/hub/context';
  import LoadingState from '$lib/states/LoadingState.svelte';

  const hub = useHub();
  const api = overrideApi(hub);
  const targets = composeApplyApi(hub);

  let view = $state<'loading' | 'unavailable' | 'ready'>('loading');
  let recipe = $state.raw<Recipe | null>(null);
  let machines = $state.raw<readonly ApplyTarget[]>([]);
  let device = $state('');
  let settings = $state<Record<string, string>>({});
  let busy = $state(false);
  let error = $state('');
  let reviewed = $state.raw<{ plan: Plan; proposal: CatalogueOverrideProposalInput; key: string } | null>(null);
  let prepared = $state.raw<Review | null>(null);
  let generation = 0;

  $effect(() => {
    const id = page.params['entry'] ?? '';
    const selected = page.url.searchParams.get('machine');
    let current = true;
    view = 'loading';
    error = '';
    reviewed = null;
    prepared = null;
    void Promise.all([api.recipe(id), targets.targets()]).then(([result, loaded]) => {
      if (!current) return;
      const next = result.ok ? result.value.catalogueEntry : null;
      if (next?.id !== id || next.overrideSlots.length === 0 || !loaded.ok) {
        view = 'unavailable';
        return;
      }
      recipe = next;
      machines = loaded.value;
      device = machines.find((machine) => machine.id === selected)?.id ?? '';
      settings = Object.fromEntries(next.overrideSlots.map((slot) => [slot.id, initialValue(slot.default)]));
      view = 'ready';
    });
    return () => { current = false; generation += 1; busy = false; };
  });

  function reveal(node: HTMLElement): void {
    // A late answer must not pull someone back from another control.
    const active = document.activeElement;
    if (active !== document.body && !(active instanceof HTMLButtonElement && node.closest('.card')?.contains(active))) return;
    if (node instanceof HTMLAnchorElement) node.focus({ preventScroll: true });
    node.scrollIntoView({ block: 'nearest' });
  }

  async function handoff(from: string, to: string): Promise<void> {
    if (document.activeElement?.id !== from) return;
    await tick();
    if (document.activeElement === document.body) document.getElementById(to)?.focus();
  }

  function reset(): void {
    generation += 1;
    reviewed = null;
    prepared = null;
    error = '';
  }

  async function preview(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy || recipe === null || device === '') return;
    const proposed = recipe.overrideSlots.flatMap((slot) => {
      const value = settings[slot.id] ?? '';
      return value === initialValue(slot.default) ? [] : [setting(slot, value)];
    });
    if (proposed.length === 0 || proposed.some((value) => value === null)) {
      error = 'Choose at least one valid changed setting.';
      return;
    }
    const changes = proposed.filter((value) => value !== null);
    const proposal = { entryId: recipe.id, recipeRevision: recipe.hostingRevision, deviceId: device, changes };
    const active = ++generation;
    busy = true;
    error = '';
    try {
      const result = await api.preview(proposal);
      if (active !== generation) return;
      const plan = result.ok ? result.value.catalogueOverridePlan : null;
      if (plan === null || !exactPlan(plan, proposal)) {
        error = 'The Hub could not confirm this recipe, machine and configuration.';
        return;
      }
      reviewed = { plan, proposal, key: crypto.randomUUID() };
      void handoff('preview-settings', 'exact-override-title');
    } finally {
      if (active === generation) busy = false;
    }
  }

  async function prepare(): Promise<void> {
    const frozen = reviewed;
    if (busy || frozen === null || prepared !== null) return;
    const active = generation;
    busy = true;
    error = '';
    try {
      const result = await api.prepare({
        proposal: frozen.proposal, planDigest: frozen.plan.digest, idempotencyKey: frozen.key,
      });
      if (active !== generation) return;
      const answer = preparedAnswer(result.ok ? result.value.prepareCatalogueOverride : null, frozen);
      if (answer.kind === 'lost') {
        error = 'The request could not be confirmed. Retry preparation to recover the same request.';
      } else if (answer.kind === 'changed') {
        reviewed = null;
        error = 'The Hub returned a different request. Preview the settings again to prepare a new one.';
        void handoff('prepare-settings', 'preview-settings');
      } else {
        prepared = answer.request;
      }
    } finally {
      if (active === generation) busy = false;
    }
  }
</script>

<a href={resolve('/hosting/catalogue')}>Back to Catalogue</a>
{#if view === 'loading'}
  <LoadingState label="Reading recipe settings" />
{:else if view === 'unavailable' || recipe === null}
  <section class="card"><h2>Configuration unavailable</h2><p>This recipe has no available reviewed override settings.</p></section>
{:else}
  <section class="card" aria-labelledby="recipe-settings-title">
    <header>
      <h2 id="recipe-settings-title">Configure {recipe.name}</h2>
      <p>Recipe {recipe.version} · New managed application</p>
    </header>
    <form onsubmit={(event) => void preview(event)}>
      <fieldset disabled={busy || prepared !== null}>
        <legend>Machine and settings</legend>
        <p class="guidance">Preview changes against the recipe defaults. Preparing a request leaves the machine unchanged.</p>
        <div class="fields">
          <label>Machine
            <select required bind:value={device} onchange={reset}>
              <option value="">Choose a machine</option>
              {#each machines as machine (machine.id)}<option value={machine.id}>{machine.name}</option>{/each}
            </select>
          </label>
          {#each recipe.overrideSlots as slot (slot.id)}
            <label>{slot.label}
              {#if slot.kind === 'ENVIRONMENT_CHOICE'}
                <select bind:value={settings[slot.id]} onchange={reset}>
                  {#each slot.choices as choice (choice.id)}<option value={choice.id}>{choice.label}</option>{/each}
                </select>
              {:else if slot.kind === 'ENVIRONMENT_BOOLEAN'}
                <select bind:value={settings[slot.id]} onchange={reset}>
                  <option value="false">Off</option><option value="true">On</option>
                </select>
              {:else}
                <input inputmode="numeric" required bind:value={settings[slot.id]} oninput={reset} />
                <small>{slot.minimum}–{slot.maximum}{slot.kind === 'PUBLISHED_PORT' ? ' · TCP loopback' : ''}</small>
              {/if}
            </label>
          {/each}
        </div>
      </fieldset>
      {#if reviewed === null}
        <FormButton id="preview-settings" type="submit" tone="primary" {busy}>Preview exact settings</FormButton>
      {/if}
    </form>
    {#if reviewed !== null}
      <section aria-labelledby="exact-override-title">
        <h3 id="exact-override-title" tabindex="-1">Review the configuration</h3>
        <PlanDetails plan={reviewed.plan} />
        {#if prepared === null}
          <FormButton id="prepare-settings" tone="primary" {busy} onclick={() => void prepare()}>Prepare review request</FormButton>
        {:else}
          <p role="status">Request prepared. Open the review in a separate browser session signed in to the same operator.</p>
          <a href={resolve('/hosting/catalogue/overrides/[request]', { request: prepared.id })} {@attach reveal}>Review request</a>
        {/if}
      </section>
    {/if}
    {#if error !== ''}<p role="alert" {@attach reveal}>{error}</p>{/if}
  </section>
{/if}

<style>
  .card {
    container-type: inline-size;
    min-inline-size: 0;
    overflow-wrap: anywhere;
    grid-template-columns: minmax(0, 1fr);
    display: grid;
    gap: var(--space-4);
    margin-block-start: var(--space-3);
    padding: var(--space-5);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }

  h2, h3, p { margin: 0; }
  p, small { color: var(--text-secondary); }
  form, section, label { display: grid; gap: var(--space-2); }
  form :global(button), section :global(button) { justify-self: start; }
  a { color: var(--accent); }

  [role='alert'], section a {
    scroll-margin-block-end: calc(var(--phone-bar-block-size, 0px) + var(--space-3));
  }

  [role='alert'] { color: var(--status-down-text); }

  section a {
    justify-self: start;
    border-radius: var(--radius-control);
  }

  section a:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--border-focus);
  }

  @media (pointer: coarse), (max-width: 767.98px) {
    section a {
      display: inline-flex;
      align-items: center;
      min-block-size: var(--target-min-touch);
    }
  }

  fieldset {
    min-inline-size: 0;
    margin: 0;
    padding: var(--space-3) 0;
    border: 0;
  }

  legend { font-weight: var(--weight-medium); }

  .guidance { margin-block: var(--space-1) var(--space-3); font-size: var(--text-sm); }
  .fields {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 11rem), 1fr));
    align-items: start;
    gap: var(--space-4);
  }

  select, input {
    min-inline-size: 0;
    block-size: var(--control-md);
    padding: 0 var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-md);
    font: inherit;
    color: inherit;
    background: var(--surface-base);
  }

  h2 { font-size: var(--text-lg); font-weight: var(--weight-medium); }
  h3 { font-size: var(--text-md); font-weight: var(--weight-medium); }
  header { display: grid; gap: var(--space-1); }
  header p { font-size: var(--text-sm); }

  @container (max-width: 32rem) {
    .fields { grid-template-columns: minmax(0, 1fr); }
  }
</style>
