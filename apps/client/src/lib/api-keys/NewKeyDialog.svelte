<script lang="ts">
  import { flushSync, untrack } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { ApiKey, ApiKeysApi } from './api';
  import KeySecret from './KeySecret.svelte';
  import HistoryGrantFields from './history/HistoryGrantFields.svelte';
  import { emptyHistoryGrant } from './history/grants';
  import { shownDate } from './listing';
  import { checkNewKey, createFailure, dayText, emptyForm, EXPIRY_CHOICES, expiryOf, grantFailure, latestExpiry, MADE_FOR, SCOPES, type NewKeyProblem } from './new-key';

  interface Props {
    api: Pick<ApiKeysApi, 'create'>;
    now: () => Date;
    /** The key without its secret. */
    onCreated: (key: ApiKey) => void;
    onClose: () => void;
  }

  const { api, now, onCreated, onClose }: Props = $props();
  const ids = $props.id();
  const form = $state(emptyForm());
  let problems = $state<readonly NewKeyProblem[]>([]);
  let failure = $state<string | null>(null);
  let busy = $state(false);
  let created = $state<ApiKey | null>(null);
  /** The whole key, from the hub's answer until the dialog closes; held nowhere else (INT-003, LOG-007). */
  let secret = $state<string | null>(null);
  let views: HTMLElement | undefined = $state();
  /** The form's height in px, kept for the secret view that replaces it, so the surface never changes height in one frame (MOT-007). */
  let reserved = $state<number | null>(null);

  /** When the dialog opened: the presets' preview and the date field's bounds count from here; the sent date counts from Create. */
  const opened = untrack(() => now());
  const preview = $derived(expiryOf(form, opened));
  const nameProblem = $derived(problems.find((problem) => problem.field === 'name')?.message ?? '');
  const madeForProblem = $derived(problems.find((problem) => problem.field === 'madeFor')?.message ?? '');
  const expiryProblem = $derived(problems.find((problem) => problem.field === 'expiry')?.message ?? '');
  const configurationProblem = $derived(problems.find((problem) => problem.field === 'configuration')?.message ?? '');
  const historyProblem = $derived(problems.find((problem) => problem.field === 'history')?.message ?? '');

  function toggleHistory(enabled: boolean): void {
    form.applicationHistory = enabled;
    form.grants = enabled ? [emptyHistoryGrant(1)] : [];
    problems = problems.filter((problem) => problem.field !== 'history');
  }

  function toggleConfiguration(enabled: boolean): void {
    form.applicationConfiguration = enabled;
    form.configurationGrants = enabled ? [emptyHistoryGrant(1)] : [];
    problems = problems.filter((problem) => problem.field !== 'configuration');
  }

  async function submit(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (busy || created !== null) return;
    const checked = checkNewKey(form, now());
    failure = null;
    if (!checked.ok) {
      problems = checked.problems;
      document.getElementById(`${ids}-${checked.problems[0]?.field ?? 'name'}`)?.focus();
      return;
    }
    problems = [];
    busy = true;
    const result = await api.create(checked.input);
    busy = false;
    if (!result.ok) {
      failure = grantFailure(checked.input, result.error) ?? createFailure(result.error);
      return;
    }
    onCreated(result.value.key);
    // No late-answer guard: a gone or fading dialog renders nothing new, and one whose page returns is still the operator's.
    reserved = views?.getBoundingClientRect().height ?? null;
    created = result.value.key;
    secret = result.value.secret;
  }

  /** Drops the secret from state and DOM before the fade; refused while the hub makes the key, so no secret is lost unseen. */
  function close(): void {
    if (busy) return;
    secret = null;
    flushSync();
    onClose();
  }
</script>

