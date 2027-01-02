<script lang="ts">
  import { visibleTimelines } from './history/visible';
  import { setContext, untrack } from 'svelte';
  import { HANDOFF, handoffDraft, type Handoff, type HandoffLinks } from '../composer/run/handoff';
  import { codeStats } from '../mode/hardware/stats';
  import { localPicker } from '../mode/local.svelte';
  import type { ThreadDraft } from '../draft/thread-draft.svelte';
  import { SvelteSet } from 'svelte/reactivity';
  import { queueAction } from '$lib/agent-threads/live/drive';
  import type { LiveThreads } from '$lib/agent-threads/live/live.svelte';
  import type { ModelLists } from '$lib/agent-threads/live/models';
  import { scopedSkills, type ChosenSkill } from '$lib/agent-threads/live/wire/commands';
  import type { LiveThread } from '$lib/agent-threads/live/timeline';
  import { folderName, programName } from '$lib/agent-threads/thread';
  import AskCard from '$lib/agent-threads/view/AskCard.svelte';
  import { signsIn } from '$lib/agent-threads/live/wire/sign-in';
  import SignedOutStop from '../sign-in/SignedOutStop.svelte';
  import Composer from '../composer/Composer.svelte';
  import type { DraftContext } from '../composer/context/context';
  import { replyChartContext } from '../composer/context/reply-context';
  import type { VisualDraftSelection } from './side/visual-destination';
  import SourceTurn from './side/SourceTurn.svelte';
  import type { ContextSources } from '../composer/context/sources';
  import type { CommandSearch } from '../composer/mentions/sources';

  interface Props {
    /** The thread the runner drives; `null` for a thread that is only read from its file. */
    thread: LiveThread | null;
    live: LiveThreads | null;
    /** The id of the open thread: the key of its unsent text. */
    id: string;
    links?: HandoffLinks | null;
    onHandoff?: (draft: ThreadDraft) => void;
    sources?: ContextSources | undefined;
  }

  const { thread, live, id, sources, onHandoff, links }: Props = $props();
  const local = localPicker();
  const timelines = visibleTimelines();
  setContext<() => Handoff | undefined>(HANDOFF, () => {
    const open = onHandoff;
    const owner = id;
    if (!open || !local || !live?.linked || thread?.row.id !== owner || thread.row.lineage != null || thread.row.parent !== undefined) return undefined;
    return (program, model) => {
      if (owner !== id || thread?.row.id !== owner || !live?.linked) return;
      const visible = timelines?.get(owner)?.() ?? thread;
      if (visible.row.id !== owner || visible.seq !== thread.seq) return;
      const draft = handoffDraft(visible, program, model, {
        origin: local.origin, request: composer?.unsentText() ?? '', links,
      });
      if (draft) open(draft);
    };
  });
  const questions = $derived(thread?.asks.filter((open) => open.ask.kind === 'question') ?? []);
  const NO_RUNNER = { ok: false, words: 'The thread runner is not running.' } as const;
  let lists = $state<ModelLists>({});
  const program = $derived(thread?.row.program);
  const runState = $derived(thread?.row.state);
  const lineage = $derived(thread?.row.lineage);
  const commandsThread = $derived(thread?.row.id === id && runState === 'idle' && lineage == null &&
    (program === 'claude_code' || (program === 'codex' && thread.row.session !== null)) ? id : null);
  const compacting = new SvelteSet<string>();
  let compactNotice = $state<{ thread: string; words: string; warning: boolean }>();
  const canCompact = $derived(program === 'codex' && commandsThread !== null && live?.linked === true && !compacting.has(id));

  async function compact(): Promise<void> {
    const runner = live;
    const owner = id;
    if (runner === null || !canCompact) return;
    compacting.add(owner);
    compactNotice = undefined;
    try {
      const answer = await runner.call({ call: 'compact', thread: owner });
      if (runner === live && owner === id) {
        compactNotice = {
          thread: owner,
          words: answer.ok ? 'Context compaction requested.' : answer.words,
          warning: !answer.ok,
        };
      }
    } finally {
      compacting.delete(owner);
    }
  }
  const onCommands = $derived.by((): CommandSearch | undefined => {
    const runner = live;
    const owner = commandsThread;
    const provider = program;
    if (runner?.linked !== true || owner === null) return undefined;
    return async () => {
      if (runner.linked !== true || commandsThread !== owner) return null;
      const answer = await runner.call({ call: 'commands', thread: owner });
      if (runner !== live || runner.linked !== true || commandsThread !== owner || provider !== program ||
          !answer.ok || answer.outcome.outcome !== 'commands') return null;
      if (provider === 'codex') {
        const { pending, canCompact } = answer.outcome;
        return { outcome: 'commands', pending, commands: [], ...(canCompact ? { canCompact } : {}) };
      }
      return { outcome: 'commands', pending: answer.outcome.pending, commands: answer.outcome.commands };
    };
  });
  const skillRoot = $derived(thread?.row.id === id && program === 'codex' && runState === 'idle' && lineage == null &&
    thread.row.localTerminalCapable === true && thread.row.workspace?.kind === 'worktree' &&
    thread.row.workspace.top === thread.row.folder ? thread.row.folder : null);
  const onSkills = $derived.by((): CommandSearch | undefined => {
    const runner = live;
    const owner = id;
    const root = skillRoot;
    if (runner?.linked !== true || root === null) return undefined;
    return async () => {
      const answer = await runner.call({ call: 'commands', thread: owner });
      if (runner !== live || runner.linked !== true || owner !== id || root !== skillRoot || !answer.ok || answer.outcome.outcome !== 'commands') return null;
      return { ...answer.outcome, skills: scopedSkills(answer.outcome, root) };
    };
  });

  async function send(text: string, files?: readonly string[], skills?: readonly ChosenSkill[]) {
    const runner = live;
    const owner = id;
    if (runner === null) return NO_RUNNER;
    if (skills !== undefined && skills.length > 0) {
      const root = skillRoot;
      const catalog = await onSkills?.();
      if (runner !== live || runner.linked !== true || owner !== id || root !== skillRoot ||
          catalog === undefined || catalog === null || catalog.pending || skills.some((chosen) =>
        !catalog.skills?.some((entry) => entry.name === chosen.name && entry.path === chosen.path),
      )) return { ok: false, words: 'The selected skills are unavailable. Open the skill picker to select them again.' } as const;
    }
    return runner.call({ call: 'send', thread: owner, text, ...(files === undefined ? {} : { attachments: files }), ...(skills === undefined ? {} : { skills }) });
  }

  let composer = $state<Composer>();

  export function addContext(thread: string, context: DraftContext): boolean {
    return thread === id && composer?.addContext(thread, context) === true;
  }

  export function addReply(selection: VisualDraftSelection, source = id): boolean {
    if (thread?.row.id !== id || selection.source.thread !== source || live?.linked !== true) return false;
    return selection.kind === 'reply-image'
      ? composer?.addReplyImage(id, selection) === true
      : addContext(id, replyChartContext(selection));
  }

  // The runner's model lists (TH104): asked when the foot opens, and again at each change of the run's state while
  // its program has no list, because a program has a list only after its first thread started.
  $effect(() => {
    if (live === null || lineage != null) return;
    void runState;
    const known = program !== undefined && untrack(() => lists[program]) !== undefined;
    if (known) return;
    void live.call({ call: 'models' }).then((answer) => {
      if (answer.ok && answer.outcome.outcome === 'models') lists = answer.outcome.models;
    });
  });
