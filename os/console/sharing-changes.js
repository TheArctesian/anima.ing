/* The changes of sharing: people, their folders and passwords, and the home network. */
window.AnimaSharingChanges = {
  create({call, supports, dialog, forms, now, place, refresh, done}) {
    const {action, html} = AnimaParts;
    const words = AnimaSharingWords;
    const {CUT, quoted, visible} = words;
    const valueOf = () => now().value;
    const personOf = id => valueOf()?.people.find(person => person.id === id);
    const named = (lead, person) => html`<p>${lead}</p><p class="folder-path"><strong>${visible(person.name)}</strong></p>`;

    /** Each try of one form is the same request, so a lost answer changes nothing two times. What a person types after that is another request. */
    const requests = new WeakMap();
    function identity(form) {
      if (!requests.has(form)) {
        requests.set(form, crypto.randomUUID());
        form.addEventListener('input', () => requests.delete(form), {once: true});
      }
      return requests.get(form);
    }

    /** How many forms were sent, for a read that must not take the place of an answer. */
    let sent = 0;
    let running = 0;
    async function change(form, op, args, told) {
      sent++;
      running++;
      const answer = await forms.send(form, call(op, {...args, ...op === 'sharing-network-clear' ? {} : {requestId: identity(form)}}).catch(error => {
        void refresh(); // The change can be made all the same, and the page must not show the state from before it.
        throw error;
      }).finally(() => { running--; }));
      if (answer === dialog.superseded) return refresh();
      dialog.close();
      const more = op === 'sharing-network-clear' && words.isShut(answer.state) ? ' Nobody can connect.' : ['on', 'off'].includes(answer.state) ? '' : ` ${answer.words}`;
      await done(told + more);
    }

    /** The suggested password is never a part of the markup: it goes into its place as text, and the dialog empties that when it closes. */
    const passwordFields = suggested => html`${suggested ? html`<div data-sharing-suggested><strong id="sharing-suggested-name">Suggested password</strong><p class="sharing-secret" data-secret tabindex="0" role="group" aria-labelledby="sharing-suggested-name"></p>
      <p class="hint">Write it down now, with the hyphens. You see it only this once.</p></div>
      <label class="reveal-password"><input type="checkbox" data-sharing-own> Type another password</label>` : ''}
      <div data-sharing-typed${suggested ? ' hidden' : ''}><label>Password<input name="password" type="password" data-secret autocomplete="off" autocapitalize="off" spellcheck="false" aria-describedby="sharing-password-hint" required${suggested ? ' disabled' : ''}></label>
      <label class="reveal-password"><input type="checkbox" data-reveal-password> Show what I type</label><p class="hint" id="sharing-password-hint">12 to 128 characters. The server cannot show it again.</p></div>`;
    async function withPassword(open) {
      const page = place();
      const answer = await forms.ask(supports('sharing-suggest-password') ? call('sharing-suggest-password').catch(() => null) : Promise.resolve(null));
      if (answer === dialog.superseded || place() !== page) return;
      const panel = open(!!answer?.password);
      if (answer?.password) panel.querySelector('.sharing-secret').textContent = answer.password;
    }
    function passwordOf(form) {
      const field = form.elements.password;
      if (field.disabled) return form.querySelector('.sharing-secret').textContent;
      const problem = words.refusal(field.value);
      if (!problem) return field.value;
      field.focus();
      throw Error(problem);
    }
    function own(box) {
      const {form} = box;
      const field = form.elements.password;
      field.disabled = !box.checked;
      form.querySelector('[data-sharing-typed]').hidden = !box.checked;
      form.querySelector('[data-sharing-suggested]').hidden = box.checked;
      if (box.checked) field.focus();
      else field.value = '';
    }

    /** A folder that the person has can stay, whatever its state is. Another one has to be ready. */
    function folderFields(had = []) {
      const rightOf = id => had.find(grant => grant.id === id)?.right ?? '';
      const shown = valueOf().folders.filter(folder => folder.state !== 'removed' || rightOf(folder.id));
      if (!shown.length) return html`<p class="hint">There is no folder yet. You can choose folders for this person later.</p>`;
      return html`<fieldset class="sharing-folders"><legend>Folders</legend>${shown.map(folder => {
        const note = folder.state === 'bad_name' && !rightOf(folder.id) ? 'It cannot be shared, because the home network cannot use its name.' : words.closed(folder);
        const options = [['', 'No access'], ['read', 'Can open'], ['write', 'Can change']].map(([value, label]) => html`<option value="${value}"${value === rightOf(folder.id) ? ' selected' : ''}>${label}</option>`);
        return html`<label class="sharing-folder"><span>${visible(folder.name)}${note ? html`<small>${note}</small>` : ''}</span><select data-sharing-right data-key="${folder.id}" data-had="${rightOf(folder.id)}"${note && !rightOf(folder.id) ? ' disabled' : ''}>${options}</select></label>`;
      })}</fieldset>`;
    }
    const chosen = form => [...form.querySelectorAll('[data-sharing-right]')].filter(field => field.value).map(field => ({id: field.dataset.key, right: field.value}));
    const taken = form => [...form.querySelectorAll('[data-sharing-right]')].some(({dataset: {had}, value}) => had && value !== had && value !== 'write');
    /** The warning is there as soon as a choice takes something away, and before anything is sent. */
    function warn(form) {
      const place = form.querySelector('[data-sharing-cut]');
      if (place) place.textContent = taken(form) ? CUT : '';
    }

    const add = () => withPassword(suggested => forms.open({id: 'sharing-add-form', title: 'Add a person', label: 'Add the person', lead: '',
      fields: html`<label>Name<input name="name" maxlength="32" autocomplete="off" autocapitalize="words" spellcheck="false" required></label>${passwordFields(suggested)}${folderFields()}`}));
    const password = id => withPassword(suggested => forms.open({id: 'sharing-password-form', title: 'New password', label: 'Change the password', data: {person: id},
      lead: html`${named('The old password stops working for:', personOf(id))}<p>${CUT}</p>`, fields: passwordFields(suggested)}));
    const folders = id => forms.open({id: 'sharing-folders-form', title: 'Change the folders', label: 'Save', data: {person: id},
      lead: named('Choose what this person can open:', personOf(id)), fields: html`${folderFields(personOf(id).folders)}<p class="sharing-cut" role="status" data-sharing-cut></p>`});
    const remove = id => forms.open({id: 'sharing-remove-form', title: 'Remove this person?', label: 'Remove', tone: 'danger', data: {person: id},
      lead: html`${named('This person can no longer open any folder:', personOf(id))}<p>The files stay. ${CUT}</p>`, fields: forms.confirmField('Type the name of the person to go on')});
    const stop = () => forms.open({id: 'sharing-stop-form', title: 'Stop sharing?', label: 'Stop sharing', tone: 'danger',
      lead: html`<p>Each connection ends, and nobody can open a folder from another computer. The people, their passwords and their folders stay. To share again, choose the home network.</p>`});

    const again = action({label: 'Look again', action: 'sharing-networks-again', glyph: 'renew'});
    function networks() {
      const {networks: found, state} = valueOf();
      const usable = found.filter(network => network.router);
      const choice = network => html`<label class="tick sharing-network"><input type="radio" name="network" value="${network.interface} ${network.router ?? ''}" required${network.router ? '' : ' disabled'}${network.home ? ' checked' : ''}><span><strong>${words.kindOf(network)}${network.home ? ' · your home network now' : ''}</strong><small>Address of this server: ${network.address}</small><small>${
        network.router ? `Router: ${network.routerAddress ?? 'address not known'}` : 'The router does not answer, so this network cannot be chosen now.'}</small></span></label>`;
      const lead = html`<p class="notice warning">${words.NETWORK_WARNING}</p>`;
      if (!usable.length) return dialog.modal('Choose the home network', html`${lead}${found.length ? html`<div class="sharing-networks">${found.map(choice)}</div>` : html`<p>The server is on no network that can be used. Connect it to your router with a cable or Wi-Fi, then look again.</p>`}<p class="message" role="alert"></p>`, html`${again}${forms.cancel}`);
      return forms.open({id: 'sharing-network-form', title: 'Choose the home network', label: 'Use this network', more: again,
        lead: html`${lead}${state === 'on' ? html`<p>With another network, each connection of now ends.</p>` : ''}`, fields: html`<fieldset class="sharing-networks"><legend>Networks of this server</legend>${found.map(choice)}</fieldset>`});
    }
    async function networksAgain() {
      if (running) return;
      const before = sent;
      if (await forms.ask(refresh()) === dialog.superseded || sent !== before) return;
      const {failed, problem} = now();
      if (failed) throw Error(`The networks could not be read, so these are the ones from before. ${problem}`);
      networks();
    }

    /** After an answer that came too late the person can be gone behind the open dialog. */
    function known(form) {
      const person = personOf(form.dataset.person);
      if (!person) throw Error(valueOf()?.state === 'still_open' ? 'This person is not in the list any more, but the server could not end the open connections. Restart the server, so that nobody keeps access.'
        : 'This person is not there any more. Close this and look at the list.');
      return person;
    }
    /** A click on a row that is gone since the last reading does nothing but read again. */
    const of = open => ({key}) => personOf(key) ? open(key) : refresh();

    return {
      clicks: {
        'sharing-person-new': () => valueOf() ? add() : refresh(), 'sharing-password': of(password), 'sharing-folders': of(folders), 'sharing-person-remove': of(remove),
        'sharing-network-choose': () => valueOf() ? networks() : refresh(), 'sharing-networks-again': networksAgain, 'sharing-stop': stop,
      },
      submits: {
        'sharing-add-form'(form) {
          const name = form.elements.name.value.trim();
          if (!name) { form.elements.name.focus(); throw Error('Type a name.'); }
          return change(form, 'sharing-person-add', {name, password: passwordOf(form), folders: chosen(form)}, `${quoted(name)} is added.`);
        },
        'sharing-password-form'(form) { const {id, name} = known(form); return change(form, 'sharing-password-set', {person: id, password: passwordOf(form)}, `${quoted(name)} has a new password.`); },
        'sharing-folders-form'(form) { const {id, name} = known(form); return change(form, 'sharing-folders-set', {person: id, folders: chosen(form)}, `The folders of ${quoted(name)} are changed.`); },
        'sharing-remove-form'(form) { const {id, name} = known(form); return change(form, 'sharing-person-remove', {person: id, confirm: forms.confirmed(form, name), confirmed: true}, `${quoted(name)} is removed.`); },
        'sharing-network-form'(form) {
          const [card, router] = form.querySelector('[name=network]:checked')?.value.split(' ') ?? [];
          if (!router) throw Error('Choose a network.');
          return change(form, 'sharing-network-set', {network: {interface: card, router}}, 'The home network is chosen.');
        },
        'sharing-stop-form': form => change(form, 'sharing-network-clear', {confirmed: true}, 'Sharing has ended.'),
      },
      change(field) {
        if (field.matches('[data-sharing-own]')) own(field);
        if (field.matches('[data-sharing-right]')) warn(field.form);
      },
    };
  },
};
