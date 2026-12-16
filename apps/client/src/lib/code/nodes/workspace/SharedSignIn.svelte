<script lang="ts">
  import CodeIcon from '$lib/code/icons/CodeIcon.svelte';
  import { onMount } from 'svelte';
  import { useHub } from '$lib/hub/context';
  import { botsApi, type HubSignIn, type SignInSource } from '../../bots/api';
  import { programName } from '$lib/agent-threads/thread';
  import type { Destination } from './phone';
  import type { RecoveryScope } from '../../mobile/remote/recovery';

  let { target, machines, scope, selected = $bindable(''), busy = $bindable(false) }: {
    target: Destination;
    machines: ReadonlyMap<string, string>;
    scope: RecoveryScope;
    selected: string;
    busy: boolean;
  } = $props();
  const api = botsApi(useHub());
  let sources = $state.raw<SignInSource[]>([]);
  let saved = $state.raw<HubSignIn>();
  let chosen = $state('');
  let error = $state('');
  const name = $derived(programName(target.program));
  const label = (id: string) => machines.get(id) ?? id;

  const preference = $derived('source:' + target.device + ':' + target.program);
  let live = false;

  function choose(id: string) {
    chosen = id;
    selected = id && id !== saved?.deviceId ? 'pending' : id;
    scope.saveDraft(preference, id || 'local');
    error = '';
  }

  onMount(() => {
    live = true;
    selected = '';
    busy = true;
    void Promise.all([api.sources(target.program), api.signIns()]).then(([list, copies]) => {
      if (!live) return;
      busy = false;
      if (!list.ok || !copies.ok) {
        error = 'Shared sign-ins are unavailable. You can still sign in on the node.';
        return;
      }
      sources = list.value.filter((s) => s.deviceId !== target.device && s.program === target.program
        && s.state === 'SIGNED_IN' && s.copy === 'PERMITTED');
      saved = copies.value.find((item) => item.program === target.program);
      const preferred = scope.draft(preference);
      if (preferred === 'local') return;
      if (preferred && !sources.some((s) => s.deviceId === preferred)) {
        error = 'The previous sign-in is unavailable. Check your choice before starting.';
        return;
      }
      if (preferred) choose(preferred);
      else if (saved && sources.some((s) => s.deviceId === saved?.deviceId)) {
        chosen = saved.deviceId;
        selected = chosen;
      } else if (sources.length === 1 && sources[0]) {
        chosen = sources[0].deviceId;
        selected = 'pending';
      }
    });
    return () => { live = false; busy = false; selected = ''; };
  });

  async function copy() {
    if (!chosen || busy) return;
    busy = true;
    error = '';
    try {
      if (!(await scope.authorize()).ok) { error = 'Check your Anima sign-in.'; return; }
      if (!live) return;
      const result = await api.copySignIn(target.program, chosen);
      if (!live) return;
      if (!result.ok) { error = result.error.message; return; }
      if (result.value.deviceId !== chosen || result.value.program !== target.program) {
        error = 'The sign-in source changed. Check it before starting.';
        return;
      }
      saved = result.value;
      selected = chosen;
    } finally { if (live) busy = false; }
  }
</script>

{#if sources.length}
  <label>{name} sign-in
    <span class="computer">
      <span aria-hidden="true">{chosen ? label(chosen) : 'Sign in on ' + target.name}</span>
      <CodeIcon name="chevron-down" />
      <select disabled={busy} aria-label="Sign-in source" value={chosen} onchange={(event) => choose(event.currentTarget.value)}>
      <option value="">Sign in on {target.name}</option>
      {#each sources as item (item.deviceId)}
        <option value={item.deviceId}>Use {label(item.deviceId)}</option>
      {/each}
      </select>
    </span>
  </label>
  {#if chosen && selected === 'pending'}
    <small>{saved ? 'Replace the hub’s current copy' : 'Save an encrypted copy on the hub'} for all its {name} sessions and bots.</small>
    <button type="button" class="node-secondary" disabled={busy} onclick={copy}>Share from {label(chosen)}</button>
  {/if}
  {#if chosen}
    <small>Programs in this private workspace on {target.name} can use your {name} sign-in from {label(chosen)} until you stop the workspace.</small>
  {/if}
{:else if busy}
  <small>Checking shared sign-ins…</small>
{/if}
{#if error}<p role="alert">{error}</p>{/if}
