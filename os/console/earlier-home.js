/*
 * The home of a system that has no `home` operation yet, made from the reads it does have.
 * It has the same shape (schema 1), and says what those reads cannot tell.
 */
window.AnimaEarlierHome = (() => {
  const now = () => Math.floor(Date.now() / 1000);
  const known = value => ({state: 'known', at: now(), value});
  const unread = {state: 'unavailable', reason: 'failed'};
  const waiting = {state: 'unavailable', reason: 'not-asked'};
  const unsupported = {state: 'unsupported'};

  function appState(containers) {
    const running = containers.filter(container => container.state === 'running').length;
    if (containers.some(container => container.health === 'unhealthy')) return 'unhealthy';
    if (running === containers.length) return 'running';
    return running ? 'partly-running' : 'stopped';
  }

  function apps(inventory) {
    if (inventory === undefined) return waiting;
    if (inventory === null || inventory.dockerAvailable === false) return unread;
    const groups = new Map();
    for (const container of inventory.containers) {
      const id = container.project ? `project:${container.project}` : `container:${container.id}`;
      const group = groups.get(id) ?? {id, name: container.project || container.name, containers: []};
      group.containers.push(container);
      groups.set(id, group);
    }
    const items = [...groups.values()].map(({id, name, containers}) => ({id, name, state: appState(containers)}));
    const count = state => items.filter(app => app.state === state).length;
    return known({
      running: count('running'), stopped: count('stopped'), unhealthy: count('unhealthy') + count('partly-running'),
      unknown: 0, items, more: 0,
    });
  }

  function compose(inventory) {
    const observed = apps(inventory);
    const trouble = observed.value?.unhealthy ?? 0;
    const items = trouble ? [{id: 'app-trouble', severity: 'problem', page: 'apps', count: trouble}] : [];
    const notChecked = ['drive-health', ...(observed.state === 'known' ? [] : ['apps'])];
    return {
      health: known({level: trouble ? 'problem' : 'unknown', reasons: items.map(need => need.id), notChecked}),
      needsYou: known({items, more: 0, complete: false}),
      apps: observed, agents: unsupported, jobs: unsupported, backups: unsupported,
    };
  }

  return {compose};
})();
