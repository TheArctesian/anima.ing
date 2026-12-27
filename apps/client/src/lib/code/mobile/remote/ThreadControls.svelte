<script lang="ts">
  import { untrack, type Snippet } from 'svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import type { AgentThreadAnswerPayload } from '$lib/hub/generated/graphql';
  import type { Connection, HubResult } from '$lib/hub/hub';
  import type { CommandReceipt, ControlOffer, RemoteCodeApi } from '../api';
  import { transferStatus, recoverFirst } from '../files/transfers.svelte';
  import PromptComposer from './PromptComposer.svelte';
  import CommandStatus from './CommandStatus.svelte';
  import { requestFocus } from '../requests/focus';
  import RequestDetails from '../requests/RequestDetails.svelte';
  import QuestionAnswer from './QuestionAnswer.svelte';
  import type { RecoveryScope } from './recovery';
  import { followReceipt, watchRemote } from './receipt.svelte';
  import { commandWaiting, remoteError } from './status';
  import './controls.css';

  interface Props {
    native?: boolean;
    api: RemoteCodeApi;
    scope: RecoveryScope;
    thread: string;
    connection: Connection;
    children: Snippet;
    transcript: Snippet;
  }

  const { native = false, api, scope, thread, connection, children, transcript }: Props = $props();
  const suggestions = [
    ['Continue', 'Continue', 'pencil'],
    ['Run tests', 'Run tests', 'flask-conical'],
    ['Explain', 'Explain changes', 'message-circle-question'],
  ] as const;
  let sessionOpen = $state(false);
  type StopTarget = ControlOffer['stopTargets'][number];
  let offer = $state.raw<ControlOffer | null>(null);
  let offerError = $state('');
  let draft = $state(untrack(() => scope.draft(thread)));
  $effect(() => { scope.saveDraft(thread, draft); });

  const upload = transferStatus(untrack(() => scope));
  const files = $derived(scope.conversations.native(thread).files);
  $effect(() => native ? recoverFirst(scope, api, thread, (text) => { draft = text; }) : undefined);
  let hasComposer = $state(false);
  let offeredAnswer = '';
  let offeredStop = '';
  const answered = new SvelteSet<string>();
  const stopped = new SvelteSet<string>();
  let ending = $state.raw<StopTarget | null>(null);
  function command(kind: 'prompt' | 'answer' | 'stop') {
    return followReceipt((id) => api.command(id), { waiting: commandWaiting }, { scope, key: scope.key([kind, thread]) });
  }

  const prompt = command('prompt');
  const answer = command('answer');
  const stop = command('stop');
  const connected = $derived(connection === 'connected');
  const live = $derived(connected ? offer : null);
  const answers = $derived(live?.actions.includes('answer') === true ? live.requests.filter((request) => !answered.has(answerKey(live.process, request.id))) : []);
  export function awaitingAnswer(): boolean { return answers.length > 0; }
  const canPrompt = $derived(live?.actions.includes('prompt') === true);
  const stopTargets = $derived(live?.actions.includes('stop') === true ? live.stopTargets : []);
  const endTargets = $derived(stopTargets.filter((target) => target.kind === 'end'));

  $effect(() => {
    offer = null;
    ending = null;
    if (!connected) return;
    let active = true;
    let checking = false;
    async function refresh(): Promise<void> {
      if (checking) return;
      checking = true;
      const result = await api.control(thread);
      checking = false;
      if (!active) return;
      offer = result.ok ? result.value : null;
      if (offer?.actions.includes('prompt') === true) hasComposer = true;
      offerError = result.ok ? '' : remoteError(result.error);
    }
    untrack(() => { void refresh(); });
    const remove = watchRemote(() => { void refresh(); });
    return () => {
      active = false;
      remove();
    };
  });

  $effect(() => {
    function refreshReceipts(): void {
      void prompt.refresh();
      void answer.refresh();
      void stop.refresh();
    }
    untrack(refreshReceipts);
    return watchRemote(refreshReceipts);
  });

  $effect(() => {
    if (prompt.receipt?.state === 'recorded') { draft = ''; untrack(() => files.clear()); }
    if (answer.receipt?.state === 'recorded') {
      focus.recorded();
      answered.add(offeredAnswer);
    } else if (answer.receipt?.state === 'refused' || answer.error !== null) focus.cancel();
    if (stop.receipt?.state === 'recorded') stopped.add(offeredStop);
  });

  async function submitCommand(
    reentry: boolean,
    offered: (offer: ControlOffer) => boolean,
    send: () => Promise<HubResult<CommandReceipt>>,
  ): Promise<HubResult<CommandReceipt>> {
    if (!reentry) return send();
    const result = await api.control(thread);
    if (!result.ok) return result;
    if (!connected || result.value === null || !offered(result.value)) {
      return { ok: false, error: { code: 'FORBIDDEN', message: 'The computer no longer offers this action.' } };
    }
    return send();
  }

  function sendPrompt(event: SubmitEvent): void {
    event.preventDefault();
    if (!canPrompt || prompt.blocked || draft.trim() === '') return;
    const input = { thread, prompt: draft };
    const transfer = native ? upload.take(files) : undefined;
    void prompt.start((command, reentry) => submitCommand(
      reentry, (current) => current.actions.includes('prompt'), () => api.prompt({ ...input, command }, transfer),
    ));
  }

  function answerKey(process: string, request: string): string {
    return JSON.stringify([process, request]);
  }

  function answerDisabled(process: string, request: string): boolean {
    return answer.blocked || answered.has(answerKey(process, request));
  }

  const focus = requestFocus();
  function sendAnswer(current: ControlOffer, request: string, payload: AgentThreadAnswerPayload, keyboard: boolean): void {
    if (live !== current || answerDisabled(current.process, request)) return;
    focus.remember(keyboard);
    offeredAnswer = answerKey(current.process, request);
    const input = { thread, process: current.process, revision: current.revision, request, answer: payload };
    void answer.start((command, reentry) => submitCommand(
      reentry,
      (next) => next.process === input.process && next.revision === input.revision
        && next.actions.includes('answer') && next.requests.some(({ id }) => id === request),
      () => api.answer({ ...input, command }),
    ));
  }

  function stopKey({ kind, process, turn }: StopTarget): string {
    return JSON.stringify([kind, process, turn ?? null]);
  }

  function stopDisabled(target: StopTarget): boolean {
    return stop.blocked || stopped.has(stopKey(target));
  }

  function sendStop(target: StopTarget): void {
    if (stopDisabled(target) || !stopTargets.some((current) => stopKey(current) === stopKey(target))) return;
    offeredStop = stopKey(target);
    ending = null;
    sessionOpen = false;
    const input = { thread, target };
    void stop.start((command, reentry) => submitCommand(
      reentry,
      (next) => next.actions.includes('stop') && next.stopTargets.some((candidate) => stopKey(candidate) === stopKey(target)),
      () => api.stop({ ...input, command }),
    ));
  }
