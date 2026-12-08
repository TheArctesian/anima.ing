# The NixOS defaults that neither the installed system nor the live ISO uses: speech, sound,
# mobile modems, default tools, documentation and the copies of the nixpkgs source for nix commands.
{ lib, ... }:
{
  # The live media add firefox, gparted and mesa-demos; the installed system adds perl, rsync and strace.
  environment.defaultPackages = lib.mkForce [ ];
  services.speechd.enable = false;
  services.pipewire.enable = lib.mkForce false;
  networking.modemmanager.enable = false;
  # The installation media profile forces the manual on.
  documentation.enable = lib.mkForce false;
  documentation.nixos.enable = lib.mkForce false;
  # Updates are signed closures; nothing evaluates nixpkgs on the device.
  nixpkgs.flake.setNixPath = false;
  nixpkgs.flake.setFlakeRegistry = false;
  # The X session sets a wallpaper with feh only when ~/.background-image exists; feh needs no
  # PostScript, HEIF, JPEG XL or SVG loader for that (ghostscript leaves the closure).
  nixpkgs.overlays = [ (_: prev: { feh = prev.feh.override { imlib2Full = prev.imlib2; }; }) ];
}
