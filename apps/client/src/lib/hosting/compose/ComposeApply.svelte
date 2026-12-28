<script lang="ts">
  import { onDestroy, onMount, tick } from 'svelte';
  import { watchSessionReset } from '$lib/access/session';
  import { Rollbacks, type RollbackAttempt } from './deployment/rollbacks.svelte';
  import type { HubResult } from '$lib/hub/hub';
  import { SvelteSet } from 'svelte/reactivity';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import KeyValueList from '$lib/page/KeyValueList.svelte';
  import { composeName } from '../installs/installs';
  import type { Source } from './RepositorySource.svelte';
  import ComposeActions from './deployment/ComposeActions.svelte';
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

  const rollbacks = new Rollbacks();
  let attempt = $state.raw<RollbackAttempt>();

  function receive(next: ApplyStatus): void {
    status = next;
    attempt = next.state === 'done' ? rollbacks.forApply(next) : undefined;
  }

  onMount(() => watchSessionReset(() => {
    rollbacks.clear();
    attempt = undefined;
    if (status?.state === 'done') {
      close();
      status = null;
      trackId = '';
      directReceipt = false;
    }
  }));

  onDestroy(() => {
    rollbacks.clear();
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

  function revealUnconfirmed(message: HTMLElement): void {
    // The dialog body may still be scrolled to the last field in the previous draft.
    message.scrollIntoView?.({ block: 'center', behavior: 'instant' });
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
    finishQueue(await calls.queue(input), input, fromExistingId, input.composeFile);
  }

  function finishQueue(answer: HubResult<ApplyStatus>, input: Pick<ComposeDraft, 'applicationId' | 'deviceId' | 'keepPrevious'>,
    fromExistingId: boolean, file: string): void {
    const receipt = queueReceipt(answer, input);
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
    onQueued?.(receipt.value, composeName(file));
    clearDraft();
    receive(receipt.value);
    checkLater();
  }

  function repositoryApplicationId(id: string): string {
    if (id !== '') return canonicalUuid(id) ?? id;
    if (draftId === '') draftId = crypto.randomUUID();
    return draftId;
  }

  async function queueRepository(): Promise<void> {
    if (!fromRepository || !ready || sending || reading || status !== null || unconfirmed !== null) return;
    if (onlyId !== null && onlyId !== target) {
      problem = 'The target changed. Choose the machine and review it again.';
      return;
    }
    const id = applicationId.trim();
    const input = {
      deviceId: target,
      applicationId: repositoryApplicationId(id),
      environmentFile: environment === '' ? null : environment,
      pull: id === '' || pull,
      keepPrevious,
      ...source, ref: source.ref.trim(), path: source.path.trim(),
    };
    if (unresolved.has(applyBinding(input))) {
      problem = 'Track the earlier apply before trying this application and machine again.';
      return;
    }
    sending = true;
    problem = '';
    finishQueue(await calls.queueFromRepository(input), input, id !== '', compose);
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
    receive(receipt.value);
    if (receipt.value.state === 'done' && !wasDone) onApplied(receipt.value.deviceId);
    checkLater();
  }

  function newApply(): void {
    const retry = status?.reason === 'secret_failed';
    target = retry ? status?.deviceId ?? '' : '';
    applicationId = retry ? status?.applicationId ?? '' : '';
    status = null;
    attempt = undefined;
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
  <Modal open solid reflow={status !== null || unconfirmed !== null} title="Deploy Compose" preset="lg" onClose={close} returnTo={() => returnFocus}>
    {#if status !== null}
      <ApplyReceipt {status} {attempt} machine={targets?.find((option) => option.id === status?.deviceId)?.name}
        back={nothingKept ? undefined : calls.back} focusOnOpen={directReceipt} {onApplied} />
    {:else if review !== null}
      <ComposeReview machine={review.machine} deviceId={review.input.deviceId}
        applicationId={review.input.applicationId} fromExistingId={review.fromExistingId}
        pull={review.input.pull} keepPrevious={review.input.keepPrevious} environmentAttached={review.input.environmentFile !== null} />
    {:else}
      {#if unconfirmed !== null}
        <p role="alert" {@attach revealUnconfirmed}>The Hub did not confirm this deployment. Track its apply ID or prepare a different application or machine.</p>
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
      <ComposeActions {status} reviewing={review !== null} unconfirmed={unconfirmed !== null}
        {fromRepository} {ready} {sending} {reading} {problem}
        {close} {editDraft} {queueDirect} {queueRepository} {reviewDirect} {newApply} {readStatus} />
    {/snippet}
  </Modal>
{/if}

<style>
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
