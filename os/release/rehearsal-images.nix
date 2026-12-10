{ workspace, osDirectory, updaterFile, fixtureKey }:
let
  flake = builtins.getFlake ("path:" + workspace + "/" + osDirectory);
  source = flake.outPath;
  publicKey = builtins.path {
    name = "anima-rehearsal-public.pem";
    path = /. + fixtureKey;
  };
  fixture = { pkgs, ... }: {
    services.anima-os-updates.package = import (source + "/" + updaterFile) {
      inherit pkgs publicKey;
      workspaceRoot = source + "/payload/source";
    };
    system.systemBuilderCommands = ''
      cp ${publicKey} "$out/anima-rehearsal-public.pem"
    '';
  };
  appliance = flake.nixosConfigurations.appliance.extendModules { modules = [ fixture ]; };
  installedSystem = appliance.config.system.build.toplevel;
  profiles = import (source + "/profiles") { inherit (flake.inputs.nixpkgs) lib; };
  installer = flake.nixosConfigurations.installer.extendModules {
    # Each set installs the one fixture system.
    specialArgs.installedSystems = builtins.listToAttrs (map (set: {
      name = profiles.setName set;
      value = installedSystem;
    }) profiles.sets);
  };
in {
  system = installedSystem;
  iso = installer.config.system.build.isoImage;
}
