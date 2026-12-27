<script lang="ts">
  import { onDestroy, tick } from 'svelte';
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
  import { composeTargets } from './deployment/targets';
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
  let targetRead = 0;
  let refresh = $state<HTMLDivElement>();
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
  let tracking = $state<HTMLDivElement>();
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

  const noTargets = $derived(targets?.length === 0 && status === null && unconfirmed === null);
  const encoder = new TextEncoder();
  const fileLimit = $derived(encoder.encode(compose).length > 256 * 1024 || encoder.encode(environment).length > 64 * 1024);
  const sourceReady = $derived(source.repository !== '' && source.ref.trim() !== '' && source.path.trim() !== '');
  const fileReady = $derived(compose.trim() !== '' && syntax?.syntaxValid !== false);
  const ready = $derived(targets?.some(option => option.id === target) === true && !fileLimit && (fromRepository ? sourceReady : fileReady));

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

  async function loadTargets(restoreFocus = false): Promise<void> {
    const request = ++targetRead;
    const initialFocus = document.activeElement;
    targets = null;
    problem = '';
    const answer = await calls.targets();
    if (!open || request !== targetRead) return;
    ({ targets, target, problem } = composeTargets(answer, { onlyId, preferredId, target, applicationId }));
    if (restoreFocus) {
      await tick();
      // The tracking field stays available while the device list refreshes.
      if (!open || request !== targetRead) return;
      restoreTargetFocus(initialFocus);
    }
  }

  function restoreTargetFocus(initialFocus: Element | null): void {
    const active = document.activeElement;
    if (tracking?.contains(active) && active instanceof HTMLElement) {
      // The editor appears above the tracking field. Leave the focus ring clear of the footer.
      active.scrollIntoView?.({ block: 'center', inline: 'nearest' });
    } else if (active === initialFocus || active === document.body) {
      (editor?.querySelector('select') ?? refresh?.querySelector('button'))?.focus();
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
    void loadTargets(true);
  }
</script>

<FormButton size="sm" tone="primary" icon="carbon:add" onclick={(event) => void openFrom(event.currentTarget)}>Deploy Compose</FormButton>

{#if open}
  <Modal open solid reflow={status !== null} title="Deploy Compose" preset="lg" onClose={close} returnTo={() => returnFocus}>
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
        {:else}
          <p class="error" role="alert">{problem}</p>
        {/if}
        <div bind:this={refresh}><FormButton reflow size="sm" onclick={() => void loadTargets(true)}>Refresh devices</FormButton></div>
      {:else}
        <ComposeDraftForm {calls} {targets} {sending} {fileLimit}
          bind:editor bind:target bind:compose bind:environment bind:source bind:fromRepository
          bind:applicationId bind:pull bind:keepPrevious bind:syntax />
      {/if}
      <details>
        <summary>Track an apply</summary>
        <div class="track" bind:this={tracking}>
          <label class="field">Apply ID<Input bind:value={trackId} /></label>
          <FormButton size="sm" busy={reading} aria-disabled={sending || trackId.trim() === ''} onclick={() => void readStatus(trackId)}>Check status</FormButton>
        </div>
      </details>
    {/if}
    {#if problem !== '' && !noTargets}<p class="error" role="alert">{problem}</p>{/if}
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

  .field {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    flex: 1 1 14rem;
    min-inline-size: 0;
    gap: var(--space-2);
    font-size: var(--text-sm);
  }

  .error {
    color: var(--status-down-text);
  }
</style>
