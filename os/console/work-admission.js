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

  function create(call, changed) {
    const admission = AnimaReading.create({call, op: 'work-admission', equal: (a, b) => a === b, changed});
    return {clear: admission.clear, refresh: admission.refresh, render: () => render(admission.value)};
  }

  return {create, render};
})();
