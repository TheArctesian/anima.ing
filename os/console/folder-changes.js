/* The changes of a whole folder: make it, name it, limit it, remove it, and its restore points. */
window.AnimaFolderChanges = {
  create({call, dialog, forms, size, space, folderOf, pointsOf, isShared, done}) {
    const {html} = AnimaParts;
    const {at, visible} = AnimaFolderWords;
    const GIB = 1024 ** 3;
    const REFUSED = '/\\:*?"<>|[];,=+%';

    const nameField = (value = '') => html`<label>Name<input name="name" value="${value}" maxlength="64" autocomplete="off" spellcheck="false" required></label>`;
    const limitField = bytes => html`<label>Size limit in GiB<input name="limit" type="number" inputmode="decimal" min="1" step="any" value="${Number.isFinite(bytes) ? Number((bytes / GIB).toFixed(2)) : 100}" aria-describedby="folder-limit-hint" required></label>
      <p class="hint" id="folder-limit-hint">${space() ? `${space()} on the system drive. ` : ''}The limit keeps one folder from filling the drive.</p>`;
    const named = (lead, folder) => html`<p>${lead}</p><p class="folder-path"><strong>${visible(folder.name)}</strong></p>`;

    /** The same rule as the server has, said before the request, because its refusal does not name the sign. */
    function nameOf(form) {
      const field = form.elements.name;
      const name = field.value.trim();
      const sign = [...name].find(letter => REFUSED.includes(letter));
      const problem = !name ? 'Type a name.' : sign ? `A name cannot have “${sign}” in it.`
        : name.startsWith('.') || /[.$]$/.test(name) ? 'A name cannot start with a dot, or end with a dot or “$”.' : '';
      if (!problem) return name;
      field.focus();
      throw Error(problem);
    }
    function limitOf(form) {
      const bytes = Math.round(Number(form.elements.limit.value) * GIB);
      if (Number.isSafeInteger(bytes) && bytes >= GIB) return bytes;
      form.elements.limit.focus();
      throw Error('Type a limit of at least 1 GiB.');
    }

    /** The share of the folder changes with it, and that ends each connection for a moment (R-NEW-sharingcut). */
    function cut(id) {
      const shared = isShared(id);
      return shared === false ? '' : html`<p data-folder-cut>${shared ? `People can open this folder from other computers. ${AnimaSharingWords.CUT}` : AnimaSharingWords.PERHAPS_CUT}</p>`;
    }

    const requests = new WeakMap();
    /** Each try from one dialog is the same request, so a lost answer never makes a second folder. Another name or limit is another request. */
    function repeatable(form, wanted) {
      const key = JSON.stringify(wanted);
      if (requests.get(form)?.key !== key) requests.set(form, {key, id: crypto.randomUUID()});
      return {...wanted, requestId: requests.get(form).id};
    }

    async function change(form, op, args, told, after) {
      const answer = await forms.send(form, call(op, args));
      if (answer === dialog.superseded) return;
      dialog.close();
      await done(told, after, answer);
    }

    const create = () => forms.open({id: 'folder-create-form', title: 'New folder', label: 'Make the folder',
      lead: html`<p>At first the folder is private: no app and no person can open it.</p>`, fields: html`${nameField()}${limitField()}`});
    const rename = id => forms.open({id: 'folder-rename-form', title: 'Rename this folder', label: 'Rename', data: {folder: id},
      lead: html`${named('It has this name now:', folderOf(id))}${cut(id)}`, fields: nameField(folderOf(id).name)});
    const limit = id => forms.open({id: 'folder-limit-form', title: 'Change the size limit', label: 'Change the limit', data: {folder: id},
      lead: named('Folder:', folderOf(id)), fields: limitField(folderOf(id).limitBytes)});
    const typed = 'Type the name of the folder to go on';
    const remove = id => forms.open({id: 'folder-remove-form', title: 'Remove this folder?', label: 'Remove', tone: 'danger', data: {folder: id},
      lead: html`${named('This moves the folder to Removed:', folderOf(id))}<p>Its files stay there and still use space. You can put it back, or erase it.</p>${cut(id)}`, fields: forms.confirmField(typed)});
    const purge = id => forms.open({id: 'folder-purge-form', title: 'Erase this folder now?', label: 'Erase now', tone: 'danger', data: {folder: id},
      lead: html`${named('This erases all its files and all its restore points:', folderOf(id))}<p>It cannot be undone. Only a backup on another drive can bring the files back.</p>`, fields: forms.confirmField(typed)});

    const pointOf = id => pointsOf().find(point => point.id === id);
    const restored = name => {
      const today = new Date();
      const day = [today.getFullYear(), today.getMonth() + 1, today.getDate()].map(part => String(part).padStart(2, '0')).join('-');
      const end = ` (restored ${day})`;
      return [...name].slice(0, 64 - end.length).join('').trim() + end;
    };
    const restore = ({folder, key}) => forms.open({id: 'folder-restore-form', title: 'Restore as a new folder', label: 'Restore', data: {folder, point: key},
      lead: html`${named(`The files as they were ${at(pointOf(key).createdAt, 'at this restore point')} go into a new folder. This folder does not change:`, folderOf(folder))}`,
      fields: nameField(restored(folderOf(folder).name))});
    const forget = ({folder, key}) => forms.open({id: 'folder-point-remove-form', title: 'Remove this restore point?', label: 'Remove', tone: 'danger', data: {folder, point: key},
      lead: html`${named(`This erases the restore point of ${at(pointOf(key).createdAt, 'an unknown time')}. The files in the folder stay:`, folderOf(folder))}<p>It cannot be undone.</p>`, fields: forms.confirmField(typed)});

    async function direct(op, folder, told) {
      if (await forms.ask(call(op, {folder})) !== dialog.superseded) await done(told);
    }
    /** After an answer that came too late the folder can be gone behind the open dialog. */
    function confirmed(form) {
      const {folder} = form.dataset;
      const known = folderOf(folder);
      if (!known) throw Error('This folder is not there any more. Close this and look at the list.');
      return {folder, confirm: forms.confirmed(form, known.name), confirmed: true};
    }

    return {
      clicks: {
        'folder-create': create, 'folder-rename': data => rename(data.key), 'folder-limit': data => limit(data.key),
        'folder-remove': data => remove(data.key), 'folder-purge': data => purge(data.key),
        'folder-undelete': data => direct('folder-undelete', data.key, `“${visible(folderOf(data.key).name)}” is back.`),
        'folder-point-add': data => direct('folder-point-add', data.key, 'The restore point is made.'),
        'folder-point-restore': restore, 'folder-point-remove': forget,
      },
      submits: {
        'folder-create-form': form => { const name = nameOf(form); return change(form, 'folder-create', repeatable(form, {name, limitBytes: limitOf(form)}), `“${name}” is ready.`, 'made'); },
        'folder-rename-form': form => { const name = nameOf(form); return change(form, 'folder-rename', {folder: form.dataset.folder, name}, `The folder is now called “${name}”.`); },
        'folder-limit-form': form => change(form, 'folder-set-limit', {folder: form.dataset.folder, limitBytes: limitOf(form)}, 'The limit is changed.'),
        'folder-remove-form': form => change(form, 'folder-remove', confirmed(form), `“${visible(folderOf(form.dataset.folder).name)}” is in Removed.`, 'gone'),
        'folder-purge-form': form => change(form, 'folder-purge', confirmed(form), `“${visible(folderOf(form.dataset.folder).name)}” is erased.`),
        'folder-restore-form': form => { const name = nameOf(form); return change(form, 'folder-point-restore', repeatable(form, {folder: form.dataset.folder, point: form.dataset.point, name}), `The files are in the new folder “${name}”.`); },
        'folder-point-remove-form': form => change(form, 'folder-point-remove', {...confirmed(form), point: form.dataset.point}, 'The restore point is removed.'),
      },
    };
  },
};
