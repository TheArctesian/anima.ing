<script lang="ts">
  import Odometer from '$lib/motion/odometer/Odometer.svelte';
  import CopyText from '$lib/forms/copy/CopyText.svelte';
  import QrCode from '$lib/qr/QrCode.svelte';
  import type { LinkInvite } from './api';
  import { countdownText, secondsLeft } from './devices';

  interface Props {
    /** The invite. Its text is drawn and copied only: never logged, put in an attribute or announced (LOG-007). */
    invite: LinkInvite;
    name: string;
    now: Date;
  }

  const { invite, name, now }: Props = $props();
  const left = $derived(secondsLeft(invite.expiresAt, now));
</script>

<!-- An expired invite is not shown at all: neither its code nor its text (security review S-9). -->
<div class="invite">
  {#if left > 0}
    <div class="pair">
      <QrCode text={invite.invite} label={name === '' ? 'Device enrollment invite' : `Invite for ${name}`} />
      <div class="side">
        {#if name}<p class="name">{name}</p>{/if}
        <p>Open Anima.ing on the device you’re adding and choose <strong>Scan enrollment QR</strong>. You can also paste the key. It works once.</p>
        <!-- Not a live region: a countdown read out every second would drown the page. -->
        <p class="left">Expires in <time datetime={invite.expiresAt}><Odometer value={countdownText(left)} /></time></p>
      </div>
    </div>
    <CopyText label="Invite" text={invite.invite} />
  {:else}
    <p class="left">Expired. Make another.</p>
  {/if}
</div>

<style>
  /* Keep the QR quiet zone intact even after scrolling back from Copy. */
  :global(.surface[role="dialog"] > .body):has(.invite) { mask-image: none; }

  .name { font-weight: var(--weight-medium); }

  .invite {
    container-type: inline-size;
    grid-template-columns: minmax(0, 1fr);
    min-inline-size: 0;
    overflow-wrap: anywhere;
    display: grid;
    gap: var(--space-3);
  }

  .pair {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    gap: var(--space-4);
    align-items: center;
  }

  .pair :global(.qr) {
    /* Whole pixels per module keep WebKit from clipping narrow lines. */
    max-inline-size: min(100%, 50dvh);
    inline-size: round(down, min(100cqi, 50dvh, calc(var(--space-16) * 3.5)), var(--qr-step));
    min-inline-size: min(100%, 50dvh, var(--qr-step));
    block-size: auto;
    aspect-ratio: 1;
    justify-self: center;
  }

  @container (width < 26rem) {
    .pair {
      grid-template-columns: minmax(0, 1fr);
      gap: var(--space-3);
    }
  }

  @container (width < 19rem) {
    .invite :global(.copy .row) { flex-direction: column; }
    .invite :global(.copy .text) { flex: none; inline-size: 100%; box-sizing: border-box; }
  }

  .side {
    display: grid;
    gap: var(--space-2);
  }

  p {
    margin: 0;
    line-height: var(--leading-normal);
  }

  .left {
    color: var(--text-secondary);
    font-size: var(--text-sm);
    font-variant-numeric: tabular-nums;
  }
</style>
