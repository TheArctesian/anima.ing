/* The start report of the hardware check (AOS-048): installed set, found set and the warnings, read only. */
window.AnimaHardware = (() => {
  const {html, row, notice, section} = AnimaParts;
  let report = null;
  const setName = name => name === '' || name === 'base' ? 'No GPU drivers' : name.split('-').join(' + ').toUpperCase();
    const warnings = () => report?.warnings ?? [];

  function body() {
    if (!report) return html`<p>No hardware report. The check runs at each start.</p>`;
    const {installed, found} = report;
    return html`${row({title: 'Installed system', value: setName(installed), glyph: 'bare-metal-server'})}${row({title: 'GPUs found', value: setName(found.set), glyph: 'bare-metal-server'})}${found.unsupported.length ? row({title: 'No profile for', value: found.unsupported.join(', '), glyph: 'activity'}) : ''}${warnings().map(warning => notice({tone: 'warning', title: warning.reason, line: undefined, children: html` <small>${warning.id}</small>`}))}${warnings().length ? html`<p><small>Changing the system for this hardware is not available yet. It needs your approval in the console.</small></p>` : ''}`;
  }

  const render = () => section({title: 'Hardware', attributes: {'data-hardware-section': ''}, children: body()});
  const overview = () => warnings().length
    ? notice({tone: 'warning', children: html`The hardware check has ${warnings().length === 1 ? 'a warning' : warnings().length + ' warnings'}. ${AnimaParts.pageLink('Recovery', 'Open hardware report', 'Installed and found GPU profiles')}`})
    : '';

  /** Replace the report; redraw the parts that are on the screen. */
  function update(frame) {
    report = frame && typeof frame === 'object' ? frame : null;
    for (const target of document.querySelectorAll('[data-hardware-section]')) target.outerHTML = String(render());
    for (const target of document.querySelectorAll('[data-hardware-overview]')) target.innerHTML = String(overview());
  }
  return {render, overview, update};
})();
