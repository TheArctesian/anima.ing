<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Field from '$lib/forms/field/Field.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { BotChoices } from '../api';
  import type { BotsState } from '../bots.svelte';
  import { TERMS_COPY, WORKER_CAUTION_COPY } from '../words';
  import { draftOf, emptyDraft, foldersFor, inputOf, nodesFor, repositoriesOf, type BotDraft, type DraftField } from './form';
  import ScheduleFields from './ScheduleFields.svelte';

  interface Props {
    bots: BotsState;
  }

  const { bots }: Props = $props();
  const editing = $derived(bots.editing === null || bots.editing === 'new' ? undefined : bots.list.find((bot) => bot.id === bots.editing));
  let draft = $state<BotDraft>(emptyDraft('UTC'));
  let choices = $state.raw<BotChoices | null>(null);
  let errors = $state<Partial<Record<DraftField, string>>>({});
  let refusal = $state<string | null>(null);
  let busy = $state(false);

  // Each opening starts from the bot that it changes, or from an empty form, and reads the choices again.
  $effect(() => {
    if (bots.editing === null) return;
    const bot = bots.list.find((each) => each.id === bots.editing);
    draft = bot === undefined ? emptyDraft(bots.zone) : draftOf(bot, bots.zone);
    errors = {};
    refusal = null;
    void bots.api.choices().then((result) => {
      if (result.ok) choices = result.value;
      else refusal = result.error.message;
    });
  });

  const projects = $derived(choices?.projects.edges.map((edge) => edge.node) ?? []);
  const repositories = $derived(repositoriesOf(projects, draft.projectId));
  const fullName = $derived(repositories.find((repository) => repository.id === draft.repositoryId)?.fullName);
  const targets = $derived(choices?.agentThreadStartTargets ?? []);
  const names = $derived(new Map(choices?.devices.edges.map(({ node }) => [node.id, node.name]) ?? []));
  const places = $derived(nodesFor(targets, draft.program, fullName));
  const folders = $derived(draft.place === 'hub' ? [] : foldersFor(targets, draft.place, draft.program, fullName));

  function close(): void {
    bots.editing = null;
  }

  async function save(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    const read = inputOf(draft);
    if (!read.ok) {
      errors = read.errors;
      return;
    }
    errors = {};
    busy = true;
    const result = editing === undefined ? await bots.api.make(read.input) : await bots.api.change(editing.id, editing.revision, read.input);
    busy = false;
    refusal = bots.settle(result);
    if (!result.ok) return;
    bots.open(result.value.id);
    close();
  }
</script>

<!-- The form of a bot (THR-261 to THR-267): a new bot, or a change, which the hub answers with "not confirmed" again (R-768). -->
<Modal open={bots.editing !== null} title={editing === undefined ? 'New bot' : `Change ${editing.name}`} onClose={close} size="form" preset="lg">
  <form id="bot-form" class="form" onsubmit={save} novalidate>
    <Field label="Name" constraint="1 to 32 lower-case letters, digits and hyphens. GitHub mentions it as @anima-name." error={errors.name}>
      {#snippet children(link)}<Input {...link} bind:value={draft.name} mono invalid={errors.name !== undefined} autocomplete="off" />{/snippet}
    </Field>
    <Field label="Program">
      {#snippet children(link)}
        <Select {...link} bind:value={draft.program}>
          <option value="claude_code">Claude Code</option>
          <option value="codex">Codex</option>
        </Select>
      {/snippet}
    </Field>
    <p class="terms">{TERMS_COPY[draft.program]}</p>
    <div class="pair">
      <Field label="Project" error={errors.project}>
        {#snippet children(link)}
          <Select {...link} bind:value={draft.projectId} onchange={() => (draft.repositoryId = '')}>
            <option value="">Choose a project</option>
            {#each projects as project (project.id)}<option value={project.id}>{project.name}</option>{/each}
          </Select>
        {/snippet}
      </Field>
      <Field label="Repository" error={errors.repository}>
        {#snippet children(link)}
          <Select {...link} bind:value={draft.repositoryId} mono>
            <option value="">Choose a repository</option>
            {#each repositories as repository (repository.id)}<option value={repository.id}>{repository.fullName}</option>{/each}
          </Select>
        {/snippet}
      </Field>
    </div>
    <div class="pair">
      <Field label="Runs on" constraint="A node shows here when it offers a folder of this repository for this program." error={errors.place}>
        {#snippet children(link)}
          <Select {...link} bind:value={draft.place} onchange={() => (draft.folder = '')}>
            <option value="hub">The hub</option>
            {#each places as place (place)}<option value={place}>{names.get(place) ?? place}</option>{/each}
          </Select>
        {/snippet}
      </Field>
      {#if draft.place !== 'hub'}
        <Field label="Folder">
          {#snippet children(link)}
            <Select {...link} bind:value={draft.folder} mono>
              <option value="">Choose a folder</option>
              {#each folders as folder (folder)}<option value={folder}>{folder}</option>{/each}
            </Select>
          {/snippet}
        </Field>
      {/if}
    </div>
    <Field label="Instructions" constraint="What the bot does at each run. It reads them with the trigger that started the run." error={errors.instructions}>
      {#snippet children(link)}<textarea {...link} class="instructions" rows="6" bind:value={draft.instructions} aria-invalid={errors.instructions !== undefined || undefined}></textarea>{/snippet}
    </Field>
    <ScheduleFields bind:draft error={errors.schedule} />
    <Field label="Workers" constraint="The most worker sessions of one run. 0 means that the run does the work alone." error={errors.workers}>
      {#snippet children(link)}<Input {...link} type="number" min="0" bind:value={draft.workers} />{/snippet}
    </Field>
    {#if draft.workers >= (editing?.workerCaution ?? 16)}<p class="caution" role="status">{WORKER_CAUTION_COPY}</p>{/if}
    {#if editing !== undefined}<p class="quiet">A change clears the confirmation: the bot starts again after you confirm it.</p>{/if}
    {#if refusal !== null}<p class="refusal" role="alert">{refusal}</p>{/if}
  </form>
  {#snippet footer()}
    <FormButton tone="secondary" onclick={close}>Cancel</FormButton>
    <FormButton tone="primary" type="submit" form="bot-form" disabled={busy}>{editing === undefined ? 'Make the bot' : 'Save the change'}</FormButton>
  {/snippet}
</Modal>

<style>
  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .pair {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-3);
  }

  .instructions {
    box-sizing: border-box;
    inline-size: 100%;
    padding: var(--space-2) var(--space-3);
    background: var(--surface-base);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    color: var(--text);
    font: inherit;
    resize: vertical;
  }

  .instructions:focus-visible {
    outline: var(--border-focus) solid var(--focus-ring);
  }

  .terms,
  .quiet {
    margin: 0;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
    line-height: var(--leading-normal);
  }

  .caution {
    margin: 0;
    color: var(--status-warning-text);
    font-size: var(--code-text-meta);
  }

  .refusal {
    margin: 0;
    color: var(--status-down-text);
    font-size: var(--text-sm);
  }
</style>
