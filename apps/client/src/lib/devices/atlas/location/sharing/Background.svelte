<script lang="ts">
  import { backgroundConsent } from '$lib/desktop/daemon/location/position';

  let { origin, device }: { origin: string; device: string } = $props();
  let allowed = $state(false);
  let failed = $state(false);
  let busy = $state(true);

  $effect(() => {
    let active = true;
    busy = true;
    allowed = false;
    void backgroundConsent(origin, device).then((value) => {
      if (active) { allowed = value; failed = false; }
    }, () => { if (active) failed = true; }).finally(() => { if (active) busy = false; });
    return () => { active = false; };
  });

  async function change(): Promise<void> {
    busy = true;
    try {
      allowed = await backgroundConsent(origin, device, !allowed);
      failed = false;
    } catch {
      failed = true;
    } finally {
      busy = false;
    }
  }
</script>

<label><input type="checkbox" checked={allowed} disabled={busy}
  onchange={(event) => { event.currentTarget.checked = allowed; void change(); }} />
  Allow approximate location even when Anima is closed
</label>
<span>The daemon uses the cloud region or checks the public IP with IP Guide every three minutes. A VPN can move the estimate.</span>
{#if failed}<span role="alert">Could not confirm background sharing with the daemon.</span>{/if}
