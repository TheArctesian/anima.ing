/*
 * Choosing a drive, its plan, and the last four characters of its serial number. Nothing is erased before the
 * owner typed them, and the session and the storage program compare the drive again.
 */
window.AnimaTwoDrivesFlow = {
  create({call, dialog, unlocked, size, report, look, started}) {
    const {action, busy, html, notice, row} = AnimaParts;
    const words = AnimaDriveWords;
    const {named, LIMITS} = AnimaTwoDrivesPage;
    const cancel = action({label: 'Cancel', action: 'close'});
    const FORM = 'two-drives-form';
    const TYPED = 4;
    const UNCERTAIN = 'The server did not say whether the work started. Close this and look at the page before you try again.';
    const titles = {protect: 'Turn on two-drive protection', replace: 'Replace the missing drive', back: 'Add the drive back'};
    const buttons = {protect: 'Erase this drive and turn on', replace: 'Erase this drive and repair'};
    const ask = request => dialog.guard(request, {active: unlocked});
    let offer = null;

    /** A warning that already says what is on the drive. */
    const SAME = {'another-installation': 'another-installation', 'old-copy': 'another-drive-is-safer'};
    const contents = ({holds}, warnings) => warnings.includes(SAME[holds]) ? ''
      : `${words.holds(holds)}.${holds === 'nothing' ? '' : ' You cannot get it back.'}`;

    /** Which drive has the unused space. A new drive keeps a little of itself free (plan/space.rs), so equal drives differ a little too. */
    function unusedWords({usableAfter, unused}, {bytes}) {
      if (!(unused > 0)) return '';
      if (unused < bytes / 50) return 'A small part of one drive stays unused, because both drives need the same space.';
      const smaller = usableAfter >= bytes * 0.99 - 1.01 * 1024 ** 3;
      return smaller ? `${size(unused)} of the drive in use stays unused, because this drive is smaller.`
        : `${size(unused)} of this drive stays unused, because the other drive is smaller.`;
    }

    const wait = (kind, line) => dialog.modal(titles[kind], html`<p role="status" data-two-drives-wait>${line}</p>`, cancel);

    /** The plan of one drive, or why it has none. Undefined when the dialog is gone. */
    async function plan(kind, drive) {
      try {
        const answer = await ask(call('drive-plan', {kind, drive: drive.id}));
        if (answer === dialog.superseded) return undefined;
        if (!Array.isArray(answer?.erase) || answer.erase.length !== 1) throw Error('Unknown plan.');
        return {kind, drive, plan: answer, erase: answer.erase[0]};
      } catch (error) {
        return {kind, drive, refused: words.refusal(error) ?? {text: 'The server could not check this drive. Try again.'}};
      }
    }

    function choiceRow(found) {
      const {drive, erase, refused} = found;
      return row({
        title: drive.model || 'Unnamed drive', attributes: {'data-two-drives-drive': drive.id},
        details: [[size(drive.bytes), drive.serial ? `Serial ${drive.serial}` : 'No serial number'].join(' · '),
          erase ? words.holds(erase.holds) : html`<span class="tone-warning">${refused.text}</span>`],
        actions: erase ? action({label: 'Choose', action: 'two-drives-plan', glyph: null, data: {drive: drive.id}, ariaLabel: `Choose ${named(drive)}`}) : undefined,
      });
    }

    /** reason: why an earlier choice came back to this list. */
    async function choose(kind, reason = '') {
      offer = null;
      wait(kind, 'Looking for drives…');
      try {
        if (await ask(look()) === dialog.superseded) return;
      } catch {
        return stop(kind, 'The drives could not be read. Try again in a moment.');
      }
      const offers = [];
      for (const drive of AnimaTwoDrivesState.unused(report())) {
        const found = await plan(kind, drive);
        if (!found) return;
        offers.push(found);
        if (found.refused?.whole) return stop(kind, found.refused.text);
      }
      offer = offers;
      const list = offers.length ? html`<p>Everything on the drive you choose will be erased.</p><div data-two-drives-list>${offers.map(choiceRow)}</div>`
        : html`<p>No other drive is connected. Connect an internal drive of at least 32 GiB, then look again.</p>`;
      dialog.modal(titles[kind], html`${reason ? notice({tone: 'warning', title: reason, live: true}) : ''}${list}`,
        html`${offers.some(found => found.plan) ? '' : action({label: 'Look again', action: 'two-drives-choose', glyph: 'renew', data: {kind}})}${cancel}`);
    }

    function stop(kind, text) {
      dialog.modal(titles[kind], notice({tone: 'warning', title: text, live: true}), html`${
        action({label: 'Try again', action: 'two-drives-choose', glyph: 'renew', data: {kind}})}${action({label: 'Close', action: 'close'})}`);
    }

    /** A drive that came back needs no choice, only its plan. */
    async function add(id) {
      const drive = AnimaTwoDrivesState.unused(report()).find(entry => entry.id === id);
      if (!drive) return choose('replace', words.refusal({code: 'unknown-drive'}).text);
      wait('back', 'Checking the drive…');
      const found = await plan('replace', drive);
      if (!found) return undefined;
      if (found.refused) return found.refused.whole ? stop('replace', found.refused.text) : choose('replace', `${named(drive)}: ${found.refused.text}`);
      offer = [{...found, title: 'back'}];
      return confirm(id);
    }

    function confirm(id) {
      const found = offer?.find(entry => entry.drive.id === id && entry.plan);
      if (!found) return;
      const {kind, title = kind, erase, plan: offered} = found;
      const warnings = offered.warnings ?? [];
      const notes = [...warnings.filter(code => code !== 'space-unused').map(words.warning), unusedWords(offered, erase)].filter(Boolean);
      const short = [...erase.serial.trim()].length <= TYPED;
      const figure = (label, value) => html`<div><dt>${label}</dt><dd>${value}</dd></div>`;
      dialog.modal(titles[title], html`<div data-two-drives-plan><p class="tone-down"><strong>This drive will be ERASED</strong></p>
        ${row({title: erase.model || 'Unnamed drive', details: [`${size(erase.bytes)} · Serial ${erase.serial}`, contents(erase, warnings)]})}
        <dl class="figures">${figure('Space afterwards', size(offered.usableAfter))}</dl>
        ${notes.map(title => notice({tone: 'warning', title}))}<p class="hint">${LIMITS}</p></div>
        <form id="${FORM}" data-drive="${id}"><label>${short ? 'Type the serial number of this drive' : 'Type the last 4 characters of the serial number'}<input name="last" maxlength="16" autocomplete="off" autocapitalize="off" spellcheck="false" required aria-describedby="two-drives-message"></label>
        <p class="message" id="two-drives-message" role="alert"></p>${action({label: buttons[kind], tone: 'danger', glyph: null, submit: true})}</form>`, cancel);
    }

    async function erase(form) {
      const found = offer?.find(entry => entry.drive.id === form.dataset.drive);
      if (!found) return;
      const {kind, plan: {plan: token}, erase: {model, serial}} = found;
      form.querySelector('.message').textContent = '';
      const release = busy(form.querySelector('[type=submit]'));
      try {
        const done = await ask(call('drive-erase', {kind, plan: token, drive: {model, serial}, lastFour: form.elements.last.value, confirmed: true}));
        if (done === dialog.superseded) return;
        offer = null;
        await started();
        if (unlocked()) dialog.close();
      } catch (error) {
        await refused(kind, error, form);
      } finally {
        release();
      }
    }

    /** Wrong characters and a busy server leave the plan as it is. Any other refusal used it up. */
    async function refused(kind, error, form) {
      const told = words.refusal(error);
      if (!told) {
        void started();
        throw Error(UNCERTAIN);
      }
      if (['last-four', 'busy'].includes(error.code)) {
        form.elements.last.select();
        throw Error(told.text);
      }
      await choose(kind, told.text);
    }

    return {
      choose, add, confirm,
      submit: form => form.id === FORM ? erase(form) : undefined,
      clear() { offer = null; },
    };
  },
};
