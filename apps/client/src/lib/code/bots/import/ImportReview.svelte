<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import { modalFooter } from '$lib/forms/modal/footer';
  import type { BotImportSource } from '$lib/hub/generated/graphql';
  import { programName } from '$lib/agent-threads/thread';
  import CodeIcon from '../../icons/CodeIcon.svelte';
  import PlacePicker from '../../pickers/PlacePicker.svelte';
  import ProgramPicker from '../../pickers/ProgramPicker.svelte';
  import RepositoryPicker from '../../pickers/RepositoryPicker.svelte';
  import { THE_HUB } from '../../pickers/places';
  import type { BotImportPreview } from '../api';
  import type { BotsState } from '../bots.svelte';
  import type { BotChoicesRead } from '../form/choices.svelte';
  import { formPlaces } from '../form/form';
  import { comesAcross, importInputs, nameClash, type ImportPlace, type ReviewRow } from './review';
  import { NAMES_PROGRAM } from './sources';

  interface Props {
    bots: BotsState;
    read: BotChoicesRead;
    rows: ReviewRow[];
    /** The app that wrote the drafts: a source with no program of Anima lets the person choose it. */
    source: BotImportSource;
    skipped: BotImportPreview['skipped'];
    onBack: () => void;
    onDone: () => void;
  }

  let { bots, read, rows = $bindable(), source, skipped, onBack, onDone }: Props = $props();
  const footer = modalFooter();
  $effect.pre(() => footer?.show(actions));
  let where = $state<ImportPlace>({ projectId: '', repositoryId: '', place: THE_HUB, folder: '' });
  let problems = $state.raw<ReadonlyMap<string, string>>(new Map());
  let made = $state(0);
  let busy = $state(false);
  const existing = $derived(new Set(bots.list.map((bot) => bot.name)));
  const count = $derived(rows.filter((row) => row.chosen).length);
  const fullName = $derived(read.fullName(where.projectId, where.repositoryId));
  /** The places of the program of the first chosen bot: a node offers a folder for one program. */
  const places = $derived(formPlaces(read.choices, read.hubReady, rows.find((row) => row.chosen)?.program ?? 'claude_code', fullName));

  /** Makes each chosen bot in turn with `makeBot`; each waits for the confirmation of its terms (THR-273). */
  async function makeAll(): Promise<void> {
    const checked = importInputs(rows, where, existing, bots.zone);
    if (!checked.ok) {
      problems = checked.problems;
      return;
    }
    busy = true;
    // eslint-disable-next-line svelte/prefer-svelte-reactivity -- filled in this call, then shown as a new raw value
    const failed = new Map<string, string>();
    let first: string | null = null;
    for (const { origin, input } of checked.inputs) {
      const result = await bots.api.make(input);
      const refusal = bots.settle(result);
      if (refusal !== null) failed.set(origin, refusal);
      else if (result.ok) {
        made += 1;
        first ??= result.value.id;
        rows = rows.map((row) => (row.origin === origin ? { ...row, chosen: false } : row));
      }
    }
    busy = false;
    problems = failed;
    if (failed.size > 0) return;
    if (first !== null) bots.open(first);
    onDone();
  }
</script>

