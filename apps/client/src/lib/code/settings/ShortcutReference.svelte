<script lang="ts">
  import KeyTable from '../palette/keys/KeyTable.svelte';
  import { keyRules, thisKeySet } from '../palette/keys/web';

  const shared = new Set([
    'commandPalette.toggle', 'sidebar.toggle', 'chat.find', 'thread.settle',
  ]);
  const desktop = new Set([
    'mode.toggle', 'navigation.back', 'navigation.forward', 'threadPanel.toggle',
    'thread.pin', 'thread.previous', 'thread.next',
  ]);

  const keys = thisKeySet();
  const rules = keyRules(keys).filter(({ command, key }) =>
    shared.has(command) || (!keys.web && (desktop.has(command) || (command === 'chat.new' && key === 'mod+n'))),
  );
</script>

<KeyTable {keys} {rules} />
