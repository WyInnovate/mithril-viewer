{
  description = "Mithril Viewer - fast, minimal GPU-accelerated image viewer for Linux";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
      cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
    in
    {
      packages = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          runtimeLibs = [
            pkgs.libglvnd
            pkgs.libxkbcommon
            pkgs.wayland
            pkgs.fontconfig
            (pkgs.libx11 or pkgs.xorg.libX11)
            (pkgs.libxcursor or pkgs.xorg.libXcursor)
            (pkgs.libxi or pkgs.xorg.libXi)
            (pkgs.libxrandr or pkgs.xorg.libXrandr)
            (pkgs.libxcb or pkgs.xorg.libxcb)
          ];
          appId = "io.github.pzwt4cc.mithril-viewer";
        in
        {
          default = pkgs.rustPlatform.buildRustPackage {
            pname = cargoToml.package.name;
            version = cargoToml.package.version;
            src = pkgs.lib.cleanSource ./.;
            cargoLock.lockFile = ./Cargo.lock;

            nativeBuildInputs = with pkgs; [
              pkg-config
              makeWrapper
            ];

            buildInputs = [ pkgs.dav1d ] ++ runtimeLibs;

            postInstall = ''
              install -Dm644 data/${appId}.desktop "$out/share/applications/${appId}.desktop"
              install -Dm644 data/${appId}.metainfo.xml "$out/share/metainfo/${appId}.metainfo.xml"
              install -Dm644 data/icons/hicolor/scalable/apps/${appId}.svg \
                "$out/share/icons/hicolor/scalable/apps/${appId}.svg"
              for size in 16 24 32 48 64 128 256 512; do
                install -Dm644 "data/icons/hicolor/''${size}x''${size}/apps/${appId}.png" \
                  "$out/share/icons/hicolor/''${size}x''${size}/apps/${appId}.png"
              done
              install -Dm644 LICENSE "$out/share/licenses/${cargoToml.package.name}/LICENSE"
              install -Dm644 assets/fonts/OFL.txt "$out/share/licenses/${cargoToml.package.name}/OFL.txt"
            '';

            postFixup = ''
              wrapProgram "$out/bin/${cargoToml.package.name}" \
                --prefix LD_LIBRARY_PATH : "${pkgs.lib.makeLibraryPath runtimeLibs}"
            '';

            meta = with pkgs.lib; {
              description = cargoToml.package.description;
              homepage = "https://github.com/pzwt4cc/mithril-viewer";
              license = [
                licenses.mit
                licenses.ofl
              ];
              mainProgram = cargoToml.package.name;
              platforms = platforms.linux;
            };
          };
        }
      );

      apps = forAllSystems (system: {
        default = {
          type = "app";
          program = "${self.packages.${system}.default}/bin/${cargoToml.package.name}";
        };
      });

      devShells = forAllSystems (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
          runtimeLibs = [
            pkgs.libglvnd
            pkgs.libxkbcommon
            pkgs.wayland
            pkgs.fontconfig
            (pkgs.libx11 or pkgs.xorg.libX11)
            (pkgs.libxcursor or pkgs.xorg.libXcursor)
            (pkgs.libxi or pkgs.xorg.libXi)
            (pkgs.libxrandr or pkgs.xorg.libXrandr)
            (pkgs.libxcb or pkgs.xorg.libxcb)
          ];
        in
        {
          default = pkgs.mkShell {
            packages = with pkgs; [
              rustc
              cargo
              pkg-config
              dav1d
            ];
            LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath runtimeLibs;
          };
        }
      );
    };
}
