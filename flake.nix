{
  description = "minecraft-rs development environment";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixpkgs-unstable";
    fenix = {
      url = "github:nix-community/fenix";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-analyzer-src.follows = "";
      };
    };
  };

  outputs =
    {
      nixpkgs,
      fenix,
      ...
    }:
    let
      inherit (nixpkgs) lib;

      supportedSystems = [
        "aarch64-linux"
        "x86_64-linux"
      ];

      forAllSystems =
        systems: f:
        lib.genAttrs systems (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [
                fenix.overlays.default
              ];
            }
          )
        );
    in
    {
      packages = forAllSystems supportedSystems (
        pkgs:
        let
          vineflower = builtins.fetchurl {
            url = "https://github.com/Vineflower/vineflower/releases/download/1.11.2/vineflower-1.11.2.jar";
            sha256 = "sha256:1gznakfymhlf589wsgm289w3s0wfr3gysjrc81h4kcvqgxg43qp1";
          };

          jar = builtins.fetchurl {
            # 26.1-snapshot-6
            url = "https://piston-data.mojang.com/v1/objects/c9028621e9dccd9b162d33b5188db8518299b792/client.jar";
            sha256 = "sha256:17fhxjmyy6b48sfwhv16csk0jw66sqci4i996rnp38r2zsnf38kc";
          };

          decompiled = pkgs.stdenv.mkDerivation {
            name = "minecraft-client-decompiled";
            src = jar;
            dontUnpack = true;
            nativeBuildInputs = [ pkgs.jdk ];
            buildPhase = ''
              java -jar ${vineflower} $src out
            '';
            installPhase = ''
              cp -r out $out
            '';
          };
        in
        {
          default = decompiled;
        }
      );

      devShells = forAllSystems supportedSystems (
        pkgs:
        let
          toolchainFile = pkgs.fenix.fromToolchainFile {
            file = ./rust-toolchain.toml;
            sha256 = "sha256-qqF33vNuAdU5vua96VKVIwuc43j4EFeEXbjQ6+l4mO4=";
          };

          rustToolchain = pkgs.fenix.combine [
            pkgs.rust-analyzer
            pkgs.fenix.latest.rustfmt
            toolchainFile
          ];
        in
        {
          default = pkgs.mkShell {
            buildInputs = [
              rustToolchain
            ];
          };
        }
      );
    };
}