<Modal open title={created === null ? 'Create API key' : `Copy key ${created.name}`} describedBy="{ids}-about" closeOnScrim={created === null} width={7} onClose={close}>
  <div class="views" bind:this={views} style:min-block-size={reserved === null ? null : `${String(reserved)}px`}>
  {#if created === null}
    <p id="{ids}-about">For programs that call the hub's GraphQL API. A key cannot make or revoke keys.</p>
    <form onsubmit={submit} novalidate>
      <fieldset class="fields" disabled={busy}>
        <div class="field">
          <label for="{ids}-name">Name</label>
          <input id="{ids}-name" type="text" autocomplete="off" spellcheck="false" bind:value={form.name} aria-invalid={nameProblem !== ''} aria-describedby="{ids}-name-problem" />
          <small id="{ids}-name-problem" class="problem">{nameProblem}</small>
        </div>
        <fieldset class="choice">
          <legend>Scope</legend>
          {#each SCOPES as scope (scope.id)}
            <label><input type="radio" name="{ids}-scope" value={scope.id} bind:group={form.scope}
              onchange={() => { if (scope.id === 'READ') { form.deviceLease = false; form.hostingRequest = false; form.hostingRouteRequest = false; form.hostingRouteRemovalRequest = false; form.catalogueOverrideRequest = false; toggleHistory(false); toggleConfiguration(false); } }} /> {scope.label} <small>{scope.hint}</small></label>
          {/each}
        </fieldset>
        {#if form.scope === 'WRITE'}
          <fieldset class="choice">
            <legend>Permissions</legend>
            <label><input type="checkbox" bind:checked={form.deviceLease} /> Lease test devices</label>
            <label><input type="checkbox" bind:checked={form.hostingRequest} /> Prepare and follow Hosting requests</label>
            <label><input type="checkbox" bind:checked={form.hostingRouteRequest} /> Prepare and follow private route requests</label>
            <label><input type="checkbox" bind:checked={form.hostingRouteRemovalRequest} /> Prepare and follow route removal requests</label>
            <label><input type="checkbox" bind:checked={form.catalogueOverrideRequest} /> Prepare and follow Catalogue override requests</label>
          </fieldset>
        {/if}
        <!-- Nothing is chosen at first: the operator must say who uses the key (LOG-015). -->
        <fieldset
          class="choice"
          role="radiogroup"
          aria-labelledby="{ids}-madeFor-label"
          aria-required="true"
          aria-invalid={madeForProblem !== ''}
          aria-describedby="{ids}-madeFor-hint {ids}-madeFor-problem"
        >
          <legend id="{ids}-madeFor-label">Used by</legend>
          {#each MADE_FOR as user, index (user.id)}
            <label><input id={index === 0 ? `${ids}-madeFor` : undefined} type="radio" name="{ids}-made-for" value={user.id} required bind:group={form.madeFor} onchange={() => { if (user.id !== 'AGENT') { toggleHistory(false); toggleConfiguration(false); } }} /> {user.label}</label>
          {/each}
          <small id="{ids}-madeFor-hint">Cannot change later.</small>
          <small id="{ids}-madeFor-problem" class="problem">{madeForProblem}</small>
        </fieldset>
        {#if form.scope === 'WRITE' && form.madeFor === 'AGENT'}
          <HistoryGrantFields
            id="{ids}-history"
            enabled={form.applicationHistory ?? false}
            rows={form.grants ?? []}
            problem={historyProblem}
            onToggle={toggleHistory}
            onRows={(rows) => { form.grants = rows; }}
          />
          <HistoryGrantFields
            id="{ids}-configuration"
            title="Application configuration"
            choice="Grant scoped configuration"
            help="Read recorded restart declarations for selected installations. Configuration must be verified when you create the key. Each grant expires separately and ends if the app is reinstalled."
            enabled={form.applicationConfiguration ?? false}
            rows={form.configurationGrants ?? []}
            problem={configurationProblem}
            onToggle={toggleConfiguration}
            onRows={(rows) => { form.configurationGrants = rows; }}
          />
        {/if}
        <fieldset class="choice" aria-describedby="{ids}-expiry-problem">
          <legend>Expires</legend>
          {#each EXPIRY_CHOICES as choice (choice.id)}
            <label><input type="radio" name="{ids}-expiry" value={choice.id} bind:group={form.expiry} /> {choice.label}</label>
          {/each}
          <!-- Always laid out, so choosing "On a date" moves nothing (MOT-007). -->
          <input
            id="{ids}-expiry"
            type="date"
            aria-label="Expiry date"
            disabled={form.expiry !== 'date'}
            min={dayText(opened)}
            max={dayText(latestExpiry(opened))}
            bind:value={form.date}
            aria-invalid={expiryProblem !== ''}
          />
          <small>{preview === null ? 'At most one year away.' : `Stops working on ${shownDate(preview.toISOString())}.`}</small>
          <small id="{ids}-expiry-problem" class="problem">{expiryProblem}</small>
        </fieldset>
      </fieldset>
      <!-- Always mounted, one line high, so a refusal moves neither the form nor the buttons (MOT-007). -->
      <p class="failure" role="alert">{failure ?? ''}</p>
      <div class="actions">
        <FormButton tabindex={0} onclick={close} aria-disabled={busy}>Cancel</FormButton>
        <!-- The buttons sit outside the disabled fieldset, so focus stays on Create key while the hub works; the label stays, so neither button moves (MOT-007). -->
        <FormButton tabindex={0} type="submit" tone="primary" aria-disabled={busy} aria-busy={busy}>Create key</FormButton>
      </div>
    </form>
  {:else}
    <p id="{ids}-about">Shown once. Copy it now; the hub keeps only a hash.</p>
    {#if secret !== null}
      <KeySecret {secret} />
    {/if}
    <div class="actions done">
      <FormButton tabindex={0} tone="primary" onclick={close}>Done</FormButton>
    </div>
  {/if}
  </div>
</Modal>

<style>
  p {
    margin: 0;
    line-height: var(--leading-normal);
  }

  .views {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  /* The buttons stay where the form's buttons were, at the foot of the reserved height. */
  .done {
    margin-block-start: auto;
  }

  .fields,
  .choice {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-inline-size: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  .fields {
    gap: var(--space-3);
  }

  form {
    min-inline-size: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .field > label,
  legend {
    padding: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .choice {
    gap: var(--space-1);
  }

  /* The whole row is the target, at least the desktop target size (UI-013). */
  .choice label {
    display: flex;
    min-block-size: var(--target-min-desktop);
    align-items: center;
    gap: var(--space-2);
  }

  small {
    color: var(--text-secondary);
    font-size: var(--text-xs);
  }

  /* A problem is text with a bar, not colour alone (UI-003). */
  .problem:not(:empty) {
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid var(--status-down);
    color: var(--text);
  }

  .problem:empty {
    display: none;
  }

  input[type='text'],
  input[type='date'] {
    box-sizing: border-box;
    min-block-size: var(--target-min-desktop);
    padding: var(--space-2) var(--space-3);
    background-color: var(--surface-raised);
    border: var(--border-thin) solid var(--border-strong);
    border-radius: var(--radius-md);
    color: var(--text);
    font: inherit;
  }

  input[type='date'] {
    align-self: start;
  }

  input:disabled {
    color: var(--text-secondary);
  }

  [aria-invalid='true'] {
    border-color: var(--status-down);
  }

  input:focus-visible {
    outline: var(--border-focus) solid var(--accent);
    outline-offset: var(--border-focus);
  }

  /* It adds no width of its own (zero inline size, stretched to the form), so a long line is cut and never widens the dialog. */
  .failure {
    box-sizing: border-box;
    inline-size: 0;
    min-inline-size: 100%;
    min-block-size: 1lh;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .failure:not(:empty) {
    padding-inline-start: var(--space-2);
    border-inline-start: var(--border-focus) solid var(--status-down);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-2);
  }
</style>
