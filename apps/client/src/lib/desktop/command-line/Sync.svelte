<script lang="ts">
  import { tokenFor } from '$lib/access/listener/check';
  import { useHub } from '$lib/hub/context';
  import { capabilities } from '$lib/platform/platform';
  import { useCommandLineAdoption } from './adoption.svelte';
  import { startCommandLineSignIn, watchCommandLineSignOut } from './sign-in';

  const RETRY_DELAYS_MS = [1_000, 5_000, 15_000];
  const hub = useHub();
  const adoption = useCommandLineAdoption();
  const connected = $derived(hub.status.current.connection === 'connected');
  let signedIn = false;
  let signedOut = $state(false);
  let pending: Promise<boolean> | undefined;

  async function attempt(signal: AbortSignal): Promise<boolean> {
    if (pending !== undefined) return pending;
    const token = await tokenFor(hub.address, true, { fresh: true })(hub.address).catch(() => null);
    if (signal.aborted || signedOut || token === null) return false;
    pending = startCommandLineSignIn(hub.address, token);
    signedIn = await pending;
    pending = undefined;
    return signedIn;
  }

  $effect(() => {
    if (capabilities().commandLine) {
      return watchCommandLineSignOut(hub.address, () => { signedOut = true; });
    }
  });

  $effect(() => {
    if (adoption === undefined || !capabilities().commandLine) return;
    void adoption.retry;
    if (signedOut) {
      adoption.phase = 'signed-out';
      return;
    }
    if (!connected || signedIn) {
      adoption.phase = signedIn ? 'complete' : 'waiting';
      return;
    }

    const controller = new AbortController();
    let timer: ReturnType<typeof setTimeout> | undefined;
    adoption.phase = 'signing-in';

    async function next(index: number): Promise<void> {
      const accepted = await attempt(controller.signal);
      if (controller.signal.aborted || adoption === undefined) return;
      const delay = RETRY_DELAYS_MS[index];
      if (accepted || delay === undefined) {
        adoption.phase = accepted ? 'complete' : 'failed';
        return;
      }
      adoption.phase = 'retrying';
      timer = setTimeout(() => { void next(index + 1); }, delay);
    }

    void next(0);
    return () => {
      controller.abort();
      clearTimeout(timer);
    };
  });
</script>
