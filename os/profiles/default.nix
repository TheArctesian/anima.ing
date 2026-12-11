# The hardware profiles (AOS-050, AOS-051) and their sets. CI builds one system for each set
# (OD-AOS14 A); the name of a set orders its profiles and joins them with "-", and the empty set
# is "base". `crates/anima-os-hardware` gives the same names.
{ lib }:
rec {
  modules = { amd = ./amd.nix; intel = ./intel.nix; nvidia = ./nvidia.nix; };
  names = [ "amd" "intel" "nvidia" ];
  # Each subset of names, in the order of names.
  sets = lib.foldr (name: rest: rest ++ map (set: [ name ] ++ set) rest) [ [ ] ] names;
  setName = set: if set == [ ] then "base" else lib.concatStringsSep "-" set;
}
