<script lang="ts">
  import { tick } from 'svelte';
  import Versions from '$lib/updates/compatibility/Versions.svelte';
  import { resolve } from '$app/paths';
  import BrandMark from '$lib/brands/BrandMark.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import SetupStep from '$lib/hosting/readiness/SetupStep.svelte';
  import RecipeFacts from './details/RecipeFacts.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { CatalogueCalls, CatalogueEntry } from './api';
  import RecipeOverview from './details/RecipeOverview.svelte';
  import type { RecipeReview } from './plan/review.svelte';
  import CataloguePlan from './plan/CataloguePlan.svelte';
  import CloudPlaces from './cloud/CloudPlaces.svelte';
  import { readsCloudPlaces } from '$lib/desktop/cloud/apps';
  import type { CatalogueMachine, Fit } from './runs';
  import { TIER_LABELS, UNREVIEWED_NOTE, entryMark, signInLine, unreviewed } from './entry';
  import type { Installs } from './install/installs.svelte';
  import ShownOnce from './install/ShownOnce.svelte';

  /**
   * Tasks H38, H39 and H60: the description of one entry. Install queues the entry on the machine that the picker chose,
   * else the first where it can run, and the line under the head follows the apply; with a refusal, or with no machine,
   * Install is off and the line gives the reason. The tier, the class, the streams and the optional parts say what the
   * entry needs beyond an application that Anima tested. Task H56 (HSE-023): one row for each machine says whether the
   * entry can run there and why not. Task H196 (HOST-061): in the desktop app, an entry that no machine can run shows its
   * cloud places. Task H288: the values that the hub shows one time after the install, beside the address of the application.
   * Task H324 (HOST-072): one line says how a person first signs in.
   */
  const { entry, workspace = false, full = false, review, machineFits = [], machines = [], fixedPlanTarget = null, loadPlan, loadOverrides, installOn = null, installs = null, onclose }: {
    entry: CatalogueEntry;
    workspace?: boolean;
    full?: boolean;
    review: RecipeReview;
    loadPlan: CatalogueCalls['plan'];
    loadOverrides?: (entry: string) => Promise<boolean> | undefined;
    machineFits?: readonly Fit[];
    machines?: readonly CatalogueMachine[];
    fixedPlanTarget?: { readonly id: string; readonly name: string } | null;
    installOn?: { readonly id: string; readonly name: string } | null;
    installs?: Installs | null;
    onclose: () => void;
  } = $props();
  const TONES: Readonly<Record<Fit['word'], string>> = {
    'Can run': 'up', 'Port in use': 'down', 'Too little memory': 'down', 'Too little disk': 'down', 'No GPU': 'down', 'Not read': 'down', Offline: 'quiet', Reading: 'quiet',
  };
  let configurable = $state(false);
  $effect(() => {
    const id = entry.id;
    let current = true;
    configurable = false;
    void loadOverrides?.(id)?.then((value) => { if (current) configurable = value; });
    return () => { current = false; };
  });
  const inCloud = $derived(fixedPlanTarget === null && readsCloudPlaces() && !machineFits.some((fit) => fit.word === 'Can run' || fit.word === 'Reading'));
  const installTarget = $derived(fixedPlanTarget ?? (review.choice === '' ? installOn : machines.find((machine) => machine.id === review.choice) ?? null));
  const progress = $derived(installs?.of(entry.id) ?? null);
  const signIn = $derived(signInLine(entry));
  const shown = $derived(installs?.shownOf(entry.id) ?? null);
  const off = $derived(entry.install.refusal !== null || installTarget === null || installs === null
    || progress?.running === true || progress?.canRetryRead === true);
  const line = $derived(
    progress?.line ?? entry.install.reason ?? (installTarget === null
      ? 'Choose the machine with Install from the catalogue in Hosting.'
      : fixedPlanTarget === null && review.choice === ''
        ? `Default target: ${installTarget.name}. Choose another machine above to change it.`
        : 'The recipe allows an install request. The machine still needs to accept it.'),
  );

  let status: HTMLParagraphElement;

  async function hideValues(): Promise<void> {
    const id = entry.id;
    installs?.hide(id);
    await tick();
    if (entry.id === id && status?.isConnected) status.focus();
  }

  function install(): void {
    if (!off && installTarget !== null) void installs?.start(entry, installTarget.id);
  }
