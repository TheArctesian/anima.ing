# The stand-ins of test-choose.sh. `here` comes from there. Each case has its own new folder
# `fake` inside `work`; the folders go together at the end.
work=$(mktemp -d) || exit 1
trap 'rm -rf "${work:?}"' EXIT
loader_id=4a67b082-0a4c-41cf-b6c7-440b29bb8c4f
count=0 failed=0 title=''
modules=$here/../../../modules/start-drives

program() { # name; the body comes from standard input
  { echo '#!/usr/bin/env bash'; cat; } >"$work/bin/$1"
  chmod +x "$work/bin/$1"
}
mkdir "$work/bin"
program sleep <<'END'
read -r now _ <"$fake/uptime"
echo "$((${now%.*} + $1)).0 0" >"$fake/uptime"
END
program cut <<'END'
# The first program that the script cannot do without.
if [ -e "$fake/broken" ]; then exit 1; fi
exec /usr/bin/cut "$@"
END
program udevadm <<'END'
case $1 in
  settle) [ ! -e "$fake/busy" ] ;;
  trigger) if ! [ -e "$fake/nolink" ]; then mkdir -p "$fake/dev/anima"; : >"$fake/dev/anima/system"; fi ;;
esac
END
program systemctl <<'END'
echo "systemctl $*" >>"$fake/log"
END
program mount <<'END'
part=$(basename "${@: -2:1}") at=${*: -1}
case $* in
  *"-t btrfs"*)
    refused=$(cat "$fake/refused")
    # The kernel looks at every drive that it knows.
    echo missing >>"$fake/known"
    if [ -n "$refused" ] && grep -q "^$refused$" "$fake/known"; then exit 32; fi
    ;;
  *)
    [ -d "$fake/esp/$part" ] || exit 32
    rmdir "$at" && ln -s "$fake/esp/$part" "$at"
    ;;
