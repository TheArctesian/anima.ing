/* The part "Two-drive protection" of the page Drives, and its warning on Home. It only draws. */
window.AnimaTwoDrivesPage = (() => {
  const {action, html, notice, section} = AnimaParts;
  const named = drive => `${drive?.model || 'Unnamed drive'}${drive?.serial ? ` · Serial ${drive.serial}` : ''}`;
  const sized = (drive, size) => [drive.model || 'Unnamed drive', Number.isFinite(drive.bytes) ? size(drive.bytes) : '', drive.serial ? `Serial ${drive.serial}` : ''].filter(Boolean).join(' · ');
  const connected = (list, size) => `Connected: ${list.map(drive => sized(drive, size)).join(' and ')}.`;
  const together = list => list.map(named).join(' and ');
  const choose = (label, kind, tone = 'primary') => action({label, action: 'two-drives-choose', tone, glyph: null, data: {kind}});
  const again = label => action({label, action: 'two-drives-resume', tone: 'primary', glyph: 'renew'});
  const look = (label, tone, busy) => action({label, action: 'two-drives-look', tone, glyph: 'renew', busy});
  const LIMITS = 'This is not a backup: a file that you delete is deleted on both drives. The space is that of the smaller drive.';
  const OFF = 'With a second drive, this server keeps everything on both. If one drive fails, it goes on with the other.';
  const KEEP = 'You can use the server. Leave it on if you can. After a restart the work goes on.';

  /** The restart of the footer, with its own checks and confirmation. */
  const restart = () => action({label: 'Restart', action: 'restart', tone: 'primary', glyph: 'renew'});
  /** Without the first drive a restart does not help, so that drive comes first and no button restarts. */
  const stuck = ({repair, first}) => {
    if (first) return AnimaDriveWords.failure('old-drive-needed').text;
    const {lost, rest, next} = AnimaDriveWords.readOnly;
    return [repair ? lost : '', rest, next].filter(Boolean).join(' ');
  };

  /** tone, title, lines and buttons of each state. */
  const states = {
    readOnly: found => ['down', AnimaDriveWords.readOnly.title, [stuck(found)], found.first ? '' : restart()],
    unread: (found, {looking}) => ['quiet', 'The drives have not been read yet', [], look('Look for drives', 'default', looking)],
    unknown: (found, {looking}) => ['warning', 'The state of the drives is not known',
      ['Do not count on a second copy. Make a backup of anything you need, then look again.'], look('Look again', 'default', looking)],
    single: (found, {looking}) => ['quiet', 'Off. No second drive is connected',
      [OFF, 'Connect an internal drive of at least 32 GiB, then look again.'], look('Look for drives', 'primary', looking)],
    off: ({spare}, {looking, size}) => ['quiet', 'Off. The other drive cannot be used',
      [OFF, `${connected(spare, size)} It needs at least 32 GiB, a serial number and good health.`],
      [look('Look for drives', 'primary', looking), choose('See why', 'protect', 'default')]],
    ready: ({spare}, {size}) => ['quiet', 'Off. Ready to turn on', [OFF, connected(spare, size)], choose('Turn on protection', 'protect')],
    working: found => ['warning', 'Your files are not protected yet', [KEEP], '', found.operation],
    repairing: found => ['warning', 'Repairing. Your files are not protected yet', [KEEP], '', found.operation],
    comparing: found => ['quiet', 'Comparing both drives', ['Your files are on both drives. The server compares them after it did not shut down normally, or when you ask. You can use it.'], '', found.operation],
    protected: (found, {report, old}) => old
      ? ['quiet', `Protected when it was last checked, ${old}`, [`Everything was on both drives: ${together(AnimaTwoDrivesState.system(report))}.`], '']
      : ['good', 'Protected', [AnimaTwoDrivesState.system(report).length === 2 ? `Everything is on both drives: ${together(AnimaTwoDrivesState.system(report))}.` : 'Everything is on both drives.'], ''],
    unfinished: () => ['warning', 'Your files are not protected yet', ['The second copy is not complete.'], again('Try again')],
    alone: ({missing}, {looking}) => ['down', 'The server runs on one drive', [
      missing ? `Missing: ${named(missing)}.` : looking ? 'Looking for the drive that is missing…' : 'The other drive is missing.',
      'Your files are on the drive that is left. If that one fails too, you lose them. Check the cable of the missing drive, or replace it.'],
    [choose('Replace the drive', 'replace'), look('Look again', 'default', looking)]],
    returned: ({back}) => ['down', 'A drive came back with old data', [
      `${named(back)}. The server went on without it, so its copy is old and is not used.`, 'The server runs on one drive until you add this one again. Adding it erases it and copies everything to it.'],
    [action({label: 'Add it back', action: 'two-drives-add', tone: 'primary', glyph: null, data: {drive: back.id}}), choose('Use another drive', 'replace', 'default')]],
    differ: () => ['warning', 'The two drives are not equal', ['The server found errors on a drive, so not every file is known to be good on both. Compare them again. If this comes back, replace the drive with errors.'], again('Compare again')],
    failed: ({text, next, operation, missing}) => ['down', operation.kind === 'check' ? 'The comparison did not finish' : operation.kind === 'replace' ? 'The repair did not finish' : 'Two-drive protection did not finish', [text, missing ? `Missing: ${named(missing)}.` : ''],
      next === 'again' ? again(AnimaDriveWords.TRY) : next === 'choose' ? choose('Choose a drive', operation.kind === 'protect' ? 'protect' : 'replace') : ''],
  };

  function progress(operation, unread) {
    if (!operation) return '';
    const percent = Number.isFinite(operation.percent) ? Math.min(100, Math.max(0, operation.percent)) : undefined;
    // The title of the page already says that the drives are compared.
    const line = operation.kind !== 'check' ? AnimaDriveWords.step(operation) : percent === undefined ? '' : `${Math.round(percent)}%`;
    return html`<div class="job" data-two-drives-step>${line ? html`<div class="job-line"><span>${line}</span></div>` : ''}${
      percent === undefined ? '' : html`<progress max="100" value="${percent}" aria-label="${AnimaDriveWords.step({...operation, percent: undefined})}"></progress>`}${
      unread ? html`<small>The progress could not be read just now.</small>` : ''}</div>`;
  }

  function render(found, view) {
    const [tone, title, lines, actions, operation] = states[found.state](found, view);
    return section({title: 'Two-drive protection', attributes: {'data-two-drives': found.state}, children: html`<div class="card"><div class="line"><span class="dot tone-${tone}" aria-hidden="true"></span><strong>${title}</strong></div>${
      progress(operation, view.unread)}${lines.filter(Boolean).map(line => html`<p>${line}</p>`)}${
      view.problem ? notice({tone: 'warning', title: view.problem, live: true}) : ''}${
      actions ? html`<div class="actions">${actions}</div>` : ''}<p class="hint">${LIMITS}</p></div>`});
  }

  const title = (found, view) => states[found.state](found, view)[1];

  const banner = (heading, lines, button) => ({title: heading, markup: html`<section class="notice warning home-warning" data-home-warning><div><h2>${heading}</h2>${
    lines.map(line => html`<p>${line}</p>`)}</div>${button}</section>`});

  /**
   * The warning at the top of Home while the server cannot save or runs on one drive, or when a repair failed.
   * Undefined in every other state.
   */
  function warning(found) {
    const {state, missing, back, operation, text, next} = found;
    if (state === 'readOnly') return banner(AnimaDriveWords.readOnly.title, [stuck(found)], found.first ? '' : restart());
    const failed = state === 'failed';
    if (!['alone', 'returned'].includes(state) && !(failed && (missing || operation.kind === 'replace'))) return undefined;
    const one = !failed || Boolean(missing);
    const heading = one ? 'The server runs on one drive' : 'The repair did not finish';
    const lines = [
      one ? 'If this drive fails too, you lose your files.' : '', failed ? `${one ? 'The repair did not finish. ' : ''}${text}` : '',
      back ? `The other drive came back with old data: ${named(back)}.` : missing ? `Drive to replace: ${named(missing)}` : one ? 'The other drive is missing.' : '',
    ].filter(Boolean);
    const label = back ? 'Add the drive back' : failed && next !== 'choose' ? 'See what to do' : 'Replace the drive';
    return banner(heading, lines, action({label, tone: 'primary', glyph: null, data: {page: 'Storage'}}));
  }

  /** What else Home says until the protection is complete again. A comparison, and turning it on, are calm. */
  function need(found) {
    const {state, operation} = found;
    const row = (severity, heading, detail) => ({id: 'two-drives', severity, title: heading, detail});
    if (state === 'repairing') return row('warning', 'The server is not protected yet', AnimaDriveWords.step(operation));
    if (state === 'differ') return row('warning', 'The two drives are not equal', 'Compare them again');
    if (state === 'unfinished') return row('warning', 'The server is not protected yet', 'The second copy is not complete');
    return state === 'failed' && !warning(found) ? row('problem', 'Two-drive protection needs you', found.text) : undefined;
  }

  return {render, need, warning, title, named, LIMITS};
})();