</script>

<section class="pane" class:workspace aria-label="About {entry.name}">
  <header class="bar">
    <div class="identity">
      <BrandMark mark={entryMark(entry)} />
      {#if !workspace}<h3>{entry.name}</h3>{/if}
      <span class="version">{entry.version}</span>
      <span class="mark">{TIER_LABELS[entry.tier]}</span>
      {#if entry.class === 'SHELL'}<span class="mark">Shell</span>{/if}
      {#if unreviewed(entry)}<span class="mark">Not reviewed</span>{/if}
    </div>
    {#if !workspace}<FormButton size="sm" tone="ghost" icon="carbon:close" label="Close the description" onclick={onclose} />{/if}
  </header>
  <p class="description">{entry.description}</p>
  {#if signIn !== null}<p class="reason"><Icon name="carbon:password" size="sm" />{signIn}</p>{/if}
  {#if unreviewed(entry)}
    <p class="reason" role="note"><Icon name="carbon:warning-alt" size="sm" />{UNREVIEWED_NOTE}</p>
  {/if}
  {#if entry.install.needsOpenToNetwork}
    <p class="reason">It needs the setting Open to the network at the machine.</p>
  {/if}
  <div class="review" class:full>
    <div class="request">
      {#if workspace}<RecipeOverview {entry} />{/if}
      {#if machines.length > 0}
        {#key entry.id + (fixedPlanTarget?.id ?? '')}
          <CataloguePlan {review} {machines} fixed={fixedPlanTarget} load={loadPlan} />
        {/key}
      {/if}
      <div class="decision">
        <p class="reason" id="install-reason" role="status" tabindex="-1" bind:this={status}><Icon name="carbon:information" size="sm" />{line}</p>
        {#if progress?.incompatible}<Versions />{/if}
        {#if progress?.apply !== undefined}
          <dl class="facts" aria-label="Install operation">
            <dt>Operation ID</dt><dd class="mono">{progress.apply.id}</dd>
            <dt>{progress.canRetryRead ? 'Last observed apply state' : 'Apply state'}</dt><dd>{progress.apply.state}</dd>
            <dt>{progress.canRetryRead ? 'Last observed health' : 'Observed health'}</dt><dd>{progress.apply.health?.replaceAll('_', ' ') ?? 'Unavailable'}</dd>
          </dl>
          {#if progress.canRetryRead}
            <div><FormButton reflow size="sm" tone="secondary" busy={progress.running} onclick={() => void installs?.retryRead(entry.id)}>Retry status read</FormButton></div>
          {/if}
        {/if}
        {#if shown !== null}<ShownOnce {shown} onhide={hideValues} />{/if}
        <div class="actions">
          {#if configurable}
            <a href={resolve(`/hosting/catalogue/settings/${encodeURIComponent(entry.id)}?machine=${encodeURIComponent(installTarget?.id ?? '')}`)}>Configure</a>
          {/if}
          <FormButton reflow size="sm" tone="primary" aria-disabled={off} aria-describedby="install-reason" onclick={install}>{installTarget === null ? 'Install' : `Install on ${installTarget.name}`}</FormButton>
        </div>
      </div>
    </div>
    {#if machineFits.length > 0 || inCloud}
      <div class="fit">
        {#if machineFits.length > 0}
          <h4>Fit on your machines</h4>
          <ul class="fits">
            {#each machineFits as fit (fit.id)}
              <li><b class="mono">{fit.machine}</b><span class="why">{fit.reason}{#if fit.step !== null}<span class="next"><SetupStep step={fit.step} /></span>{/if}</span><span class="word {TONES[fit.word]}">{fit.word}</span></li>
            {/each}
          </ul>
        {/if}
        {#if inCloud}
          {#key entry.id}<CloudPlaces {entry} />{/key}
        {/if}
      </div>
    {/if}
  </div>
  <RecipeFacts {entry} />
</section>

<style>
  .pane {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    container-type: inline-size;
    min-block-size: 0;
    min-inline-size: 0;
    padding: var(--space-4);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }

  .bar,
  .identity {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  .pane.workspace { padding: 0; border: 0; background: none; }
  .review, .request, .fit { display: grid; gap: var(--space-3); min-inline-size: 0; align-content: start; }
  @container (min-width: 44rem) {
    .full .fit { border-block-start: var(--border-thin) solid var(--border-subtle); padding-block-start: var(--space-3); }
    .full .request { gap: var(--space-5); }
    .full:has(.fit) { grid-template-columns: minmax(0, 3fr) minmax(0, 2fr); gap: var(--space-6); }
  }

  .identity {
    flex: 1;
    max-inline-size: 100%;
    min-inline-size: 0;
  }

  .version {
    overflow-wrap: anywhere;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .decision,
  .actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  .decision {
    padding-block: var(--space-3);
    border-block-end: var(--border-thin) solid var(--border-subtle);
  }

  .decision .reason {
    flex: 1 1 13rem;
  }

  .decision .reason:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
    outline-offset: var(--space-1);
  }

  .actions {
    min-inline-size: 0;
    margin-inline-start: auto;
  }

  .actions :global(button.primary) {
    block-size: auto;
    min-block-size: var(--control-sm);
    white-space: normal;
    overflow-wrap: anywhere;
  }

  h3 {
    overflow-wrap: anywhere;
    margin: 0;
    color: var(--text);
    font-size: var(--text-lg);
    font-weight: var(--weight-medium);
  }

  h4 {
    margin: 0;
    color: var(--text);
    font-size: var(--text-md);
    font-weight: var(--weight-medium);
  }

  p {
    margin: 0;
    font-size: var(--text-sm);
  }

  .reason {
    display: flex;
    overflow-wrap: anywhere;
    align-items: start;
    gap: var(--space-2);
    color: var(--text-secondary);
  }

  .description {
    color: var(--text);
  }

  /* The fit rows of the Library of the models (Frame 9 of the Hosting mockup). */
  .fits {
    display: grid;
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: var(--text-sm);
  }

  .fits li {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 2fr) auto;
    overflow-wrap: anywhere;
    gap: var(--space-3);
    align-items: center;
    padding-block: var(--space-2);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .word.quiet,
  dt,
  .why {
    color: var(--text-secondary);
  }

  .next {
    display: block;
    margin-block-start: var(--space-1);
  }

  .word.up {
    color: var(--status-up);
  }

  .word.down {
    color: var(--status-down);
  }

  .facts {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: var(--space-1) var(--space-4);
    inline-size: 100%;
    margin: 0;
    font-size: var(--text-sm);
  }

  dd {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    overflow-wrap: anywhere;
    color: var(--text);
  }

  .mono {
    font-family: var(--font-mono);
    font-weight: var(--weight-regular);
  }

  .mark {
    flex: none;
    padding: 0 var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-pill);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    white-space: nowrap;
  }

  @container (max-width: 28rem) {
    .fits li {
      grid-template-columns: minmax(0, 1fr) auto;
      gap: var(--space-1) var(--space-2);
    }

    .why {
      grid-column: 1 / -1;
      grid-row: 2;
    }

    .facts {
      grid-template-columns: minmax(0, 1fr);
    }
  }

  @container (width < 19rem) {
    .identity > :global(:first-child) { display: none; }
    .identity { flex-basis: 100%; gap: var(--space-1); }
    .mark { max-inline-size: 100%; white-space: normal; overflow-wrap: anywhere; }
    .fits li { grid-template-columns: minmax(0, 1fr); }
    .review, .request, .fit { grid-template-columns: minmax(0, 1fr); overflow-wrap: anywhere; }
  }
</style>