esac
END
program umount <<'END'
if [ -L "$1" ]; then unlink "$1" && mkdir "$1"; fi
END
program blkid <<'END'
part=$(basename "${@: -1}")
case " $*" in
  *" -t "*)
    wanted=" $*" wanted=${wanted#* -t } wanted=${wanted%% *} found=2
    read -r now _ <"$fake/uptime"
    for folder in "$fake"/tags/*; do
      if [ "${now%.*}" -lt "$(cat "$folder/COMES" 2>/dev/null || echo 0)" ]; then continue; fi
      if [ "$(cat "$folder/${wanted%%=*}")" = "${wanted#*=}" ]; then
        echo "$fake/dev/$(basename "$folder")"
        found=0
      fi
    done
    exit $found
    ;;
  *) tag=" $*" tag=${tag#* -s } && cat "$fake/tags/$part/${tag%% *}" ;;
esac
END
program btrfs <<'END'
echo "btrfs $*" >>"$fake/log"
last=$(basename "${@: -1}")
case $* in
  *dump-super*) cat "$fake/super/$last" ;;
  *--forget) : >"$fake/known" ;;
  *--forget*) grep -q "^$last$" "$fake/known" && sed -i "/^$last$/d" "$fake/known" ;;
  "device scan"*) for path in "${@:3}"; do basename "$path"; done >>"$fake/known" ;;
  "device ready"*) [ "$(sort -u "$fake/known" | wc -l)" -ge 2 ] ;;
esac
END

reset() {
  fake=$(mktemp -d "$work/case.XXXXXX") || exit 1
  export fake
  mkdir -p "$fake"/{sys/class/block,sys/firmware/efi/efivars,sys/class/tty/console,dev/disk/by-partuuid,run,esp,tags,super}
  echo "5.0 0" >"$fake/uptime"
  echo "quiet init=/nix/store/new/init" >"$fake/cmdline"
  echo tty0 >"$fake/sys/class/tty/console/active"
  : >"$fake/log"
  : >"$fake/known"
  refused='' person=''
}
number() { printf '0000000%x' "'$1"; } # a PARTUUID for the drive of this name
variable() { : >"$fake/sys/firmware/efi/efivars/$1-$loader_id"; }
fault() { : >"$fake/$1"; }
unreadable() { mv "$fake/esp/${1}1" "$fake/esp/gone"; }
from() { # the drive whose loader started the computer
  variable LoaderInfo
  # Four bytes of attributes, then UTF-16.
  { printf '\1\2\3\4'; printf '%s' "E-$1" | sed 's/./&\x00/g'; } >"$fake/sys/firmware/efi/efivars/LoaderDevicePartUUID-$loader_id"
}
drive() { # name filesystem drives id generation alone joins
  local name=$1 part
  for part in "${name}1" "${name}2"; do
    mkdir -p "$fake/sys/devices/$name/$part" "$fake/tags/$part"
    echo 1 >"$fake/sys/devices/$name/$part/partition"
    ln -s "$fake/sys/devices/$name/$part" "$fake/sys/class/block/$part"
    : >"$fake/dev/$part"
  done
  echo "${name}2" >>"$fake/known" # the rules of udev have told the kernel
  ln -s "$fake/sys/devices/$name" "$fake/sys/class/block/$name"
  echo "S-$name" >"$fake/sys/devices/$name/serial"
  mkdir "$fake/esp/${name}1"
  echo vfat >"$fake/tags/${name}1/TYPE"
  echo ANIMA_EFI >"$fake/tags/${name}1/LABEL"
  echo btrfs >"$fake/tags/${name}2/TYPE"
  echo ANIMA_OS >"$fake/tags/${name}2/LABEL"
  echo "$2" >"$fake/tags/${name}2/UUID"
  number "$name" >"$fake/tags/${name}2/PARTUUID"
  printf 'generation\t%s\nnum_devices\t%s\ndev_item.devid\t%s\n' "$5" "$3" "$4" >"$fake/super/${name}2"
  if [ "$6" != - ]; then echo "$6" >"$fake/esp/${name}1/anima-alone"; fi
  if [ "$7" != - ]; then number "$7" >"$fake/esp/${name}1/anima-joining"; fi
  ln -s "$fake/dev/${name}1" "$fake/dev/disk/by-partuuid/e-$name"
  ln -s "$fake/dev/${name}2" "$fake/dev/disk/by-partuuid/$(number "$name")"
}
comes() { # drive, seconds after the script begins
  echo "$(($2 + 5))" | tee "$fake/tags/${1}1/COMES" >"$fake/tags/${1}2/COMES"
}
entry() { # drive, name of a boot entry for the system of this start
  mkdir -p "$fake/esp/${1}1/loader/entries"
  echo "options init=/nix/store/new/init quiet" >"$fake/esp/${1}1/loader/entries/$2"
}

wrong() {
  echo "$title: $*" >&2
  failed=$((failed + 1))
}
holds() { grep -q -- "$2" "$fake/$1" || wrong "$1 does not have $2"; }
lacks() { ! grep -q -- "$2" "$fake/$1" || wrong "$1 has $2"; }
gives() { # the state, what is used, how long it waited
  local state used waited alone=true
  local paths=(-e "s#/sys/#$fake/sys/#g" -e "s#/dev/kmsg#$fake/kmsg#g" -e "s#>$fake/kmsg#>>$fake/kmsg#g"
    -e "s#/dev/disk#$fake/dev/disk#g" -e "s#/dev/anima#$fake/dev/anima#g" -e 's#"/dev/\$#"'"$fake"'/dev/$#g'
    -e "s#part=/dev/#part=$fake/dev/#g" -e "s#/run/#$fake/run/#g" -e "s#/proc/uptime#$fake/uptime#g"
    -e "s#/proc/cmdline#$fake/cmdline#g" -e "s#-c /dev/null##g")
  count=$((count + 1))
  echo "$refused" >"$fake/refused"
  if [ -n "$person" ]; then
    echo "$person" >"$fake/dev/tty0"
    alone=false
  fi
  {
    echo "set -e"
    echo "LABEL=ANIMA_OS WAIT_SECONDS=60 ALONE_WITHOUT_PERSON=$alone"
    cat "$modules"/{stop,decide,drives,choose}.sh
  } | sed "${paths[@]}" >"$fake/script"
  PATH=$work/bin:$PATH timeout 60 bash "$fake/script" >"$fake/output" 2>&1
  # The mark for the storage program is there when the loader said nothing, and only then.
  if [ -e "$fake/sys/firmware/efi/efivars/LoaderDevicePartUUID-$loader_id" ]; then
    [ ! -e "$fake/run/anima-drives/no-loader" ] || wrong "no-loader is there"
  else
    [ -e "$fake/run/anima-drives/no-loader" ] || wrong "no-loader is not there"
  fi
  state=$(cat "$fake/run/anima-drives/state" 2>/dev/null)
  used=$(cd "$fake/run/anima-drives" && shopt -s nullglob && echo boot-* use-*)
  waited=$(cat "$fake/run/anima-drives/waited" 2>/dev/null)
  if [ "$state|$used|$waited" != "$1|$2|$3" ]; then
    wrong "[$state|$used|$waited], not [$1|$2|$3]"
    cat "$fake/output" "$fake/kmsg" >&2
  fi
}
