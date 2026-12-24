<script lang="ts">
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';
  import { onMount } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import { botsApi, type SignInSource } from '../../bots/api';
  import { programName } from '$lib/agent-threads/thread';
  import type { Destination } from './phone';
  import type { RecoveryScope } from '../../mobile/remote/recovery';

  let { native = false, target, machines, scope, selected = $bindable<string | null>(null), busy = $bindable(false) }: {
    native?: boolean; target: Destination;
    machines: ReadonlyMap<string, string>;
    scope: RecoveryScope;
    selected: string | null;
    busy: boolean;
  } = $props();
  const api = botsApi(useHub());
  let sources = $state.raw<SignInSource[]>([]);
  let chosen = $state('');
  let error = $state('');
  const name = $derived(programName(target.program));
  const label = (id: string) => machines.get(id) ?? 'Computer · ' + id.slice(-6);

  const preference = $derived('source:' + target.device + ':' + target.program);
  let live = false;

  function choose(id: string) {
    chosen = id;
    selected = id;
    if (!native) scope.saveDraft(preference, id || 'local');
    error = '';
  }

  async function refresh() {
    busy = true;
    error = '';
    selected = null;
    const list = await api.sources(target.program);
    if (!live) return;
    busy = false;
    const preferred = scope.draft(preference);
    sources = list.ok ? list.value.filter((s) => s.deviceId !== target.device && s.program === target.program
      && s.state === 'SIGNED_IN' && s.copy === 'PERMITTED') : [];
    if (native || preferred === 'local') choose('');
    else if (!list.ok) error = 'Cannot check shared sign-ins. Retry or choose a sign-in on this computer.';
    else if (preferred && !sources.some((s) => s.deviceId === preferred)) {
      error = 'The saved sign-in is unavailable. Choosing another sign-in opens a separate workspace.';
    } else if (preferred) choose(preferred);
    else if (sources[0]) choose(sources[0].deviceId);
    else choose('');
  }

  onMount(() => {
    live = true;
    void refresh();
    return () => { live = false; busy = false; };
  });

</script>

{#if sources.length || error}
  <label>{name} sign-in
    <span class="computer">
      <span aria-hidden="true">{error ? 'Choose a sign-in' : chosen ? label(chosen) : 'Sign in on ' + target.name}</span>
      <CodeIcon name="chevron-down" />
      <select disabled={busy} aria-label="Sign-in source" value={error ? 'missing' : chosen} onchange={(event) => choose(event.currentTarget.value)}>
      {#if error}<option value="missing" disabled>Choose a sign-in</option>{/if}
      <option value="">Sign in on {target.name}</option>
      {#each sources as item (item.deviceId)}
        <option value={item.deviceId}>Use {label(item.deviceId)}</option>
      {/each}
      </select>
    </span>
  </label>
  {#if chosen && !error}
    <small>{native ? 'Shares a temporary sign-in with this computer for up to 8 hours. Keep the source online.' : 'Renew within 8 hours. Other programs may keep access until the workspace stops.'}</small>
  {/if}
{:else if busy}
  <small>Checking shared sign-ins…</small>
{/if}
{#if error}
  <small role="alert">{error}</small>
  <button type="button" class="computer" onclick={() => void refresh()}>Retry sign-in check</button>
{/if}

<style>
  label { display: grid; min-inline-size: 0; gap: var(--space-2); overflow-wrap: anywhere; }
  .computer { position: relative; display: grid; grid-template-columns: minmax(0, 1fr) auto; align-items: center; gap: var(--space-2); min-block-size: var(--target-min-touch); border-radius: var(--radius-md); background: var(--surface-raised); padding: var(--space-2) var(--space-3); }
  .computer select { position: absolute; inset: 0; opacity: 0; inline-size: 100%; block-size: 100%; cursor: pointer; }
  .computer:focus-within { outline: var(--border-thin) solid var(--accent); }
</style>
