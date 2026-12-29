{
  description = "quietbox: gets past DPI-based site blocking";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};
      # loaded at run time by the window toolkit
      libraries = with pkgs; [ fontconfig libGL libxkbcommon wayland libx11 libxcursor libxi libxcb ];
    in
    {
      packages.${system}.default = pkgs.rustPlatform.buildRustPackage {
        pname = "quietbox";
        version = (nixpkgs.lib.importTOML ./Cargo.toml).workspace.package.version;
        src = self;
        cargoLock = {
          lockFile = ./Cargo.lock;
          allowBuiltinFetchGit = true;
        };
        nativeBuildInputs = with pkgs; [ pkg-config cmake makeWrapper ];
        dontUseCmakeConfigure = true;
        buildInputs = libraries;
        doCheck = false; # the tests need a network
        postInstall = ''
          install -Dm644 crates/ui-slint/assets/icon.png $out/share/icons/hicolor/256x256/apps/quietbox.png
          install -Dm644 quietbox.desktop -t $out/share/applications
          wrapProgram $out/bin/quietbox --prefix LD_LIBRARY_PATH : ${nixpkgs.lib.makeLibraryPath libraries}
          wrapProgram $out/bin/quietboxd --prefix PATH : ${nixpkgs.lib.makeBinPath [ pkgs.nftables ]}
        '';
        meta.mainProgram = "quietbox";
      };

      nixosModules.default = import ./module.nix self.packages.${system}.default;
    };
}
