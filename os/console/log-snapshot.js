window.AnimaLogs = {
  buildStage(stage) {
    const labels = {
      'waiting-for-builder': 'Waiting for builder',
      detecting: 'Detecting project',
      building: 'Building image',
      'checking-export': 'Checking exported image',
    };
    return Object.hasOwn(labels, stage) ? labels[stage] : '';
  },

  container({container, name, call, dialog}) {
    AnimaLogs.open({
      title: 'Container logs', name, dialog, recentLines: true,
      async snapshot(lines) {
        const result = await call('workload-logs', {container, lines});
        return {...result, summary: `Showing up to ${result.tail} recent lines.`};
      },
    });
  },

  build({attempt, call, dialog}) {
    AnimaLogs.open({
      title: 'Build logs', name: `Attempt ${attempt}`, dialog, recentLines: false,
      async snapshot() {
        const result = await call('workload-build-logs', {attempt});
        const program = result.program === 'railpack' ? 'Railpack' : 'BuildKit';
        const stage = AnimaLogs.buildStage(result.stage) || 'Stage unavailable';
        const incomplete = result.finished ? '' : ' · Stage did not finish';
        return {...result, summary: `${program} · ${stage}${incomplete}`};
      },
    });
  },

  open({title, name, dialog, recentLines, snapshot: load}) {
    const {action, choice, html} = AnimaParts;
    const panel = dialog.modal(title, html`
      <p class="log-target" data-log-name></p>
      <div class="log-controls">
        ${recentLines ? choice({label: 'Recent lines', selected: 200, data: {logLines: true},
          options: [[50, '50'], [200, '200'], [500, '500'], [1000, '1000']]}) : ''}
        ${action({label: 'Refresh', glyph: 'renew', data: {logRefresh: true}})}
        <label class="log-search">Search loaded logs<input type="search" data-log-search></label>
      </div>
      <p data-log-status role="status"></p>
      <h3>Standard output</h3><pre class="container-log" tabindex="0" aria-label="Standard output" data-log-stdout></pre>
      <h3>Standard error</h3><pre class="container-log" tabindex="0" aria-label="Standard error" data-log-stderr></pre>
    `, action({label: 'Close', action: 'close'}));
    const version = dialog.version;
    const find = name => panel.querySelector(`[data-log-${name}]`);
    const lines = find('lines'), search = find('search'), refresh = find('refresh');
    const status = find('status'), stdout = find('stdout'), stderr = find('stderr');
    find('name').textContent = name;
    let snapshot;
    let reading = false;

    function displayed(entries, query, empty) {
      if (!entries.length) return empty;
      if (!query) return entries.join('\n');
      return entries.filter(line => line.toLowerCase().includes(query)).join('\n') || 'No matching lines';
    }

    function render() {
      if (!snapshot) return;
      const query = search.value.trim().toLowerCase();
      stdout.textContent = displayed(snapshot.stdout, query, 'No output');
      stderr.textContent = displayed(snapshot.stderr, query, 'No errors');
    }

    async function read() {
      if (reading || dialog.version !== version) return;
      reading = true;
      const release = AnimaParts.busy(refresh);
      status.textContent = 'Reading logs…';
      try {
        const result = await dialog.guard(load(recentLines ? Number(lines.value) : undefined));
        if (result === dialog.superseded) return;
        snapshot = {stdout: result.stdout ? result.stdout.split('\n') : [],
          stderr: result.stderr ? result.stderr.split('\n') : []};
        status.textContent = result.summary;
        render();
      } catch (error) {
        if (!recentLines) {
          snapshot = undefined;
          stdout.textContent = stderr.textContent = '';
        }
        status.textContent = error.message + (snapshot ? ' Showing the previous snapshot.' : '');
      } finally {
        reading = false;
        release();
      }
    }

    search.addEventListener('input', render);
    refresh.addEventListener('click', read);
    void read();
  },
};
