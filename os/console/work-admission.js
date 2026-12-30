window.AnimaWorkAdmission = (() => {
  const labels = {
    maintenance: ['Maintenance is holding new work', 'Review the pending operation to reopen admission.'],
    reconciling: ['Recovering previous work', 'New work waits for this boot’s recovery checks.'],
    draining: ['Paused by the operator', 'Review maintenance to resume new agent and build work.'],
    'update-window': ['Update window is holding new work', 'Existing work can finish. Review the scheduled restart in Updates.'],
    'hosting-pressure': ['Hosting memory pressure', 'New agent and build work waits while this computer protects hosted applications.'],
    'pressure-unavailable': ['Waiting for a fresh hosting pressure check', 'New work waits for a current sample.'],
  };

  function render(state) {
    if (state === undefined || state === 'clear') {
      return state === 'clear' && AnimaLockWelcome.enrolled()
        ? '<p class="admission-clear" data-work-admission role="status">New agent and build work is accepted.</p>' : '';
    }
    const [title, detail] = Object.hasOwn(labels, state) ? labels[state]
      : ['Work admission is unavailable', ''];
    const next = state === 'update-window' ? AnimaParts.pageLink('Updates', 'View activation window', '')
      : state === 'maintenance' || state === 'draining'
        ? AnimaParts.action({label: 'Review maintenance', action: 'maintenance-review'}) : '';
    return `<section class="notice warning" data-work-admission aria-label="New agent and build work">
      <div role="status"><small class="overline">New agent and build work</small><br><strong>${title}</strong>${detail ? `<p>${detail}</p>` : ''}</div>${next}</section>`;
  }

  /** What a person can do about a hold, and where: [words, page or action]. */
  const steps = {
    maintenance: ['Review maintenance', {action: 'maintenance-review'}],
    draining: ['Review maintenance', {action: 'maintenance-review'}],
    'update-window': ['See the planned restart', {page: 'Updates'}],
    'hosting-pressure': ['Stop an app that you do not need', {page: 'Workloads'}],
    'pressure-unavailable': ['See what is running', {page: 'Workloads'}],
    reconciling: ['See what is running', {page: 'Workloads'}],
  };

  /** The hold as one row of Home; empty when new work can start or when that is still being read. */
  function overview(state) {
    if (state === undefined || state === 'clear') return '';
    const known = Object.hasOwn(labels, state);
    const [step, data] = known ? steps[state] : ['Open diagnostics', {page: 'Recovery'}];
    return AnimaParts.html`<div data-work-admission>${AnimaParts.linkRow({
      glyph: data.page ?? 'locked', data, title: known ? 'New agent and build work waits' : 'It is not known whether new work can start',
      detail: known ? `${labels[state][0]}. ${step}` : step,
    })}</div>`;
  }

  function create(call, changed) {
    const admission = AnimaReading.create({call, op: 'work-admission', equal: (a, b) => a === b, changed});
    return {clear: admission.clear, refresh: admission.refresh, render: () => render(admission.value),
      overview: () => overview(admission.value), accepted: () => admission.value === 'clear' && AnimaLockWelcome.enrolled()};
  }

  return {create, render};
})();
