{ pkgs, workspaceRoot ? ../.. }:
let
  restic = import ./restic-package.nix { inherit pkgs; };
  folders = import ./folders-package.nix { inherit pkgs workspaceRoot; };
  sharing = import ./sharing-package.nix { inherit pkgs workspaceRoot; };
  binary = (import ./rust-package.nix {
    inherit pkgs workspaceRoot;
    name = "anima-os-backup";
    workspaceDependencies = [
      "chrono" "chrono-tz" "getrandom" "serde" "serde_json" "tempfile" "thiserror" "uuid"
    ];
  }).overrideAttrs {
    ANIMA_TEST_RESTIC = "${restic}/bin/restic";
    # The engine starts its programs without PATH, and the build has only /bin/sh.
    postPatch = ''
      substituteInPlace crates/anima-os-backup/tests/it/fake-restic.sh \
        --replace-fail /usr/bin/env ${pkgs.coreutils}/bin/env \
        --replace-fail PATH=/usr/bin:/bin PATH=${pkgs.coreutils}/bin:${pkgs.findutils}/bin
      substituteInPlace crates/anima-os-backup/tests/it/stopping.rs crates/anima-os-backup/src/restic/process.rs \
        --replace-fail /bin/sleep ${pkgs.coreutils}/bin/sleep
    '';
  };
in pkgs.writeShellApplication {
  name = "anima-os-backup";
  runtimeInputs = [ folders sharing pkgs.coreutils pkgs.docker pkgs.util-linux ];
  # In a mount space of its own each mount goes away with the program, also after a crash. The
  # system sees none of them, and a drive that the system unmounts goes away here too.
  text = ''
    export ANIMA_RESTIC=${restic}/bin/restic
    exec unshare --mount --propagation slave -- ${binary}/bin/anima-os-backup "$@"
  '';
}
