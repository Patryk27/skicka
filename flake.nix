{
  inputs = {
    nixpkgs = {
      url = "github:NixOS/nixpkgs/nixos-unstable";
    };

    utils = {
      url = "github:numtide/flake-utils";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      utils,
    }:
    let
      packages = utils.lib.eachDefaultSystem (
        system:
        let
          pkgs = import nixpkgs {
            inherit system;
          };

        in
        {
          packages = {
            default = pkgs.rustPlatform.buildRustPackage {
              pname = "skicka";
              version = (pkgs.lib.importTOML ./Cargo.toml).package.version;
              src = ./.;

              cargoLock = {
                lockFile = ./Cargo.lock;
              };
            };
          };
        }
      );

      nixosModules = {
        default =
          {
            config,
            lib,
            pkgs,
            ...
          }:
          with lib;
          let
            cfg = config.services.skicka;
          in
          {
            options = {
              services.skicka = {
                enable = mkEnableOption "Send files between machines";

                package = mkOption {
                  type = types.package;
                  default = self.packages.${pkgs.stdenv.hostPlatform.system}.default;
                };

                listen = mkOption {
                  type = types.nullOr types.str;
                  default = null;
                };

                remote = mkOption {
                  type = types.nullOr types.str;
                  default = null;
                };
              };
            };

            config = mkIf cfg.enable {
              systemd.services.skicka = {
                script = ''
                  ${cfg.package}/bin/skicka \
                      ${optionalString (cfg.listen != null) "--listen ${cfg.listen}"} \
                      ${optionalString (cfg.remote != null) "--remote ${cfg.remote}"}
                '';

                wantedBy = [ "multi-user.target" ];
                after = [ "network.target" ];
              };
            };
          };
      };

      nixosConfigurations = {
        container = nixpkgs.lib.nixosSystem {
          system = "x86_64-linux";

          modules = [
            self.nixosModules.default

            ({ pkgs, ... }: {
              boot = {
                isContainer = true;
              };

              environment = {
                systemPackages = with pkgs; [
                  htop
                ];
              };

              networking = {
                firewall = {
                  enable = false;
                };
              };

              services = {
                caddy = {
                  enable = true;

                  extraConfig = ''
                    http://10.233.1.2:80 {
                      reverse_proxy http://127.0.0.1:8080
                    }
                  '';
                };

                skicka = {
                  enable = true;
                  listen = "0.0.0.0:8080";
                };
              };

              system = {
                stateVersion = "24.05";
              };
            })
          ];
        };
      };

    in
    packages // { inherit nixosModules; } // { inherit nixosConfigurations; };
}
