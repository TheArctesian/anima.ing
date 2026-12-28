<script lang="ts">
  import { onDestroy } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { ApplicationRow } from '../list';
  import type { HostingStore } from '../store.svelte';
  import type { RemovalStatus, RemovalSubmission, RemovalTarget } from './api';
  import type { RemovalPlan } from './plan';
  import RemovalImpact from './RemovalImpact.svelte';
  import { confirmed, ended, removalMessage, storageMessage, uncertainRemoval } from './removal';

  /** HSE-026 (task H59): Remove of an application says what goes and what stays; Anima removes only what it installed. */
  const { store, machineId, machineName, row }: { store: HostingStore; machineId: string; machineName: string; row: ApplicationRow } = $props();

  let opener = $state.raw<HTMLElement | null>(null);
  /** Focus goes back to Remove after the dialog closes. */
  let back: HTMLElement | undefined;
  let volumes = $state(false);
  let images = $state(false);
  let typed = $state('');
  let plan = $state.raw<RemovalPlan | null>(null);
  let planning = $state(false);
  let planProblem = $state('');
  let retryPlan = $state(false);
  let observed = $state<HTMLParagraphElement>();
  let outcome = $state<HTMLParagraphElement>();
  let problem = $state('');
  let reading = $state(false);
  let cycle = 0;

  const applicationId = $derived(row.managedApplicationId);
  const submissions = $derived(store.removal.submissions);
  const attempt = $derived(applicationId === null ? undefined : submissions.get(applicationId));
  const status = $derived(attempt?.kind === 'known' ? attempt.receipt : null);
  const sending = $derived(attempt?.kind === 'sending');
  const ready = $derived(confirmed(typed, row.name) && attempt === undefined);

  onDestroy(() => { cycle += 1; });

  $effect(() => {
    if (opener === null || status === null || ended(status) || problem !== '' || reading) return;
    const id = status.id;
    const timer = setTimeout(() => void read(id), 2500);
    return () => clearTimeout(timer);
  });

  async function show(target: HTMLElement): Promise<void> {
    opener = target;
    back = target;
    cycle += 1;
    volumes = false;
    images = false;
    typed = '';
    problem = '';
    reading = false;
    if (attempt === undefined) await readPlan();
  }

  async function readPlan(trigger?: HTMLButtonElement): Promise<void> {
    const id = applicationId;
    if (id === null || planning) return;
    const current = cycle;
    plan = null;
    planProblem = '';
    retryPlan = trigger !== undefined;
    planning = true;
    const result = await store.removal.review(machineId, id);
    if (current !== cycle) return;
    planning = false;
    if (result.ok) plan = result.value;
    else planProblem = 'The Hub could not read the removal impact.';
    retryPlan = !result.ok || result.value.routeRead !== 'observed';
    // Only hand off focus when the disappearing retry still owns it.
    if (!retryPlan && trigger?.matches(':focus')) observed?.focus({ preventScroll: true });
  }

  function close(): void {
    if (sending) return;
    cycle += 1;
    planning = false;
    opener = null;
    const saved = attempt;
    if (saved?.kind === 'known' && ended(saved.receipt)) {
      submissions.delete(saved.target.applicationId);
      if (saved.receipt.state === 'done') void store.refreshMachine(machineId);
    }
  }

  function exact(next: RemovalStatus, target: RemovalTarget): boolean {
    return next.id.trim() !== ''
      && next.applicationId === target.applicationId && next.deviceId === target.deviceId
      && next.volumes === target.volumes && next.images === target.images;
  }

  async function remove(): Promise<void> {
    const id = applicationId;
    if (id === null || !ready || submissions.has(id)) return;
    const input = { applicationId: id, volumes, images };
    const target = { ...input, deviceId: machineId };
    const sent: RemovalSubmission = { kind: 'sending', target };
    const current = cycle;
    problem = '';
    submissions.set(id, sent);
    const answer = await store.removal.queue(input);
    if (submissions.get(id) !== sent) return;
    if (!answer.ok) {
      if (uncertainRemoval(answer.error.code)) {
        submissions.set(id, { kind: 'unverified', target, notice: 'The Hub did not confirm the request. Check application History before submitting another removal.' });
      } else {
        submissions.delete(id);
        if (current === cycle) problem = answer.error.message;
      }
    } else if (exact(answer.value, target)) {
      submissions.set(id, { kind: 'known', target, receipt: answer.value });
    } else {
      submissions.set(id, { kind: 'unverified', target, notice: 'The returned receipt did not match this removal request. Check application History.' });
    }
  }

  async function read(id: string, trigger?: HTMLButtonElement): Promise<void> {
    const current = cycle;
    const saved = attempt;
    if (reading || saved?.kind !== 'known' || saved.receipt.id !== id) return;
    reading = true;
    const answer = await store.removal.status(id);
    if (current === cycle) reading = false;
    if (submissions.get(saved.target.applicationId) === saved && answer.ok && answer.value !== null
      && answer.value.id === id && exact(answer.value, saved.target)) {
      submissions.set(saved.target.applicationId, { ...saved, receipt: answer.value });
      if (current !== cycle) return;
      problem = '';
      if (trigger === document.activeElement) outcome?.focus();
    } else if (current === cycle) {
      problem = 'The latest state of this receipt is unavailable. Check it again.';
    }
  }
</script>

<FormButton size="sm" tone="ghost" aria-label="Remove {row.name}" onclick={(event) => void show(event.currentTarget)}>Remove</FormButton>

