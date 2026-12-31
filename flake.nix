{
  description = "Charming development environment";

  inputs = {
    nixpkgs.url = "github:cachix/devenv-nixpkgs/rolling";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    git-hooks = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      nixpkgs,
      rust-overlay,
      git-hooks,
      ...
    }:
    let
      tools = builtins.fromTOML (builtins.readFile ./ci/tools.toml);
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
    in
    {
      devShells = nixpkgs.lib.genAttrs systems (
        system:
        let
          pkgs = import nixpkgs {
            inherit system;
            overlays = [ rust-overlay.overlays.default ];
          };
          inherit (pkgs) lib;
          rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ./rust-toolchain.toml;
          wasmBindgenCli = import ./nix/wasm-bindgen-cli.nix {
            inherit pkgs;
            version = tools.wasm-bindgen;
          };
          libraryPackages = lib.optionals pkgs.stdenv.hostPlatform.isLinux (
            with pkgs;
            [
              pkg-config
              gobject-introspection
              glib-networking
              xdotool
              udev
            ]
          );
          packages =
            with pkgs;
            [
              dioxus-cli
              wasmBindgenCli
              wasm-pack
              trunk
              leptosfmt
              openssl
              rustToolchain
              python3
              nixfmt
              taplo
            ]
            ++ lib.optionals pkgs.stdenv.hostPlatform.isLinux (
              with pkgs;
              [
                at-spi2-atk
                atkmm
                cairo
                gdk-pixbuf
                glib
                gtk3
                harfbuzz
                librsvg
                libsoup_3
                pango
                webkitgtk_4_1
              ]
            );
          rustyV8Hashes = {
            x86_64-linux = "0xml6268gjs2pj7xf50gx3ly337c63j5l724b9hgrwfi235651zl";
            aarch64-linux = "09x5ck4fh3i90dfx1apambmmif0pwm18p19jdxwsb5m32lw2i7jk";
            aarch64-darwin = "sha256-Wu/9jVoMG3msHXCvg9WxkJllX9nGRaeU3EPxAfd5g4w=";
          };
          target = pkgs.stdenv.hostPlatform.rust.rustcTarget;
          librustyV8 = pkgs.fetchurl {
            name = "librusty_v8-${tools.v8}-${target}.a.gz";
            url = "https://github.com/denoland/rusty_v8/releases/download/v${tools.v8}/librusty_v8_simdutf_release_${target}.a.gz";
            sha256 = rustyV8Hashes.${system};
          };
          browser =
            if pkgs.stdenv.hostPlatform.isDarwin then
              let
                chrome = pkgs.fetchzip {
                  url = "https://storage.googleapis.com/chrome-for-testing-public/${pkgs.chromedriver.version}/mac-arm64/chrome-mac-arm64.zip";
                  hash = "sha256-RtO5hg0cU2d4qiX7gZFaL2qmsmI6bbMHsb+7ktF/FIM=";
                };
              in
              pkgs.writeShellScriptBin "chromium" ''
                exec "${chrome}/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing" "$@"
              ''
            else
              pkgs.chromium;
          hooks = git-hooks.lib.${system}.run {
            src = ./.;
            hooks = {
              nixfmt-rfc-style.enable = true;
              taplo.enable = true;
              rustfmt = {
                enable = true;
                package = rustToolchain;
              };
              clippy = {
                enable = true;
                package = rustToolchain;
                entry = lib.mkForce "${pkgs.python3}/bin/python3 scripts/check.py run clippy";
                pass_filenames = false;
              };
            };
          };
        in
        rec {
          default =
            assert pkgs.dioxus-cli.version == tools.dioxus-cli;
            assert pkgs.trunk.version == tools.trunk;
            pkgs.mkShell {
              packages = libraryPackages ++ packages ++ hooks.enabledPackages;
              RUSTY_V8_ARCHIVE = "${librustyV8}";
              shellHook = ''
                ${hooks.shellHook}
                export PATH="${wasmBindgenCli}/bin:$PATH"
              ''
              + lib.optionalString pkgs.stdenv.hostPlatform.isLinux ''
                export GIO_MODULE_DIR=${pkgs.glib-networking.out}/lib/gio/modules/
                export LD_LIBRARY_PATH="$LD_LIBRARY_PATH:${lib.makeLibraryPath libraryPackages}"
                export XDG_DATA_DIRS=${pkgs.gsettings-desktop-schemas}/share/gsettings-schemas/${pkgs.gsettings-desktop-schemas.name}:${pkgs.gtk3}/share/gsettings-schemas/${pkgs.gtk3.name}:$XDG_DATA_DIRS
              '';
            };
          wasm-browser = pkgs.mkShell {
            inputsFrom = [ default ];
            packages = [
              browser
              pkgs.chromedriver
            ];
          };
        }
      );
    };
}
