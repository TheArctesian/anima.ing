<script lang="ts">
  import './palette.css';
  import { highlight } from './highlight';
  import { isPatch, patchLines } from './patch';

  const { text, language, streaming = false }: { text: string; language: string; streaming?: boolean } = $props();
  const patch = $derived(isPatch(text, language));
  let tokens = $state.raw<Awaited<ReturnType<typeof highlight>>>(null);

  $effect(() => {
    tokens = null;
    if (patch || !language) return;
    const source = text;
    const lang = language;
    let current = true;
    const timer = setTimeout(() => {
      void highlight(source, lang).then(result => {
        if (current) tokens = result;
      });
    }, streaming ? 120 : 0);
    return () => {
      current = false;
      clearTimeout(timer);
    };
  });
</script>

<!-- The source stays text. Only the local grammar supplies colors. -->
{#if patch && text.length <= 128_000}
  <span class="patch">{#each patchLines(text) as line, i (i)}{i ? '\n' : ''}<span class={line.kind}>{line.content}</span>{/each}</span>
{:else if tokens}
  <span class="syntax">{#each tokens as line, i (i)}{i ? '\n' : ''}{#each line as token, j (j)}<span style:color={token.color}>{token.content}</span>{/each}{/each}</span>
{:else}
  {text}
{/if}

<style>
  .patch { display: block; }

  .patch > span {
    display: inline-block;
    box-sizing: border-box;
    min-inline-size: 100%;
    padding-inline: var(--space-2);
    vertical-align: top;
  }

  .added {
    background: var(--status-up-tint);
    color: var(--status-up-text);
    box-shadow: inset var(--border-focus) 0 var(--status-up);
  }

  .removed {
    background: var(--status-down-tint);
    color: var(--status-down-text);
    box-shadow: inset var(--border-focus) 0 var(--status-down);
  }

  .file { color: var(--text-secondary); }
  .hunk {
    color: color-mix(in srgb, var(--accent), var(--text));
    background: var(--accent-tint);
  }
</style>
