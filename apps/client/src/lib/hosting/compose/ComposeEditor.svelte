<script lang="ts">
  import FormButton from '$lib/forms/FormButton.svelte';
  import Segmented from '$lib/forms/segmented/Segmented.svelte';
  import type { ApplyCalls, ComposeCheck, ComposeFromRun } from './api';
  import {
    checkSummary,
    conversionDetails,
    conversionSummary,
    environmentProblemLabel,
    environmentProblems,
    lineCount,
    offsetOf,
    problemLabel,
  } from './editor';

  type Pane = 'compose' | 'environment' | 'run';

  interface Props {
    calls: Pick<ApplyCalls, 'check' | 'fromRun'>;
    compose: string;
    environment: string;
    syntax: ComposeCheck | null;
    tooLarge: boolean;
  }

  let { calls, compose = $bindable(), environment = $bindable(), syntax = $bindable(), tooLarge }: Props = $props();
  let pane = $state<Pane>('compose');
  let command = $state('');
  let converted = $state.raw<ComposeFromRun | null>(null);
  let checking = $state(false);
  let converting = $state(false);
  let syntaxProblem = $state('');
  let conversionProblem = $state('');
  let composeField: HTMLTextAreaElement | undefined = $state();

  let gutter: HTMLSpanElement | undefined = $state();
  const lineNumbers = $derived(Array.from({ length: compose.split('\n').length }, (_, index) => index + 1));
  const environmentFaults = $derived(environmentProblems(environment));
  const options = $derived([
    { value: 'compose' as const, label: 'Compose file' },
    { value: 'environment' as const, label: 'Environment file', count: lineCount(environment) },
    { value: 'run' as const, label: 'From docker run' },
  ]);

  async function checkSyntax(): Promise<void> {
    if (checking || compose.trim() === '' || tooLarge) return;
    checking = true;
    syntaxProblem = '';
    const file = compose;
    const answer = await calls.check(file);
    checking = false;
    if (compose !== file) return;
    if (answer.ok) syntax = answer.value;
    else syntaxProblem = answer.error.message;
  }

  function goTo(line: number, column: number): void {
    if (composeField === undefined) return;
    const at = offsetOf(compose, line, column);
    composeField.focus();
    composeField.setSelectionRange(at, at);
  }

  async function convert(): Promise<void> {
    if (converting || command.trim() === '') return;
    converting = true;
    conversionProblem = '';
    const submitted = command;
    const answer = await calls.fromRun(submitted);
    converting = false;
    if (command !== submitted) return;
    if (answer.ok) converted = answer.value;
    else conversionProblem = answer.error.message;
  }

  function useConverted(): void {
    if (converted?.composeFile == null) return;
    compose = converted.composeFile;
    syntax = null;
    syntaxProblem = '';
    converted = null;
    command = '';
    pane = 'compose';
  }
</script>