</script>

<div class="conversation-history">
{@render transcript()}
{#if answers.length === 0}
  {@render children()}
{/if}

{#if connected && offerError !== ''}
  <p class="remote-note" role="status">Remote controls · {offerError}</p>
{/if}

</div>

{#if live !== null && answers.length > 0}
  {@const current = live}
  {#each answers.slice(0, 1) as request (answerKey(current.process, request.id))}
    {@const disabled = answerDisabled(current.process, request.id)}
    <section class="remote-control requests" class:approval={request.kind === 'approval'} aria-labelledby="remote-answer-title">
      <h2 class:single={answers.length === 1} id="remote-answer-title">Needs you{answers.length > 1 ? " · " + String(answers.length - 1) + " more" : ""}</h2>
      <h3 tabindex="-1" {@attach request.subject ? undefined : focus.subject}>{request.kind === 'approval' ? 'Approval request' : 'Question from the agent'}</h3>
      {#if request.subject}<pre tabindex="-1" {@attach focus.subject}>{request.subject}</pre>{/if}
      {#if request.details}
        <RequestDetails subject={request.subject} details={request.details} />
      {/if}
      {#if request.kind === 'approval'}
        <div class="remote-actions">
          {#if request.decisions?.includes('allow_once')}
            <FormButton size="lg" reflow {disabled} onclick={(event) => { sendAnswer(current, request.id, { kind: 'approval', decision: 'allow_once' }, event.detail === 0); }}>Allow once</FormButton>
          {/if}
          {#if request.decisions?.includes('decline')}
            <FormButton size="lg" reflow {disabled} onclick={(event) => { sendAnswer(current, request.id, { kind: 'approval', decision: 'decline' }, event.detail === 0); }}>Decline</FormButton>
          {/if}
          {#if request.decisions?.includes('allow_session')}
            {#each request.rules ?? [] as rule (rule.selector)}
              <FormButton size="lg" reflow {disabled} onclick={(event) => {
                sendAnswer(current, request.id, { kind: 'approval', decision: 'allow_session', selector: rule.selector }, event.detail === 0);
              }}><span class="remote-rule">Allow for this session · {rule.label}</span></FormButton>
            {/each}
          {/if}
        </div>
      {:else}
        {#key current.revision}
          <QuestionAnswer {request} {disabled} send={(values, keyboard) => { sendAnswer(current, request.id, { kind: 'question', answers: values }, keyboard); }} />
        {/key}
      {/if}
    </section>
  {/each}
{/if}

{#snippet sessionMenu()}
  <button class="session-menu" type="button" aria-label="Session controls" onclick={() => { sessionOpen = true; }}><CodeIcon name="ellipsis" size="lg" /></button>
{/snippet}

{#if (hasComposer && answers.length === 0) || stopTargets.length > 0 || prompt.blocked || prompt.receipt !== null || prompt.error !== null
  || answer.blocked || answer.receipt !== null || answer.error !== null || stop.blocked || stop.receipt !== null || stop.error !== null}
  <section class="conversation-actions" aria-label="Thread actions">
    {#each stopTargets.filter((target) => target.kind === 'interrupt') as target (stopKey(target))}
      <FormButton size="lg" disabled={stopDisabled(target)} onclick={() => { sendStop(target); }}>Stop the turn</FormButton>
    {/each}
    {#if hasComposer && answers.length === 0}
      <PromptComposer files={native ? files : undefined} bind:value={draft} label="Follow-up" action="Send follow-up" locked={prompt.blocked}
        leading={endTargets.length > 0 ? sessionMenu : undefined}
        ready={canPrompt && !prompt.blocked && draft.trim() !== ''} submit={sendPrompt}>
        {#if draft === '' && !upload.message && connected && canPrompt && !prompt.blocked}
          <div class="suggestions">
            {#each suggestions as [label, text, icon] (text)}
              <FormButton tone="ghost" aria-label={label} title={`Insert “${text}” into the draft`} onclick={(event) => {
                draft = text;
                if (event.detail === 0) event.currentTarget.closest('section')?.querySelector('textarea')?.focus();
              }}>
                <span class="word">{label}</span>
                <span class="symbol"><CodeIcon name={icon} size="md" /></span>
              </FormButton>
            {/each}
          </div>
        {/if}
        {#if upload.message}<span role="status">{upload.message}</span>
        {:else if !connected}Reconnecting · your draft stays here
        {:else if !canPrompt}Waiting for the computer to allow another message
        {/if}
      </PromptComposer>
    {/if}
    {#if (!hasComposer || answers.length > 0) && endTargets.length > 0}
      <FormButton onclick={() => { sessionOpen = true; }}>Session controls</FormButton>
    {/if}
    <CommandStatus action={prompt} label="Follow-up" offered={canPrompt} hasDraft={hasComposer && answers.length === 0 && draft.trim() !== ''} />
    <CommandStatus action={answer} label={answers.length > 0 && answer.receipt?.state === 'recorded' ? 'Previous answer' : 'Answer'} offered={answers.length > 0} />
    <CommandStatus action={stop} label="Stop" offered={stopTargets.length > 0} />
  </section>
{/if}

<Modal open={sessionOpen} title="Session controls" onClose={() => { sessionOpen = false; ending = null; }} dismissible solid>
      <div class="remote-actions code-project">
        {#each endTargets as target (stopKey(target))}
          {#if ending !== null && stopKey(ending) === stopKey(target)}
            <FormButton size="lg" tone="danger" disabled={stopDisabled(target)} onclick={() => { sendStop(target); }}>Confirm end session</FormButton>
            <FormButton size="lg" onclick={() => { ending = null; }}>Cancel</FormButton>
          {:else}
            <FormButton size="lg" disabled={stopDisabled(target)} onclick={() => { ending = target; }}>End session…</FormButton>
          {/if}
        {:else}
          <p class="remote-note" role="status">The computer no longer offers to end this session.</p>
        {/each}
      </div>
</Modal>

<style>
  .suggestions { display: flex; gap: var(--space-1); container: suggestions / inline-size; justify-content: space-evenly; }
  .suggestions :global(button) { flex: none; min-block-size: var(--target-min-touch); min-inline-size: var(--target-min-touch); padding-inline: var(--space-1); border: 0; font-size: var(--text-sm); }
  .symbol { display: none; }
  @container suggestions (width < 13.5rem) {
    .word { display: none; }
    .symbol { display: grid; --icon-md: min(1.25rem, 24px); }
    .suggestions :global(button) { inline-size: var(--target-min-touch); min-inline-size: var(--target-min-touch); padding-inline: 0; }
  }
  .conversation-actions { grid-template-columns: minmax(0, 1fr); display: grid; gap: var(--space-2); flex-shrink: 0; padding-block-start: var(--space-2); min-inline-size: 0; }
  @container phone-thread (inline-size < 12rem) {
    .conversation-actions { gap: var(--space-1); padding-block-start: var(--space-1); }
  }
  .session-menu { min-inline-size: var(--target-min-touch); min-block-size: var(--target-min-touch); padding: 0; border: 0; border-radius: var(--radius-pill); background: transparent; color: var(--text-secondary); font: inherit; font-size: var(--text-xl); cursor: pointer; }
</style>
