{
  description = "Battery Checker Rust loyihasi uchun Nix muhiti";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = { self, nixpkgs, rust-overlay, ... }:
    let
      system = "x86_64-linux";
      overlays = [ (import rust-overlay) ];
      pkgs = import nixpkgs { inherit system overlays; };

      runtimeLibs = with pkgs; [
        glib
        pango
        gdk-pixbuf
        cairo
        relm4
      ];

      buildInputs = with pkgs; [
        pkg-config
        (rust-bin.stable.latest.default.override {
          extensions = [ "rust-src" "rust-analyzer" ];
        })
      ] ++ runtimeLibs;
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        inherit buildInputs;
      };
    };
}