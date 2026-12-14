<script lang="ts">
  import { resolve } from '$app/paths';
  import BrandMark from '$lib/brands/BrandMark.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Switch from '$lib/forms/switch/Switch.svelte';
  import Icon from '$lib/icons/Icon.svelte';
  import type { CatalogueCalls, CatalogueEntry } from './api';
  import CataloguePlan from './plan/CataloguePlan.svelte';
  import type { CatalogueMachine, Fit } from './runs';
  import { SHELL_REASON, TIER_LABELS, UNREVIEWED_NOTE, entryMark, enumWords, machineTest, markWords, partState, protocolWords, reviewFact, tierFact, unreviewed } from './entry';
  import type { Installs } from './install/installs.svelte';

  /**
   * Tasks H38, H39 and H60: the description of one entry. Install queues the entry on the machine that the picker chose,
   * else the first where it can run, and the line under the head follows the apply; with a refusal, or with no machine,
   * Install is off and the line gives the reason. The tier, the class, the streams and the optional parts say what the
   * entry needs beyond an application that Anima tested. Task H56 (HSE-023): one row for each machine says whether the
   * entry can run there and why not.
   */
  const { entry, machineFits = [], machines = [], fixedPlanTarget = null, loadPlan, loadOverrides, installOn = null, installs = null, onclose }: {
    entry: CatalogueEntry;
    loadPlan: CatalogueCalls['plan'];
    loadOverrides?: (entry: string) => Promise<boolean> | undefined;
    machineFits?: readonly Fit[];
    machines?: readonly CatalogueMachine[];
    fixedPlanTarget?: { readonly id: string; readonly name: string } | null;
    installOn?: { readonly id: string; readonly name: string } | null;
    installs?: Installs | null;
    onclose: () => void;
  } = $props();
  const TONES: Readonly<Record<Fit['word'], string>> = { 'Can run': 'up', 'Port in use': 'down', 'Not read': 'down', Offline: 'quiet', Reading: 'quiet' };
  let planMachine = $state('');
  let configurable = $state(false);
  $effect(() => {
    const id = entry.id;
    let current = true;
    configurable = false;
    void loadOverrides?.(id)?.then((value) => { if (current) configurable = value; });
    return () => { current = false; };
  });
  const installTarget = $derived(fixedPlanTarget ?? (planMachine === '' ? installOn : machines.find((machine) => machine.id === planMachine) ?? null));
  const progress = $derived(installs?.of(entry.id) ?? null);
  const off = $derived(entry.install.refusal !== null || installTarget === null || installs === null
    || progress?.running === true || progress?.canRetryRead === true);
  const line = $derived(
    progress?.line ?? entry.install.reason ?? (installTarget === null ? 'Choose the machine with Install from the catalogue in Hosting.' : 'The hub can install this entry.'),
  );

  function install(): void {
    if (!off && installTarget !== null) void installs?.start(entry, installTarget.id);
  }
</script>

