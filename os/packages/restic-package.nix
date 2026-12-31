# The official restic program. Our nixpkgs has 0.18.1, and `restore` needs the security fix of 0.20.0.
{ pkgs }:
let
  version = "0.20.0";
  targets = {
    x86_64-linux = {
      name = "linux_amd64";
      sha256 = "0ccd9fa7885074a24603b051e01bf9bd8b5e45d6a1791e9d9887e9e9372107f7";
    };
    aarch64-linux = {
      name = "linux_arm64";
      sha256 = "1188daded239bccb5952a01d2ad33e77a0d3dc34f9d9fc1e7fdda618d44938ef";
    };
  };
  target = targets.${pkgs.stdenv.hostPlatform.system};
in pkgs.stdenvNoCC.mkDerivation {
  pname = "restic";
  inherit version;
  src = pkgs.fetchurl {
    url = "https://github.com/restic/restic/releases/download/v${version}/restic_${version}_${target.name}.bz2";
    inherit (target) sha256;
  };
  nativeBuildInputs = [ pkgs.bzip2 ];
  dontUnpack = true;
  dontStrip = true;
  installPhase = ''
    runHook preInstall
    mkdir -p $out/bin
    bzip2 -dc $src > $out/bin/restic
    chmod 0555 $out/bin/restic
    runHook postInstall
  '';
  meta = {
    description = "Encrypted, deduplicated copies";
    homepage = "https://restic.net";
    license = pkgs.lib.licenses.bsd2;
    platforms = builtins.attrNames targets;
    mainProgram = "restic";
  };
}
