<script lang="ts">
  import { onDestroy, tick } from 'svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import KeyValueList from '$lib/page/KeyValueList.svelte';
  import { composeName } from '../installs/installs';
  import type { Source } from './RepositorySource.svelte';
  import ComposeDraftForm from './deployment/ComposeDraftForm.svelte';
  import ComposeReview from './deployment/ComposeReview.svelte';
  import { applyBinding, canonicalUuid, queueReceipt, readReceipt, type ComposeDraft } from './deployment/receipt';
  import ApplyReceipt from './deployment/ApplyReceipt.svelte';
  import { ended, type ApplyCalls, type ApplyStatus, type ApplyTarget, type ComposeCheck } from './api';

  interface Props {
    calls: ApplyCalls;
    onlyId: string | null;
    preferredId: string;
    onApplied: (id: string) => void;
    /** HSE-025: a queued install, with the name of its project, for its row in the list. */
    onQueued?: (apply: ApplyStatus, name: string) => void;
  }

  const { calls, onlyId, preferredId, onApplied, onQueued }: Props = $props();
  let open = $state(false);
  let returnFocus: HTMLElement | undefined;
  let targets = $state.raw<readonly ApplyTarget[] | null>(null);
  let target = $state('');
  let compose = $state('');
  let fromRepository = $state(false);
  let source = $state<Source>({ repository: '', ref: '', path: 'compose.yaml', follow: 'PINNED' });
  let environment = $state('');
  let applicationId = $state('');
  let draftId = '';
  let review = $state.raw<Readonly<{ input: ComposeDraft; machine: string; fromExistingId: boolean }> | null>(null);
  let unconfirmed = $state.raw<Pick<ComposeDraft, 'applicationId' | 'deviceId'> | null>(null);
  const unresolved = new SvelteSet<string>();
  let directReceipt = $state(false);
  let editor = $state<HTMLFieldSetElement>();
  let trackId = $state('');
  let pull = $state(true);
  let keepPrevious = $state(true);
  /** The apply of this dialog kept no earlier version: a first install, or Keep the previous version off. */
  let nothingKept = $state(false);

  let status = $state.raw<ApplyStatus | null>(null);
  let syntax = $state.raw<ComposeCheck | null>(null);
  let problem = $state('');
  let sending = $state(false);
  let reading = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  const encoder = new TextEncoder();
  const fileLimit = $derived(encoder.encode(compose).length > 256 * 1024 || encoder.encode(environment).length > 64 * 1024);
  const sourceReady = $derived(source.repository !== '' && source.ref.trim() !== '' && source.path.trim() !== '');
  const fileReady = $derived(compose.trim() !== '' && syntax?.syntaxValid !== false);
  const ready = $derived(target !== '' && !fileLimit && (fromRepository ? sourceReady : fileReady));

  onDestroy(() => {
    clearTimeout(timer);
    open = false;
  });

  async function openFrom(button: HTMLElement): Promise<void> {
    returnFocus = button;
    open = true;
    problem = '';
    if (status !== null && !ended(status)) await readStatus(status.id);
    else if (status === null && unconfirmed === null) await loadTargets();
  }

  async function loadTargets(): Promise<void> {
    targets = null;
    const answer = await calls.targets();
    if (!open) return;
    if (!answer.ok) {
      targets = [];
      problem = answer.error.message;
      return;
    }
    targets = answer.value.filter((option) => onlyId === null || onlyId === option.id);
    if (!targets.some((option) => option.id === target)) {
      target = targets.find((option) => option.id === preferredId)?.id ?? (targets.length === 1 ? targets[0]?.id ?? '' : '');
    }
  }

  function close(): void {
    if (sending) return;
    clearTimeout(timer);
    open = false;
    // Cancelling a pasted draft must not carry an update ID or discard policy into a new deployment.
    if (!fromRepository && status === null && unconfirmed === null) {
      applicationId = '';
      pull = true;
      keepPrevious = true;
    }
    clearDraft();
  }

  function clearDraft(): void {
    review = null;
    compose = '';
    environment = '';
    syntax = null;
  }

  function reviewDirect(): void {
    if (fromRepository || !ready || reading || sending || status !== null || unconfirmed !== null) return;
    const machine = targets?.find((option) => option.id === target);
    if (machine === undefined) return;
    const fromExistingId = applicationId.trim() !== '';
    const id = fromExistingId ? canonicalUuid(applicationId.trim()) : crypto.randomUUID();
    if (id === null || id === '00000000-0000-0000-0000-000000000000') {
      problem = 'Enter a valid application UUID before reviewing.';
      return;
    }
    if (unresolved.has(applyBinding({ applicationId: id, deviceId: machine.id }))) {
      problem = 'Track the earlier apply before trying this application and machine again.';
      return;
    }
    problem = '';
    review = {
      machine: machine.name, fromExistingId,
      input: {
        deviceId: machine.id, applicationId: id, composeFile: compose, environmentFile: environment === '' ? null : environment,
        pull: !fromExistingId || pull, keepPrevious,
      },
    };
  }

  async function editDraft(): Promise<void> {
    review = null;
    problem = '';
    await tick();
    editor?.querySelector('select')?.focus();
  }

  async function queueDirect(): Promise<void> {
    if (review === null || sending || reading || status !== null) return;
    const { input, fromExistingId } = review;
    if (onlyId !== null && onlyId !== input.deviceId) {
      await editDraft();
      problem = 'The target changed. Choose the machine and review it again.';
      return;
    }
    sending = true;
    problem = '';
    const receipt = queueReceipt(await calls.queue(input), input);
    sending = false;
    if (!open) return;
    if (receipt !== null && 'problem' in receipt) {
      problem = receipt.problem;
      return;
    }
    directReceipt = true;
    nothingKept = !fromExistingId || !input.keepPrevious;
    if (receipt === null) {
      unresolved.add(applyBinding(input));
      unconfirmed = { deviceId: input.deviceId, applicationId: input.applicationId };
      clearDraft();
      return;
    }
    onQueued?.(receipt.value, composeName(input.composeFile));
    clearDraft();
    status = receipt.value;
    checkLater();
  }

  async function queueRepository(): Promise<void> {
    if (!fromRepository || !ready || sending || reading || status !== null) return;
    sending = true;
    problem = '';
    const id = applicationId.trim();
    if (id === '' && draftId === '') draftId = crypto.randomUUID();
    const common = {
      deviceId: target,
      applicationId: id === '' ? draftId : id,
      environmentFile: environment === '' ? null : environment,
      pull: id === '' || pull,
      keepPrevious,
    };
    nothingKept = id === '' || !keepPrevious;
    const answer = await calls.queueFromRepository({ ...common, ...source, ref: source.ref.trim(), path: source.path.trim() });
    sending = false;
    if (!open) return;
    if (!answer.ok) {
      problem = answer.error.message;
      return;
    }
    onQueued?.(answer.value, composeName(compose));
    compose = '';
    environment = '';
    syntax = null;
    status = answer.value;
    checkLater();
  }

  function checkLater(): void {
    clearTimeout(timer);
    if (status !== null && !ended(status)) {
      const id = status.id;
      timer = setTimeout(() => void readStatus(id), 2500);
    }
  }

  async function readStatus(id: string): Promise<void> {
    if (sending || reading || id.trim() === '') return;
    const expectedId = canonicalUuid(id.trim()) ?? id.trim();
    const expected = status ?? unconfirmed;
    reading = true;
    if (!directReceipt) nothingKept = false;
    const receipt = readReceipt(await calls.status(expectedId), expectedId, expected, onlyId);
    reading = false;
    if (!open) return;
    if ('problem' in receipt) {
      problem = receipt.problem;
      return;
    }
    problem = '';
    if (unconfirmed !== null) unresolved.delete(applyBinding(receipt.value));
    unconfirmed = null;
    const wasDone = status?.state === 'done';
    clearDraft();
    status = receipt.value;
    if (status.state === 'done' && !wasDone) onApplied(status.deviceId);
    checkLater();
  }

  function newApply(): void {
    const retry = status?.reason === 'secret_failed';
    target = retry ? status?.deviceId ?? '' : '';
    applicationId = retry ? status?.applicationId ?? '' : '';
    status = null;
    draftId = '';
    unconfirmed = null;
    directReceipt = false;
    trackId = '';
    problem = '';
    pull = true;
    keepPrevious = true;
    nothingKept = false;
    void loadTargets();
  }
