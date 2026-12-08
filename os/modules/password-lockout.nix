# Five wrong passwords lock an account for 5 minutes on the console, SSH and xrdp (OS3-R14).
# pam_faillock counts each user's failures in /run/faillock across these services, so a reboot
# also clears a lock. The console unlock and its terminal check the password through sudo.
# anima-vnc is left out: x0vncserver runs as admin and cannot write the root-owned tally.
{ config, lib, ... }:
let
  services = [ "login" "sudo" "sshd" "xrdp-sesman" ];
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
