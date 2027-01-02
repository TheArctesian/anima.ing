# Runs in the initrd, before the system filesystem is mounted. Until it has chosen, the udev rule
# in start-drives.nix keeps every member of that filesystem "not ready", so nothing can mount it.
#
# LABEL, WAIT_SECONDS and ALONE_WITHOUT_PERSON come from start-drives.nix, the functions from
# stop.sh, decide.sh and drives.sh.
stop() {
  stopped "$1" "$2 Nothing was changed on any drive."
  exit 1
}
chosen() {
  finished=yes
  exit 0
}
split() {
  stop split "The drives $(serial "$1") and $(serial "$2") each ran without the other. A person must choose one."
}
# A device that answers slowly, also one that is not ours, must not end the start.
settle() { udevadm settle --timeout=30 || say "some devices are still not ready after 30 seconds"; }

use() { # boot partition or nothing, then the members
  local boot=$1 member
  shift
  if [ -n "$boot" ]; then : >"$state/boot-$(name "$boot")"; fi
  for member; do : >"$state/use-$(name "$member")"; done
  for _ in 1 2 3; do
    udevadm trigger --action=change ${boot:+"$boot"} "$@" || true
    settle
    if [ -e /dev/anima/system ]; then return; fi
  done
  stop link "The chosen drive $(serial "$1") did not become ready."
}

start_together() { # state, then the members
  local boot='' member
  echo "$1" >"$state/state"
  shift
  btrfs device scan "$@" || say "not every drive could be registered"
  for member; do
    if [ "$(disk "$member")" = "$(disk "$started")" ]; then boot=$started; fi
  done
  # The loader can come from a drive that is left out. Its boot files do not count then.
  use "${boot:-$(boot_partition "$1")}" "$@"
}

# Mounting takes every member that the kernel knows, so it must not know a drive that is left out.
# This fails when the kernel does not know it, which is as good.
forget() { btrfs device scan --forget "$1" || say "$(serial "$1") was not registered"; }

start_alone() { # member generation reason, then the members that are left out
  local member=$1 generation=$2 reason=$3 other
  shift 3
  for other; do forget "$other"; done
  # With the other one forgotten, the filesystem cannot be complete.
  if [ "$#" != 0 ] && btrfs device ready "$member"; then
    stop old-copy "The old copy on the drive $(serial "$1") could not be left out."
  fi
  mark_alone "$member" "$generation" || stop unmarked "The drive $(serial "$member") cannot record that it runs alone."
  echo "alone $(serial "$member") $reason" >"$state/state"
  say "starting on one drive: $(serial "$member") ($reason)"
  use "$(boot_partition "$member")" "$member"
}

# Whether the kernel takes these two together. It refuses the target of a replace that has ended,
# and only the kernel knows if it has. Nothing is written: no log is replayed on a read-only mount
# with this option, and a replace goes on only after a mount that can write.
mounts() { # member target
  local answer=no
  btrfs device scan "$1" "$2" || true
  mkdir -p "$state/try"
  if mount -t btrfs -o ro,degraded,rescue=nologreplay "$1" "$state/try"; then
    answer=yes
    umount "$state/try" || stop busy "The drive $(serial "$1") could not be released after a check."
  fi
  # After a mount without one of its drives, the kernel counts that place as filled. Begin again.
  btrfs device scan --forget || true
  [ "$answer" = yes ]
}

readers=()
ask() { # a person can sit at any console, so each one has a reader
  local consoles console answer
  show "One of two drives is missing. Connect it, or type START and press Enter to start on the drive $(serial "$own") alone."
  read -ra consoles </sys/class/tty/console/active
  for console in "${consoles[@]}"; do
    while read -r answer; do
      if [ "$answer" = START ]; then
        : >"$state/allowed"
        break
      fi
    done <"/dev/$console" &
    readers+=($!)
  done
}

settle
loader=/sys/firmware/efi/efivars/LoaderDevicePartUUID-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f
started=''
if [ -r "$loader" ]; then
  started=/dev/disk/by-partuuid/$(tail -c +5 "$loader" | tr -d '\0' | tr '[:upper:]' '[:lower:]')
else
  # The storage program refuses a second drive then: two drives could not start here.
  : >"$state/no-loader"
  say "the loader did not say from which drive it started; a single system must be the only one for 10 seconds"
fi

