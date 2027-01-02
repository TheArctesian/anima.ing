{ lib, pkgs, ... }:
let
  # The look of the terminal prompt: one line, cyan, and red only after a command that failed.
  look = symbols: {
    add_newline = true;
    command_timeout = 300;
    scan_timeout = 20;
    format = "$username$hostname$directory$git_branch$git_status$cmd_duration$status$character";
    username = { show_always = true; format = "[$user]($style)"; style_user = "cyan"; style_root = "bold red"; };
    hostname = { ssh_only = false; format = "[@$hostname](cyan) "; };
    directory = {
      format = "[$path]($style) ";
      style = "bold cyan";
      truncation_length = 2;
      truncation_symbol = symbols.cut;
    };
    git_branch = { format = "[$branch]($style) "; style = "italic cyan"; };
    git_status = {
      format = "([$all_status$ahead_behind]($style) )";
      style = "cyan";
      conflicted = "=";
      stashed = "*";
      deleted = "x";
      renamed = "r";
      modified = "!";
      staged = "+";
      untracked = "?";
      inherit (symbols) ahead behind diverged;
    };
    cmd_duration = { min_time = 2000; format = "[$duration](yellow) "; };
    status = { disabled = false; symbol = "exit "; success_symbol = ""; format = "[$symbol$status](bold red) "; };
    character = { success_symbol = "[${symbols.ready}](bold cyan)"; error_symbol = "[${symbols.failed}](bold red)"; };
  };
  # ASCII only: the font of the text console does not have the symbols of `colour`.
  plain = look { cut = ".../"; ahead = ">"; behind = "<"; diverged = "<>"; ready = ">"; failed = "x"; };
  colour = look { cut = "…/"; ahead = "⇡"; behind = "⇣"; diverged = "⇕"; ready = "❯"; failed = "✗"; };
  powerline = lib.recursiveUpdate plain {
    format = "[ ANIMA ](bg:#88C0D0 fg:#151C20)[](fg:#88C0D0 bg:#2E3440)$username$hostname[](fg:#2E3440 bg:#434C5E)$directory[](fg:#434C5E)$git_branch$git_status$cmd_duration$status$line_break$character";
    username = {
      style_user = "bg:#2E3440 fg:#ECEFF4";
      style_root = "bg:#2E3440 fg:#D99BA1 bold";
      format = "[ $user]($style)";
    };
    hostname = { format = "[@$hostname ]($style)"; style = "bg:#2E3440 fg:#ECEFF4"; };
    directory = { format = "[ $path ]($style)"; style = "bg:#434C5E fg:#ECEFF4"; };
    git_branch = { format = "[ $branch]($style)"; style = "#88C0D0"; };
    git_status = { format = "([ $all_status$ahead_behind]($style))"; style = "#D8B47B"; };
    cmd_duration = { format = "[ $duration]($style)"; style = "#A4A8B0"; };
    status = { format = "[ $symbol$status]($style)"; style = "#D99BA1"; };
    character = { success_symbol = "[❯](#88C0D0)"; error_symbol = "[❯](#D99BA1)"; };
  };
  toml = (pkgs.formats.toml {}).generate;
  # ble.sh: suggestions from the history and the completions while a person types, and colours for
  # the command line. The prompt already shows a failure and the duration.
  suggestions = pkgs.writeText "anima-blerc" ''
    bleopt exec_errexit_mark= exec_elapsed_mark=
    ble-face -s auto_complete fg=242
  '';
  # The two faces that xterm draws the powerline prompt with (os/console/terminal.py), not the family.
  powerlineFont = pkgs.runCommand "jetbrains-mono-nerd-font-terminal" {} ''
    mkdir -p $out/share/fonts/truetype
    for face in Regular Bold; do
      font=$(find ${pkgs.nerd-fonts.jetbrains-mono}/share/fonts -name "JetBrainsMonoNerdFont-$face.ttf")
      test -n "$font"
      cp "$font" $out/share/fonts/truetype/
    done
  '';
in
{
  environment.systemPackages = [ pkgs.xterm ];
  environment.etc."anima/starship-powerline.toml".source =
    toml "anima-starship-powerline.toml" powerline;
  environment.etc."anima/starship-colour.toml".source = toml "anima-starship-colour.toml" colour;
  fonts.packages = [ powerlineFont ];
  systemd.tmpfiles.rules = [ "d /run/anima-root-prompt 0700 root root -" ];
  programs.bash.interactiveShellInit = lib.mkBefore ''
    if [ "$EUID" -eq 0 ]; then
      export STARSHIP_CACHE=/run/anima-root-prompt
    fi
    # Only for the owner in a graphical or remote terminal. Root has a home that nobody can write,
    # and the text and serial consoles stay plain for repairs. Without ~/.cache, ble.sh writes its
    # cache beside itself, in the read-only store.
    case "$EUID:$TERM" in
      0:* | *:dumb | *:linux | *:vt*) ;;
      *)
        if [ -t 0 ] && [ -t 1 ] && [ -t 2 ] && mkdir -p "$HOME/.cache" 2>/dev/null; then
          if [ -r "$HOME/.blerc" ]; then
            source ${pkgs.blesh}/share/blesh/ble.sh
          else
            source ${pkgs.blesh}/share/blesh/ble.sh --rcfile ${suggestions}
          fi
        fi
        ;;
    esac
  '';
  programs.bash.promptInit = lib.mkBefore ''
    case "$TERM" in
      dumb | linux | vt*) ;;
      *)
        if [ -z "''${STARSHIP_CONFIG:-}" ] && [ ! -f "$HOME/.config/starship.toml" ]; then
          export STARSHIP_CONFIG=/etc/anima/starship-colour.toml
        fi
        ;;
    esac
  '';
  programs.starship = {
    enable = true;
    interactiveOnly = true;
    settings = plain;
  };
}
