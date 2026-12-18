<script lang="ts">
  const { prepare, disabled }: { prepare: (name: string, instruction: string) => void; disabled: boolean } = $props();
  let source = $state('');
  const value = $derived(source.trim());
  const valid = $derived(/^[a-z\d][a-z\d-]{0,38}\/[a-z\d_][a-z\d._-]{0,99}$/i.test(value));

  function review(): void {
    if (!valid || disabled) return;
    const repo = value.slice(value.indexOf('/') + 1).replace(/\.git$/i, '');
    const name = repo.replace(/^_/, 'project-').slice(0, 80);
    prepare(name, `Clone https://github.com/${value} into the current directory only if it is empty. If it contains files, stop and ask me. Do not overwrite anything or run setup scripts.`);
  }
</script>

<details>
  <summary>Import from GitHub</summary>
  <div>
    <label>GitHub repository
      <input bind:value={source} {disabled} autocapitalize="none" autocomplete="off" spellcheck="false" placeholder="owner/repository" />
    </label>
    {#if value && !valid}<p role="status">Use owner/repository without a URL or credentials.</p>{/if}
    <p class="remote-note">Review the folder and prompt before starting. Anima prepares the folder first. The agent then requests the clone.</p>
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
