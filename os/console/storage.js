window.AnimaStorage = {
  create({call, supports, redraw, size, dialog, unlocked, shows}) {
    const {action, html, pageHeader, pageLink, reading, row, section} = AnimaParts;
    const drives = AnimaDrives.create({call, supports, size, changed: redraw, live: () => twoDrives.cover()});
    const twoDrives = AnimaTwoDrives.create({call, supports, dialog, unlocked, shows, size, drives, changed: redraw});
    const volumes = AnimaReading.create({
      call, op: 'data-volumes', notifyStart: true, changed: redraw,
      accept(value) {
        if (!Array.isArray(value)) throw Error('Data volumes are not a list.');
        return value;
      },
    });
    const states = {
      'not-mounted': 'Recorded filesystem is unmounted',
      'unexpected-mount': 'Unexpected filesystem mounted here',
      unavailable: 'Mount or capacity is unavailable',
    };
    const free = storage => storage.available ?? storage.total - storage.used;
    const line = storage => storage ? `${size(free(storage))} free of ${size(storage.total)}` : 'Free space is not known';

    function volumeRow(volume) {
      const capacity = volume.state === 'mounted' ? volume.capacity : null;
      const status = capacity
        ? html`${size(capacity.available)} available of ${size(capacity.total)}<br>${size(capacity.used)} used`
        : (Object.hasOwn(states, volume.state) ? states[volume.state] : states.unavailable);
      return row({
        title: volume.model || `Data volume ${volume.uuid.slice(0, 8)}`,
        details: html`<code>${volume.mountpoint}</code>`, value: status, glyph: 'data-base',
        attributes: {'data-volume-state': volume.state},
      });
    }

    const dataVolumes = () => section({
      title: 'Data volumes', attributes: {'data-data-volumes': true},
      children: html`<div class="card">${reading(volumes, {
        loading: 'Reading data volumes…', unavailable: 'Data volume status is unavailable.',
        empty: 'No data volumes configured.', render: list => list.map(volumeRow),
      })}</div>`,
    });

    function system(storage) {
      if (!storage) return html`<p>System storage is unavailable.</p>`;
      const values = [['Used', storage.used], ['Available', free(storage)], ['Total', storage.total]];
      return html`${drives.bar(storage)}<dl class="figures">${values.map(([label, bytes]) =>
        html`<div><dt>${label}</dt><dd>${size(bytes)}</dd></div>`)}</dl>`;
    }

    function devices(state) {
      const disks = (state?.drives || []).filter(disk => disk.type === 'disk').map(disk =>
        row({title: disk.model || disk.name, details: '/dev/' + disk.name, value: size(disk.size), glyph: 'data-base'}));
      if (!disks.length) return '';
      return drives.listed
        ? html`<details><summary>Physical disks</summary>${disks}</details>`
        : section({title: 'Physical disks', children: html`<div class="card">${disks}</div>`});
    }

    function render(state) {
      const again = action({label: 'Refresh', action: 'storage-refresh', busy: volumes.loading || drives.loading, glyph: 'renew', ariaLabel: 'Refresh drives and volumes'});
      return html`<div class="page-top"><div>${pageHeader({title: 'Drives', detail: line(state?.storage)})}</div>${again}</div>
        <div class="home-grid"><div class="home-main">${twoDrives.render()}${
        section({title: 'What fills the system drive', children: html`<div class="card">${system(state?.storage)}${drives.shares()}</div>`})}${
        drives.list()}${dataVolumes()}${devices(state)}</div>
        <div class="home-side">${section({title: 'If a drive fails', children: html`<div class="card">${drives.warning()}</div>`})}${
        section({title: 'System updates', children: html`<div class="card"><p>If you go back to the previous system, your data stays as it is.</p>${pageLink('Updates', 'OS updates', '')}</div>`})}</div></div>`;
    }

    const summary = state => section({title: 'Drives', attributes: {'data-home-drives': true}, children: html`<div class="card">${
      html`<p class="free">${line(state?.storage)}</p>`}${drives.bar(state?.storage)}${drives.verdict()}${drives.warning()}${
      pageLink('Storage', 'See drives', '')}</div>`});

    /** Home tells the missing system drive once, in the words of the two-drive protection. */
    const driveCheck = () => drives.check({told: Boolean(twoDrives.need() || twoDrives.warning())});
    /** The work is read after the drives, because it says what the kept reading does not know yet. */
    async function readDrives() {
      await drives.refresh();
      if (unlocked()) await twoDrives.refresh();
    }

    return {
      render, summary, driveCheck, driveNeed: twoDrives.need, driveWarning: twoDrives.warning, readDrives, handle: twoDrives.handle, submit: twoDrives.submit,
      settled: async () => { if (drives.loading) await readDrives(); },
      clear() { volumes.clear(); drives.clear(); twoDrives.clear(); },
      refresh: () => Promise.all([volumes.refresh(), readDrives()]),
    };
  },
};
