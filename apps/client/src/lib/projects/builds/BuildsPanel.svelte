<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { watchSessionReset } from '$lib/access/session';
  import { sourcePlacementError, submissionHint, targetHint } from './fit';
  import Icon from '$lib/icons/Icon.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import Section from '$lib/page/Section.svelte';
  import Notice from '$lib/states/Notice.svelte';
  import type { Project } from '../api';
  import type { SourceBuildApi } from './api';
  import BuildPlacement from './BuildPlacement.svelte';
  import { browserStorage, SourceBuilds } from './builds.svelte';
  import { DesktopBuilds } from './desktop.svelte';
  import { ProjectBuildList } from './list.svelte';
  import { BuildNodePin } from './placement.svelte';
  import ProjectBuildListView from './ProjectBuildList.svelte';
  import {
    desktopTargetWords, options, recipeWords, stateWords, strategyWords, targetWords,
  } from './records';

  interface Props {
    api: SourceBuildApi;
    project: Pick<Project, 'id' | 'repositories'>;
  }

  const { api, project }: Props = $props();
  const id = $props.id();
  const builds = untrack(() => new SourceBuilds(
    api, browserStorage(), project.id, (repo) => eligible.some((row) => row.id === repo),
  ));
  const pin = untrack(() => new BuildNodePin(api, project.id));
  let recipe = $state<keyof typeof recipeWords>('DESKTOP_RELEASE');
  const desktop = untrack(() => new DesktopBuilds(api));
  const list = untrack(() => new ProjectBuildList(api, project.id));
  const eligible = $derived(project.repositories.filter((repo) => !repo.archived && !repo.leftOut && !repo.gone));
  const pinned = $derived(pin.placement?.pinned);
  const selectedRepository = $derived(eligible.find((repo) => repo.id === repository));
  const placementError = $derived(recipe === 'DESKTOP_RELEASE'
    ? selectedRepository?.private ? 'A desktop build needs a public repository.' : undefined
    : sourcePlacementError(pin, selectedRepository?.private === true));
  const offPage = $derived(builds.recovered && !list.builds.some((row) => row.id === builds.recovered));
  const shown = $derived(builds.requests.filter((entry) => eligible.some((row) => row.id === entry.input.repository)
    && (entry.job === null || list.available === false || (offPage && builds.recovered === entry.job))));
  const stalePin = $derived(pin.placement !== null && pin.error !== '');
  const placementPending = $derived(pin.reading || pin.saving || pin.hasChanges || stalePin);
  const pending = $derived(shown.some((entry) => entry.job === null) || desktop.pending !== null);
  const sending = $derived(builds.sending || desktop.sending);
  let creating = $state(false);
  let desktopTarget = $state<keyof typeof desktopTargetWords>('LINUX_X86_64');
  let version = $state<string | number | null>('');
  let repository = $state('');
  let desktopCommit = $state<string | number | null>('');
  let draft = $state<{ source: string; value: string | number | null }>();
  const source = $derived(JSON.stringify([project.id, selectedRepository?.id, selectedRepository?.fullName, selectedRepository?.private]));
  const commit = $derived(recipe === 'DESKTOP_RELEASE' ? desktopCommit : draft?.source === source ? draft.value : '');
  $effect(() => {
    if (draft && draft.source !== source) draft = undefined;
  });
  function editCommit(value: string | number | null): void {
    if (recipe === 'DESKTOP_RELEASE') desktopCommit = value;
    else draft = { source, value };
  }
  let strategy = $state<keyof typeof strategyWords>('AUTO');
  let automaticTarget = $state<keyof typeof targetWords>('LINUX_X86_64');
  let memoryMib = $state<string | number | null>(2048);
  const selection = $derived(options({
    repository, commit: typeof commit === 'string' ? commit.trim() : '', strategy,
    target: pinned?.target ?? automaticTarget, memoryMib,
  }));
  const desktopSelection = $derived(selectedRepository && desktop.selection(repository, desktopCommit, desktopTarget, version));
  const ready = $derived(recipe === 'DESKTOP_RELEASE' ? desktopSelection !== null : selection !== null);

  function openForm(): void {
    if (!eligible.some((repo) => repo.id === repository)) repository = eligible[0]?.id ?? '';
    creating = !creating;
  }

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!selectedRepository || placementError || sending || pending) return;
    const requested = selection;
    const placement = pin.placement;
    const current = () => recipe === 'SOURCE_IMAGE' && selection === requested && !placementPending
      && !placementError && pin.placement === placement;
    const desktopRequest = recipe === 'DESKTOP_RELEASE';
    if (desktopRequest) {
      if (!desktopSelection || !await desktop.start(desktopSelection)) return;
      desktopCommit = '';
    } else if (!requested || !current() || !await builds.start(requested, current)) return;
    void list.refresh();
    if (!desktopRequest && !current()) return;
    if (!desktopRequest) draft = undefined;
    creating = false;
  }

  async function refresh(): Promise<void> {
    await list.refresh();
    if (list.available === false) await builds.refresh();
    else if (offPage) await builds.refresh(builds.recovered);
  }

  async function recover(): Promise<void> {
    if (await desktop.retry()) void list.refresh();
  }

  onMount(() => {
    void pin.load();
    const unsubscribe = watchSessionReset(() => {
      draft = undefined;
      builds.clear();
    });
    void refresh();
    void builds.restore().then((ready) => {
      if (ready && list.available === false) void builds.refresh();
    });
    const timer = setInterval(() => {
      if (document.visibilityState === 'visible') void refresh();
    }, 5000);
    return () => {
      clearInterval(timer);
      unsubscribe();
      builds.clear();
    };
  });
