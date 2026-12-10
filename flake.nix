{
  description = "mandir — terminal animation library for Go with a CLI, TUI and braille artwork";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      eachSystem = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      version = "2.0.0";
    in
    {
      packages = eachSystem (
        pkgs:
        let
          mandir = pkgs.buildGoModule {
            pname = "mandir";
            inherit version;
            src = self;
            subPackages = [
              "cmd/mandir"
              "cmd/mandir-tui"
              "cmd/flf2bit"
            ];
            vendorHash = "sha256-fCzzGWh0xnU8D3Fz+TJ3eVCp5IHw4b/noG3hamhQkaI=";
            ldflags = [
              "-s"
              "-w"
            ];
            nativeBuildInputs = [ pkgs.makeWrapper ];

            # The asset lookup honours MANDIR_ASSETS, so the wrapper points every
            # binary at the read-only copy shipped in the store.
            postInstall = ''
              install -d $out/share/mandir/assets
              install -m644 assets/*.txt $out/share/mandir/assets/
              for bin in mandir mandir-tui; do
                wrapProgram $out/bin/$bin --set MANDIR_ASSETS $out/share/mandir/assets
              done
            '';

            meta = with pkgs.lib; {
              description = "Terminal animation library for Go: 43 effects, 382 base16 themes";
              homepage = "https://github.com/Sanatana-Linux/mandir";
              license = licenses.mit;
              mainProgram = "mandir";
              platforms = systems;
            };
          };
        in
        {
          inherit mandir;
          default = mandir;
        }
      );

      devShells = eachSystem (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            go
            gopls
            gotools
            golangci-lint
            python3
            ascii-image-converter
            chafa
          ];
        };
      });

      overlays.default = final: prev: {
        mandir = self.packages.${final.stdenv.hostPlatform.system}.mandir;
      };

      nixosModules.default =
        {
          config,
          lib,
          pkgs,
          ...
        }:
        let
          cfg = config.programs.mandir;
        in
        {
          options.programs.mandir = {
            enable = lib.mkEnableOption "mandir terminal animation CLI and TUI";
            package = lib.mkOption {
              type = lib.types.package;
              default = self.packages.${pkgs.stdenv.hostPlatform.system}.mandir;
              defaultText = lib.literalExpression "mandir.packages.\${system}.mandir";
              description = "The mandir package to install.";
            };
          };

          config = lib.mkIf cfg.enable {
            environment.systemPackages = [ cfg.package ];
          };
        };

      formatter = eachSystem (pkgs: pkgs.nixfmt);
    };
}
