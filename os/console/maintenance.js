window.AnimaMaintenance = {
  create({call, dialog, unlocked, changed}) {
    const {action, html, pageLink, row} = AnimaParts;
    const power = new Map([
      ['restart', {title: 'Restart this computer?', label: 'Restart'}],
      ['shutdown', {title: 'Shut down this computer?', label: 'Shut down'}],
      ['update-activate', {title: 'Restart to apply the update?', label: 'Restart and update', update: 'activate'}],
      ['update-rollback', {title: 'Restart into the previous system?', label: 'Restart and roll back', update: 'rollback'}],
    ]);
    let reviewed = null;

    const control = (label, name, target = '', tone = 'quiet', data = {}) =>
      action({label, action: name, tone, glyph: null, data: {target, ...data}});
    const observation = (title, details, value) => row({title, details, value, glyph: 'activity'});

    function readableCount(value) {
      return Number.isSafeInteger(value) && value >= 0 ? String(value) : 'Unavailable';
    }

    function observations(impact) {
      const legacy = impact.legacyRunning;
      return [
        observation('Active reservations', 'Agent workspaces and builds', readableCount(impact.reservations)),
        observation('Source build pipeline', 'Covers the handoff from source checkout to build',
          impact.sourceInProgress === true ? 'In progress' : impact.sourceInProgress === false ? 'Clear' : 'Unavailable'),
        observation('Running Docker containers', 'Includes managed workspaces', readableCount(impact.runningDocker)),
        observation('Legacy Podman workloads', 'Observed across local accounts',
          legacy === true ? 'Running' : legacy === false ? 'None observed' : 'Unavailable'),
        observation('Hosting dispatch', 'Managed application operations', impact.hostingClear ? 'Clear' : 'In progress or needs review'),
      ];
    }

    function drainActions(impact, target) {
      if (impact.pendingTransition) {
        return html`<p>A previous maintenance request holds admission.</p>${control('Review previous request', 'maintenance-status')}`;
      }
      const scheduled = Number.isSafeInteger(impact.updateWindowEndsAt)
        ? html`<p>The update window is holding new agent and build work. Hosted applications keep running until their owners stop them.</p>${pageLink('Updates', 'View activation window', '')}`
        : '';
      if (impact.drain) {
        const resume = control(scheduled ? 'Clear manual pause' : 'Resume new work', 'maintenance-drain-cancel', target, 'quiet', {receipt: impact.drain.id});
        return html`${scheduled}<p>New workspace and build reservations are paused. Accepted source builds and work with an active reservation can finish. Stop long-lived workspaces and applications through their owners before continuing.</p>${resume}`;
      }
      if (scheduled) return scheduled;
      return html`<p>Pause new workspace and build reservations while reserved work finishes. Hosted applications stay running until their owners stop them.</p>${control('Pause new work', 'maintenance-drain-begin', target)}`;
    }

    function updateSelection(kind, status) {
      const revision = status?.review?.[kind];
      if (!/^[a-f0-9]{64}$/.test(revision)) return null;
      if (kind === 'activate' && status.phase === 'staged' && status.version) {
        return {revision, summary: row({title: 'Release', details: 'Verified update ready to install', value: status.version, glyph: 'activity'})};
      }
      if (kind === 'rollback' && typeof status.previous === 'string' && status.previous.startsWith('/nix/store/')) {
        return {revision, summary: row({title: 'Previous system', details: 'Rollback target', value: status.previous.slice('/nix/store/'.length), glyph: 'activity'})};
      }
      return null;
    }

    async function review(target = '') {
      const transition = power.get(target);
      const title = transition?.title ?? 'Maintenance';
      dialog.modal(title, '<p role="status">Checking running work…</p>', '');
      const observed = await dialog.guard(Promise.all([
        call('maintenance-impact'),
        transition?.update ? call('update-status') : null,
      ]), {active: unlocked});
      if (observed === dialog.superseded) return;
      const [impact, updateStatus] = observed;
      const selection = updateSelection(transition?.update, updateStatus);
      const awaitingUpdate = transition?.update && !selection;
      const note = awaitingUpdate ? html`<p>The update selection is unavailable. Check OS updates again before restarting.</p>` : transition
        ? (impact.ready ? html`<p>Workload checks passed. Remote access disconnects while this computer is offline.</p>`
          : html`<p>Power changes are held until these checks clear.</p>`)
        : '';
      const confirm = transition && impact.ready && !awaitingUpdate ? control(transition.label, 'power-confirm', target, 'primary') : '';
      dialog.modal(title, html`${selection?.summary || ''}${note}${observations(impact)}${drainActions(impact, target)}`,
        html`${action({label: transition ? 'Cancel' : 'Close', action: 'close'})}${control('Refresh status', 'maintenance-review', target)}${confirm}`);
      reviewed = confirm ? {target, version: dialog.version, revision: selection?.revision} : null;
    }

    async function previous() {
      const receipt = await dialog.guard(call('maintenance-status'), {active: unlocked});
      if (receipt === dialog.superseded) return;
      if (!receipt) {
        await review();
        return;
      }
      const release = control('Reconcile and release', 'maintenance-release', '', 'quiet', {receipt: receipt.id});
      dialog.modal('Previous maintenance request',
        html`<p>A previous ${receipt.operation} request has closed admission. Confirm the requested action did not take effect before releasing the receipt.</p>${release}`,
        action({label: 'Close', action: 'close'}));
    }

    async function update(name, target, id) {
      const done = await dialog.guard(call(name, {id, confirmed: true}), {active: unlocked});
      changed();
      if (done !== dialog.superseded) await review(target);
    }

    async function dispatch(target) {
      const transition = power.get(target);
      if (!transition || reviewed?.target !== target || reviewed.version !== dialog.version) return;
      const args = {confirmed: true};
      if (reviewed.revision) args.reviewRevision = reviewed.revision;
      dialog.modal(transition.title, '<p>Checking workload state and requesting the power change…</p>', '');
      const done = await dialog.guard(call(target, args), {active: unlocked});
      if (done !== dialog.superseded) dialog.close(true);
    }

    return {
      handle(name, {target, receipt}) {
        switch (name) {
          case 'restart':
          case 'shutdown': return review(name);
          case 'update-restart': return review('update-activate');
          case 'update-rollback-prompt': return review('update-rollback');
          case 'maintenance-review': return review(target);
          case 'maintenance-status': return previous();
          case 'maintenance-release':
          case 'maintenance-drain-begin':
          case 'maintenance-drain-cancel': return update(name, target, receipt);
          case 'power-confirm': return dispatch(target);
          default: return null;
        }
      },
    };
  },
};