</script>

<!--
  The foot of the chat column: the composer of the copy (stage 4), and over it the form of each question the program
  asks. The timeline shows a question as a line; T3's question panel docked on the composer is not built yet.
-->
<!-- T3's composer lane (03 B.1): 12 px at the sides, 48 px from 640 px wide, and a stack centred in the lane of the chat. -->
<div class="lane"><div class="foot">
  {#if thread !== null && live !== null}
    {#each questions as open (open.request)}
      <AskCard {open} program={programName(thread.row.program)} folder={folderName(thread.row.folder)} onAnswer={(request, answer) => live.call({ call: 'answer', thread: id, request, answer })} />
    {/each}
  {/if}
  {#if lineage != null}
    <p class="side">Read-only Side Chat</p>
    {#key id}<SourceTurn {lineage} {live} />{/key}
  {/if}
  {#if compactNotice?.thread === id}
    <p class="side" role={compactNotice.warning ? 'alert' : 'status'}>{compactNotice.words}</p>
  {/if}
  {#if links && live}
    {#each links.neighbours(id, live.threads) as link (link.row.id)}
      <button type="button" class="linked" onclick={() => links?.open(link.row.id)}>
        {link.source ? 'Back to' : 'Open continuation in'} {programName(link.row.program)} · {link.row.title || link.row.model}
      </button>
    {/each}
  {/if}
  {#if thread?.row.localModel && thread.row.id === id}
    {@const stats = codeStats(thread.row.usage, local?.facts(thread.row.model))}
    {#if stats}<p class="side">{stats}</p>{/if}
  {/if}
  {#if live !== null && thread?.row.signedOut && signsIn(thread.row.program)}
    {#key id}<SignedOutStop {live} thread={id} program={thread.row.program} onopen={(next) => links?.open(next)} />{/key}
  {:else}
  <Composer bind:this={composer}
    row={thread?.row ?? null}
    {sources}
    {onCommands}
    onCompact={canCompact ? compact : undefined}
    draft={id}
    {onSkills}
    onSend={send}
    onAttach={(act, thread) => live?.call({ ...act, thread }) ?? Promise.resolve(NO_RUNNER)}
    onInterrupt={() => live?.call({ call: 'interrupt', thread: id }) ?? Promise.resolve(NO_RUNNER)}
    onStop={() => live?.call({ call: 'stop', thread: id }) ?? Promise.resolve(NO_RUNNER)}
    onQueue={(act) => live?.call(queueAction(act, id)) ?? Promise.resolve(NO_RUNNER)}
    onSet={(change) => live?.call({ call: 'set', thread: id, ...change }) ?? Promise.resolve(NO_RUNNER)}
    models={program === undefined ? undefined : lists[program]}
    onFiles={(query, most) => live?.files(id, query, most) ?? Promise.resolve(NO_RUNNER)}
  />
  {/if}
</div></div>

<style>
  .linked {
    justify-self: start;
    max-inline-size: 100%;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    border: 0;
    background: none;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
    text-decoration: underline;
    cursor: pointer;
  }

  .side {
    margin: 0;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  /* T3 Code `ChatView.tsx:3705, 4008-4011`: 6 px over the composer and 1rem under it, 8 px and 1.25rem from 640 px, over the safe area. */
  .lane {
    padding: calc(var(--space-3) / 2) var(--space-3) calc(var(--space-4) + env(safe-area-inset-bottom));
  }

  @media (width >= 40rem) {
    .lane {
      padding: var(--space-2) var(--space-12) calc(var(--space-5) + env(safe-area-inset-bottom));
    }
  }

  .foot {
    display: grid;
    gap: var(--space-3);
    inline-size: 100%;
    max-inline-size: var(--code-lane);
    margin-inline: auto;
  }

  /* At double text size, leave the transcript and its return button room above the draft. */
  @media (height < 54rem) {
    @container code-workspace (width < 18rem) {
      .lane {
        padding: var(--return-gap) var(--space-1) calc(var(--return-gap) + env(safe-area-inset-bottom));
        --code-composer-pad-start: var(--space-1);
        --code-composer-pad-inline: var(--space-1);
        --code-composer-pad-end: var(--return-gap);
      }
      .foot { grid-template-columns: minmax(0, 1fr); }
      .foot :global(.code-editor-page) {
        min-block-size: calc(1lh + 2 * var(--code-composer-editor-pad));
        max-block-size: calc(2lh + 2 * var(--code-composer-editor-pad));
      }
    }
  }
</style>
