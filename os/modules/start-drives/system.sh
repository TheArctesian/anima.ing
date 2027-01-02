# Runs in the initrd, after the system is mounted and before it starts. The loader of an old drive
# can ask for a system that the chosen drive no longer has, or never had.
# A failed unit would start the emergency mode, so a stop holds here.
trap 'unexpected; if [ -z "$passed" ]; then sleep infinity; fi' EXIT
trap 'finished=yes passed=yes; exit 1' TERM
passed=''
pass() {
  finished=yes passed=yes
  exit 0
}

init=$(asked_for)
case $init in
  /nix/store/*) ;;
  *) pass ;; # a person asked for a shell
esac
if [ -e "/sysroot$init" ] || [ -L "/sysroot$init" ]; then pass; fi

loader=$(cat "$state/loader") || true
read -r found serial detail <"$state/state" || true
mount -o remount,ro /sysroot || true
case "$found $detail" in
  "alone old-copy")
    stopped loader "The computer started from the drive $loader, which holds an old copy. The drive $serial is current and does not have that old system. Remove the drive $loader and start again."
    ;;
  "single "*)
    stopped loader "The drive $loader does not have the system that its loader asks for."
    ;;
  *)
    stopped loader "The boot files on the drive $loader are old, and the system they ask for is gone. Start from the other drive, or remove the drive $loader and start again."
    ;;
esac
