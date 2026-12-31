import { watchSummary } from '$lib/code/mobile/live.svelte';
import type { Hub } from '$lib/hub/hub';
import { phoneLayout } from '$lib/nav/phone/layout.svelte';
import { attention, type Attention } from './attention';

export function phoneAttention(hub: Hub) {
  let data = $state.raw<Attention>();
  $effect(() => {
    if (!phoneLayout()) return;
    let active = true;
    let busy = false;
    async function refresh(): Promise<void> {
      if (busy || document.visibilityState !== 'visible') return;
      busy = true;
      try {
        const next = await attention(hub, () => active);
        if (active) data = next;
      } finally {
        busy = false;
      }
    }
    void refresh();
    const stop = watchSummary(() => { void refresh(); });
    return () => {
      active = false;
      data = undefined;
      stop();
    };
  });
  return () => data;
}
