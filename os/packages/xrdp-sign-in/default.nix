# The xrdp sign-in window in the style of the console (os/console/style.css): xrdp with flat
# windows, fields and buttons and anti-aliased text, and the files that xrdp.ini names for it.
{ pkgs }:
let
  # The last IBM Plex Sans Regular file in sorted order: the TrueType file, if it exists.
  plexSans = ''
    font=$(find ${pkgs.ibm-plex.override { families = [ "sans" ]; }}/share/fonts \( -name IBMPlexSans-Regular.ttf -o -name IBMPlexSans-Regular.otf \) | sort | tail -n 1)
    test -n "$font"
  '';
  card = "#1b1d21";
in rec {
  # freetype adds xrdp-mkfv1, which makes xrdp's font from IBM Plex Sans.
  package = pkgs.xrdp.overrideAttrs (old: {
    patches = (old.patches or [ ]) ++ [ ./flat-sign-in.patch ];
    buildInputs = old.buildInputs ++ [ pkgs.freetype ];
    configureFlags = old.configureFlags ++ [ "--with-freetype2=yes" ];
  });

  # plex-sans.fv1, and plex-sans.fv1.a8: the anti-aliased glyphs that the patched xrdp draws
  # when it draws the screen itself.
  font = pkgs.runCommand "anima-xrdp-plex-sans" { nativeBuildInputs = [ package ]; } ''
    ${plexSans}
    mkdir $out
    xrdp-mkfv1 -n "IBM Plex Sans" -p 10 -a $out/plex-sans.fv1.a8 "$font" $out/plex-sans.fv1
  '';

  # The top of the card: the wordmark and a line of muted text.
  header = pkgs.runCommand "anima-xrdp-header.bmp" {
    nativeBuildInputs = [ pkgs.librsvg pkgs.imagemagick ];
  } ''
    ${plexSans}
    rsvg-convert -w 172 -h 25 -b '${card}' ${../../branding/wordmark.svg} > wordmark.png
    magick -size 336x58 xc:'${card}' wordmark.png -geometry +0+0 -composite \
      -font "$font" -pointsize 14 -fill '#a4a8b0' -annotate +0+52 'Sign in to the shared console' \
      -type truecolor BMP3:$out
  '';

  # The screen behind the card: the corridor of the lock screen, without its text, under the
  # colour of the console's overlay.
  screen = pkgs.runCommand "anima-xrdp-screen.bmp" { nativeBuildInputs = [ pkgs.imagemagick ]; } ''
    magick -size 1920x1080 xc:'${card}' \
      \( ${../../branding/hero.png} -crop 1280x1280+1280+330 +repage -resize 1060x1060 \) \
      -gravity center -composite \
      \( -size 1920x1080 xc:'#101216' -alpha set -channel A -evaluate set 55% +channel \) -composite \
      -type truecolor BMP3:$out
  '';
}
