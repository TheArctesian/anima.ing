# The firmware of one GPU vendor: only the named folders of the compressed linux-firmware.
# Their relative links stay inside these folders (radeon to amdgpu, nvidia chip to chip).
{ pkgs, name, trees }:
pkgs.runCommand "${pkgs.linux-firmware.name}-${name}-zstd" {
  allowedReferences = [ ];
  passthru.compressFirmware = false;
} ''
  mkdir -p $out/lib/firmware
  cd ${pkgs.compressFirmwareZstd pkgs.linux-firmware}/lib/firmware
  cp -a ${toString trees} $out/lib/firmware/
  chmod -R u+w $out
  find $out -xtype l -delete
''
