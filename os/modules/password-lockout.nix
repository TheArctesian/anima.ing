# Five wrong passwords over SSH or xrdp lock an account for 5 minutes (OS3-R14).
# Only the remote sign-ins count (operator, 2026-12-09): a guess from the network must not lock
# the owner out of the physical console, so `login` and `sudo` (the console unlock and its
# terminal) have no lockout. pam_faillock counts each user's failures in /run/faillock, so a
# reboot also clears a lock. anima-vnc is left out: x0vncserver runs as admin and cannot write
# the root-owned tally, and VNC is reachable only through the private network.
{ config, lib, ... }:
let
  services = [ "sshd" "xrdp-sesman" ];
  limits = { deny = 5; unlock_time = 300; };
  lockout = service: let
    rules = config.security.pam.services.${service}.rules;
    faillock = "${config.security.pam.package}/lib/security/pam_faillock.so";
  in {
    # A locked account fails before its password is checked.
    auth.faillock-preauth = {
      order = rules.auth.unix.order - 10;
      control = "requisite";
      modulePath = faillock;
      settings = limits // { preauth = true; };
    };
    # pam_unix is sufficient, so this rule runs only after a wrong password.
    auth.faillock-authfail = {
      order = rules.auth.unix.order + 10;
      control = "[default=die]";
      modulePath = faillock;
      settings = limits // { authfail = true; };
    };
    # A correct password clears the count.
    account.faillock = {
      order = rules.account.unix.order - 10;
      control = "required";
      modulePath = faillock;
    };
  };
in {
  security.pam.services = lib.genAttrs services (service: { rules = lockout service; });
}
