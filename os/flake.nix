{
  description = "AnimaOS UEFI installer and isolated recovery qualification fixture";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";
  outputs = { self, nixpkgs }: let
    system = "x86_64-linux";
    pkgs = import nixpkgs { inherit system; };
    workspaceRoot = ./payload/source;
    daemonPackage = import ./packages/daemon-package.nix { inherit pkgs; };
    profiles = import ./profiles { inherit (nixpkgs) lib; };
    # The installed system of one set of hardware profiles (AOS-050, OD-AOS14 A).
    applianceOf = set: nixpkgs.lib.nixosSystem {
      inherit system;
      specialArgs = { inherit daemonPackage workspaceRoot; };
      modules = [ ./images/appliance.nix ] ++ map (name: profiles.modules.${name}) set;
    };
    appliances = builtins.listToAttrs (map (set: {
      name = profiles.setName set;
      value = applianceOf set;
    }) profiles.sets);
  in {
    packages.${system} = rec {
      console-python = import ./packages/console-python.nix { inherit pkgs; };
      default = iso;
      recovery-image = import ./tests/nixos/image.nix {
        inherit pkgs;
        systemA = self.nixosConfigurations.prototype.config.system.build.toplevel;
        systemB = self.nixosConfigurations.candidate.config.system.build.toplevel;
        paramsA = self.nixosConfigurations.prototype.config.boot.kernelParams;
        paramsB = self.nixosConfigurations.candidate.config.boot.kernelParams;
      };
      iso = self.nixosConfigurations.installer.config.system.build.isoImage;
    };
    # `appliance` has every profile: the signed feed of today, which each device installed before
    # the profiles follows. `appliance-<set>` is the system of one set of hardware profiles.
    nixosConfigurations = nixpkgs.lib.mapAttrs' (name: value: { name = "appliance-${name}"; inherit value; }) appliances // {
      appliance = appliances.${profiles.setName profiles.names};
      installer = nixpkgs.lib.nixosSystem {
        inherit system;
        specialArgs.workspaceRoot = workspaceRoot;
        specialArgs.installedSystems = builtins.mapAttrs (_: appliance: appliance.config.system.build.toplevel) appliances;
        modules = [ ./images/iso.nix ];
      };
      candidate = nixpkgs.lib.nixosSystem {
        inherit system;
        modules = [ ./tests/nixos/machine.nix { anima.revision = "B"; } ];
      };
      prototype = nixpkgs.lib.nixosSystem {
        inherit system;
        modules = [ ./tests/nixos/machine.nix ];
      };
    };
  };
}
