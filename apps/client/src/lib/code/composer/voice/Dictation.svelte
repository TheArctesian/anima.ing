<script module lang="ts">
  export { appendDictation } from './voice';
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import { CAN } from '../draft';
  import MicButton from './MicButton.svelte';
  import RecordingPill from './RecordingPill.svelte';
  import { hasVoiceShell, voiceAction, type VoiceStatus } from './native';
  import { BARS, type VoicePhase } from './voice';

  interface Props {
    onDraft: (text: string) => void;
    onProblem: (reason: string) => void;
  }

  const { onDraft, onProblem }: Props = $props();
  let host: HTMLSpanElement | undefined = $state();
  let available = $state(false);
  let phase = $state<VoicePhase | null>(null);
  let seconds = $state(0);
  let levels = $state<number[]>([]);
  let session: string | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let started: number | null = null;
  let finishing = false;

  onMount(() => {
    let disposed = false;
    if (hasVoiceShell()) {
      void voiceAction('probe').then((result) => {
        if (!disposed) available = result.state === 'idle';
      }).catch(() => undefined);
    }
    return () => {
      disposed = true;
      cancel();
    };
  });

  function reset(): void {
    clearTimeout(timer);
    session = null;
    started = null;
    finishing = false;
    phase = null;
    seconds = 0;
    levels = [];
  }

  function cancel(): void {
    const id = session;
    reset();
    if (id !== null) void voiceAction('cancel', id).catch(() => undefined);
  }

  function update(id: string, status: VoiceStatus): void {
    switch (status.state) {
      case 'preparing':
      case 'transcribing':
      case 'ready':
        phase = status.state;
        break;
      case 'recording':
        phase = 'recording';
        started ??= performance.now();
        levels = [...levels.slice(1 - BARS), Number.isFinite(status.level) ? status.level : 0];
        seconds = Math.floor((performance.now() - started) / 1000);
        break;
      case 'done':
        reset();
        if (status.text.trim() === '') onProblem('No speech was recognized.');
        else onDraft(status.text);
        return;
      default:
        cancel();
        if (status.state === 'failed') onProblem(status.reason);
        else if (status.state === 'busy') onProblem('Finish or cancel voice input in the other composer.');
        else if (status.state === 'unavailable') onProblem('On-device voice input is unavailable for the system language.');
        else onProblem('The voice recording ended.');
        return;
    }
    timer = setTimeout(() => void ask(id, 'read'), 250);
  }

  async function ask(id: string, action: 'start' | 'read' | 'finish'): Promise<void> {
    try {
      const status = await voiceAction(action, id);
      if (id === session) update(id, status);
    } catch {
      if (id !== session) return;
      cancel();
      onProblem('The desktop voice service did not respond.');
    }
  }

  function toggle(): void {
    if (session === null) {
      if (!available) return;
      session = crypto.randomUUID();
      phase = 'preparing';
      void ask(session, 'start');
    } else if (!finishing && (phase === 'recording' || phase === 'ready')) {
      finishing = true;
      phase = 'transcribing';
      clearTimeout(timer);
      void ask(session, 'finish');
    }
  }

  function key(event: KeyboardEvent): void {
    if (event.defaultPrevented || event.isComposing || event.repeat || event.altKey || !available) return;
    if (!event.metaKey || !event.shiftKey || event.code !== 'KeyD') return;
    const form = host?.closest('form');
    if (form === null || form === undefined || !form.contains(document.activeElement)) return;
    event.preventDefault();
    toggle();
  }

  function visibility(): void {
    if (document.visibilityState === 'hidden') cancel();
  }
</script>

<svelte:window onkeydown={key} onpagehide={cancel} />
<svelte:document onvisibilitychange={visibility} />

<span class="dictation" bind:this={host}>
  {#if phase !== null}
    <RecordingPill {phase} {seconds} {levels} onCancel={cancel} onFinish={toggle} />
  {:else if available}
    <MicButton can={CAN} onStart={toggle} />
  {/if}
</span>

<style>
  .dictation {
    display: contents;
  }
</style>
