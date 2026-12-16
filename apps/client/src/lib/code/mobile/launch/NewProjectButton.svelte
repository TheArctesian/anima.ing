<script lang="ts">
  import CodeIcon from '../../icons/CodeIcon.svelte';
  const { newProject }: { newProject: () => void } = $props();
</script>

    <button class="new-project" type="button" onclick={newProject}><CodeIcon name="plus" /> New project</button>

<style>
  .new-project {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    padding-inline: var(--space-3);
    min-block-size: var(--target-min-touch);
    border: 0;
    border-radius: var(--radius-pill);
    background: var(--surface-raised);
    color: var(--text);
    font: inherit;
  }
</style>
