{
  description = "flint development environment";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixpkgs-unstable";
    fenix = {
      url = "github:nix-community/fenix";
      inputs = {
        nixpkgs.follows = "nixpkgs";
        rust-analyzer-src.follows = "";
      };
    };

    vineflower-jar = {
      url = "https://github.com/Vineflower/vineflower/releases/download/1.11.2/vineflower-1.11.2.jar";
      flake = false;
    };

    minecraft-client-jar = {
      # 26.1-pre-2
      url = "https://piston-data.mojang.com/v1/objects/93079d0d5608af9e10283be6be89b67a772d0c8f/client.jar";
      flake = false;
    };

    minecraft-server-jar = {
      # 26.1-pre-2
      url = "https://piston-data.mojang.com/v1/objects/f48ed6831e21ca9a94c508d7fef3e80d2fc7836e/server.jar";
      flake = false;
    };
  };

  outputs =
    {
      nixpkgs,
      fenix,
      ...
    }@inputs:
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
          decompiled-minecraft-client-jar = pkgs.stdenv.mkDerivation {
            name = "decompiled-minecraft-client-jar";
            src = inputs.minecraft-client-jar;
            dontUnpack = true;
            nativeBuildInputs = [ pkgs.jdk ];
            buildPhase = ''
              java -jar ${inputs.vineflower-jar} $src out
            '';
            installPhase = ''
              cp -r out $out
            '';
          };

          decompiled-minecraft-server-jar = pkgs.stdenv.mkDerivation {
            name = "decompiled-minecraft-server-jar";
            src = inputs.minecraft-server-jar;
            dontUnpack = true;
            nativeBuildInputs = [ pkgs.jdk ];
            buildPhase = ''
              java -jar ${inputs.vineflower-jar} $src out
            '';
            installPhase = ''
              cp -r out $out
            '';
          };

          authlib-jar = "${decompiled-minecraft-server-jar}/META-INF/libraries/com/mojang/authlib/7.0.62/authlib-7.0.62.jar";
          decompiled-authlib-jar = pkgs.stdenv.mkDerivation {
            name = "decompiled-authlib-jar";
            src = authlib-jar;
            dontUnpack = true;
            nativeBuildInputs = [ pkgs.jdk ];
            buildPhase = ''
              java -jar ${inputs.vineflower-jar} $src out
            '';
            installPhase = ''
              cp -r out $out
            '';
          };
        in
        {
          decompiled-client = decompiled-minecraft-client-jar;
          decompiled-server = decompiled-minecraft-server-jar;
          decompiled-authlib = decompiled-authlib-jar;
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
