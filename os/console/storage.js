window.AnimaStorage = {
  create({call, redraw, size}) {
    const {action, html, notice, pageHeader, reading, row, section, trusted} = AnimaParts;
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

    function dataVolumes() {
      const refresh = action({label: 'Refresh data volumes', action: 'storage-refresh', glyph: 'renew', busy: volumes.loading});
      return section({
        title: 'Data volumes', attributes: {'data-data-volumes': true},
        children: [reading(volumes, {
          loading: 'Reading data volumes…', unavailable: 'Data volume status is unavailable.',
          empty: 'No data volumes configured.', render: list => list.map(volumeRow),
        }), refresh],
      });
    }

    function persistent(storage) {
      if (!storage) return trusted('<p>System storage is unavailable.</p>');
      const values = [
        ['Used', storage.used],
        ['Available', storage.available ?? storage.total - storage.used],
        ['Total', storage.total],
      ];
      return html`<div class="numbers">${values.map(([label, bytes]) =>
        html`<div><div class="overline">${label}</div><div class="number">${size(bytes)}</div></div>`)}</div>`;
    }

    function render(state) {
      const drives = (state?.drives || []).filter(drive => drive.type === 'disk').map(drive =>
        row({title: drive.model || drive.name, details: '/dev/' + drive.name, value: size(drive.size), glyph: 'data-base'}));
      return html`${pageHeader({title: 'Storage', detail: 'Disks and persistent capacity on this computer.'})}
        ${section({title: 'System storage', children: persistent(state?.storage)})}${dataVolumes()}
        ${drives.length ? section({title: 'Physical disks', children: drives}) : ''}
        ${notice({title: 'OS rollback keeps the current workload data.'})}`;
    }

    return {clear: volumes.clear, refresh: volumes.refresh, render};
  },
};
