{
  description = "yomimasu project";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay, ... }:
    flake-utils.lib.eachDefaultSystem(system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
      in
      {
        devShells.default = with pkgs; mkShell {
          buildInputs = [
            git
            pkg-config
            alsa-lib
            (rust-bin.stable.latest.default.override {
              extensions = [ "rust-src" ];
            })
          ];

          shellHook = ''
            rustc --version
            cargo --version
          '';
        };
      }
    );
}
