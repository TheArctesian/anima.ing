//! The commands with the real restic. Drives, mounts and shared folders are stand-ins on the disk
//! of the test: `os/tests/nixos/backup-vm.nix` uses the real ones.
mod adopting;
mod all;
mod choosing;
mod copying;
mod interrupted;
mod locks;
mod looking;
mod months;
mod people;
mod restoring;
mod upkeep;
mod world;
mod year;
