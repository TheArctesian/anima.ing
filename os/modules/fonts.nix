# The fonts of Anima OS: IBM Plex Sans for the interface and IBM Plex Mono for monospaced text.
# No default font set: the console, the installer and the sign-in window name IBM Plex Sans.
{ pkgs, ... }:
{
  fonts.enableDefaultPackages = false;
  fonts.packages = [ (pkgs.ibm-plex.override { families = [ "sans" "mono" ]; }) ];
  fonts.fontconfig.defaultFonts = {
    sansSerif = [ "IBM Plex Sans" ];
    serif = [ "IBM Plex Sans" ];
    monospace = [ "IBM Plex Mono" ];
    emoji = [ ];
  };
}
