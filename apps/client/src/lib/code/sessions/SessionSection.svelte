<script lang="ts">
  import { ago } from '$lib/agent-threads/thread';
  import CodeIcon from '../icons/CodeIcon.svelte';
  import ProgramMark from '../icons/ProgramMark.svelte';
  import { sessionsState } from './context';
  import ImportDialog from './ImportDialog.svelte';
  import SessionSheet from './SessionSheet.svelte';
  import { botsState } from '../bots/context';
  import { sessionLine, sessionTitle } from './words';

  const sessions = sessionsState();
  const bots = botsState();

  /** The "+" opens the composer of a new session in the main column, where a bot or a thread showed (THR-293). */
  function compose(): void {
    if (sessions === undefined) return;
    bots?.close();
    sessions.composing = true;
  }
  // The read is optional: a page with no hub shows no section of sessions (THR-286).
  $effect(() => sessions?.watch());
</script>

<!--
  The sessions of the other computers that the person imported (THR-286): each is a row with its node on the second
  line. A row opens its content, which the hub reads from the node (THR-288). The two buttons open the sessions to
  import and the composer of a new session (R-770, THR-293).
-->
{#if sessions !== undefined && sessions.loaded}
  <li class="heading">
    <span>Sessions</span>
    <button type="button" class="tool" aria-label="Import a session of a computer" title="Import a session" onclick={() => (sessions.dialog = 'import')}><CodeIcon name="download" /></button>
    <button type="button" class="tool" aria-label="Start a session" title="Start a session" aria-pressed={sessions.composing} onclick={compose}><CodeIcon name="plus" /></button>
    <ImportDialog {sessions} />
    <SessionSheet {sessions} />
  </li>
  {#each sessions.imported as reference (reference.id)}
    {@const program = reference.program === 'codex' || reference.program === 'claude_code' ? reference.program : null}
    <li class="session" class:open={sessions.chosen === reference.id}>
      <button type="button" class="main" aria-current={sessions.chosen === reference.id ? 'true' : undefined} onclick={() => (sessions.chosen = reference.id)}>
        <span class="mark">{#if program !== null}<ProgramMark {program} />{:else}<CodeIcon name="message-square" />{/if}</span>
        <span class="one"><span class="name">{sessionTitle(reference)}</span><time class="end" datetime={reference.activityAt}>{ago(new Date(reference.activityAt), sessions.moment)}</time></span>
        <span class="two">{sessionLine(reference, sessions.nodes)}</span>
      </button>
    </li>
  {/each}
  {#if sessions.problem !== null && sessions.imported.length === 0}<li class="problem" role="status">The sessions are not read: {sessions.problem}</li>{/if}
{/if}

<style>
  li {
    list-style: none;
  }

  .heading {
    display: flex;
    align-items: center;
    padding: var(--space-2) var(--space-2) var(--space-1);
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
    font-weight: var(--weight-medium);
  }

  .heading span {
    margin-inline-end: auto;
  }

  .tool {
    display: grid;
    place-items: center;
    inline-size: var(--code-control-dense);
    block-size: var(--code-control-dense);
    padding: 0;
    border: 0;
    border-radius: var(--radius-md);
    background: none;
    color: var(--code-quiet-text);
    cursor: pointer;
  }

  .tool:hover {
    background: var(--surface-hover);
    color: var(--text);
  }

  .tool:focus-visible,
  .main:focus-visible {
    outline: none;
    box-shadow: inset 0 0 0 var(--border-focus) var(--focus-ring);
  }

  .session {
    padding-block: var(--border-focus);
  }

  .main {
    display: grid;
    grid-template-columns: var(--icon-sm) minmax(0, 1fr);
    column-gap: calc(var(--space-1) * 1.5);
    align-items: center;
    inline-size: 100%;
    margin: 0;
    padding: var(--code-card-pad-block) var(--code-row-pad-inline);
    border: 0;
    border-radius: var(--radius-md);
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .session:hover .main {
    background: var(--surface-hover);
  }

  .open .main {
    background: var(--surface-selected);
  }

  .mark {
    display: inline-flex;
    grid-row: 1 / 3;
    align-self: start;
    block-size: var(--space-5);
    align-items: center;
    color: var(--code-quiet-text);
  }

  .one {
    display: flex;
    align-items: center;
    gap: calc(var(--space-1) * 1.5);
    min-inline-size: 0;
    block-size: var(--space-5);
    font-size: var(--code-text-body);
  }

  .name,
  .two {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .two {
    grid-column: 2;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .end {
    flex: none;
    margin-inline-start: auto;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
    font-variant-numeric: tabular-nums;
  }

  .problem {
    padding: var(--space-1) var(--space-2);
    color: var(--status-down-text);
    font-size: var(--code-text-meta);
  }
</style>
