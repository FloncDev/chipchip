{
  description = "Rust development environment";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      utils,
    }:
    utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs { inherit system overlays; };

        # Define the rust toolchain (stable, nightly, or a specific version)
        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [
            "rust-src"
            "rust-analyzer"
            "clippy"
          ];
        };

        # System dependencies often required by Rust crates
        runtimeDeps = with pkgs; [
          openssl
          pkg-config
          libxkbcommon
          libGL
          libX11
          libXcursor
          libXi
          libXrandr
          # add alsa-lib, libxkbcommon, etc., if doing GUI/Audio work
        ];
      in
      {
        devShells.default = pkgs.mkShell {
          buildInputs = [ rustToolchain ] ++ runtimeDeps;

          # High-capability: Set env vars so crates find system libs
          shellHook = ''
            export LD_LIBRARY_PATH=${pkgs.lib.makeLibraryPath runtimeDeps}:$LD_LIBRARY_PATH
            export PKG_CONFIG_PATH=${pkgs.openssl.dev}/lib/pkgconfig
            echo "🦀 Rust $(rustc --version) environment loaded!"
          '';
        };
      }
    );
}
