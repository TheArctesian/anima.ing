<script lang="ts">
  import ProgramMark from '../icons/ProgramMark.svelte';
  import CodeIcon from '../icons/CodeIcon.svelte';
  import ComposerChoice from './mobile/ComposerChoice.svelte';

  type Agent = 'codex' | 'claude_code';
  interface Props {
    phone: boolean;
    activeProgram: Agent;
    provider: Agent;
    mode: 'full_access' | 'accept_edits' | 'ask';
    resumed: boolean;
    continuing: boolean;
    projectPreset: boolean;
    sending: boolean;
    busy: boolean;
    canSend: boolean;
  }
  let {
    phone, activeProgram, provider = $bindable(), mode = $bindable(),
    resumed, continuing, projectPreset, sending, busy, canSend,
  }: Props = $props();

  const fixedProgram = $derived(projectPreset || (resumed && (phone || continuing)));
  const action = $derived(busy ? 'Sending…' : resumed ? 'Send' : phone ? 'Start' : 'Start session');
</script>

{#if !phone || fixedProgram}<ProgramMark program={activeProgram} />{/if}
{#if fixedProgram}
  <span>{activeProgram === 'codex' ? 'Codex' : 'Claude'}</span>
{:else}
  <ComposerChoice {phone} label="Agent program" bind:value={provider} disabled={resumed || sending}
    choices={{ codex: 'Codex', claude_code: 'Claude' }} />
{/if}
<!-- A resumed session reports its agent but not the permissions it started with. -->
{#if !projectPreset && !(phone && resumed)}
  <ComposerChoice {phone} label="Agent permissions" bind:value={mode} disabled={resumed || sending}
    choices={{ full_access: 'Full access', accept_edits: 'Accept edits', ask: 'Ask first' }} />
{/if}
<button type="submit" class="node-primary" disabled={!canSend} aria-label={phone ? action : undefined}>
  {#if phone && !busy}<CodeIcon name="arrow-up" size="lg" />{:else}{action}{/if}
</button>
