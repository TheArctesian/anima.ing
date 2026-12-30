<script lang="ts">
  import ApprovalText from './ApprovalText.svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import CodeIcon from '../icons/CodeIcon.svelte';
  import Menu from '../kit/Menu.svelte';
  import type { MenuEntry } from '../kit/menu';
  import { APPROVAL_LOOKS, DEFAULT_MORE, PROCESS_GONE, visibleApprovalText, type ApprovalKind } from './approval';

  interface Props {
    kind: ApprovalKind;
    /** The thing to approve: the command, the path, the permission. */
    detail: string;
    /** The app that asks, for an app permission or access. */
    app?: string;
    reason?: string;
    machine?: string;
    folder?: string;
    tool?: string;
    patch?: string;
    /** The agent's own answers past Decline and Approve; the default is Cancel and "Always allow this session". */
    more?: readonly MenuEntry[];
    /** An answer is on its way, or this viewer cannot answer: every answer is disabled. */
    locked?: boolean;
    /** The agent's process has stopped, so no answer can reach it. */
    gone?: boolean;
    /** The answer: "decline", "accept", or the id of a choice in the "More" menu. */
    onDecide: (decision: string) => void;
  }

  const { kind, detail, app, reason, machine, folder, tool, patch, more = DEFAULT_MORE, locked = false, gone = false, onDecide }: Props = $props();
  const look = $derived(APPROVAL_LOOKS[kind]);
  /** What the detail is, for a screen reader. */
  const DETAIL_NAMES: Readonly<Record<ApprovalKind, string>> = {
    command: 'Command',
    'file-change': 'File',
    'file-read': 'File',
    permission: 'Permission',
    'app-access': 'Access',
  };
</script>

<!--
  An approval is a row of the work log at the place of the tool call, not a card (03 section A.10). Approve is the
  row's one primary button (decision D13); Decline is a secondary button beside it.
-->
<div class="approval" role="group" aria-label={look.name}>
  <div class="line">
    <span class="slot"><CodeIcon name={look.icon} /></span>
    <ApprovalText label={DETAIL_NAMES[kind]} text={detail.trim() === '' ? look.name : detail} />
  </div>
  <div class="under">
    {#if machine || folder || tool}
      <dl class="context">
        {#if machine}<dt>Machine</dt><dd>{visibleApprovalText(machine)}</dd>{/if}
        {#if folder}<dt>Folder</dt><dd>{visibleApprovalText(folder)}</dd>{/if}
        {#if tool}<dt>Tool</dt><dd>{visibleApprovalText(tool)}</dd>{/if}
      </dl>
    {/if}
    {#if app !== undefined}<span class="quiet">{visibleApprovalText(app)}</span>{/if}
    {#if reason !== undefined}<span class="quiet">{visibleApprovalText(reason)}</span>{/if}
    {#if patch !== undefined}
      <span class="quiet">Patch</span>
      <ApprovalText label="Patch" text={patch} patch />
    {/if}
    <div class="answers">
      <span class="waiting"><CodeIcon name="shield" />Waiting for approval</span>
      {#if gone}
        <span class="waiting">{PROCESS_GONE}</span>
      {:else}
        <FormButton size="sm" disabled={locked} onclick={() => { onDecide('decline'); }}>Decline</FormButton>
        <FormButton size="sm" tone="primary" disabled={locked} onclick={() => { onDecide('accept'); }}>Approve</FormButton>
        <Menu label="More approval options" face={{ icon: 'ellipsis' }} entries={more} side={{ side: 'above', align: 'end' }} disabled={locked} onChoose={onDecide} />
      {/if}
    </div>
  </div>
</div>

<style>
  .approval {
    display: grid;
    gap: var(--space-2);
    padding-block: var(--space-1);
    color: var(--text);
  }

  /* Fidelity 17: the icon in the 24 px slot of the work log with a 6 px gap, so the detail starts 32 px in. */
  .line {
    display: flex;
    align-items: flex-start;
    gap: 0.375rem;
  }

  .slot {
    display: inline-flex;
    flex: none;
    justify-content: center;
    inline-size: var(--space-6);
    padding-block-start: 2px;
    color: var(--code-quiet-text);
  }

  .under {
    display: grid;
    gap: var(--space-1);
    padding-inline-start: calc(var(--space-6) + 0.375rem);
  }

  .context {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    gap: var(--space-1) var(--space-2);
    margin: 0;
    font-size: var(--code-text-meta);
  }

  dt {
    color: var(--code-quiet-text);
  }

  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .quiet {
    overflow-wrap: anywhere;
    color: var(--code-quiet-text);
    font-size: var(--code-text-meta);
  }

  .answers {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-2);
  }

  .waiting {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    margin-inline-end: var(--space-2);
    color: var(--status-degraded-text);
    font-size: var(--code-text-meta);
  }

  @media (any-pointer: coarse), (width < 40rem) {
    .approval {
      --control-sm: var(--target-min-touch);
      --code-control-dense: var(--target-min-touch);
      --code-menu-item: var(--target-min-touch);
    }

    .waiting { flex-basis: 100%; }
  }
</style>
