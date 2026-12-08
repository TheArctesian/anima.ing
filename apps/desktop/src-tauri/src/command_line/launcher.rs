//! The Linux launcher (INS-005, OD-18): a short `sh` script named `anima` that runs the `AppImage`
//! file with [`super::dispatch::FLAG`], so the app starts its bundled `anima` in place of the
//! window. The `AppImage` mounts itself at a new path on every start, so the launcher names the
//! file, never the mount. The updater writes a new `AppImage` to the same path (`$APPIMAGE`), so
//! the launcher keeps working after an update. Pure.

use std::path::{Path, PathBuf};

use super::dispatch::FLAG;

/// The second line of every launcher this app writes: how a launcher is known as the app's own.
const MARK: &str = "# anima launcher, written by the Anima desktop application (INS-005).";
/// The line that names the `AppImage`, before its quoted path.
const FILE_LINE: &str = "appimage=";
/// The largest launcher this app writes is far below this; a larger file is not one.
pub const SIZE_LIMIT: u64 = 4096;

/// Picks how the `AppImage` mounts, unless the caller chose. A setuid FUSE helper cannot mount
/// under `no_new_privs`, nor in a user namespace without host root (a sandboxed agent session):
/// there the helper shows as owned by `nobody` and the runtime refuses it, so the launcher asks
/// for extract-and-run. Elsewhere it names `fusermount3` when that is the only helper. Only `sh`
/// builtins, so it works with any `PATH`.
const FUSE_SETUP: &str = r#"anima_setuid=1
if [ -r /proc/self/status ]; then
  while read -r anima_key anima_value; do
    [ "$anima_key $anima_value" != "NoNewPrivs: 1" ] || anima_setuid=
  done < /proc/self/status
fi
if [ -r /proc/self/uid_map ]; then
  read -r anima_inside anima_outside anima_count < /proc/self/uid_map
  [ "$anima_inside $anima_outside $anima_count" = "0 0 4294967295" ] || anima_setuid=
fi
if [ "${FUSERMOUNT_PROG+x}" != x ]; then
  if [ -z "$anima_setuid" ]; then
    [ "${APPIMAGE_EXTRACT_AND_RUN+x}" = x ] || export APPIMAGE_EXTRACT_AND_RUN=1
  elif ! command -v fusermount >/dev/null 2>&1; then
    if fuse3=$(command -v fusermount3); then
      case "$fuse3" in /*) ;; *) fuse3="$(pwd -P)/$fuse3" ;; esac
      export FUSERMOUNT_PROG="$fuse3"
    elif [ "${APPIMAGE_EXTRACT_AND_RUN+x}" != x ]; then
      export APPIMAGE_EXTRACT_AND_RUN=1
    fi
  fi
fi"#;

/// `text` in single quotes for `sh`: a `'` inside becomes `'\''`.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

/// The text [`quoted`] made, or `None` for anything it would not make.
fn unquoted(text: &str) -> Option<String> {
    let mut out = String::new();
    let mut rest = text;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix(r"\'") {
            out.push('\'');
            rest = after;
            continue;
        }
        let inner = rest.strip_prefix('\'')?;
        let end = inner.find('\'')?;
        out.push_str(&inner[..end]);
        rest = &inner[end + 1..];
    }
    Some(out)
}

/// The launcher for the `AppImage` at `appimage`, or `None` when the path is not absolute UTF-8
/// free of control characters: such a path could not be shown or checked as written.
pub fn script(appimage: &Path) -> Option<String> {
    let path = appimage.to_str()?;
    if !appimage.is_absolute() || path.chars().any(char::is_control) {
        return None;
    }
    let script = format!(
        "#!/bin/sh\n\
         {MARK}\n\
         # It runs the anima program inside the AppImage below. Remove it in Anima.ing:\n\
         # Settings > Updates > Command line tool.\n\
         {FILE_LINE}{}\n\
         if [ ! -f \"$appimage\" ]; then\n  \
         echo \"anima: the Anima.ing AppImage is not at $appimage. It was moved or deleted. Open Anima.ing and install the command line tool again (Settings > Updates).\" >&2\n  \
         exit 127\n\
         fi\n\
         {FUSE_SETUP}\n\
         exec \"$appimage\" {FLAG} \"$@\"\n",
        quoted(path)
    );
    (u64::try_from(script.len()).ok()? <= SIZE_LIMIT).then_some(script)
}

/// The `AppImage` a launcher this app wrote runs, or `None` when `text` is not such a launcher.
/// The mark and the `appimage=` line decide, so a launcher an older version wrote with other
/// words is still the app's own to replace or remove.
pub fn appimage_of(text: &str) -> Option<PathBuf> {
    let mut lines = text.lines();
    if lines.next() != Some("#!/bin/sh") || lines.next() != Some(MARK) {
        return None;
    }
    let path = lines.find_map(|line| line.strip_prefix(FILE_LINE))?;
    Some(PathBuf::from(unquoted(path)?))
}
