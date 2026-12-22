# The VNC engine of the remote display

This is `Vendor/rootshell-vnc` of [OpenScreens](https://github.com/burakgon/OpenScreens) at the tag `v1.6.5`, the last
that we may use under the MIT License: later versions of OpenScreens are GPLv3. The engine is
[rootshellVNC](https://github.com/kitknox/rootshell) (Rootshell LLC and Kit Knox, MIT); see [LICENSE](LICENSE). Do not
copy code from a later version of OpenScreens.

Anima changed it:

- Removed: its own TCP and TLS connections, each sign-in method, its views with their keyboard input, the clipboard
  sync and all outside packages. The hub's tunnel carries the stream, the gateway signs in (SEC-005) and the web view
  owns the clipboard rules (RA-033).
- It accepts only a server that asks for no sign-in, which is what the gateway shows it.
- It builds for iOS 17; the headroom of HDR surfaces is used from iOS 18.
