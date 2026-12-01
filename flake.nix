{
  description = "AoC";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    naersk.url = "github:nix-community/naersk";
    flake-utils.url = "github:numtide/flake-utils";
    fenix.url = "github:nix-community/fenix";
    rust-overlay.url = "github:oxalica/rust-overlay";
    crane.url = "github:ipetkov/crane";
  };

  outputs =
    inputs:
    with inputs;
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        nativeBuildInputs = with pkgs; [
          (rust-bin.stable.latest.default.override {
            extensions = [ "rust-src" "rust-analyzer" "clippy" ];
          })
          cargo-nextest
          cargo-criterion
          cargo-watch
          samply
          just
          sccache
        ];

        buildInputs = with pkgs; [
          gcc
          stdenv
          gdb
          lldb
          cargo-flamegraph
          bacon
          cargo-aoc
        ];

      in
        {
        devShell = pkgs.mkShell
            {
              inherit nativeBuildInputs buildInputs;
            };
      }
    );
}
