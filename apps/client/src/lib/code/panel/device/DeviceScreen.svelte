<script lang="ts">
  import { onMount } from 'svelte';
  import FormButton from '$lib/forms/FormButton.svelte';
  import { useHub } from '$lib/hub/context';
  import { simulatorApi, type DeviceLease } from '../../devices/api';
  import { viewScreen, type Status } from './screen';

  let { lease }: { lease: DeviceLease } = $props();
  const hub = useHub();
  const api = simulatorApi(hub);
  let canvas: HTMLCanvasElement;
  let stop: (() => void) | undefined;
  let revision = 0;
  let status = $state<Status | 'unsupported'>('connecting');

  onMount(() => {
    document.addEventListener('visibilitychange', onVisibility);
    onVisibility();
    return () => {
      document.removeEventListener('visibilitychange', onVisibility);
      disconnect();
    };
  });

  function disconnect(): void {
    revision += 1;
    stop?.();
    stop = undefined;
  }

  function onVisibility(): void {
    if (document.hidden) disconnect();
    else void connect();
  }

  async function connect(): Promise<void> {
    disconnect();
    if (typeof VideoDecoder === 'undefined' || typeof EncodedVideoChunk === 'undefined') {
      status = 'unsupported';
      return;
    }
    const attempt = revision;
    status = 'connecting';
    const result = await api.openScreen(lease);
    if (attempt !== revision || document.hidden) return;
    if (!result.ok) {
      status = 'unavailable';
      return;
    }
    stop = viewScreen(hub.address.origin, result.value.openDeviceLeaseScreen, lease.generation, {
      canvas,
      changed: (next) => { if (attempt === revision) status = next; },
    });
    if (stop === undefined) status = 'unavailable';
  }
</script>

<section class="device-screen" aria-label="Read-only device screen">
  <canvas bind:this={canvas} class:visible={status === 'live'} aria-label="Live device image"></canvas>
  {#if status === 'connecting'}
    <p role="status">Connecting to the device screen…</p>
  {:else if status === 'unsupported'}
    <p role="status">This window does not support the device video format.</p>
  {:else if status === 'ended' || status === 'unavailable'}
    <p role="status">{status === 'ended' ? 'The device screen disconnected.' : 'The device screen is unavailable.'}</p>
    <FormButton size="sm" onclick={() => void connect()}>Retry screen</FormButton>
  {/if}
</section>

<style>
  .device-screen {
    display: grid;
    gap: var(--space-2);
    justify-items: start;
    min-inline-size: 0;
  }

  p {
    margin: 0;
    color: var(--text-secondary);
  }

  canvas {
    display: none;
    max-inline-size: 100%;
    max-block-size: min(56vh, 48rem);
    object-fit: contain;
    justify-self: center;
  }

  .visible { display: block; }
</style>
