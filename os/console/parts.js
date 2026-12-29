/*
 * Page parts of the console. Names and props follow the client: Row, Notice, EmptyState,
 * LoadingState, PageHeader, Section, BackLink. A plain string is text and is escaped.
 * A part is trusted markup: it joins with + or ${} like a string and passes through.
 */
window.AnimaParts = (() => {
  const {escape, icon: iconMarkup} = AnimaPresentation;

  class Trusted {
    constructor(markup) { this.markup = markup; }
    toString() { return this.markup; }
  }
  const trusted = markup => new Trusted(markup);
  const icon = name => trusted(iconMarkup(name));
  const text = value => value instanceof Trusted ? value.markup : escape(value);
  const many = list => [list ?? []].flat(Infinity).filter(item => item !== false && item != null).map(text).join('');

  /** Tagged template: every plain interpolation is escaped, parts and arrays of parts pass through. */
  const html = (strings, ...values) =>
    trusted(strings.reduce((out, chunk, index) => out + chunk + (index < values.length ? many(values[index]) : ''), ''));

  function attributes(map = {}) {
    return Object.entries(map).filter(([, value]) => value !== false && value != null)
      .map(([name, value]) => value === true ? ` ${name}` : ` ${name}="${escape(value)}"`).join('');
  }
  const dataAttributes = data => attributes(Object.fromEntries(Object.entries(data ?? {}).map(([name, value]) =>
    ['data-' + name.replace(/[A-Z]/g, letter => '-' + letter.toLowerCase()), value])));

  const glyphs = {
    'activity-refresh': 'renew', 'screen-off': 'screen', 'update-check': 'renew', 'update-download': 'download',
    'update-restart': 'renew', 'update-rollback-prompt': 'arrow-left', selfhost: 'network-3', 'sign-in': 'user-avatar',
    'add-computer': 'add', 'switch-account': 'user-avatar', close: 'close', 'remote-access-status': 'connection-signal',
    'maintenance-status': 'locked', diagnostics: 'activity', 'power-confirm': 'checkmark', terminal: 'terminal',
    'keep-rotation': 'checkmark', 'settings-back': 'arrow-left',
  };

  /*
   * A button. tone: default, primary, quiet or danger. glyph: an icon name, null for none,
   * or by default the icon of the action and then an arrow. submit makes a form button.
   */
  function action({label, action: name, tone = 'default', glyph, busy = false, disabled = false, data, ariaLabel, submit = false}) {
    const picture = glyph === null ? '' : icon(glyph ?? glyphs[name] ?? 'arrow-right');
    const tones = {default: '', primary: 'primary', quiet: 'quiet', danger: 'danger'};
    return trusted(`<button type="${submit ? 'submit' : 'button'}"${attributes({
      class: tones[tone] || false, 'data-action': name, 'aria-label': ariaLabel, 'aria-disabled': busy ? 'true' : false, disabled,
    })}${dataAttributes(data)}>${picture}${picture ? html`<span>${label}</span>` : escape(label)}</button>`);
  }

  /** An icon-only button for the header and footer; labelled adds the words. */
  const utility = (label, name, glyph, labelled = false) => trusted(
    `<button type="button" class="quiet ${labelled ? '' : 'utility'}" data-action="${name}" aria-label="${escape(label)}" title="${escape(label)}">${icon(glyph)}${labelled ? html`<span>${label}</span>` : ''}</button>`);

  /** Set aria-disabled on a live button while its request runs; returns the release. */
  function busy(button) {
    button.setAttribute('aria-disabled', 'true');
    return () => button.removeAttribute('aria-disabled');
  }

  function row({title, hint, details = [], value, valueAttributes, actions, glyph, edge, attributes: extra}) {
    const lines = many([details].flat().map(line => line === '' || line == null ? '' : html`<small>${line}</small>`));
    const end = actions
      ? html`<div class="actions">${value === undefined ? '' : trusted(`<span class="value"${attributes(valueAttributes)}>${text(value)}</span>`)}${actions}</div>`
      : value === undefined ? '' : trusted(`<div class="value"${attributes(valueAttributes)}>${text(value)}</div>`);
    return trusted(`<div class="row"${attributes({'data-edge': edge, ...extra})}><div class="row-title">${glyph ? icon(glyph) : ''}<div><strong${attributes({title: hint})}>${text(title)}</strong>${lines}</div></div>${end}</div>`);
  }

  const noticeRole = (tone, live) => live || tone === 'error' ? ' role="status"' : '';
  function notice({tone = 'info', title, line, live = false, children}) {
    const lead = title === undefined ? '' : line === undefined ? text(title) : `<strong>${text(title)}</strong> ${text(line)}`;
    return trusted(`<div class="notice${tone === 'info' ? '' : ' ' + tone}"${noticeRole(tone, live)}>${lead}${many(children)}</div>`);
  }
  const empty = ({title, line}) => trusted(`<p class="empty-state">${line === undefined ? text(title) : `<strong>${text(title)}</strong> ${text(line)}`}</p>`);
  const loading = ({label}) => trusted(`<p role="status">${text(label)}</p>`);

  function section({title, children, attributes: extra}) {
    return trusted(`<section class="section"${attributes(extra)}><h2>${text(title)}</h2>${many(children)}</section>`);
  }

  function pageHeader({title, detail, back}) {
    const link = back ? action({label: back.label, action: back.action, glyph: 'arrow-left'}) : '';
    return trusted(`${link}<h1 tabindex="-1">${text(title)}</h1>${detail === undefined ? '' : html`<p>${detail}</p>`}`);
  }

  /** A whole row that is one link. data says where it goes: a page or an action. */
  const linkRow = ({glyph, title, detail = '', data}) => trusted(
    `<button type="button" class="setting-link"${dataAttributes(data)}>${icon(glyph)}<span><strong>${text(title)}</strong>${detail === '' ? '' : html`<small>${detail}</small>`}</span>${icon('arrow-right')}</button>`);
  const pageLink = (name, title, detail) => linkRow({glyph: name, title, detail, data: {page: name}});

  /** A labelled select. options are [value, label] pairs. */
  function choice({label, name, id, options, selected, data, inline = false}) {
    const entries = options.map(([value, title]) =>
      html`<option value="${value}"${String(value) === String(selected) ? ' selected' : ''}>${title}</option>`);
    return trusted(`<label${attributes({class: inline ? 'inline-choice' : false})}>${text(label)}<select${attributes({id, name})}${dataAttributes(data)}>${many(entries)}</select></label>`);
  }

  /** The three answers of a guarded read: not read yet, unavailable, and the value (or empty). */
  function reading(read, {loading: waiting, unavailable, empty: none, render}) {
    const value = read.value;
    if (value === undefined) return loading({label: waiting});
    if (value === null) return notice({tone: 'warning', title: unavailable, live: true});
    if (none !== undefined && value.length === 0) return empty({title: none});
    return render(value);
  }

  return {trusted, html, escape, icon, action, utility, busy, row, notice, empty, loading, section, pageHeader, linkRow, pageLink, choice, reading};
})();
