/* "Check this machine" (AOS-048): the report of the machine itself, faults first. The page changes nothing. */
window.AnimaMachineCheck = (() => {
  const {action, html, loading, notice, row, section} = AnimaParts;
  const states = {
    problem: {label: 'Problem', glyph: 'activity'},
    'could-not-check': {label: 'Could not check', glyph: 'activity'},
    ok: {label: 'OK', glyph: 'checkmark'},
  };
  const order = Object.keys(states);

  function accept(report) {
    if (!report?.checks?.length || !report.checks.every(check => Object.hasOwn(states, check.state))) throw new Error('Unknown report');
    return [...report.checks].sort((left, right) => order.indexOf(left.state) - order.indexOf(right.state));
  }

  function summary(checks) {
    const count = state => checks.filter(check => check.state === state).length;
    const [problems, unchecked] = [count('problem'), count('could-not-check')];
    if (!problems && !unchecked) return 'All checks are OK.';
    return [
      problems ? `${problems} ${problems === 1 ? 'problem' : 'problems'} found.` : 'No problem found.',
      unchecked ? `${unchecked} could not be checked.` : '',
    ].join(' ').trim();
  }

  const result = ({id, title, state, reason, help}) => row({
    title, details: state === 'ok' ? reason : [reason, `Help: ${help}`], value: states[state].label,
    glyph: states[state].glyph, attributes: {'data-check': id}, valueAttributes: {'data-check-state': state},
  });
  const results = checks => html`${notice({tone: checks.some(({state}) => state !== 'ok') ? 'warning' : 'info', title: summary(checks)})}${checks.map(result)}`;

  function create({call}) {
    const report = AnimaReading.create({call, op: 'machine-check', accept, notifyStart: true, changed: redraw});
    const body = () => {
      if (report.loading) return loading({label: 'Checking this machine…'});
      if (report.value === undefined) return '';
      return report.value ? results(report.value) : notice({tone: 'warning', title: 'The check did not finish, so the state of this machine is not known. Try again.'});
    };
    const render = () => section({title: 'Check this machine', attributes: {'data-machine-check': ''}, children: html`${row({
      title: 'What is wrong, and what to do', details: 'Docker, disk, memory, network, private link, updates, workspace image, agent sign-in, clock and watchdog. Nothing is changed.',
      value: action({label: 'Check now', ariaLabel: 'Check this machine now', action: 'machine-check', glyph: 'activity', busy: report.loading}), glyph: 'bare-metal-server',
    })}<div data-machine-report aria-live="polite">${body()}</div>`});

    function redraw() {
      const target = document.querySelector('[data-machine-check]');
      if (!target) return;
      target.querySelector('[data-machine-report]').innerHTML = String(body());
      const button = target.querySelector('[data-action=machine-check]');
      if (report.loading) button.setAttribute('aria-disabled', 'true');
      else button.removeAttribute('aria-disabled');
    }
    return {render, refresh: report.refresh, clear: report.clear};
  }
  return {create};
})();
