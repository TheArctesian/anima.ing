# Runs in the initrd, after the system is mounted and before it starts. The loader of an old drive
# can ask for a system that the chosen drive no longer has, or never had.
init=''
read -ra words </proc/cmdline
for word in "${words[@]}"; do
  case $word in init=*) init=${word#init=} ;; esac
done
case $init in
  /nix/store/*) ;;
  *) exit 0 ;; # a person asked for a shell
esac
if [ -e "/sysroot$init" ] || [ -L "/sysroot$init" ]; then exit 0; fi

loader=$(cat "$state/loader")
read -r found serial detail <"$state/state"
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
# Nothing after this may run, and a failed unit would start the emergency mode.
sleep infinity
