/* The Folders page and the page of one folder as markup. It gets the readings and holds no state. */
window.AnimaFolderPage = (() => {
  const {action, html, icon, linkRow, notice, row, section, trusted} = AnimaParts;
  const {at, filled, lastPoint, several, since, visible} = AnimaFolderWords;
  const {changing, daily, room, rowNote} = AnimaFolderState;
  const SHOWN = 6;
  const UNSUPPORTED = 'This version of Anima OS does not have shared folders.';
  const button = (label, name, key, tone, data = {}, ariaLabel) => action({label, action: name, glyph: null, data: {key, ...data}, tone, ariaLabel});

  /** One compact line: the way back, the title, and the actions of the page. */
  const top = ({title, back, actions, detail}) => html`<div class="page-top folder-top"><div class="folder-title">${
    back ? trusted(`<button type="button" class="quiet utility" data-action="folder-home" aria-label="Back to Folders" title="Back to Folders">${icon('arrow-left')}</button>`) : ''}<div><h1 tabindex="-1">${title}</h1>${
    detail ? html`<p>${detail}</p>` : ''}</div></div><div class="actions folder-actions">${actions}</div></div>`;
  const refresh = busy => action({label: 'Refresh', action: 'folders-refresh', glyph: 'renew', busy});
  const told = text => text ? html`<p class="folder-told" data-folder-told>${text}</p>` : '';
  const old = ({failed, readAt}) => failed ? notice({tone: 'warning', live: true,
    title: `The last check failed. What you see is from ${readAt.toLocaleTimeString([], {timeStyle: 'short'})}.`}) : '';

  function bar({part, nearly}) {
    return part === null ? html`<span class="fill unknown" aria-hidden="true"></span>`
      : trusted(`<span class="fill${nearly ? ' nearly' : ''}" aria-hidden="true"><i style="width:${(part * 100).toFixed(1)}%"></i></span>`);
  }

  function folderRow(folder, {can, size}) {
    const used = filled(folder, size);
    const inner = html`<span class="folder-name">${icon('Folders')}<strong>${visible(folder.name)}</strong></span><span class="folder-used">${bar(used)}<small>${used.text}</small></span><small class="folder-point">${lastPoint(folder)}${rowNote(folder)}</small>`;
    return html`<li>${can('folder-details') ? html`<button type="button" class="folder-row" data-action="folder-open" data-key="${folder.id}">${inner}${icon('arrow-right')}</button>` : html`<div class="folder-row">${inner}</div>`}</li>`;
  }

  function removed(folders, {can, size}) {
    if (!folders.length) return '';
    const rows = folders.map(folder => row({title: visible(folder.name), attributes: {'data-removed': folder.id}, details: [
      since('Removed', folder.removed.at), folder.removed.eraseBegan ? 'Part of it is erased already, so it cannot come back.' : '',
      Number.isFinite(folder.usedBytes) ? `Uses ${AnimaBackupWords.amount(folder.usedBytes, size)}` : 'Used space not known'],
    actions: html`${can('folder-undelete') && !folder.removed.eraseBegan ? button('Put back', 'folder-undelete', folder.id, 'default', {}, `Put back ${visible(folder.name)}`) : ''}${
      can('folder-purge') ? button('Erase now', 'folder-purge', folder.id, 'danger', {}, `Erase ${visible(folder.name)} now`) : ''}`}));
    return section({title: 'Removed', attributes: {'data-removed-folders': true}, children: html`<div class="card">${rows}<p class="hint">Files in Removed still use space until you erase them.</p></div>`});
  }

  const bringLink = () => section({title: 'Files somewhere else?', children: html`<div class="card">${linkRow({glyph: 'download', title: 'Bring over', detail: 'Copy folders from a drive or an old server', data: {action: 'bring-open'}})}</div>`});

  function folders(view) {
    const {value, can, loading, work, sharing} = view;
    const active = value.folders.filter(folder => !folder.removed);
    const gone = value.folders.filter(folder => folder.removed);
    const list = active.length ? html`<ul class="card folder-list">${active.map(folder => folderRow(folder, view))}</ul>`
      : html`<div class="card" data-no-folders><strong>No folders yet</strong><p>Make a folder for files that you want to keep on this server.</p>${can('folder-create') ? action({label: 'New folder', action: 'folder-create', glyph: 'add', tone: 'primary'}) : ''}</div>`;
    const side = html`${sharing}${can('bring-status') ? bringLink() : ''}${removed(gone, view)}`;
    return html`${top({title: 'Folders', detail: active.length ? several(active.length, 'folder', 'folders') : '', actions: html`${
      can('folder-create') && active.length ? action({label: 'New folder', action: 'folder-create', glyph: 'add', tone: 'primary'}) : ''}${refresh(loading)}`})}${told(view.told)}${old(view)}${changing(value, view.late)}${room(value, view.size)}${
      can('folder-create') ? '' : notice({title: 'This version of Anima OS can show the folders and cannot change them.'})}<div class="home-grid backup-grid"><div class="home-main">${work}${
      section({title: 'On this server', children: list})}</div><div class="home-side">${side}</div></div>`;
  }

  function points(detail, {can, all, held}) {
    const {folder} = detail;
    const newest = [...detail.points].sort((a, b) => (b.createdAt ?? 0) - (a.createdAt ?? 0));
    const shown = all ? newest : newest.slice(0, SHOWN);
    const rows = shown.map(point => {
      const when = at(point.createdAt, 'Time not known');
      return row({title: when, attributes: {'data-point': point.id}, details: [
        point.kind === 'daily' ? 'Made by itself' : 'Made by hand', point.complete ? '' : 'Not complete: a part that an app keeps apart is missing.'],
      actions: html`${can('folder-point-restore') ? button('Restore', 'folder-point-restore', point.id, 'default', {folder: folder.id}, `Restore the files of ${when}`) : ''}${
        can('folder-point-remove') ? button('Remove', 'folder-point-remove', point.id, 'default', {folder: folder.id}, `Remove the restore point of ${when}`) : ''}`});
    });
    return section({title: 'Restore points', attributes: {'data-points': true}, children: html`<div class="card"><p>On the same drive, so this is not a backup.</p>${daily(detail)}${
      can('folder-point-add') ? action({label: 'Add a restore point', action: 'folder-point-add', glyph: 'add', busy: held, data: {key: folder.id}}) : ''}${
      held ? html`<p data-point-held>The restore point that you asked for may still come. You can add another one when this page is up to date again.</p>` : ''}${
      rows.length ? rows : html`<p class="empty-state">There is no restore point yet.</p>`}${newest.length > shown.length ? button(`Show all ${newest.length}`, 'folder-points-all', folder.id) : ''}</div>`});
  }

  function space(folder, {size}) {
    const used = filled(folder, size);
    return section({title: 'Space', children: html`<div class="card" data-space>${bar(used)}<strong>${used.text}</strong>${since('Made', folder.createdAt) ? html`<small>${since('Made', folder.createdAt)}</small>` : ''}</div>`});
  }

  function folder(view) {
    const {detail, known, files, can, loading} = view;
    const shown = detail?.folder ?? known;
    const change = (label, name, tone) => can(name === 'folder-limit' ? 'folder-set-limit' : name) ? button(label, name, shown.id, tone) : '';
    const side = detail ? html`${space(detail.folder, view)}${detail.folder.removed ? '' : view.access}${points(detail, view)}` : view.problem
      ? notice({tone: 'warning', live: true, title: 'This folder could not be read.', line: view.problem}) : html`<p role="status">Reading the folder…</p>`;
    return html`${top({title: shown ? visible(shown.name) : 'Folder', back: true, actions: html`${
      shown ? html`${change('Rename', 'folder-rename')}${change('Change the limit', 'folder-limit')}` : ''}${refresh(loading)}${shown ? change('Remove', 'folder-remove', 'danger') : ''}`})}${told(view.told)}${
      detail ? old(view) : ''}${changing(view.listed, view.late, 'page')}<div class="home-grid backup-grid"><div class="home-main">${files}</div><div class="home-side">${side}</div></div>`;
  }

  /** Nothing was read yet: a failure says so, and it never looks like an empty list. A copy goes on without the list. */
  function waiting({failed, problem, loading, work, can}) {
    const state = failed
      ? notice({tone: 'warning', live: true, title: 'The folders could not be read.', line: `${problem} Your files are not changed.`}) : html`<p role="status">Reading the folders…</p>`;
    return html`${top({title: 'Folders', actions: refresh(loading)})}<div class="home-grid backup-grid"><div class="home-main">${work}${state}</div><div class="home-side">${can('bring-status') ? bringLink() : ''}</div></div>`;
  }
  const unsupported = () => html`${top({title: 'Folders', actions: ''})}<div class="card" data-folders-unsupported><strong>Not on this system</strong><p>${UNSUPPORTED}</p></div>`;

  return {top, told, folders, folder, waiting, unsupported, button, UNSUPPORTED};
})();
