/* The Backups page: its readings, and the actions that start, stop and test copies. */
window.AnimaBackups = {
  create({call, supports, dialog, unlocked, size, changed}) {
    const reading = (op, accept) => AnimaReading.create({call, op, accept, keepOnFailure: true, changed});
    const list = name => value => {
      if (!Array.isArray(value?.[name])) throw Error('Unknown reading.');
      return value;
    };
    const status = AnimaReading.create({call: (op, args) => call(op, args).catch(error => { problem = error.message; throw error; }),
      op: 'backup-status', keepOnFailure: true, changed, accept: value => list('places')(list('things')(value))});
    const plan = reading('backup-plan', value => list('notCovered')(list('things')(value)));
    const jobs = reading('backup-jobs', list('jobs'));
    let problem = '';
    const supported = () => supports('backup-status');
    /** An earlier answer does not count when the program itself is not there. */
    const absent = () => !supported() || status.failed && problem === AnimaBackupWords.ABSENT;

    /** The state and the work are read often. The plan measures folders, so it is read on a visit only. */
    async function refresh({visit = false} = {}) {
      if (!supported()) return;
      const wanted = [status.refresh(), supports('backup-jobs') && jobs.refresh(), visit && plan.refresh()];
      await Promise.all(wanted.filter(Boolean));
    }
    /** A read that started before a change could still show the old state. */
    async function again() {
      if (status.loading) await status.refresh();
      if (unlocked()) await refresh();
    }
    const refreshed = () => { void again(); };

    const placeOf = id => status.value?.places.find(place => place.id === id);
    const shared = {call, supports, dialog, unlocked, size, refreshed, placeOf};
    const setup = AnimaBackupSetup.create(shared);
    const restore = AnimaBackupRestore.create(shared);

    /** One job copies everything to one drive. With more drives, the one with the oldest copy is first. */
    async function run() {
      const shown = dialog.version;
      const usable = () => (status.value?.places ?? []).filter(AnimaBackupPage.usable);
      // Directly after the set-up, the last answer can be from before it.
      if (!usable().length) await again();
      const oldest = place => Math.min(...(status.value?.things ?? []).filter(entry => entry.place === place.id).map(entry => entry.copiedAt ?? 0));
      const [place] = usable().sort((a, b) => oldest(a) - oldest(b));
      if (!place) throw Error('Nothing can be copied now. Check the drive and its recovery key.');
      await call('backup-run-all', {place: place.id});
      // A refusal is written into the dialog that asked, so it closes only now.
      if (shown === dialog.version) dialog.close();
      await again();
    }

    async function cancel() {
      if (!status.value) return;
      for (const job of AnimaBackupPage.copying({status: status.value, jobs: jobs.value})) await call('backup-cancel', {job});
      await again();
    }

    async function test({place}) {
      await call('backup-test', {place});
      await again();
    }

    const clicks = {...setup.clicks, ...restore.clicks, 'backup-run': run, 'backup-cancel': cancel, 'backup-test': test,
      'backups-refresh': () => refresh({visit: true})};
    const named = (map, key, value) => supported() && Object.hasOwn(map, key ?? '') ? Promise.resolve(map[key](value)) : null;

    return {
      refresh,
      /** Runs each ten seconds. */
      tick: open => open ? refresh() : undefined,
      handle: (name, data) => named(clicks, name, data),
      submit: form => named(setup.forms, form.id, form),
      clear() {
        for (const read of [status, plan, jobs]) read.clear();
        problem = '';
        setup.clear();
        restore.clear();
      },
      render: () => absent() ? AnimaBackupPage.unsupported() : AnimaBackupPage.render({status: status.value, plan: plan.value, jobs: jobs.value,
        failed: status.failed, loading: status.loading, readAt: status.observedAt, problem}, size),
    };
  },
};