<div class="editor">
  <div class="file-tabs"><Segmented label="File" size="sm" {options} bind:value={pane} /></div>

  <div class="pane" hidden={pane !== 'compose'}>
    <label class="field">Compose file
      <span class="code">
        <span class="gutter" aria-hidden="true" bind:this={gutter}>{#each lineNumbers as number (number)}<span>{number}</span>{/each}</span>
        <textarea rows="12" wrap="off" spellcheck={false} autocapitalize="none" onscroll={(event) => { if (gutter !== undefined) gutter.scrollTop = event.currentTarget.scrollTop; }} bind:this={composeField} bind:value={compose} oninput={() => { syntax = null; syntaxProblem = ''; }}></textarea>
      </span>
    </label>
    <p class="hint">Use variable references for secret values. The hub reads this draft to check syntax.</p>
    <div class="row">
      <FormButton size="sm" busy={checking} aria-disabled={compose.trim() === '' || tooLarge} onclick={() => void checkSyntax()}>Check syntax</FormButton>
      {#if syntax !== null}<span role="status">{checkSummary(syntax)}</span>{/if}
    </div>
    {#if syntaxProblem !== ''}<p class="error" role="alert">{syntaxProblem}</p>{/if}
    {#if syntax !== null && syntax.problems.length > 0}
      <ul class="problems" aria-label="Compose syntax problems">
        {#each syntax.problems as entry, index (index)}
          <li><button type="button" class:error={entry.severity === 'ERROR'} onclick={() => { goTo(entry.line, entry.column); }}>{problemLabel(entry)}</button></li>
        {/each}
      </ul>
    {/if}
  </div>

  <div class="pane" hidden={pane !== 'environment'}>
    <label class="field">Variables
      <textarea rows="8" wrap="off" placeholder="NAME=value" spellcheck={false} autocapitalize="none" autocomplete="off" bind:value={environment}></textarea>
    </label>
    <p class="hint">Checked here. The values go to the hub only with the apply, which keeps them sealed.</p>
    {#if environmentFaults.length > 0}
      <ul class="problems" aria-label="Environment file problems">
        {#each environmentFaults as entry (entry.line)}<li class="error">{environmentProblemLabel(entry)}</li>{/each}
      </ul>
    {/if}
  </div>

  <div class="pane" hidden={pane !== 'run'}>
    <label class="field">docker run command
      <textarea rows="4" placeholder="docker run -d -p 8080:80 nginx:1.27" spellcheck={false} autocapitalize="none" autocomplete="off" bind:value={command} oninput={() => { converted = null; conversionProblem = ''; }}></textarea>
    </label>
    <p class="hint">Use variable references for secret values. The hub converts the text without running it.</p>
    <div class="row">
      <FormButton size="sm" busy={converting} aria-disabled={command.trim() === ''} onclick={() => void convert()}>Convert</FormButton>
      {#if converted !== null}<span role="status">{conversionSummary(converted)}</span>{/if}
    </div>
    {#if conversionProblem !== ''}<p class="error" role="alert">{conversionProblem}</p>{/if}
    {#if converted !== null}
      {#if conversionDetails(converted).length > 0}
        <ul class="problems" aria-label="Conversion notes">
          {#each conversionDetails(converted) as line, index (index)}<li>{line}</li>{/each}
        </ul>
      {/if}
      {#if converted.composeFile != null}
        <pre class="preview">{converted.composeFile}</pre>
        <FormButton size="sm" tone="primary" onclick={useConverted}>Use this file</FormButton>
      {/if}
    {/if}
  </div>

</div>

<style>
  .editor,
  .pane,
  .field {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
    min-inline-size: 0;
  }

  .file-tabs :global([role="radiogroup"]) {
    flex-wrap: wrap;
    block-size: auto;
    max-inline-size: 100%;
  }

  .file-tabs :global([role="radio"]) {
    min-block-size: calc(var(--control-sm) - var(--space-2));
  }

  .pane[hidden] {
    display: none;
  }

  .code {
    display: grid;
    grid-template-columns: max-content minmax(0, 1fr);
    background: var(--surface-sunken);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-sm);
    overflow: hidden;
  }

  .gutter {
    display: grid;
    align-content: start;
    block-size: 0;
    min-block-size: 100%;
    box-sizing: border-box;
    overflow: hidden;
    border-inline-end: var(--border-thin) solid var(--border-subtle);
    padding: var(--space-3) var(--space-2);
    color: var(--text-tertiary);
    font-family: var(--font-mono);
    font-size: var(--text-sm);
    line-height: var(--leading-normal);
    text-align: end;
    user-select: none;
  }

  textarea,
  .preview {
    box-sizing: border-box;
    inline-size: 100%;
    margin: 0;
    padding: var(--space-3);
    background: var(--surface-sunken);
    border: var(--border-thin) solid var(--border-subtle);
    border-radius: var(--radius-sm);
    color: var(--text);
    font-family: var(--font-mono);
    font-size: var(--text-sm);
    line-height: var(--leading-normal);
    resize: vertical;
  }

  .code textarea {
    border: 0;
    border-radius: 0;
  }

  .preview {
    max-block-size: calc(var(--control-lg) * 4);
    overflow: auto;
  }

  .code:focus-within,
  textarea:focus-visible {
    outline: var(--border-thin) solid var(--accent);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .problems {
    display: grid;
    gap: var(--space-1);
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: var(--text-sm);
  }

  .problems button {
    padding: 0;
    background: none;
    border: 0;
    color: var(--text-secondary);
    font: inherit;
    text-align: start;
    cursor: pointer;
  }

  .hint {
    margin: 0;
    color: var(--text-secondary);
    font-size: var(--text-sm);
  }

  .error,
  .problems button.error {
    color: var(--status-down);
  }

  @media (max-width: 767.98px) {
    .file-tabs :global([role="radio"]),
    .row :global(button),
    .problems button {
      min-block-size: var(--target-min-touch);
    }
  }
</style>
