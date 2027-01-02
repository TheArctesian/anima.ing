# The desktop starts on each kind of display that a VM can have, and a desktop that cannot start
# says so. No VM has a real NVIDIA GPU; `crates/anima-os-hardware/src/display/tests.rs` has those.
{ pkgs, workspaceRoot }:
let
  computer = extra: { lib, ... }: {
    imports = [ ../../modules/hardware.nix (import ../../modules/display-choice.nix) extra ];
    _module.args = { inherit workspaceRoot; };
    virtualisation = { memorySize = 2048; graphics = true; };
    users.users.admin = { isNormalUser = true; password = "disposable"; };
    services.xserver.enable = true;
    services.xserver.windowManager.openbox.enable = true;
    services.xserver.displayManager.lightdm.enable = true;
    services.displayManager = { defaultSession = "none+openbox"; autoLogin = { enable = true; user = "admin"; }; };
    environment.systemPackages = [ pkgs.xrandr ];
  };
  # An X server that ends at once for the attempts up to `last`.
  failing = last: "${pkgs.writeShellScript "failing-xserver" ''
    read -r attempt _ </run/anima-display/attempt
    [ "$attempt" -gt ${toString last} ] || exit 1
    exec ${pkgs.xorg-server.out}/bin/X "$@"
  ''}";
in pkgs.testers.runNixOSTest {
  name = "anima-os-display";
  # The NVIDIA profile allows its package, which a shared package set refuses.
  node.pkgsReadOnly = false;
  nodes = {
    ordinary = computer { };
    # The system of a computer with two vendors, on a computer without an NVIDIA GPU.
    mixed = computer ../../profiles/nvidia.nix;
    # No driver for the GPU: only the picture of the firmware.
    firmware = computer {
      boot.kernelParams = [ "nomodeset" ];
      boot.loader.systemd-boot.enable = true;
      virtualisation = { useBootLoader = true; useEFIBoot = true; };
    };
    second = computer { anima.display.xserver = failing 1; };
    broken = computer { anima.display.xserver = failing 99; };
  };
  testScript = ''
    def desktop(machine, attempt):
        try:
            machine.wait_until_succeeds("su admin -c 'DISPLAY=:0 XAUTHORITY=/home/admin/.Xauthority xrandr' | grep ' connected'", timeout=60)
        except Exception:
            print(machine.execute("journalctl -b --no-pager -u display-manager -u anima-display-driver | tail -n 40; tail -n 40 /var/log/lightdm/lightdm.log; ls -l /run/anima-display; tail -n 15 /var/log/X.0.log; ps -ef | grep -i xserver")[1])
            raise
        machine.succeed(f"grep -q '^{attempt} ' /run/anima-display/attempt")
        machine.succeed("grep -q 'using drv /dev/dri/card' /var/log/X.0.log")
        machine.fail("test -e /run/issue.d/anima-display.issue")

    start_all()
    desktop(ordinary, 1)
    desktop(mixed, 1)
    mixed.succeed("grep -q 'Driver \"modesetting\"' /run/anima-display/choice")
    desktop(firmware, 1)
    firmware.succeed("grep -q 'simple-framebuffer' /run/anima-display/choice")
    desktop(second, 2)
    second.succeed("grep -q 'AccelMethod' /run/anima-display/choice")

    broken.wait_until_tty_matches("1", "The desktop could not start", timeout=180)
    broken.wait_until_tty_matches("1", "login:")
    broken.succeed("test -e /run/anima-display/attempt-2.log || grep -q AccelMethod /run/anima-display/choice")
    assert broken.succeed("fgconsole").strip() == "1"
    # The command of the notice tries each way again.
    broken.succeed("test ! -e /run/anima-display/attempt")
    for machine in (ordinary, mixed, firmware, second, broken):
        print(machine.name, machine.execute("systemctl --failed --no-legend")[1])
    broken.screenshot("broken")
    firmware.screenshot("firmware")
  '';
}
