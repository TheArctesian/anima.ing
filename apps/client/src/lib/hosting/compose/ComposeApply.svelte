<script lang="ts">
  import { onDestroy } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Input from '$lib/forms/input/Input.svelte';
  import Select from '$lib/forms/input/Select.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import { composeName } from '../installs/installs';
  import RepositorySource, { type Source } from './RepositorySource.svelte';
  import ComposeEditor from './ComposeEditor.svelte';
  import GoBack from './GoBack.svelte';
  import { ended, statusMessage, type ApplyCalls, type ApplyStatus, type ApplyTarget, type ComposeCheck } from './api';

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
    if (status === null) await loadTargets();
    else if (!ended(status)) await readStatus(status.id);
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
    compose = '';
    environment = '';
    syntax = null;
  }

  async function queue(): Promise<void> {
    if (!ready || sending || reading || status !== null) return;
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
    const answer = fromRepository
      ? await calls.queueFromRepository({ ...common, ...source, ref: source.ref.trim(), path: source.path.trim() })
      : await calls.queue({ ...common, composeFile: compose });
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
    reading = true;
    nothingKept = false;
    const answer = await calls.status(id.trim());
    reading = false;
    if (!open) return;
    if (!answer.ok || answer.value === null) {
      problem = answer.ok ? 'No apply has that ID.' : answer.error.message;
      return;
    }
    problem = '';
    if (onlyId !== null && answer.value.deviceId !== onlyId) {
      problem = 'This apply belongs to a different device.';
      return;
    }
    const wasDone = status?.state === 'done';
    compose = '';
    environment = '';
    syntax = null;
    status = answer.value;
    if (status.state === 'done' && !wasDone) onApplied(status.deviceId);
    checkLater();
  }

  function newApply(): void {
    const retry = status?.reason === 'secret_failed';
    target = retry ? status?.deviceId ?? '' : '';
    applicationId = retry ? status?.applicationId ?? '' : '';
    status = null;
    draftId = '';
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
  <Modal open title="Deploy Compose" preset="lg" onClose={close} returnTo={() => returnFocus}>
    {#if status !== null}
      <p role="status">{statusMessage(status)}</p>
      <dl class="result">
        <dt>Device</dt><dd>{targets?.find((option) => option.id === status?.deviceId)?.name ?? status.deviceId}</dd>
        <dt>Application ID</dt><dd><code>{status.applicationId}</code></dd>
        <dt>Apply ID</dt><dd><code>{status.id}</code></dd>
      </dl>
      {#if calls.back !== undefined && status.state === 'done' && !nothingKept}
        {#key status.id}<GoBack calls={calls.back} applicationId={status.applicationId} deviceId={status.deviceId} onRestored={onApplied} />{/key}
      {/if}
    {:else}
      {#if targets === null}
        <p role="status">Finding devices ready for Compose…</p>
      {:else if targets.length === 0}
        {#if problem === ''}
          <p>No device is ready for Compose. Enable Manage applications on the target device. On a fresh AnimaOS node, run <code>sudo anima-enable-hosting --enable</code> in its administration terminal.</p>
        {/if}
        <FormButton size="sm" onclick={() => void loadTargets()}>Refresh devices</FormButton>
      {:else}
        <fieldset disabled={sending} class="fields">
          <label class="field">Target device
            <Select bind:value={target}>
              <option value="" disabled>Choose a device</option>
              {#each targets as option (option.id)}<option value={option.id}>{option.name}</option>{/each}
            </Select>
          </label>
          <div class="source" role="radiogroup" aria-label="Source">
            <label><input type="radio" bind:group={fromRepository} value={false} /> Paste a file</label>
            <label><input type="radio" bind:group={fromRepository} value={true} /> From a repository</label>
          </div>
          {#if fromRepository}
            <RepositorySource {calls} bind:source />
            <details open={environment !== ''}>
              <summary>Environment file</summary>
              <label class="field">Variables
                <textarea rows="4" placeholder="NAME=value" spellcheck={false} autocapitalize="none" autocomplete="off" bind:value={environment}></textarea>
              </label>
            </details>
          {:else}
            <ComposeEditor calls={calls} bind:compose bind:environment bind:syntax tooLarge={fileLimit} />
          {/if}
          <details open={applicationId !== ''}>
            <summary>Update an existing application</summary>
            <label class="field">Application ID
              <Input bind:value={applicationId} />
            </label>
            <label><input type="checkbox" bind:checked={pull} /> Pull images again</label>
            <label><input type="checkbox" bind:checked={keepPrevious} /> Keep the previous version</label>
          </details>
          {#if fileLimit}<p role="alert">Use up to 256 KiB for Compose and 64 KiB for the environment file.</p>{/if}
        </fieldset>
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
      <FormButton aria-disabled={sending} onclick={close}>Close</FormButton>
      {#if status === null}
        <FormButton tone="primary" busy={sending} aria-disabled={!ready || reading} onclick={() => void queue()}>Queue apply</FormButton>
      {:else if ended(status)}
        <FormButton tone="primary" onclick={newApply}>{status.reason === 'secret_failed' ? 'Prepare fresh apply' : 'New apply'}</FormButton>
      {:else if problem !== ''}
        <FormButton busy={reading} onclick={() => { if (status !== null) void readStatus(status.id); }}>Check status</FormButton>
      {/if}
    {/snippet}
  </Modal>
{/if}

<style>
  .fields,
  .field {
    display: grid;
    gap: var(--space-2);
  }

  .fields {
    min-inline-size: 0;
    padding: 0;
    border: 0;
  }

  summary {
    margin-block: var(--space-3) var(--space-2);
    color: var(--text-secondary);
    cursor: pointer;
  }

  .track,
  .source {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: var(--space-2);
  }

  .result {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: var(--space-2) var(--space-4);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .error {
    color: var(--status-down);
  }
</style>
