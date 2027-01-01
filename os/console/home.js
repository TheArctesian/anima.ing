/* The first page: whether this computer is well, what needs a person, and what it is doing. */
window.AnimaHome = (() => {
  const {action, html, icon, notice, pageHeader, pageLink, section} = AnimaParts;
  const SHOWN = 9;
  const networkLabel = state => state?.devices?.find(d => d.state === 'connected')?.connection || 'No active connection';
  const several = (count, one, many) => count === 1 ? one : `${count} ${many}`;
  // The pages of the shared home shape, by the name this console gives them.
  const pages = {home: 'Recovery', apps: 'Workloads', drives: 'Storage', agents: 'Activity', updates: 'Updates', jobs: 'Overview', backups: 'Backups', settings: 'Settings'};
  const needs = {
    'drive-replace': count => [several(count, 'A drive needs replacing', 'drives need replacing'), 'Copy anything you need off it'],
    'app-trouble': count => [several(count, 'An app has a problem', 'apps have a problem'), 'See what it reports'],
    'drive-watch': count => [several(count, 'A drive needs watching', 'drives need watching'), 'See what was found'],
    'volume-not-mounted': count => [several(count, 'A data drive is not available', 'data drives are not available'), 'Check its cable and power'],
    'space-low': () => ['The system drive is nearly full', 'See what fills it'],
    'backup-late': () => [AnimaBackupWords.title('late'), 'See what to do'],
    'backup-failed': () => [AnimaBackupWords.title('failed'), 'See what to do'],
    'backup-test-failed': () => [AnimaBackupWords.title('test_failed'), 'See what to do'],
    'backup-incomplete': () => [AnimaBackupWords.title('incomplete'), 'See what to do'],
    'backup-needs-person': () => [AnimaBackupWords.title('needs_person'), 'See what to do'],
    'update-returned': () => ['The last system update was undone', 'This computer runs the previous system'],
  };
  // These have a live read of their own, which also says how old or incomplete it is.
  const live = new Set(['agent-waiting', 'update-ready', 'work-held', 'job-attention']);
  const appStates = {
    running: ['Running', 'good'], unhealthy: ['Has a problem', 'warning'], 'partly-running': ['Partly running', 'warning'],
    failing: ['Keeps failing', 'down'], paused: ['Paused', 'quiet'], stopped: ['Stopped', 'quiet'], unknown: ['Not known', 'quiet'],
  };
  const unchecked = {
    'drive-health': 'the health of the drives', 'data-volumes': 'data drives', apps: 'apps', 'app-state': 'some apps', backups: 'backups',
    readings: 'processor and memory', updates: 'system updates', agents: 'agents', jobs: 'work in progress', drives: 'drives', work: 'whether new work is held',
  };

  /** Only what was really not checked: the drive report says how many drives, when there is one. */
  function names(codes, drives) {
    const gaps = codes.filter(code => code !== 'drive-health');
    // A drive that sleeps for more than a day is a gap for the machine; its last answer is in the report.
    const count = drives ? drives.unknown + (codes.includes('drive-health') ? drives.earlier : 0) : 0;
    if (count) gaps.unshift('drive-count');
    else if (codes.includes('drive-health')) gaps.unshift('drive-health');
    const words = code => {
      if (code === 'drive-count') return `the health of ${count === drives.total ? (count === 1 ? 'the drive' : 'the drives') : drives.some(count)}`;
      if (code === 'drive-health' && drives) return 'the health of some drives';
      if (code === 'drives' && drives?.old) return `the drives since the reading ${drives.old}`;
      return Object.hasOwn(unchecked, code) ? unchecked[code] : AnimaJobs.words(code).toLowerCase();
    };
    return gaps.map(words).join(', ');
  }
  /** Compose names a managed app after its application ID. */
  const appName = name => /^anima-[0-9a-f]{32}$/.test(name) ? `App ${name.slice(6, 14)}` : name;
  const clock = seconds => AnimaBackupWords.dated(seconds) ? new Date(seconds * 1000).toLocaleTimeString([], {timeStyle: 'short'}) : 'an unknown time';
  const aged = part => part.state === 'stale' ? html`<p class="hint">Last read at ${clock(part.at)}</p>` : '';

  /** One list part: its value, or one plain line when there is none. */
  function part(observed, {title, missing, render, link}) {
    const value = observed?.value;
    const waiting = !observed || observed.reason === 'not-asked';
    const body = value ? html`${render(value)}${aged(observed)}` : html`<div class="card"><p>${waiting ? 'Reading…' : missing}</p>${link ?? ''}</div>`;
    return section({title, children: body});
  }

  function described(entry) {
    const [title, detail] = Object.hasOwn(needs, entry.id) ? needs[entry.id](entry.count) : ['Something needs a look', AnimaJobs.words(entry.id)];
    const page = Object.hasOwn(pages, entry.page) ? pages[entry.page] : 'Recovery';
    return {id: entry.id, title, severity: entry.severity, row: pageLink(page, title, detail)};
  }

  /** Every need as one row: what is wrong, what to do, one link. Each fact comes from one read only. */
  function wanted(home, {state, admission, updateReady, driveCheck, driveNeed}) {
    const told = driveCheck ? ['drive-replace', 'drive-watch'] : [];
    const items = (home?.needsYou?.value?.items ?? []).filter(entry => !live.has(entry.id) && !told.includes(entry.id)).map(described);
    const drives = [driveNeed ?? [], driveCheck?.needs ?? []].flat().map(({title, detail, severity}) => ({title, severity, row: pageLink('Storage', title, detail)}));
    const rank = entry => ['problem', 'warning', 'info'].indexOf(entry.severity);
    const serious = [...drives, ...items].sort((a, b) => rank(a) - rank(b));
    const copies = items.some(entry => entry.id.startsWith('backup-')) ? ['backup', 'backup-test', 'backup-cleanup'] : [];
    const rows = [
      ...serious.map(entry => entry.row), AnimaJobs.need(home?.jobs, copies),
      html`<div data-attention-overview>${AnimaActivity.overview()}</div>`,
      admission,
      html`<div data-hardware-overview>${AnimaHardware.overview()}</div>`,
      state?.daemon === 'failed' ? pageLink('Recovery', 'Monitoring needs attention', 'Open diagnostics') : '',
      updateReady ? pageLink('Updates', 'An OS update is ready', 'Restart when you are ready') : '',
    ];
    const count = rows.filter(row => String(row).includes('<button')).length;
    return {rows, count, first: serious.find(entry => entry.severity !== 'info')?.title};
  }

  function headline(home, view, {count, first}) {
    const host = view.state?.hostname || 'This computer';
    // The warning below the title has its own words, so the title does not repeat them.
    const all = count + (view.driveWarning ? 1 : 0);
    if (first && !view.driveWarning) return `${host} is on. ${first}.`;
    if (all) return `${host} is on. ${several(all, 'One thing needs you', 'things need you')}.`;
    const sure = !view.failed && !view.stale && home?.health?.state === 'known' && home.health.value.level === 'ok' && home.needsYou?.value?.complete
      && AnimaActivity.waiting().complete;
    return sure ? `${host} is on. Nothing needs you.` : `${host} is on.`;
  }

  function apps({items, more}) {
    if (!items.length) {
      return html`<div class="card"><strong>No apps yet</strong><p>Add them from Hosting in the Anima app.</p>${pageLink('Workloads', 'Hosting on this computer', '')}</div>`;
    }
    const rank = app => ['unhealthy', 'failing', 'partly-running', 'unknown', 'stopped', 'paused', 'running'].indexOf(app.state);
    const shown = [...items].sort((a, b) => rank(a) - rank(b)).slice(0, SHOWN);
    const rest = items.length - shown.length + more;
    return html`<div class="tiles">${shown.map(app => {
      const [label, tone] = Object.hasOwn(appStates, app.state) ? appStates[app.state] : appStates.unknown;
      return html`<button type="button" class="tile" data-page="Workloads" data-app="${app.id}">${icon('Workloads')}<span><strong>${appName(app.name)}</strong><small><span class="dot tone-${tone}"></span>${label}</small></span></button>`;
    })}</div>${rest > 0 ? pageLink('Workloads', `See ${rest} more`, '') : ''}`;
  }

  /** An incomplete count is only the least there can be, so it never says that no agent works. */
  function working({working: count, complete}) {
    if (!count) return complete ? 'No agent is working' : 'Working agents are not counted';
    const busy = several(count, 'one agent is working', 'agents are working');
    return complete ? busy[0].toUpperCase() + busy.slice(1) : `At least ${busy}`;
  }

  /** Who works comes from the home read; who waits comes from the read that also makes the need. */
  function agents(observed, accepted) {
    const title = observed?.value ? working(observed.value)
      : observed?.state === 'unsupported' ? 'Working agents are not counted'
        : !observed || observed.reason === 'not-asked' ? 'Reading…' : 'Working agents could not be read';
    return section({title: 'Agents', attributes: {'data-home-agents': true}, children: html`<div class="card"><strong>${title}</strong><p>${AnimaActivity.waitingLine()}${
      accepted ? ' New agent and build work is accepted.' : ''}</p>${pageLink('Workloads', 'See workspaces', '')}</div>${observed ? aged(observed) : ''}`});
  }

  function computer(state) {
    return section({title: 'This computer', children: html`<div class="card"><div id="telemetry-readings"></div>${
      pageLink('Network', 'Network settings', networkLabel(state))}</div>`});
  }

  function notes(home, view) {
    const missed = home?.health?.value?.notChecked ?? [];
    const old = view.failed ? notice({tone: 'warning', live: true, title: view.readAt
      ? `The last check failed. What you see is from ${view.readAt.toLocaleTimeString([], {timeStyle: 'short'})}.` : 'This computer could not be checked. Try Refresh.'}) : '';
    const listed = names(missed, view.driveCheck);
    return html`${listed ? html`<p data-not-checked>Not checked: ${listed}.</p>` : ''}${old}`;
  }

  /** A redraw replaces the page, so a change of the headline is told in a region that stays. */
  function announce(text) {
    const region = document.querySelector('[data-home-status]');
    if (region.textContent !== text) region.textContent = text;
  }

  function page(home, view) {
    const found = wanted(home, view);
    const title = headline(home, view, found);
    const {state, connection, driveWarning} = view;
    announce(driveWarning ? `${title} ${driveWarning.title}.` : title);
    const other = driveWarning ? ' else' : '';
    const incomplete = home?.needsYou?.value && !home.needsYou.value.complete;
    return html`<div class="page-top"><div>${pageHeader({title})}${notes(home, view)}</div>${
      action({label: 'Refresh', action: 'home-refresh', glyph: 'renew', busy: view.loading})}</div>
      ${driveWarning?.markup ?? ''}${state?.enrolled ? '' : connection}
      <div class="home-grid"><div class="home-needs">${section({title: 'Needs you', attributes: {'data-needs': true}, children: html`<div class="card needs">${found.rows}${
        found.count ? '' : html`<p>${incomplete || !home || view.failed ? `Nothing${other} found, but not everything could be checked.` : `Nothing${other} needs you.`}</p>`}</div>`})}</div>
      <div class="home-main">${AnimaJobs.render(home?.jobs)}${
      part(home?.apps, {title: 'Apps', missing: 'Apps could not be read.', render: apps, link: pageLink('Workloads', 'Open Workloads', '')})}${
      view.drives}${
      agents(home?.agents, view.accepted)}</div>
      <div class="home-side">${computer(state)}${state?.enrolled ? section({title: 'Remote access', children: connection}) : ''}${
      section({title: 'Backups', children: AnimaBackupPage.homeCard(home?.backups)})}</div></div>`;
  }

  function create({call, supports, changed}) {
    const home = AnimaReading.create({call, op: 'home', keepOnFailure: true, changed, accept(value) {
      if (value?.schema !== 1) throw Error('Unknown home reading.');
      return value;
    }});
    const inventory = AnimaReading.create({call, op: 'workloads', changed});
    const source = () => supports('home') ? home : inventory;
    return {
      refresh: () => source().refresh(),
      /** A person who asks again gets a read that starts after the question. */
      settled: async () => { if (source().loading) await source().refresh(); },
      clear() { home.clear(); inventory.clear(); announce(''); },
      render(view) {
        const read = source();
        const value = supports('home') ? home.value : AnimaEarlierHome.compose(inventory.value);
        return page(value, {...view, failed: read.failed, loading: read.loading, readAt: read.observedAt});
      },
    };
  }

  return {create};
})();
