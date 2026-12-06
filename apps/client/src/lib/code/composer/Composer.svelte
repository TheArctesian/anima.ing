<script lang="ts">
  import type { PreviewCapture } from './context/preview-evidence';
  import type { CallResult } from '$lib/agent-threads/live/live.svelte';
  import type { ChosenSkill } from '$lib/agent-threads/live/wire/commands';
  import type { RunRow } from '$lib/agent-threads/live/run';
  import Card from './Card.svelte';
  import type { DraftContext } from './context/context';
  import type { ReplyImageSelection } from '../timeline/visual/selection';
  import type { ContextSources } from './context/sources';
  import ReadOnlyBar from './ReadOnlyBar.svelte';
  import { untrack } from 'svelte';
  import { phaseOf, runEngine, type FileSearch, type QueueCall } from './engine';
  import type { ProgramModel, SetCall } from './run/choice';
  import type { CommandSearch } from './mentions/sources';
  import type { AttachCall, AttachTo } from './run/upload';
  import { heldQueue, NOT_WATCHED, type Went } from './queue/held.svelte';
  import './composer.css';

  interface Props {
    /** The run of the chat; null for a chat that is only read, which no program of this computer runs. */
    row: RunRow | null;
    /** `files`: the runner's ids of the files of the prompt (TH111), for the `attachments` of its `send`; left out when there are none. */
    onSend: (text: string, files?: readonly string[], skills?: readonly ChosenSkill[]) => Promise<CallResult>;
    onInterrupt: () => Promise<CallResult>;
    /** Ends the program. The composer has no control for it (T3's Stop interrupts the turn): the chat's header has. */
    onStop: () => Promise<CallResult>;
    /** The calls of the runner's own queue for this chat (TH109); without them the window holds the queue. */
    onQueue?: QueueCall;
    /** The runner's `attach`, `attach_more` and `unattach` (TH111), for the chat that the composer names; without them the paperclip says that nothing is attached. */
    onAttach?: AttachTo;
    /** The runner's `set` call for this chat (TH110): the mode and the effort after the start. */
    onSet?: SetCall;
    /** The models of this chat's program, from the runner's `models` call (TH104); used only together with `onSet`. */
    models?: readonly ProgramModel[];
    /** The runner's file list for this chat (`live.files`), for the `@` list; without it the list says there is no search. */
    onFiles?: FileSearch;
    onCommands?: CommandSearch | undefined;
    onCompact?: (() => Promise<void>) | undefined;
    onSkills?: CommandSearch | undefined;
    /** The chat's id, as the page names it in its calls: the key of the unsent text and the thread of each file. */
    draft?: string;
    sources?: ContextSources | undefined;
  }

  /*
   * The composer of a chat of the Code section (TC4; 03 Part B). It sets no width and no place: the chat column
   * gives it the lane and pins it to the foot.
   */
  const { row, onSend, onInterrupt, onQueue, onAttach, onSet, models, onFiles, onCommands, onCompact, onSkills, draft, sources }: Props = $props();
  const chat = $derived(row?.id);
  // Looked up apart from the engine: the engine must follow the queue's messages, and state is not followed by the
  // computation that made it.
  const queue = $derived(chat === undefined || onQueue !== undefined ? null : heldQueue(chat));
  // The thread of the files is the one of the page's own calls and of the unsent text: a file never waits at a chat that its `send` does not name. The card is made again when it changes.
  const thread = $derived(draft ?? row?.id);
  // Each call of a file names the chat of this composer: a part or an `unattach` never goes to the chat that is opened after it.
  const attachHere = $derived.by((): AttachCall | undefined => {
    const mine = thread;
    const call = onAttach;
    return call === undefined || mine === undefined ? undefined : (act) => call(act, mine);
  });
  const engine = $derived(row === null ? null : runEngine(row, { onSend, onInterrupt, onQueue, onAttach: attachHere, onSet, models, onFiles, onCommands, onSkills }, queue));
  // A run whose state is not known says nothing of its turn: the queue is told only of states that are.
  let card = $state<Card>();

  export function addContext(target: string, context: DraftContext): boolean {
    return target === thread && card?.addContext(target, context) === true;
  }

  export function addPreviewCapture(target: string, capture: PreviewCapture, note: string): boolean {
    return target === thread && card?.addImage(target, { capture, note }) === null;
  }

  export function addReplyImage(target: string, selection: ReplyImageSelection): boolean {
    return target === thread && card?.addImage(target, selection) === null;
  }

  export function addDeviceScreenshot(target: string, file: File): string | null {
    if (target !== thread || card === undefined) return 'The conversation draft is unavailable.';
    return card.addImage(target, { kind: 'device-screenshot', file });
  }

  const phase = $derived(row === null || row.state === 'unknown' ? null : phaseOf(row));

  // The queue of the chat is told of each turn's end while this composer shows the chat, and sends through it.
  $effect(() => {
    if (chat === undefined || phase === null || queue === null) return;
    const watched = queue;
    const mine = chat;
    const asking = row?.state === 'needs_you';
    // The page gives one `onSend` for whichever chat is open: a message of this queue never goes to a different chat.
    const send = async (prompt: string): Promise<Went> => {
      if (row?.id !== mine) return NOT_WATCHED;
      const result = await onSend(prompt);
      return result.ok ? { ok: true } : { ok: false, words: result.words };
    };
    untrack(() => {
      watched.attend(phase, send, asking);
    });
    return () => {
      watched.leave();
    };
  });
</script>

{#if engine === null}
  <ReadOnlyBar status="This chat is read from its file; no program of this computer runs it." />
{:else if engine.ended !== null}
  {#if row?.queued?.length}
    <details class="retained-queue">
      <summary>Retained queue ({row.queued.length})</summary>
      <ol>
        {#each row.queued as message (message.id)}
          <li>
            {#if message.maybeSent}<strong>May have been sent</strong>{/if}
            <p>{message.text}</p>
          </li>
        {/each}
      </ol>
    </details>
  {/if}
  <ReadOnlyBar status={engine.ended} />
{:else}
  {#key draft ?? row?.id}<Card bind:this={card} {engine} {sources} {onCompact} draft={thread} title={row?.title} />{/key}
{/if}

<style>
  .retained-queue {
    padding: var(--space-3);
    border: var(--border-thin) solid var(--code-composer-line);
    border-radius: var(--code-composer-radius);
    background: var(--code-composer-surface);
    max-block-size: var(--code-composer-editor-max);
    overflow: auto;
  }

  .retained-queue p {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }
</style>
