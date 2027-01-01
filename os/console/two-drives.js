/* Two-drive protection: reads what the work does now, keeps the page up to date, and starts what the owner asks. */
window.AnimaTwoDrives = {
  create({call, supports, dialog, unlocked, shows, size, drives, changed}) {
    const ACTIVE = 3000;
    const CALM = 15_000;
    const words = AnimaDriveWords;
    const NO_JOB = {operation: null, start: 'unknown'};
    let looking = false;
    let problem = '';
    let timer = null;
    let told = '';
    let failed = false;
    /** The last start or end of work for which the drives were read again. */
    let looked = '';
    const job = AnimaReading.create({
      call, op: 'drive-job', keepOnFailure: true, changed,
      accept(value) {
        if (value?.schema !== 1 || value.operation === undefined) throw Error('Unknown reading.');
        return value;
      },
      equal(before, now) {
        const same = failed === job.failed && JSON.stringify(before) === JSON.stringify(now);
        failed = job.failed;
        return same;
      },
    });
    const able = () => supports('drive-job');
    const current = () => job.value ?? NO_JOB;
    const report = () => drives.report;
    /** Undefined while nothing was read, and on a system without this. */
    const found = () => able() && (report() !== undefined || job.value) ? AnimaTwoDrivesState.find(report(), current()) : undefined;
    const view = () => ({looking, problem, size, report: report(), old: drives.old, unread: job.failed});

    async function look() {
      looking = true;
      problem = '';
      changed();
      try {
        await call('drive-look');
        // A read that started before the look can still have the old drives.
        if (unlocked() && drives.loading) await drives.refresh();
        if (unlocked()) await drives.refresh();
      } finally {
        looking = false;
        if (unlocked()) {
          changed();
          // The job can have changed while this look was under way, and then nothing looked for that.
          catchUp();
        }
      }
    }

    /** What the person asked for by a button, so a failure is told on the page. */
    async function lookNow() {
      if (looking) return;
      try {
        await look();
      } catch {
        if (!unlocked()) return;
        problem = 'The drives could not be read. Try again in a moment.';
        changed();
      }
      await refresh();
    }

    /** One new reading for each start on one drive and each end of work, which the kept reading does not have. */
    function catchUp() {
      const {operation, start} = current();
      if (looking || !AnimaTwoDrivesState.outdated(report(), current())) return;
      const key = JSON.stringify([start, operation?.id, operation?.endedAt]);
      if (key === looked) return;
      looked = key;
      look().catch(() => {});
    }

    /** The state and the step, not each percent, in the region that stays when the page is drawn again. */
    function announce() {
      const now = found();
      if (!now || !shows()) return;
      const text = `${AnimaTwoDrivesPage.title(now, view())}.${now.operation && !now.operation.endedAt ? ` ${words.step({...now.operation, percent: undefined})}.` : ''}`;
      if (told && told !== text) document.querySelector('[data-home-status]').textContent = text;
      told = text;
    }

    function poll() {
      clearTimeout(timer);
      if (!able() || !unlocked() || !shows()) return;
      const active = AnimaTwoDrivesState.active(current().operation);
      timer = setTimeout(async () => {
        // The server renews the kept reading by itself, for example when a drive goes away.
        if (!active && unlocked() && shows()) await drives.refresh();
        if (unlocked() && shows()) void refresh();
      }, active ? ACTIVE : CALM);
    }

    async function refresh() {
      if (!able()) return;
      await job.refresh();
      if (!unlocked()) return;
      catchUp();
      announce();
      poll();
    }

    async function resume() {
      try {
        await call('drive-resume');
      } catch (error) {
        const known = words.refusal(error);
        throw known ? Error(known.text) : error;
      } finally {
        if (unlocked()) await settled();
      }
    }
    /** A read that started before a change can still show the old state. */
    async function settled() {
      if (job.loading) await job.refresh();
      await refresh();
    }

    const flow = AnimaTwoDrivesFlow.create({call, dialog, unlocked, size, report, look, started: settled});
    const clicks = {
      'two-drives-look': lookNow, 'two-drives-resume': resume, 'two-drives-choose': data => flow.choose(data.kind),
      'two-drives-add': data => flow.add(data.drive), 'two-drives-plan': data => flow.confirm(data.drive),
    };

    return {
      refresh, submit: flow.submit,
      handle: (name, data) => Object.hasOwn(clicks, name) ? Promise.resolve(clicks[name](data)) : undefined,
      render() { const now = found(); return now ? AnimaTwoDrivesPage.render(now, view()) : ''; },
      need() { const now = found(); return now && AnimaTwoDrivesPage.need(now); },
      warning() { const now = found(); return now && AnimaTwoDrivesPage.warning(now); },
      cover() { const now = found(); return now && AnimaTwoDrivesState.cover(now); },
      clear() {
        clearTimeout(timer);
        job.clear();
        flow.clear();
        looking = failed = false;
        problem = told = looked = '';
      },
    };
  },
};
