<script lang="ts">
  const { prepare, disabled }: { prepare: (instruction: string) => void; disabled: boolean } = $props();
  let source = $state('');
  let action = $state('clone');
  const cloning = $derived(action === 'clone');
  const value = $derived(source.trim());
  const valid = $derived(cloning
    ? /^[a-z\d][a-z\d-]{0,38}\/[a-z\d_][a-z\d._-]{0,99}$/i.test(value)
    : /^[a-z\d][a-z\d._-]{0,79}$/i.test(value));

  function review(): void {
    if (!valid || disabled) return;
    const request = cloning
      ? `Clone https://github.com/${value} into a new subfolder here. Do not overwrite an existing folder or run setup scripts.`
      : action === 'create'
        ? `Create a new project folder named ${value} here. Stop if it already exists.`
        : `Open the existing project folder ${value} here. Stop if it does not exist.`;
    prepare(`${request} Stay inside the selected workspace. Confirm the folder before continuing.`);
  }
</script>

<details>
  <summary>Set up a project with the agent</summary>
  <div>
    <label>Project<select bind:value={action} {disabled} onchange={() => { source = ''; }}>
      <option value="clone">Clone from GitHub</option>
      <option value="create">New folder</option>
      <option value="open">Open saved folder</option>
    </select></label>
    <label>{cloning ? 'GitHub repository' : 'Folder name'}
      <input bind:value={source} {disabled} autocapitalize="none" autocomplete="off" spellcheck="false" placeholder={cloning ? 'owner/repository' : 'my-project'} />
    </label>
    {#if value && !valid}<p role="status">{cloning ? 'Use owner/repository without a URL or credentials.' : 'Enter a single folder name without spaces or slashes.'}</p>{/if}
    <p class="remote-note">Review the first prompt before sending. The agent will ask for any needed approvals. Files stay on this computer.</p>
    <button type="button" disabled={disabled || !valid} onclick={review}>Review supervised prompt</button>
  </div>
</details>

<style>
  summary, button, input { min-block-size: var(--target-min-touch); font: inherit; color: var(--text); }
  summary { display: flex; align-items: center; cursor: pointer; }
  summary::after { content: '+'; margin-inline-start: auto; }
  details[open] summary::after { content: '−'; }
  div { display: grid; gap: var(--space-3); grid-template-columns: minmax(0, 1fr); }
  button, input { background: var(--surface-sunken); padding-inline: var(--space-3); border: var(--border-thin) solid var(--border-subtle); border-radius: var(--space-4); min-inline-size: 0; }
  button:disabled { opacity: var(--opacity-disabled); }
</style>
