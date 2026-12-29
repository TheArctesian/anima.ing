// A router or its current data cannot enumerate gated views, native plugins or inline pages.
const MARKUP = /\.(?:svelte|vue|astro|jsx|tsx|html?|hbs|njk|twig|tmpl|qml|storyboard|xib|xaml|slint|ui)$/i;
const ROUTE = /\/\+(?:page|layout|error)(?:@[^/]*)?(?:\.server)?\.[jt]s$/;
const FIXTURE = /(?:^|\/)(?:tests|fixtures|androidTest|spikes|__tests__)\/|(?:\.test|\.spec|\.fixture|Fixture|Tests)\.[^.]+$/i;
const NATIVE = /\b(?:ASWebAuthenticationSession|requestWhenInUseAuthorization|requestAlwaysAuthorization|requestPermissionForAlias|requestPermissions|requestAccess|UI(?:View|ViewController|Window|HostingController|Touch|NotificationFeedbackGenerator)|NS(?:Alert|Menu|Window|View)|View|SwiftUI|Activity|AppCompatActivity|ViewGroup|WKWebView|WebView|Toast|AlertDialog|Composable|NotificationCompat|Flutter|StatelessWidget|StatefulWidget)\b/;
const SHELL = /\b(?:TrayIcon(?:Builder)?|MenuItem|MenuBuilder|Webview(?:Window)?Builder|WebviewWindow|NotificationExt|DialogExt|MessageDialog|gtk|egui|iced|ratatui|slint|MessageBoxW|NSAlert|NSMenu|NSWindow|NSOpenPanel|NSSavePanel|pkexec|with administrator privileges)\b|\b(?:display (?:alert|dialog|notification)|notify-send|zenity|kdialog)\b/;
const INLINE = /<!doctype\s+html\b|<html\s|<main[ >]|<form[ >]|<body[ >]|<button[ >]|<h1[ >]/;
const DOM = /\b(?:createElement(?:NS)?|getContext|drawImage|showNotification|sendNotification|Notification|WebviewWindow|showOpenFilePicker|showSaveFilePicker|Notification\.requestPermission|geolocation\.(?:getCurrentPosition|watchPosition)|getUserMedia|getDisplayMedia)\(|\.innerHTML\s*=|@tauri-apps\/plugin-(?:dialog|notification)/;

function markupKind(path: string): string {
  if (/\.svelte$/.test(path)) return /\/\+(page|layout|error)(?:@[^/]*)?\.svelte$/.exec(path)?.[1] ?? 'component';
  if (/\.html?$/i.test(path)) return 'html';
  if (/\.(?:jsx|tsx|vue|astro)$/i.test(path)) return 'component';
  return 'template';
}

function codeKind(path: string, source: string): string | undefined {
  if (INLINE.test(source)) return 'embedded-html';
  if (/\.(?:swift|kt|java|mm?|dart)$/i.test(path) && NATIVE.test(source)) return 'native';
  if (/\.(?:rs|go|py|sh|ps1|mm?)$/i.test(path) && SHELL.test(source)) return 'native';
  if (/\.(?:[jt]s|mjs)$/.test(path) && DOM.test(source)) return 'scripted';
  return undefined;
}

function classify(path: string, read: (path: string) => string): string | undefined {
  if (FIXTURE.test(path) || path.startsWith('deploy/test/')) return MARKUP.test(path) ? 'fixture' : undefined;
  if (MARKUP.test(path)) return markupKind(path);
  if (ROUTE.test(path)) return 'route';
  if (/\/tauri(?:\.[^.]+)?\.conf\.json$/.test(path)) return 'native-config';
  if (/\/res\/(?:layout|menu|navigation)(?:-[^/]+)?\/[^/]+\.xml$/.test(path)) return 'native';
  if (/^os\/console\/.*\.js$/.test(path)) return 'scripted';
  if (!/\.(?:[jt]s|mjs|swift|kt|java|mm?|dart|rs|go|py|sh|ps1)$/i.test(path)) return undefined;
  if (path.endsWith('/Package.swift') || /\/(?:tests?|test_[^/]+)\.(?:rs|go|py)$/.test(path)) return undefined;
  return codeKind(path, read(path).replace(/^\s*\/\/.*$/gm, ''));
}

/** Keep review-only surfaces visible without conflating them with production routes. */
export function sourceKind(path: string, read: (path: string) => string): string | undefined {
  const kind = classify(path, read);
  if (kind && /^apps\/client\/src\/routes\/(?:specimen|code-kit)\//.test(path)) return 'specimen';
  return kind;
}
