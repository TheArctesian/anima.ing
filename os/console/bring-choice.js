/*
 * What a person ticks on an old drive or server: whole folders, and parts of them that stay behind.
 * Pure. An entry is {path, skip}: every path starts at the top of the source, also the ones to skip.
 */
window.AnimaBringChoice = (() => {
  const {inside} = AnimaFolderWords;
  const within = (path, top) => path === top || inside(path, top);
  const holder = (items, path) => items.find(entry => within(path, entry.path));

  /** on: it comes over. off: it does not. held: a folder above it stays behind, so it cannot be ticked alone. */
  function stateOf(items, path) {
    const entry = holder(items, path);
    if (!entry) return {state: 'off', partly: items.some(other => inside(other.path, path))};
    if (entry.skip.some(part => inside(path, part))) return {state: 'held', partly: false};
    if (entry.skip.includes(path)) return {state: 'off', partly: false, left: true};
    return {state: 'on', partly: entry.skip.some(part => inside(part, path))};
  }

  function tick(items, path) {
    const entry = holder(items, path);
    if (!entry) return [...items.filter(other => !inside(other.path, path)), {path, skip: []}];
    return items.map(other => other === entry ? {...entry, skip: entry.skip.filter(part => !within(part, path))} : other);
  }

  function untick(items, path) {
    const entry = holder(items, path);
    if (!entry || entry.path === path) return items.filter(other => other !== entry);
    return items.map(other => other === entry ? {...entry, skip: [...entry.skip.filter(part => !within(part, path)), path]} : other);
  }

  /** The most that the server takes for one copy. */
  const ITEMS = 100;
  const PARTS = 1000;

  /** One request has at most 65,536 bytes (frame.rs in the session). The rest of it, with the longest name and password, needs less than 4,000. */
  const BYTES = 65_536 - 4_000;

  /** The bytes of a value on its way to the session: the bridge writes UTF-8, with a space after each comma and colon. */
  function bytes(value) {
    const text = JSON.stringify(value);
    return new TextEncoder().encode(text).length + (text.match(/[,:]/g)?.length ?? 0);
  }

  /** Why this choice cannot be sent, or ''. */
  function refusal(items) {
    if (!items.length) return 'Tick at least one folder.';
    if (items.length > ITEMS) return `Tick at most ${ITEMS} folders for one copy. You ticked ${items.length}.`;
    const parts = items.reduce((sum, entry) => sum + entry.skip.length, 0);
    if (parts > PARTS) return `Leave out at most ${PARTS.toLocaleString()} parts for one copy. You left out ${parts.toLocaleString()}.`;
    const name = clash(items);
    if (name) return `Two ticked folders have the name “${AnimaFolderWords.visible(name)}”. Bring them over one after the other.`;
    return bytes(items) > BYTES ? 'Choose fewer parts. Their names together are too long for one copy.' : '';
  }

  /** Each ticked folder keeps its own name in the folder that receives it, so two with one name cannot come together. */
  function clash(items) {
    const names = new Set();
    for (const {path} of items) {
      const name = AnimaFolderWords.last(path);
      if (names.has(name.toLowerCase())) return name;
      names.add(name.toLowerCase());
    }
    return '';
  }

  return {stateOf, tick, untick, refusal};
})();