<section class="pane" aria-label="About {entry.name}">
  <header class="bar">
    <div class="identity">
      <BrandMark mark={entryMark(entry)} />
      <h3>{entry.name}</h3>
      <span class="mark">{TIER_LABELS[entry.tier]}</span>
      {#if entry.class === 'SHELL'}<span class="mark">Shell</span>{/if}
      {#if unreviewed(entry)}<span class="mark">Not reviewed</span>{/if}
    </div>
    <div class="actions">
      {#if configurable}
        <a href={resolve(`/hosting/catalogue/settings/${encodeURIComponent(entry.id)}?machine=${encodeURIComponent(installTarget?.id ?? '')}`)}>Configure</a>
      {/if}
      <FormButton size="sm" tone="primary" aria-disabled={off} aria-describedby="install-reason" onclick={install}>{installTarget === null ? 'Install' : `Install on ${installTarget.name}`}</FormButton>
      <FormButton size="sm" tone="ghost" icon="carbon:close" label="Close the description" onclick={onclose} />
    </div>
  </header>
  <p class="reason" id="install-reason" role="status"><Icon name="carbon:information" size="sm" />{line}</p>
  {#if progress?.apply !== undefined}
    <dl class="facts" aria-label="Install operation">
      <dt>Operation ID</dt><dd class="mono">{progress.apply.id}</dd>
      <dt>{progress.canRetryRead ? 'Last observed apply state' : 'Apply state'}</dt><dd>{progress.apply.state}</dd>
      <dt>{progress.canRetryRead ? 'Last observed health' : 'Observed health'}</dt><dd>{progress.apply.health?.replaceAll('_', ' ') ?? 'Unavailable'}</dd>
    </dl>
    {#if progress.canRetryRead}
      <div><FormButton size="sm" tone="secondary" onclick={() => void installs?.retryRead(entry.id)}>Retry status read</FormButton></div>
    {/if}
  {/if}
  {#if unreviewed(entry)}
    <p class="reason" role="note"><Icon name="carbon:warning-alt" size="sm" />{UNREVIEWED_NOTE}</p>
  {/if}
  {#if entry.install.needsOpenToNetwork}
    <p class="reason">It needs the setting Open to the network at the machine.</p>
  {/if}
  {#if machines.length > 0}
    {#key entry.id + (fixedPlanTarget?.id ?? '')}
      <CataloguePlan entryId={entry.id} {machines} fixed={fixedPlanTarget} load={loadPlan} bind:choice={planMachine} />
    {/key}
  {/if}
  <p class="description">{entry.description}</p>
  <dl class="facts">
    <dt>Tier</dt><dd>{tierFact(entry)}</dd>
    {#if reviewFact(entry) !== null}<dt>Reviewed</dt><dd>{reviewFact(entry)}</dd>{/if}
    <dt>Class</dt><dd>{enumWords(entry.class)}{#if entry.class === 'SHELL'}. {SHELL_REASON}{/if}</dd>
    {#if entry.kind !== 'APPLICATION'}<dt>Kind</dt><dd>{enumWords(entry.kind)}</dd>{/if}
    <dt>Version</dt><dd class="mono">{entry.version}</dd>
    <dt>Author</dt><dd>{entry.author}</dd>
    <dt>Tags</dt><dd>{entry.tags.join(', ')}</dd>
    <dt>Streams</dt>
    <dd>
      {#each entry.streams as stream (stream.port)}
        <span class="part"><span class="mono">{stream.port}</span>{protocolWords(stream.protocols)}</span>
      {:else}<span class="none">None</span>{/each}
    </dd>
    <dt>Optional parts</dt>
    <dd>
      {#each entry.optionalParts as part (part.path)}
        <span class="part">
          <span class="mono">{part.path}</span>
          <label class="state"><Switch checked={part.on} disabled label="{part.path}: {partState(part)}" /><span aria-hidden="true">{partState(part)}</span></label>
          {#if part.needsMachineSetting}<span class="mark">Needs machine setting</span>{/if}
        </span>
      {:else}<span class="none">None</span>{/each}
    </dd>
    <dt>Machine test</dt><dd>{machineTest(entry)}</dd>
    <dt>Images pinned</dt><dd>{entry.pinned}</dd>
    <dt>Image digests</dt>
    <dd>
      {#each entry.digests as digest (digest)}
        <code class="digest">{digest}</code>
      {:else}<span class="none">None listed</span>{/each}
    </dd>
    <dt>Marks</dt><dd>{markWords(entry)}</dd>
    <dt>Variables</dt><dd class="mono">{entry.environmentVariables.join(', ')}</dd>
    <dt>Documentation</dt>
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- an https:// address of the recipe, outside the application -->
    <dd><a href={entry.documentationUrl} target="_blank" rel="noopener noreferrer">{entry.documentationUrl}</a></dd>
  </dl>
  {#if machineFits.length > 0}
    <h4>Docker and published-port fit</h4>
    <ul class="fits">
      {#each machineFits as fit (fit.id)}
        <li><b class="mono">{fit.machine}</b><span class="why">{fit.reason}</span><span class="word {TONES[fit.word]}">{fit.word}</span></li>
      {/each}
    </ul>
  {/if}
  <h4>Compose file</h4>
  <pre class="file">{entry.composeFile}</pre>
</section>

<style>
  .digest {
    display: block;
    overflow-wrap: anywhere;
  }

  /* The description is one raised card beside the list, as the log of a container is under its table (R-224). */
  .pane {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-block-size: 0;
    min-inline-size: 0;
    padding: var(--space-4);
    overflow: auto;
    border-radius: var(--radius-lg);
    background: var(--surface-raised);
  }

  .bar,
  .identity,
  .actions {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  .bar,
  .identity {
    flex-wrap: wrap;
  }

  .identity {
    flex: 1 0 max-content;
    max-inline-size: 100%;
    min-inline-size: 0;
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
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  h4 {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  p {
    margin: 0;
    font-size: var(--text-sm);
  }

  .reason {
    display: flex;
    align-items: center;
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
    grid-template-columns: 6rem minmax(0, 1fr) auto;
    gap: var(--space-3);
    align-items: center;
    padding-block: var(--space-2);
    border-block-start: var(--border-thin) solid var(--border-subtle);
  }

  .why {
    color: var(--text-secondary);
  }

  .word.up {
    color: var(--status-up);
  }

  .word.down {
    color: var(--status-down);
  }

  .word.quiet {
    color: var(--text-secondary);
  }

  .facts {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: var(--space-1) var(--space-4);
    margin: 0;
    font-size: var(--text-sm);
  }

  dt {
    color: var(--text-secondary);
  }

  dd {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    margin: 0;
    overflow-wrap: anywhere;
    color: var(--text);
  }

  .part,
  .state {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .state {
    color: var(--text-secondary);
  }

  .none {
    color: var(--text-secondary);
  }

  /* A neutral mark: the tier, the class and a needed setting are not a status (5.1.2). */
  .mark {
    flex: none;
    padding: 0 var(--space-2);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-pill);
    color: var(--text-secondary);
    font-size: var(--text-sm);
    white-space: nowrap;
  }

  .mono,
  .file {
    font-family: var(--font-mono);
  }

  .file {
    margin: 0;
    padding: var(--space-3);
    overflow: auto;
    border-radius: var(--radius-md);
    background: var(--surface-sunken);
    color: var(--text);
    font-size: var(--text-sm);
  }
</style>