{#snippet actions()}
  <div class="foot">
    <FormButton tone="secondary" onclick={onBack}>Back</FormButton>
    <FormButton tone="primary" disabled={count === 0 || busy} {busy} onclick={() => void makeAll()}>Make {count} {count === 1 ? 'bot' : 'bots'}</FormButton>
  </div>
{/snippet}

<!-- The review of an import (THR-292): which bots, their names, where they go, and what comes across and what stays behind. -->
<div class="where" role="group" aria-label="Where the bots go">
  <span class="quiet">Each bot goes to</span>
  <RepositoryPicker projects={read.projects} projectId={where.projectId} repositoryId={where.repositoryId} onChoose={(choice) => (where = { ...where, projectId: choice.projectId, repositoryId: choice.repositoryId, folder: '' })} />
  <PlacePicker entries={places.entries} value={where.place} folder={where.folder} folders={places.folders} onChoose={(place, folder) => (where = { ...where, place, folder })} />
</div>
<ul class="drafts" aria-label="Bots found">
  {#each rows as row (row.origin)}
    {@const clash = row.chosen ? nameClash(row, rows, existing) : null}
    {@const problem = problems.get(row.origin) ?? null}
    <li class="draft" class:off={!row.chosen}>
      <div class="head">
        <input type="checkbox" aria-label="Make {row.name}" bind:checked={row.chosen} />
        <span class="mark" aria-hidden="true">{row.name.slice(0, 1).toUpperCase()}</span>
        <input class="name" aria-label="Name of the bot from {row.origin}" bind:value={row.name} aria-invalid={clash !== null || undefined} spellcheck="false" autocomplete="off" />
        {#if NAMES_PROGRAM.has(source)}<span class="quiet">{programName(row.program)}</span>
        {:else}<ProgramPicker value={row.program} onChoose={(program) => (row.program = program)} />{/if}
      </div>
      <p class="origin">{row.origin}</p>
      {#if clash !== null || problem !== null}<p class="problem" role="alert">{clash ?? problem}</p>{/if}
      <div class="lists">
        <div><p class="list-head"><CodeIcon name="check" />Comes across</p><p class="list">{comesAcross(row).join(' · ')}</p></div>
        <div><p class="list-head"><CodeIcon name="minus" />Stays behind</p><p class="list">{row.draft.leftOut.length === 0 ? 'Nothing' : row.draft.leftOut.join(' · ')}</p></div>
      </div>
    </li>
  {/each}
</ul>
{#if skipped.length > 0}
  <details class="skipped"><summary>{skipped.length} {skipped.length === 1 ? 'file gave' : 'files gave'} no bot</summary>
    <ul>{#each skipped as skip (skip.origin)}<li><span class="origin">{skip.origin}</span>: {skip.reason}</li>{/each}</ul>
  </details>
{/if}
<p class="note"><CodeIcon name="shield-check" />Each bot waits until you confirm its terms. No trigger runs before that.</p>
{#if made > 0 && problems.size > 0}<p class="quiet" role="status">{made} made. The others need a change.</p>{/if}
{#if footer === undefined}{@render actions()}{/if}

<style>
  .where {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: center;
  }

  .quiet,
  .origin,
  .problem,
  .note,
  .list,
  .list-head {
    margin: 0;
    font-size: var(--code-text-meta);
    line-height: var(--leading-normal);
  }

  .quiet,
  .origin,
  .list-head {
    color: var(--code-quiet-text);
  }

  .origin,
  .list {
    overflow-wrap: anywhere;
  }

  .origin {
    font-family: var(--font-mono);
  }

  .problem {
    color: var(--status-down-text);
  }

  .drafts {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .draft {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    padding: var(--space-3);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    background: var(--surface-base);
  }

  .draft.off {
    opacity: var(--opacity-disabled);
  }

  .head {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }

  .head input[type='checkbox'] {
    accent-color: var(--accent);
  }

  .mark {
    display: grid;
    flex: none;
    place-items: center;
    inline-size: var(--space-6);
    block-size: var(--space-6);
    border-radius: var(--radius-sm);
    background: linear-gradient(135deg, var(--accent-pressed), var(--accent));
    color: var(--surface-base);
    font-size: var(--code-text-meta);
    font-weight: var(--weight-medium);
  }

  /* No width of its own: the field takes what the row leaves, so it never widens the sheet on a phone. */
  .name {
    flex: 1;
    inline-size: 0;
    min-inline-size: 0;
    min-block-size: var(--code-control-dense);
    padding: 0 var(--space-2);
    border: var(--border-thin) solid transparent;
    border-radius: var(--radius-sm);
    background: none;
    color: var(--text);
    font: inherit;
    font-weight: var(--weight-medium);
  }

  .name:hover,
  .name:focus-visible {
    border-color: var(--border-strong);
  }

  .name:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  .name[aria-invalid='true'] {
    border-color: var(--status-down);
  }

  /* Two columns where they fit; one under the other on a phone. A long name of a field never widens the sheet. */
  .lists {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, calc(var(--space-16) * 3)), 1fr));
    gap: var(--space-3);
    margin-block-start: var(--space-1);
  }

  .list-head {
    display: flex;
    gap: var(--space-1);
    align-items: center;
    font-weight: var(--weight-medium);
  }

  .list-head :global(.code-icon) {
    inline-size: var(--code-icon-small);
    block-size: var(--code-icon-small);
  }

  .skipped {
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .skipped ul {
    margin: var(--space-1) 0 0;
    padding-inline-start: var(--space-4);
  }

  .note {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    color: var(--text-secondary);
  }

  .foot {
    display: flex;
    gap: var(--space-2);
    justify-content: flex-end;
    padding-block-start: var(--space-2);
  }
</style>
