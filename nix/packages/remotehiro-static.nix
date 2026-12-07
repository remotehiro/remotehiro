{ self, pkgs, asset-builder, version }:
let
  rev = self.shortRev or "dev";
in
pkgs.stdenv.mkDerivation {
  inherit version;
  name = "remotehiro-static";
  src = ../../.;

  installPhase = ''
    mkdir $out

    # Static assets
    ${asset-builder}/bin/builder
    cp -r public/ $out
  '';
}