# The partition that a job is making a copy of this drive; "-" when there is no job.
promised=''
told='' lonely='' since=0
begin=$(cut -d. -f1 /proc/uptime)
while :; do
  members=() ids=() own='' foreign='' expected=''
  here=''
  if [ "$promised" = - ] || [ -e "/dev/disk/by-partuuid/$promised" ]; then here=yes; fi
  mapfile -t found < <(labelled)
  # Some firmware does not keep what the loader says. One system then needs no answer.
  if [ -z "$started" ] && [ "${#found[@]}" = 1 ]; then own=${found[0]}; fi
  for member in "${found[@]}"; do
    if [ -e "$started" ] && [ "$(disk "$member")" = "$(disk "$started")" ]; then own=$member; fi
  done
  if [ -n "$own" ]; then
    if [ -z "$promised" ]; then
      # One drive needs no mark to start, so here an unreadable one is the same as none.
      promised=$(marks "$own") || promised='- -'
      promised=${promised#* }
      continue
    fi
    system=$(tag "$own" UUID)
    for member in "${found[@]}"; do
      if [ "$(tag "$member" UUID)" = "$system" ]; then
        members+=("$member")
        ids+=("$(field "$member" dev_item.devid)")
      else
        foreign=$member
      fi
    done
    expected=$(field "$own" num_devices)
  fi
  now=$(cut -d. -f1 /proc/uptime)
  waited=$((now - begin))
  if [ "$own" != "$lonely" ]; then lonely=$own since=$now; fi
  if [ -z "$started" ] && [ "$(without_loader "${#found[@]}" "${expected:-0}" "$((now - since))")" = wait ]; then
    sleep 1
    continue
  fi
  all=''
  filled=()
  for id in "${ids[@]}"; do
    if [ "$id" != 0 ] || [ "$(target_partnered)" = yes ]; then filled+=("$id"); fi
  done
  if [ -n "$own" ] && [ "$(places "${filled[@]}")" -ge "$expected" ]; then all=yes; fi
  if [ -n "$all" ] && [ -n "$here" ]; then break; fi
  if [ "$waited" -ge 5 ] && [ -z "$told" ]; then
    show "waiting for a drive, at most $WAIT_SECONDS seconds"
    told=yes
  fi
  if [ "$waited" -ge "$WAIT_SECONDS" ]; then
    if [ "$ALONE_WITHOUT_PERSON" = true ] || [ -n "$all" ] || [ -z "$own" ] || [ -e "$state/allowed" ]; then break; fi
    if [ "${#readers[@]}" = 0 ]; then ask; fi
  fi
  sleep 1
done
if [ "${#readers[@]}" != 0 ]; then kill "${readers[@]}" 2>/dev/null || true; fi
echo "$waited" >"$state/waited"
# The rules for a drive that has just come also tell the kernel about it. Let them end first.
settle

if [ -z "$started" ]; then
  mapfile -t found < <(labelled)
  [ "$(without_loader "${#found[@]}" "${expected:-0}" "$((now - since))")" = use ] ||
    stop loader "The loader did not say from which drive it started, and there is more than one answer."
  say "$(serial "$own") has the only system"
  started=$(boot_partition "$own") || say "the drive $(serial "$own") has no boot partition"
fi
[ -n "$own" ] || stop no-system "The drive that started has no Anima OS system."
serial "$own" >"$state/loader"
[ -z "$foreign" ] || stop foreign "Another installation has the same name, on drive $(serial "$foreign"). This computer started from the drive $(serial "$own"). Remove one of them."

# In each list, the same place is the same drive. `out` says why a drive is left out.
gens=() alone=() joins=() parts=() out=()
if [ "${#members[@]}" != 1 ]; then
  for place in "${!members[@]}"; do
    member=${members[place]}
    both_marks=$(marks "$member") || stop unread "The boot partition of the drive $(serial "$member") cannot be read."
    gens+=("$(field "$member" generation)") out+=('')
    alone+=("${both_marks% *}") joins+=("${both_marks#* }") parts+=("$(tag "$member" PARTUUID)")
    say "$(serial "$member") id ${ids[place]}, generation ${gens[place]}, alone ${alone[place]}, joins ${joins[place]}"
  done
else
  gens=("$(field "$own" generation)") out=('')
fi

# A repair onto a third drive gives it the number of the old one, which can still be connected.
for one in "${!members[@]}"; do
  for two in "${!members[@]}"; do
    if [ "$one" -ge "$two" ] || [ "${ids[one]}" != "${ids[two]}" ] || [ -n "${out[one]}${out[two]}" ]; then continue; fi
    case $(same_place "$expected" "${gens[one]}" "${alone[one]}" "${gens[two]}" "${alone[two]}") in
      one) out[two]=missing ;;
      two) out[one]=missing ;;
      split) split "${members[one]}" "${members[two]}" ;;
      *) stop copy "One of the drives $(serial "${members[one]}") and $(serial "${members[two]}") is a copy of the other." ;;
    esac
  done
done

# A replace gives its target the number 0 until it ends.
for target in "${!members[@]}"; do
  if [ "${ids[target]}" != 0 ] || [ -n "${out[target]}" ]; then continue; fi
  partner=''
  for other in "${!members[@]}"; do
    if [ "${ids[other]}" = 0 ] || [ -n "${out[other]}" ]; then continue; fi
    if [ -z "$partner" ] || [ "${gens[other]}" -gt "${gens[partner]}" ]; then partner=$other; fi
  done
  [ -n "$partner" ] && [ "$(target_partnered)" = yes ] || stop unfinished "The drive $(serial "${members[target]}") holds a copy that was not completed. Connect the other drive."
  for other in "${!members[@]}"; do
    if [ "$other" != "$partner" ] && [ "$other" != "$target" ]; then forget "${members[other]}"; fi
  done
  if ! mounts "${members[partner]}" "${members[target]}"; then
    say "the copy on $(serial "${members[target]}") was not completed and cannot go on; it is left out"
    out[target]=old-copy
  fi
done

kept=() left=() why=missing
for place in "${!members[@]}"; do
  if [ -z "${out[place]}" ]; then
    kept+=("$place")
  else
    left+=("${members[place]}")
    if [ "${out[place]}" = old-copy ]; then why=old-copy; fi
  fi
done
count=${#kept[@]}

if [ "$count" = 1 ]; then
  only=${kept[0]}
  case $expected in
    1)
      for member in "${left[@]}"; do forget "$member"; done
      echo "single $(serial "${members[only]}")" >"$state/state"
      use "$started" "${members[only]}"
      ;;
    2) start_alone "${members[only]}" "${gens[only]}" "$why" "${left[@]}" ;;
    *) stop layout "The system expects $expected drives and 1 is here." ;;
  esac
  chosen
