<script lang="ts">
  import { resolve } from '$app/paths';
  import type { SetupStep } from './steps';

  /** H69 and H224: one setup step of a machine in words, with the link to the existing settings where its owner acts. */
  const { step }: { step: SetupStep } = $props();
</script>

{step.owner} · {#if step.path === null}{step.action}{:else}<a href={resolve(step.path)}>{step.action}</a>{/if}{step.then}

<style>
  a { color: var(--accent); }
</style>
