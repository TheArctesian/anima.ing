<script lang="ts">
  import type { DeviceCheck } from '$lib/checks/api';
  import { statusLabel } from '$lib/devices/card/card';
  import Icon from '$lib/icons/Icon.svelte';
  import { checkValue } from './phone';

  const { checks }: { checks: readonly DeviceCheck[] } = $props();
</script>

<!-- The check summary in the Overview in the phone layout (mockup 5): a check keeps its status even when a measurement is available. -->
{#if checks.length > 0}
  <section class="overview-card" aria-labelledby="phone-checks">
    <h2 id="phone-checks" class="overview-card-title"><Icon name="carbon:task-complete" />Check readings</h2>
    <ul class="phone-device-checks">
      {#each checks as check (check.id)}
        {@const state = check.paused ? 'Paused' : statusLabel(check.status)}
        {@const value = check.paused ? state : checkValue(check)}
        <li>
          <span class="dot {check.paused ? 'unknown' : check.status.toLowerCase()}" aria-hidden="true"></span>
          <span class="name">{check.name}</span>
          <span class="reading" class:warn={!check.paused && check.status === 'DEGRADED'} class:bad={!check.paused && check.status === 'DOWN'}>
            {#if value !== state}<span>{state}</span>{/if}
            <span class="value">{value}</span>
          </span>
        </li>
      {/each}
    </ul>
  </section>
{/if}
