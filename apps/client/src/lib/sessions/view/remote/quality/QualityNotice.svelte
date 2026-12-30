<script lang="ts">
  import Toast from '$lib/nav/notices/Toast.svelte';
  import { HIDE_CHECKS, relayedChecks, USE_LOW, WHAT_TO_CHECK } from './notices';
  import type { SessionQuality } from './quality.svelte';
  import { qualityOnScreen } from './shown.svelte';

  /** The notice of the session on screen: "connection unstable" (RA-070) or the relayed path (TRL-005). */
  const quality = $derived(qualityOnScreen.current);
  const notice = $derived(quality?.notice);
  const offerChecks = $derived(notice?.kind === 'relayed' || notice?.offerChecks === true);
  /** The session whose checks are open, so that another session starts with them closed. */
  let checked: SessionQuality | undefined = $state.raw();
  const checking = $derived(offerChecks && checked === quality);

  function useLow() {
    quality?.useLow();
    quality?.close();
  }

  const action = $derived.by(() => {
    if (offerChecks) return { label: checking ? HIDE_CHECKS : WHAT_TO_CHECK, run: () => { checked = checking ? undefined : quality; } };
    return notice?.kind === 'unstable' && notice.offerLow ? { label: USE_LOW, run: useLow } : undefined;
  });
</script>

<Toast
  tone="warning"
  title={notice?.title ?? null}
  {action}
  dismiss={() => {
    checked = undefined;
    quality?.close();
  }}
>
  <span>{notice?.line}</span>
  {#if checking}
    <ul aria-label={WHAT_TO_CHECK}>
      {#each relayedChecks(quality?.route) as check (check)}<li>{check}</li>{/each}
    </ul>
  {/if}
</Toast>

<style>
  ul {
    margin: var(--space-1) 0 0;
    padding-inline-start: var(--space-4);
  }
</style>