{#if opener !== null}
  <Modal open reflow solid title="Remove {row.name}" preset={applicationId !== null && attempt?.kind !== 'unverified' && status === null ? 'lg' : 'md'} onClose={close} returnTo={() => back}>
    {#if applicationId === null}
      <p>Anima did not install {row.name}, so Anima cannot remove it. Nothing is removed from here.</p>
      <dl>
        <dt>To remove it</dt>
        <dd>On {machineName}, stop and remove it with the program that started it, for example <code>docker compose down</code> in its project folder. Its volumes stay unless you name them.</dd>
      </dl>
    {:else if attempt?.kind === 'unverified'}
      <p role="alert">{attempt.notice}</p>
    {:else if status === null}
      {#if retryPlan}
        <div class="retry">
          {#if planning}<p role="status">Reading removal impact…</p>
          {:else if planProblem}<p class="error" role="alert">{planProblem}</p>
          {:else}<p>Route references are incomplete.</p>{/if}
          <FormButton size="sm" busy={planning} onclick={(event) => void readPlan(event.currentTarget)}>Read impact again</FormButton>
        </div>
      {/if}
      <p bind:this={observed} tabindex="-1">Observed on <strong>{machineName}</strong>. <span class="note">The Hub resolves the current machine when submission starts.</span></p>
      <RemovalImpact {plan} loading={planning} />
      <fieldset>
        <legend>Additional deletion</legend>
        <label class="option"><input type="checkbox" bind:checked={volumes} disabled={sending} /> <span>Also delete managed volumes, bind data and retained copies<small>The machine refuses it unless its setting "The hub may delete volumes" is on.</small></span></label>
        <label class="option"><input type="checkbox" bind:checked={images} disabled={sending} /> <span>Also remove its images<small>An image that another container uses stays.</small></span></label>
      </fieldset>
      <label class="name">Type {row.name} to remove it
        <Input bind:value={typed} autocomplete="off" spellcheck={false} disabled={sending} />
      </label>
    {:else}
      {@const storage = storageMessage(status)}
      <p class="outcome" role="status" tabindex="-1" bind:this={outcome}>{removalMessage(status)}</p>
      {#if problem !== ''}<p class="error" role="alert">{problem}</p>{/if}
      {#if storage !== null}
        {@const unavailable = status.volumes && status.removed?.volumes == null}
        <div class="storage" class:unavailable>
          <h3>{!status.volumes ? 'Retention requested' : unavailable ? 'Volume count unavailable' : 'Reported volume count'}</h3>
          <p class="note">{storage}</p>
        </div>
      {/if}
      <dl>
        <dt>Receipt machine</dt>
        <dd>{#if status.deviceId === machineId}<span class="machine">{machineName}</span>{/if}<code>{status.deviceId}</code></dd>
        <dt>Removal ID</dt><dd><code>{status.id}</code></dd>
      </dl>
    {/if}
    {#if problem !== '' && status === null}<p class="error" role="alert">{problem}</p>{/if}
    {#snippet footer()}
      <FormButton data-autofocus aria-disabled={sending} onclick={close}>{applicationId === null || attempt?.kind === 'unverified' || status !== null ? 'Close' : 'Cancel'}</FormButton>
      {#if applicationId !== null && attempt?.kind !== 'unverified' && status === null}
        <FormButton tone="danger" busy={sending} aria-disabled={!ready} onclick={() => void remove()}>Remove {row.name}</FormButton>
      {:else if status !== null && problem !== ''}
        <FormButton busy={reading} pendingLabel="Reading receipt" onclick={(event) => void read(status?.id ?? '', event.currentTarget)}>Check again</FormButton>
      {/if}
    {/snippet}
  </Modal>
{/if}

<style>
  p {
    margin: 0 0 var(--space-3);
    line-height: var(--leading-normal);
  }

  h3, legend {
    font-weight: var(--weight-medium);
    margin: 0 0 var(--space-1);
    padding: 0;
    font-size: var(--text-sm);
  }

  fieldset {
    padding: 0;
    margin: var(--space-4) 0 0;
    border: 0;
    min-inline-size: 0;
  }

  p:focus-visible { outline: var(--border-focus) solid var(--focus-ring); }
  .retry { font-size: var(--text-sm); }

  .retry :global(button) {
    max-inline-size: 100%;
    block-size: auto;
    min-block-size: var(--target-min-touch);
    white-space: normal;
    overflow-wrap: anywhere;
  }

  .option, .storage {
    border: var(--border-thin) solid var(--border-subtle);
    background: var(--surface-base);
    padding: var(--space-3);
    border-radius: var(--radius-md);
  }

  .option:has(input:checked), .storage.unavailable { border-color: var(--status-down-text); }
  .storage { margin-block-end: var(--space-4); }
  .storage p { margin: 0; }
  .outcome { font-weight: var(--weight-medium); }
  p, dd, label { overflow-wrap: anywhere; }

  dl {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: var(--space-2) var(--space-4);
    margin: 0 0 var(--space-3);
    font-size: var(--text-sm);
  }

  @media (max-width: 36rem) {
    dl { grid-template-columns: minmax(0, 1fr); }
    dt:not(:first-child) { margin-block-start: var(--space-2); }
    .option, .storage { padding: var(--space-2); }
  }

  dt {
    font-weight: 500;
  }

  dd {
    margin: 0;
    color: var(--text-secondary);
  }

  .option {
    display: flex;
    gap: var(--space-2);
    align-items: start;
    margin-block-end: var(--space-3);
  }

  .option span,
  .name {
    min-inline-size: 0;
    display: grid;
    gap: var(--space-1);
  }

  small,
  .note {
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .error {
    color: var(--status-down-text);
  }

  .machine { display: block; color: var(--text); }

  code {
    font-family: var(--font-mono);
  }
</style>
