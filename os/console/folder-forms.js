/* The dialogs of the folders: a form that keeps what was typed when it is refused, and the typed name. */
window.AnimaFolderForms = {
  create({dialog, unlocked}) {
    const {action, busy, html} = AnimaParts;
    const cancel = action({label: 'Cancel', action: 'close'});
    const ask = request => dialog.guard(request, {active: unlocked});

    /** The title is trusted markup in the dialog, so a name from a drive or a person goes into `lead`. */
    function open({id, title, lead, fields = '', label, tone = 'primary', data = {}, more = ''}) {
      const marks = Object.entries(data).map(([name, value]) => html` data-${name}="${value}"`);
      return dialog.modal(title, html`${lead}<form id="${id}"${marks}>${fields}<p class="message" role="alert"></p>${
        action({label, tone, glyph: tone === 'danger' ? null : 'checkmark', submit: true})}</form>`, html`${more}${cancel}`);
    }

    /** Sends a form. A refusal leaves the form as it is and puts the focus on its first field. */
    async function send(form, request) {
      const message = form.querySelector('.message');
      message.textContent = '';
      const release = busy(form.querySelector('[type=submit]'));
      try {
        return await ask(request);
      } catch (error) {
        form.querySelector('input,select')?.focus();
        throw error;
      } finally {
        release();
      }
    }

    const confirmField = label => html`<label>${label}<input name="confirm" autocomplete="off" autocapitalize="off" spellcheck="false" required></label>`;
    /** One letter can have two codes, and a keyboard has one space. Everything else must be as it is shown. */
    const plain = text => text.normalize('NFC').replace(/\p{Zs}/gu, ' ');
    function confirmed(form, name) {
      const field = form.elements.confirm;
      if (plain(field.value) === plain(AnimaFolderWords.visible(name))) return name;
      field.focus();
      throw Error('This is not the name. Type it exactly as it is shown.');
    }

    return {open, send, ask, cancel, confirmField, confirmed};
  },
};
