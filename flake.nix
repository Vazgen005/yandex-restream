{
  description = "YandexDisk restream flake";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      nixpkgs,
      rust-overlay,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
      in rec {
        devShells.default =
          with pkgs;
          mkShell {
            buildInputs =
              [
                (rust-bin.stable.latest.default.override { extensions = [ "rust-src" ]; })
                pkg-config
              ]
              ++ lib.optionals (lib.strings.hasInfix "linux" system) [
                rust-analyzer
                openssl
                nix-bundle
              ];
            RUST_SRC_PATH = "${pkgs.rust.packages.stable.rustPlatform.rustLibSrc}";
          };

        yandex-restream = pkgs.rustPlatform.buildRustPackage {
          name = "yandex-restream";
          src = ./.;
          buildInputs = [ pkgs.openssl ];
          nativeBuildInputs = [ pkgs.pkg-config ];
          cargoLock.lockFile = ./Cargo.lock;
        };

        packages.default = yandex-restream;

        packages.dockerImage = pkgs.dockerTools.buildImage {
          name = "yandex-restream";
          tag = "latest";
          copyToRoot = [ yandex-restream pkgs.dockerTools.caCertificates ];
          config = {
            Cmd = [ "/bin/yandex-restream" ];
            ExposedPorts = { "8080/tcp" = {}; };
            Env = [ "RUST_LOG=info" ];
          };
        };
      }
    );
}
