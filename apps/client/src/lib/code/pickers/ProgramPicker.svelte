<script lang="ts">
  import { programName } from '$lib/agent-threads/thread';
  import type { AgentThreadLaunchProgram } from '$lib/hub/generated/graphql';
  import CodeIcon from '../icons/CodeIcon.svelte';
  import { PROGRAM_ICONS } from '../icons/program';
  import ChipPicker from './ChipPicker.svelte';
  import './options.css';

  interface Props {
    value: AgentThreadLaunchProgram;
    onChoose: (program: AgentThreadLaunchProgram) => void;
    open?: boolean;
  }

  let { value, onChoose, open = $bindable(false) }: Props = $props();
  const PROGRAMS: readonly AgentThreadLaunchProgram[] = ['claude_code', 'codex'];
</script>

{#snippet lead()}<CodeIcon name={PROGRAM_ICONS[value]} />{/snippet}

<!-- The program of a bot (THR-261): Claude Code or Codex, by its mark. -->
<ChipPicker label="Program" value={programName(value)} {lead} width={3.5} bind:open>
  {#snippet panel(close)}
    <div class="pick-list" role="listbox" aria-label="Program">
      {#each PROGRAMS as program (program)}
        <button type="button" class="pick-option" role="option" tabindex="-1" aria-selected={program === value} onclick={() => { onChoose(program); close(true); }}>
          <span class="pick-mark"><CodeIcon name={PROGRAM_ICONS[program]} /></span>
          <span class="pick-name">{programName(program)}</span>
          {#if program === value}<span class="pick-check"><CodeIcon name="check" /></span>{/if}
        </button>
      {/each}
    </div>
  {/snippet}
</ChipPicker>
