# Which of two drives may start the system. No I/O, so it can be tested alone.
#
# generation: the number of the last write in the Btrfs superblock.
# alone:      the generation at which this drive first started without the other one, or "-".
#
# Prints one of:  both | one | two | split
decide() { # generation_one alone_one generation_two alone_two
  local gen_one=$1 alone_one=$2 gen_two=$3 alone_two=$4
  if [ "$alone_one" != - ] && [ "$alone_two" != - ]; then
    echo split
  elif [ "$alone_one" != - ]; then
    # The other drive must not hold a write from after the moment they parted.
    if [ "$gen_two" -gt $((alone_one + 1)) ]; then echo split; else echo one; fi
  elif [ "$alone_two" != - ]; then
    if [ "$gen_one" -gt $((alone_two + 1)) ]; then echo split; else echo two; fi
  # Btrfs ends a write on both drives before it begins the next, so a power cut leaves a
  # difference of 1 at most. More means that one drive was gone while the system ran.
  elif [ $((gen_one - gen_two)) -gt 1 ]; then
    echo one
  elif [ $((gen_two - gen_one)) -gt 1 ]; then
    echo two
  else
    echo both
  fi
}
