/* Diagnostic readings arrive as named values from the session; the name picks the icon. */
window.AnimaDiagnostics = (() => {
  const {html, row} = AnimaParts;
  const byName = [
    [/^SSH$/, 'terminal'], [/^(RDP|VNC)$/, 'screen'], [/^Sign in$/, 'user-avatar'], [/^Ready$/, 'checkmark'],
    [/Wi-Fi|network|Wireless/, 'connection-signal'], [/Storage|drive|Filesystem|Capacity/, 'data-base'],
    [/Account|Signed in/, 'user-avatar'], [/Workspace|workspace|Anima/, 'network-3'],
    [/Computer|computer|Device/, 'bare-metal-server'], [/Security|Encryption/, 'security'],
    [/Internet|Address/, 'earth'], [/report/, 'document'],
  ];
  const glyphFor = name => byName.find(([pattern]) => pattern.test(name))?.[1] ?? 'activity';
  const rows = readings => html`${Object.entries(readings).map(([name, value]) => row({title: name, value, glyph: glyphFor(name)}))}`;
  return {rows};
})();