</script>

<FormButton size="sm" tone="primary" icon="carbon:add" onclick={(event) => void openFrom(event.currentTarget)}>Deploy Compose</FormButton>

{#if open}
  <Modal open solid title="Deploy Compose" preset="lg" onClose={close} returnTo={() => returnFocus}>
    {#if status !== null}
      <ApplyReceipt {status} machine={targets?.find((option) => option.id === status?.deviceId)?.name}
        back={nothingKept ? undefined : calls.back} focusOnOpen={directReceipt} {onApplied} />
    {:else if review !== null}
      <ComposeReview machine={review.machine} deviceId={review.input.deviceId}
        applicationId={review.input.applicationId} fromExistingId={review.fromExistingId}
        pull={review.input.pull} keepPrevious={review.input.keepPrevious} environmentAttached={review.input.environmentFile !== null} />
    {:else}
      {#if unconfirmed !== null}
        <p role="alert">The Hub did not confirm this deployment. Track its apply ID or prepare a different application or machine.</p>
        <KeyValueList pairs={[
          { label: 'Device ID', value: unconfirmed.deviceId, mono: true },
          { label: 'Application ID', value: unconfirmed.applicationId, mono: true },
        ]} />
      {:else if targets === null}
        <p role="status">Finding devices ready for Compose…</p>
      {:else if targets.length === 0}
        {#if problem === ''}
          <p>No device is ready for Compose. Enable Manage applications on the target device. On a fresh AnimaOS node, run <code>sudo anima-enable-hosting --enable</code> in its administration terminal.</p>
        {/if}
        <FormButton size="sm" onclick={() => void loadTargets()}>Refresh devices</FormButton>
      {:else}
        <ComposeDraftForm {calls} {targets} {sending} {fileLimit}
          bind:editor bind:target bind:compose bind:environment bind:source bind:fromRepository
          bind:applicationId bind:pull bind:keepPrevious bind:syntax />
      {/if}
      <details>
        <summary>Track an apply</summary>
        <div class="track">
          <label class="field">Apply ID<Input bind:value={trackId} /></label>
          <FormButton size="sm" busy={reading} aria-disabled={sending || trackId.trim() === ''} onclick={() => void readStatus(trackId)}>Check status</FormButton>
        </div>
      </details>
    {/if}
    {#if problem !== ''}<p class="error" role="alert">{problem}</p>{/if}
    {#snippet footer()}
      <div class="compose-actions">
        <FormButton aria-disabled={sending} onclick={close}>Close</FormButton>
        {#if review !== null}
          <FormButton aria-disabled={sending} onclick={() => void editDraft()}>Edit draft</FormButton>
          <FormButton tone="primary" busy={sending} onclick={() => void queueDirect()}>Queue apply</FormButton>
        {:else if status === null && unconfirmed !== null}
          <FormButton aria-disabled={reading} onclick={newApply}>Prepare a different apply</FormButton>
        {:else if status === null}
          {#if fromRepository}
            <FormButton tone="primary" busy={sending} aria-disabled={!ready || reading} onclick={() => void queueRepository()}>Queue apply</FormButton>
          {:else}
            <FormButton tone="primary" aria-disabled={!ready || reading} onclick={reviewDirect}>Review deployment</FormButton>
          {/if}
        {:else if ended(status)}
          <FormButton tone={status.state === 'done' ? 'secondary' : 'primary'} onclick={newApply}>{status.reason === 'secret_failed' ? 'Prepare fresh apply' : 'New apply'}</FormButton>
        {:else if problem !== ''}
          <FormButton busy={reading} onclick={() => { if (status !== null) void readStatus(status.id); }}>Check status</FormButton>
        {/if}
      </div>
    {/snippet}
  </Modal>
{/if}

<style>
  .compose-actions {
    display: flex;
    flex-wrap: wrap;
    justify-content: flex-end;
    gap: var(--space-2);
  }

  @media (max-width: 767.98px) {
    .compose-actions :global(button) {
      min-block-size: var(--target-min-touch);
      max-inline-size: 100%;
      block-size: auto;
      padding-inline: var(--space-2);
      white-space: normal;
      overflow-wrap: anywhere;
    }
  }

  summary {
    font-size: var(--text-sm);
    margin-block: var(--space-3) var(--space-2);
    color: var(--text-secondary);
    cursor: pointer;
  }

  .track {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--space-2);
  }

  .error {
    color: var(--status-down);
  }
</style>