</script>

{#snippet actions()}
  {#if list.available || builds.requests.some((entry) => entry.job !== null)}
    <FormButton size="sm" tone="ghost" icon="carbon:renew" label="Refresh builds" onclick={() => void refresh()} />
  {/if}
  {#if eligible.length > 0}
    <FormButton size="sm" icon={creating ? 'carbon:close' : 'carbon:add'} tone={creating ? 'ghost' : 'primary'} aria-expanded={creating} aria-controls={creating ? id : undefined}
      disabled={pending || sending} onclick={openForm}>{creating ? 'Close build form' : 'New build'}</FormButton>
  {/if}
{/snippet}

<Section title="Builds" icon="carbon:code" action={actions}>
  <div class="content">
    {#if !creating && (eligible.length > 0 || pinned)}
      <BuildPlacement {pin} />
    {/if}
    {#if eligible.length === 0}
      <p>Connect a repository to build an image.</p>
    {/if}
    {#if creating}
      <form class="project-build-composer" {id} onsubmit={(event) => void submit(event)}>
        <div class="plan">
          <div class="endpoint">
            <Icon name="carbon:branch" size="lg" />
            <div><span>Build from</span><strong>{selectedRepository?.fullName ?? 'Choose a repository'}</strong></div>
          </div>
          <div class="direction"><Icon name="carbon:arrow-right" /></div>
          <div class="endpoint">
            <Icon name={recipe === 'SOURCE_IMAGE' ? 'carbon:bare-metal-server' : 'carbon:screen'} size="lg" />
            <div><span>{recipeWords[recipe]}</span>
              <strong>{recipe === 'DESKTOP_RELEASE' ? desktopTargetWords[desktopTarget]
                : pinned && (!pinned.target || pin.conflictingPin) ? 'Target unavailable' : targetWords[pinned?.target ?? automaticTarget]}</strong>
            </div>
          </div>
        </div>
        <div class="options">
          <div class="inputs">
            <Field label="Recipe">
              {#snippet children(link)}
                <Select {...link} bind:value={recipe}>
                  {#each Object.entries(recipeWords) as [value, label] (value)}<option {value}>{label}</option>{/each}
                </Select>
              {/snippet}
            </Field>
            <Field label="Repository" error={placementError}>
              {#snippet children(link)}
                <Select {...link} bind:value={() => repository, (value) => { repository = value; draft = undefined; }}>
                  {#each eligible as repo (repo.id)}<option value={repo.id}>{repo.fullName}</option>{/each}
                </Select>
              {/snippet}
            </Field>
            <Field label="Git commit" constraint="Use the full 40-character SHA.">
              {#snippet children(link)}<Input {...link} bind:value={() => commit, editCommit} placeholder="Paste a commit SHA" spellcheck={false} autocomplete="off" required mono />{/snippet}
            </Field>
          </div>
          <div class="inputs">
            {#if recipe === 'DESKTOP_RELEASE'}
              <Field label="Target">
                {#snippet children(link)}
                  <Select {...link} bind:value={desktopTarget}>
                    {#each Object.entries(desktopTargetWords) as [value, label] (value)}<option {value}>{label}</option>{/each}
                  </Select>
                {/snippet}
              </Field>
              <Field label="Version" constraint="Use three numbers, such as 1.4.0.">
                {#snippet children(link)}<Input {...link} bind:value={version} spellcheck={false} autocomplete="off" required mono />{/snippet}
              </Field>
            {:else}
              <Field label="Build method" constraint={strategy === 'AUTO'
                ? 'Uses a Dockerfile at the build root if present. Otherwise tries Railpack.'
                : undefined}>
                {#snippet children(link)}
                  <Select {...link} bind:value={strategy}>
                    {#each Object.entries(strategyWords) as [value, label] (value)}<option {value}>{label}</option>{/each}
                  </Select>
                {/snippet}
              </Field>
              <Field label="Target" constraint={targetHint(pin, automaticTarget, selectedRepository?.private === true)}>
                {#snippet children(link)}
                  {#if pinned?.target}
                    <Select {...link} value={pinned.target} disabled>
                      <option value={pinned.target}>{targetWords[pinned.target]}</option>
                    </Select>
                  {:else}
                    <Select {...link} bind:value={automaticTarget}>
                      {#each Object.entries(targetWords) as [value, label] (value)}<option {value}>{label}</option>{/each}
                    </Select>
                  {/if}
                {/snippet}
              </Field>
              <Field label="Build memory (MiB)">
                {#snippet children(link)}<Input {...link} type="number" min={512} max={2048} bind:value={memoryMib} required />{/snippet}
              </Field>
            {/if}
          </div>
        </div>
        {#if recipe === 'SOURCE_IMAGE'}<BuildPlacement {pin} />{/if}
        <div class="submit">
          <span>{submissionHint(pin, recipe === 'SOURCE_IMAGE', String(commit ?? '').trim(), String(version ?? '').trim())}</span>
          <FormButton tone="primary" icon="carbon:play" type="submit"
            disabled={!ready || pending || Boolean(placementError) || (recipe === 'SOURCE_IMAGE' && placementPending)}
            busy={sending}>Queue build</FormButton>
        </div>
      </form>
    {/if}
    {#if (builds.error && !builds.unresolved) || desktop.error}
      <Notice tone="warning" title={desktop.error || builds.error} />
    {/if}
    {#if desktop.pending}
      <div class="recover" role="status">
        <span>Desktop build of <code title={desktop.pending.commit}>{desktop.pending.commit.slice(0, 12)}</code>, not confirmed</span>
        <FormButton size="sm" busy={desktop.sending} onclick={() => void recover()}>Recover build request</FormButton>
        <FormButton size="sm" tone="ghost" disabled={desktop.sending} onclick={() => desktop.discard()}>Discard request</FormButton>
      </div>
    {/if}
    {#if list.available}
      <ProjectBuildListView {list} />
    {/if}
    {#if shown.length > 0}
      <strong>Saved requests on this device</strong>
      {#if builds.unresolved && builds.error}<Notice tone="warning" title={builds.error} />{/if}
      <ul aria-label="Saved requests on this device">
        {#each shown as entry (entry.input.request)}
          {@const repo = project.repositories.find((row) => row.id === entry.input.repository)}
          {@const build = entry.job === null ? undefined : builds.receipts[entry.job]}
          <li>
            <div class="facts">
              <strong>{repo?.fullName ?? 'Repository'}</strong>
              <span><code title={entry.input.commit}>{entry.input.commit.slice(0, 12)}</code> · {targetWords[entry.input.target]}</span>
              {#if entry.job !== null}<code class="id" aria-label="Build ID">{entry.job}</code>{/if}
            </div>
            {#if entry.job === null}
              <div class="recover">
                <FormButton size="sm" busy={builds.sending} onclick={async () => {
                  if (await builds.recover(entry)) void list.refresh();
                }}>Recover build request</FormButton>
                {#if builds.unresolved === entry.input.request}
                  <FormButton size="sm" tone="ghost" disabled={builds.sending}
                    onclick={() => builds.forget(entry)}>Forget local request</FormButton>
                {/if}
              </div>
            {:else}
              <div class="facts status" role="status">
                <span>{builds.unavailable[entry.job] ? 'Status unavailable' : stateWords(build)}</span>
                {#if build !== undefined && build.attempt > 0}<span>Attempt {build.attempt}</span>{/if}
                {#if build?.reason}
                  <span>{build.reason === 'limit_memory'
                    ? 'The build ran out of memory. Review the memory limit before retrying.'
                    : build.reason.replaceAll('_', ' ')}</span>
                {/if}
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    {/if}
  </div>
</Section>

<style>
  @import './composer.css';
  .content, .facts { display: grid; gap: var(--space-1); min-inline-size: 0; }
  .content { gap: var(--space-3); }
  p { margin: 0; font-size: var(--text-sm); color: var(--text-tertiary); }
  .recover { display: flex; flex-wrap: wrap; align-items: center; gap: var(--space-2); font-size: var(--text-sm); }
  ul { margin: 0; padding: 0; list-style: none; border-block-end: var(--border-thin) solid var(--border-subtle); }
  li {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    padding-block: var(--space-3);
    border-block-start: var(--border-thin) solid var(--border-subtle);
    font-size: var(--text-sm);
  }
  span, .id { color: var(--text-secondary); }
  code { font-family: var(--font-mono); overflow-wrap: anywhere; }
  .status { max-inline-size: var(--content-form); overflow-wrap: anywhere; }
</style>
