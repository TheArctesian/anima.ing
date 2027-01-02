<script lang="ts">
  import type { AgentThreadLaunchProgram } from '../bots/api';
  import CodeIcon from '../icons/CodeIcon.svelte';
  import ChipPicker from '../pickers/ChipPicker.svelte';
  import AccountFix from './AccountFix.svelte';
  import AccountList from './AccountList.svelte';
  import { accountFor, type AgentAccount, needsSignIn, type Wanted, wantedOf } from './choice';
  import type { AccountMenu } from './menu.svelte';

  interface Props {
    menu: AccountMenu;
    program: AgentThreadLaunchProgram;
    held: readonly AgentAccount[];
    wanted: Wanted;
    nodes: ReadonlyMap<string, string>;
    onpick: (wanted: Wanted) => void;
    /** A repaired account becomes the choice. False where a pick changes more than a draft. */
    takes?: boolean;
    /** A full row of a phone form. */
    row?: boolean;
    invalid?: boolean;
    disabled?: boolean;
  }

  const { menu, program, held, wanted, nodes, onpick, takes = true, row = false, invalid = false, disabled = false }: Props = $props();
  const chosen = $derived(accountFor(held, wanted));

  $effect(() => { if (!menu.open) menu.leave(); });
  // A change of the program leaves no step of the other one open.
  $effect(() => {
    void program;
    menu.open = false;
  });

  function fixed(account: AgentAccount, close: (back: boolean) => void): void {
    if (!takes && account.id !== chosen?.id) {
      menu.leave();
      return;
    }
    if (account.id !== chosen?.id) onpick(wantedOf(account));
    close(true);
  }
</script>

{#snippet lead()}
  <CodeIcon name={chosen === undefined || needsSignIn(chosen) ? 'triangle-alert' : 'user-round'} />
{/snippet}

<!-- The account of a bot or a session on the hub (THR-342). Its owner shows it only when there is a choice. -->
<ChipPicker label="Account" value={chosen?.label ?? ''} empty="Choose an account" popup="dialog" width={5.6} held={menu.fixing !== null} {row} {invalid} {disabled} {lead} bind:open={menu.open}>
  {#snippet panel(close)}
    {#if menu.fixing !== null}
      {@const account = menu.fixing}
      <AccountFix {menu} {account} {program} onfixed={() => { fixed(account, close); }} />
    {:else}
      <AccountList {menu} {program} {held} {wanted} {nodes} onpick={(next) => { onpick(next); close(true); }} />
    {/if}
  {/snippet}
</ChipPicker>
