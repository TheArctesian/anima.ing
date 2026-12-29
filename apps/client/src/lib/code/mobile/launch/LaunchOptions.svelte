<script lang="ts">
  import { tick } from 'svelte';
  import Modal from '$lib/forms/modal/Modal.svelte';
  import DesktopWorkspace from '../setup/DesktopWorkspace.svelte';
  import WorkspaceOptions from '../setup/WorkspaceOptions.svelte';
  import Computers from '../setup/Computers.svelte';
  import TargetPicker from '../setup/TargetPicker.svelte';
  import type { StartTarget } from '../api';
  import type { RecoveryScope } from '../remote/recovery';
  import FormButton from '$lib/forms/FormButton.svelte';
  import type { Mode } from '$lib/agent-threads/live/run';
  import { dedicated, targetKey } from './targets';

  const accessId = $props.id();
  let accessSelect = $state<HTMLSelectElement>();
  let { choosing = $bindable(), selected = $bindable(), hubTarget = $bindable(), access = $bindable(), prepareProject,
    setup, onnodes, targets, machines, scope, locked, fetching, failure, loadTargets }: {
    choosing: boolean; selected: StartTarget | null; access: Mode | ''; prepareProject: (target: StartTarget, name: string, instruction: string) => void;
    hubTarget: { project: string; program: StartTarget['program']; persistWorkspace?: true } | null;
    setup: boolean; onnodes?: (() => void) | undefined; targets: readonly StartTarget[];
    machines: ReadonlyMap<string, string>; scope: RecoveryScope; locked: boolean;
    fetching: boolean; failure: string; loadTargets: () => Promise<void>;
  } = $props();
</script>

    <Modal open={choosing} title={setup ? 'Choose workspace' : 'Project & agent'} onClose={() => { choosing = false; }} dismissible solid reflow>
      <div class="remote-control code-project setup-fields">

      <WorkspaceOptions onnodes={onnodes ? () => { choosing = false; onnodes?.(); } : undefined} disabled={locked || fetching || scope.files.files.length > 0} choose={(project, program, keep) => {
        selected = null;
        hubTarget = keep ? { project, program, persistWorkspace: true } : { project, program };
        access = 'ask';
        choosing = false;
      }} />
      {#if !fetching}<Computers refresh={loadTargets} {targets} expanded={setup} />{/if}
      {#if targets.length > 0}
        <TargetPicker {targets} {machines} {selected} disabled={locked || fetching || scope.files.files.length > 0} choose={(target, pointer) => {
          hubTarget = null;
          if (selected !== target) access = dedicated(target) ? 'ask' : '';
          selected = target;
          scope.rememberTarget(targetKey(target));
          if (pointer && !access) {
            void tick().then(() => {
              if (choosing && selected === target && !access) accessSelect?.scrollIntoView({ block: 'nearest' });
            });
          }
        }} />
      {#if !hubTarget}
      {#if !selected || !dedicated(selected)}
      <div class="access">
        <div class="access-heading">
          <label for={accessId}>Requested access</label>
          {#if selected}
            <bdi id="{accessId}-machine">{machines.get(selected.device) ?? selected.device}</bdi>
          {/if}
        </div>
        <select id={accessId} aria-describedby={selected ? accessId + '-machine' : undefined}
          bind:this={accessSelect} bind:value={access} disabled={locked || selected === null || fetching}>
          <option value="">Choose access</option>
          <option value="ask">Supervised</option>
          <option value="accept_edits">Accept edits</option>
          {#if selected?.program === 'claude_code'}<option value="plan">Plan</option>{/if}
          <option value="full_access">Full access</option>
        </select>
      </div>
      {#if access === 'full_access'}
        <p class="remote-note">The agent can run commands without asking. Anima does not stop what it does with the computer’s tools.</p>
      {/if}
      {/if}
      {#if selected && dedicated(selected)}
        {#key targetKey(selected)}
          <DesktopWorkspace disabled={locked || fetching || scope.files.files.length > 0} prepare={(name, instruction) => {
            if (!selected) return;
            prepareProject(selected, name, instruction);
            choosing = false;
          }} />
        {/key}
      {/if}
      {/if}
      {:else if fetching}
        <p role="status">Looking for shared projects…</p>
      {:else}
        <p role="status">{failure || 'No desktop is offering a folder right now. Check that Code is enabled on the computer.'}</p>
      {/if}
      </div>
      {#snippet footer()}
        <div class="code-project setup-fields picker-footer">
          <div class="remote-actions">
            {#if !setup}<FormButton size="lg" reflow disabled={fetching || (!hubTarget && selected === null) || access === ''} onclick={() => { choosing = false; }}>Done</FormButton>{/if}
            <FormButton size="lg" reflow tone="ghost" disabled={locked || fetching || scope.files.files.length > 0} onclick={() => { void loadTargets(); }}>Refresh targets</FormButton>
          </div>
        </div>
      {/snippet}
    </Modal>


<style>
  .setup-fields { margin: 0; padding: 0; border: 0; background: transparent; }
  .access { padding-block-end: var(--space-2); }
  .access-heading {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-1) var(--space-2);
    margin-block-end: var(--space-2);
    font-size: var(--text-sm);
  }
  .access-heading bdi { color: var(--accent); font-weight: var(--weight-medium); }
  select { scroll-margin-block-end: var(--space-2); }

  .picker-footer {
    container-type: inline-size;
    inline-size: 100%;
    min-inline-size: 0;
  }

  /* Leave room for both words of “Refresh targets” at enlarged text sizes. */
  @container (width < 14rem) {
    .picker-footer .remote-actions :global(button) { padding-inline: var(--space-1); }
    .picker-footer .remote-actions :global(button:first-child:not(:only-child)) { flex: none; }
  }
</style>