fi
for member in "${left[@]}"; do forget "$member"; done
names() { if [ "${joins[$1]}" != - ] && [ "${joins[$1]}" = "${parts[$2]}" ]; then echo yes; else echo no; fi; }

# A job is at work on these two: the one that holds the data, and the one that becomes its copy.
holder='' target=''
for one in "${kept[@]}"; do
  for two in "${kept[@]}"; do
    [ "$one" -lt "$two" ] || continue
    case $(joining "$(names "$one" "$two")" "${alone[one]}" "$(names "$two" "$one")" "${alone[two]}") in
      one) holder=$one target=$two ;;
      two) holder=$two target=$one ;;
      split) split "${members[one]}" "${members[two]}" ;;
      none) ;;
    esac
  done
done

if [ -n "$holder" ]; then
  job="joining $(serial "${members[holder]}") $(serial "${members[target]}")"
  used=("${members[holder]}" "${members[target]}")
  # While a drive that still works is replaced, it is here too.
  for other in "${kept[@]}"; do
    if [ "$other" = "$holder" ] || [ "$other" = "$target" ]; then continue; fi
    [ "$count" = 3 ] || stop layout "The system expects $expected drives and $count are here."
    case $(decide "${gens[holder]}" "${alone[holder]}" "${gens[other]}" "${alone[other]}") in
      both) used+=("${members[other]}") ;;
      one) forget "${members[other]}" ;;
      *) split "${members[holder]}" "${members[other]}" ;;
    esac
  done
  start_together "$job" "${used[@]}"
  chosen
fi

[ "$expected:$count" = 2:2 ] || stop layout "The system expects $expected drives and $count are here."
one=${kept[0]} two=${kept[1]}
case $(decide "${gens[one]}" "${alone[one]}" "${gens[two]}" "${alone[two]}") in
  both) start_together both "${members[one]}" "${members[two]}" ;;
  one) start_alone "${members[one]}" "${gens[two]}" old-copy "${members[two]}" ;;
  two) start_alone "${members[two]}" "${gens[one]}" old-copy "${members[one]}" ;;
  *) split "${members[one]}" "${members[two]}" ;;
esac
chosen
