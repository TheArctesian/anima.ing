/*
 * What the codes of two-drive protection say on the page. The storage program owns the codes
 * (crates/anima-os-storage/src/protection) and os/tests/console/two-drive-codes.mjs finds one without words.
 */
window.AnimaDriveWords = (() => {
  const TRY = 'Try again';
  /** Why a drive, or the whole server, was refused. `whole` is not about the one drive that was asked for. */
  const refusals = {
    'unknown-drive': {text: 'This drive is not connected any more.'},
    'no-serial': {text: 'It reports no serial number, so it cannot be told apart from another drive.'},
    'same-serial': {text: 'Two drives report the same serial number. Disconnect one of them.'},
    'system-drive': {text: 'The server runs from this drive.'},
    'in-use': {text: 'It is in use. Stop what uses it first.'},
    'data-volume': {text: 'It is a data drive of this server.'},
    'pool-member': {text: 'It belongs to a set of drives. Erasing it can destroy files on the others. Take it out of that set first.'},
    'other-server-pair': {text: 'It is one of two system drives of another Anima OS server. Erasing it can destroy the files of that server. If nobody needs them any more, empty this drive on another computer first.'},
    'drive-failing': {text: 'It says that it is failing. Use another drive.'},
    'unsuitable-drive': {text: 'The server cannot use this drive. It must be a fixed, internal drive of at least 32 GiB.'},
    'too-small': {text: 'It is too small for what is on this server.'},
    'old-copy-connected': {text: 'Another connected drive holds an old copy of this server. Choose that drive, or disconnect it first.'},
    'system-drive-failing': {whole: true, text: 'The drive that the server runs on is failing. Make a backup before anything else.'},
    encrypted: {whole: true, text: 'This server is encrypted. Two-drive protection does not work with that yet.'},
    'no-start-rule': {whole: true, text: 'This server cannot start from two drives yet. Update Anima OS and restart first.'},
    'no-loader-word': {whole: true, text: 'This computer does not tell Anima OS from which drive it started, so it could not start with two drives. Your server stays on one drive.'},
    'already-two-drives': {whole: true, text: 'The server already uses two drives.'},
    'one-drive': {whole: true, text: 'The server uses one drive only. Turn on two-drive protection instead.'},
    'nothing-missing': {whole: true, text: 'No drive is missing, so there is nothing to replace.'},
    'unknown-layout': {whole: true, text: 'The drives are not in a state that Anima OS knows, so nothing can be changed here.'},
    'update-open': {whole: true, text: 'A system update is in progress. Finish it and restart first.'},
    busy: {whole: true, text: 'The server is busy with other work on the drives or with an update. Wait a moment, then try again.'},
    'plan-expired': {text: 'You had ten minutes to confirm, and they are over. Nothing was erased. Choose the drive again.'},
    'plan-changed': {text: 'Something about the drives changed after you chose. Nothing was erased. Choose the drive again.'},
    'not-confirmed': {text: 'The confirmation did not fit the drive. Nothing was erased. Choose the drive again.'},
    'last-four': {text: 'These are not the last characters of the serial number. Nothing was erased. Look at the label of the drive and type them again.'},
    'nothing-to-resume': {text: 'There is no stopped work to go on with. Choose a drive instead.'},
    refused: {text: 'The server did not accept this. Nothing was erased.'},
  };
  /** Why the work ended early. next: `again` goes on, `choose` needs a drive again, `none` is only advice. */
  const failures = {
    'not-started': {next: 'choose', text: 'The work did not start. Nothing was erased.'},
    'damaged-files': {next: 'again', text: 'Some files are damaged on both drives. Bring them back from a backup or delete them, then try again. The system log has their names.'},
    'check-failed': {next: 'again', text: 'The two drives could not be compared to the end. Look at the health of both drives below, then try again.'},
    'boot-copy-failed': {next: 'again', text: 'Your files are on both drives, but the server cannot start from the new one yet.'},
    'boot-partition': {next: 'again', text: 'The start files on one of the drives cannot be written. Look at the health of both drives below, then try again.'},
    'not-mirrored': {next: 'again', text: 'Not everything fits on both drives. Free some space, then try again.'},
    'step-failed': {next: 'again', text: 'A step did not work. The server goes on with the drive that holds your files.'},
    busy: {next: 'again', text: 'The server was busy with other work on the drives.'},
    'no-loader-word': {next: 'none', text: 'This computer does not tell Anima OS from which drive it started, so it could not start with two drives. The server goes on with one drive.'},
    'new-drive-absent': {next: 'choose', text: 'The new drive is not connected. Connect it, then choose it again.'},
    'new-drive-changed': {next: 'choose', text: 'The new drive was in use, or it changed after you confirmed. It was not erased.'},
    'new-drive-lost': {next: 'choose', text: 'The new drive stopped working. Check its cable, or use another drive.'},
    'drive-lost': {next: 'choose', text: 'One of the two drives is gone. Check its cable, or replace it.'},
    'no-progress': {next: 'choose', text: 'The new drive could not be filled. Check it, or use another drive.'},
    'old-drive-lost': {next: 'none', text: 'The first drive stopped working. Do not restart the server: it may not start again. Make a backup now, and connect the first drive again if you can.'},
    'old-drive-needed': {next: 'none', text: 'The first drive stopped working before everything was copied, and the server cannot save anything now. Connect the first drive again, then restart.'},
  };
  /** Linux takes no more writes after the new drive drops out of a repair, until a restart.
   * `sign` starts the message of the program only when that drive is the cause: its code has other causes too. */
  const readOnly = {
    title: 'The server cannot save anything', sign: 'The new drive was lost', lost: 'The new drive was lost during the repair.',
    rest: 'Files saved before that are on the other drive.', next: 'Restart the server to go on.',
  };
  // Shown only when the server can save again and the work did not go on by itself.
  failures['server-read-only'] = {next: 'choose', text: 'The server could not save anything, so the work stopped.'};
  const warnings = {
    'system-drive-failing': 'The drive that the server runs on now shows errors. Make a backup before you go on.',
    'another-drive-is-safer': 'This drive holds an old copy of this server. You lose it. An empty drive is safer: if the drive in use has damaged files, the old copy can be the last good one.',
    'more-than-a-copy': 'There is more on this drive than the old copy. You lose that too.',
    'another-installation': 'Another installed system is on this drive. You lose it.',
    'health-unknown': 'The health of this drive could not be read.',
    'health-watch': 'This drive shows early signs of trouble. A healthy one is better.',
    'space-unused': 'One drive is larger than the other. The rest of it stays unused.',
  };
  const holds = {
    nothing: 'It is empty', 'old-copy': 'It holds an old copy of this server',
    'another-installation': 'It holds another installed system', files: 'It holds files',
  };
  const phases = {
    marking: 'Getting ready', erasing: 'Erasing the new drive', joining: 'Adding the new drive', balancing: 'Copying your files',
    checking: 'Comparing both drives', 'copying-boot': 'Making both drives able to start the server', finishing: 'Finishing', done: 'Done',
  };
  const order = Object.keys(phases).slice(0, -1);
  const known = (list, key) => Object.hasOwn(list, key) ? list[key] : undefined;

  /** The sentence for an error of the session. Undefined when it has no code, so nothing certain is known. */
  const refusal = error => error.code === undefined ? undefined : known(refusals, error.code) ?? {text: refusals.refused.text, unknown: true};
  const failure = code => known(failures, code) ?? {next: 'again', text: 'The work stopped early. The server goes on with the drive that holds your files.'};

  /** "Step 4 of 7: Copying your files, 38%". The comparison alone has no steps. */
  function step({kind, phase, percent}) {
    const at = order.indexOf(phase);
    const name = known(phases, phase) ?? 'Working';
    const words = kind === 'check' || at < 0 ? name : `Step ${at + 1} of ${order.length}: ${name}`;
    return Number.isFinite(percent) ? `${words}, ${Math.round(percent)}%` : words;
  }

  return {
    TRY, readOnly, refusal, failure, step, order,
    warning: code => known(warnings, code) ?? 'The server found something unusual about this drive.',
    holds: code => known(holds, code) ?? 'It is not known what is on it',
    codes: {refusals, failures, warnings, holds, phases},
  };
})();
