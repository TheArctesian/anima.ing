/* What the server does with the folders by itself, as sentences: a change that a list does not show yet, the space of the drive, and the daily restore points. */
window.AnimaFolderState = (() => {
  const {html, notice} = AnimaParts;
  const {at, several} = AnimaFolderWords;
  /** A change ends long before this, also on a slow drive. */
  const LONG = 10 * 60;
  const RECENT = 30 * 86_400;

  /** An older system does not give the number. Zero is a change that just began. */
  const isChanging = value => Number.isFinite(value?.changeSeconds);

  /** `late` is the last change of this person when its answer did not come, or when sharing did not follow it. */
  function changing(value, late, what = 'list') {
    if (!isChanging(value)) return '';
    const [title, line] = late?.saved ? [`Your change is saved, but this ${what} may show the folder as it was before.`, 'Sharing on the home network does not follow the change yet. The server tries again by itself.']
      : late ? ['Your last change may still come.', 'Wait until this notice goes before you make the same change again.']
        : ['The server is still making a change, or it waits for sharing on the home network.', `This ${what} may not show the last change yet, or it may show an old name or a removed folder. The page looks again by itself.`];
    return html`<div data-folders-changing>${notice({tone: value.changeSeconds >= LONG ? 'warning' : 'info', live: true, title, line: `${line}${value.changeSeconds >= LONG ? ' This takes longer than expected. If this notice stays, restart the server.' : ''}`})}</div>`;
  }

  const LOW = 'The drive has little free space.';
  const rooms = {
    removing: ['info', 'The server removes its oldest daily restore points until enough is free. You do not have to do anything.'],
    other_files: ['warning', 'Restore points do not fill it, so the server keeps them. Erase files that you do not need, or folders in Removed.'],
    kept_points: ['warning', 'Restore points that the server does not remove by itself can hold the space: the newest ones, and those made by hand. Open a folder and remove the ones that you do not need, or erase folders in Removed.'],
    no_more_points: ['warning', 'The server has no more restore points that it may remove by itself. Erase files that you do not need, folders in Removed, or restore points made by hand.'],
  };
  const OTHER = ['warning', 'Erase files that you do not need, folders in Removed, or restore points made by hand.'];

  /** The state is from the last look of the server, and the free space is of now. So space that came back since then needs no words. */
  function room(value, size) {
    const {state, freeBytes, lowBelowBytes, enoughAboveBytes} = value?.room ?? {};
    const free = Number.isFinite(freeBytes);
    const known = Object.hasOwn(rooms, state ?? '');
    const low = free && Number.isFinite(lowBelowBytes) && freeBytes < lowBelowBytes;
    const enough = free && Number.isFinite(enoughAboveBytes) && freeBytes >= enoughAboveBytes;
    if (known ? enough : !low) return '';
    const [tone, line] = known ? rooms[state] : OTHER;
    return html`<div data-folders-room="${known ? state : 'low'}">${notice({tone, title: LOW, line: `${free ? `${AnimaBackupWords.amount(freeBytes, size)} is free. ` : ''}${line}`})}</div>`;
  }

  /** The first two go away without a person. */
  const passing = {
    busy: 'The server was busy with maintenance.',
    copying: 'A backup read this folder at that time, or Bring over filled it.',
  };
  const needs = {
    clock_not_set: 'The clock of the server was not set. Connect the server to the internet, so that it reaches a time server.',
    no_space: 'The drive had too little free space. Erase folders in Removed, or restore points made by hand that you do not need.',
    missing: 'The files of this folder are not on the drive. Bring them back from a restore point or from a backup.',
  };
  const FAILED = 'The server could not make it. If this happens again, restart the server.';
  const missedOf = folder => typeof folder?.daily?.missed?.code === 'string' ? folder.daily.missed : null;

  /** The list of all folders says only what a person must look at. */
  function rowNote(folder) {
    const missed = missedOf(folder);
    return missed && !Object.hasOwn(passing, missed.code) ? ' · the last daily one was not made' : '';
  }

  function missedNote({code, at: when}) {
    const title = `The last daily restore point was not made${Number.isFinite(when) ? ` (${at(when)})` : ''}.`;
    if (Object.hasOwn(passing, code)) return html`<p data-missed="${code}">${title} ${passing[code]} The next daily run tries again.</p>`;
    return html`<div data-missed="${code}">${notice({tone: 'warning', title, line: Object.hasOwn(needs, code) ? needs[code] : FAILED})}</div>`;
  }

  /** The daily points can be switched off, so nothing here promises the next one. */
  function daily({folder, points}) {
    const facts = folder.daily;
    if (!facts || typeof facts !== 'object' || folder.removed) return '';
    const missed = missedOf(folder);
    const last = Number.isFinite(facts.lastAt) ? `Last daily restore point: ${at(facts.lastAt)}.` : points.some(point => point.kind === 'daily') ? '' : 'There is no daily restore point.';
    const {removedForSpace: count, removedForSpaceAt: gone} = facts;
    const recent = !Number.isFinite(gone) || Date.now() / 1000 - gone < RECENT;
    const removed = Number.isSafeInteger(count) && count > 0 && recent
      ? `To make space, the server removed ${several(count, 'daily restore point', 'daily restore points')}${Number.isFinite(gone) ? `, the last one ${at(gone)}` : ''}. The files in the folder did not change.` : '';
    return html`<div data-daily>${last ? html`<p>${last}</p>` : ''}${missed ? missedNote(missed) : ''}${removed ? html`<p>${removed}</p>` : ''}</div>`;
  }

  return {isChanging, changing, room, rowNote, daily};
})();
