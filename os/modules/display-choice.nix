# The GPU and the driver of the desktop, chosen at each start (AOS-050). X gives a GPU to the first
# driver in its configuration and ends when that driver cannot use it, so each start names one GPU
# and one driver (`crates/anima-os-hardware/src/display.rs`). When X does not stay up, the display
# manager starts again and X draws without acceleration. When that fails too, the text console says so.
{ config, lib, pkgs, workspaceRoot ? ../.., ... }:
let
  hardware = import ../packages/hardware-package.nix { inherit pkgs workspaceRoot; };
  state = "/run/anima-display";
  notice = "/run/issue.d/anima-display.issue";
  attempts = 3;
  xserver = pkgs.writeShellScript "anima-xserver" ''
    export PATH=${lib.makeBinPath [ pkgs.coreutils hardware ]}
    mkdir -p ${state}
    read -r now _ </proc/uptime
    now=''${now%.*}
    attempt=0 last=0 manager=0
    [ ! -r ${state}/attempt ] || read -r attempt last manager <${state}/attempt
    if [ $((now - last)) -ge 60 ]; then
      # A server that stayed up for a minute worked, so this is a first attempt again.
      attempt=0
    elif [ "$manager" = "$PPID" ] || [ "$attempt" -ge ${toString attempts} ]; then
      # LightDM would now show a sign-in page in place of the console. It ends when this fails too,
      # and its next start signs the owner in again. After the last attempt the unit fails.
      exit 1
    fi
    attempt=$((attempt + 1))
    [ "$attempt" -eq 1 ] || cp /var/log/X.0.log "${state}/attempt-$((attempt - 1)).log" 2>/dev/null
    echo "$attempt $now $PPID" >${state}/attempt
    # Without a choice, X starts as NixOS configured it.
    if anima-os-hardware xorg --attempt "$attempt" >${state}/choice; then
      # The options of NixOS name the configuration with the fonts and the input devices.
      for argument in "$@"; do
        [ "''${previous:-}" != -config ] || base=$argument
        previous=$argument
      done
      cat "$base" ${state}/choice >${state}/xorg.conf
      set -- "$@" -config ${state}/xorg.conf -layout anima
    fi
    exec ${config.anima.display.xserver} "$@"
  '';
in {
  options.anima.display.xserver = lib.mkOption {
    type = lib.types.str;
    default = "${pkgs.xorg-server.out}/bin/X";
    description = "The X server that starts with the chosen configuration.";
  };
  config = {
    # The chosen configuration replaces the screens of these drivers. `fbdev` does not load.
    services.xserver.videoDrivers = [ "modesetting" ];
    services.xserver.displayManager.xserverBin = lib.mkForce "${xserver}";
    systemd.services.anima-display-driver = {
      description = "Load the driver of each GPU before the desktop starts";
      wantedBy = [ "display-manager.service" ];
      before = [ "display-manager.service" ];
      after = [ "systemd-modules-load.service" "systemd-udev-trigger.service" ];
      path = [ pkgs.coreutils pkgs.kmod hardware ];
      serviceConfig = { Type = "oneshot"; RemainAfterExit = true; TimeoutStartSec = "60s"; };
      # NVIDIA's driver does not run a GPU before Turing. Its NixOS module keeps nouveau from
      # loading by itself, which a load by name still does. A failure leaves the picture of the
      # firmware, so nothing here stops the desktop.
      script = ''
        set +e
        module=$(anima-os-hardware nvidia-module)
        [ -z "$module" ] || modprobe "$module"
        for attempt in $(seq 50); do
          ls /sys/class/drm/card*/device >/dev/null 2>&1 && break
          sleep 0.2
        done
        # A connector does not know its monitor until something asks.
        for connector in /sys/class/drm/card*-*/status; do
          [ ! -w "$connector" ] || echo detect >"$connector"
        done
        true
      '';
    };
    systemd.services.display-manager = {
      unitConfig.OnFailure = [ "anima-display-failed.service" ];
      # Only the last failure counts: without this, the notice follows the first one and its text
      # console stops the next attempt.
      serviceConfig.RestartMode = "direct";
      preStart = "rm -f ${notice}";
    };
    systemd.services.anima-display-failed = {
      description = "Say on the text console that the desktop did not start";
      path = [ pkgs.coreutils pkgs.kbd config.systemd.package ];
      serviceConfig.Type = "oneshot";
      script = ''
        mkdir -p /run/issue.d
        cat >${notice} <<'NOTICE'
        The desktop could not start on this graphics card.
        Anima OS is running: your apps and remote access do not need the desktop.

        Sign in below as admin with your owner password. Then you can:
          see the reason                   sudo grep EE /var/log/X.0.log
          try the desktop again            sudo systemctl restart display-manager
          go back to the previous system   sudo anima-os-update rollback
          connect to a network             nmtui

        NOTICE
        systemctl restart getty@tty1.service
        chvt 1
        # The next start tries each way again.
        rm -f ${state}/attempt
      '';
    };
  };
}
