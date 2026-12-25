# cpuopt dev shell: Rust toolchain + compilers for flag validation.
# nixpkgs is pinned by lon (lon.nix/lon.lock, SRI hash; updates via the lon bot
# workflow). Override locally with LON_OVERRIDE_nixpkgs=/path/to/nixpkgs.
let
  sources = import ./lon.nix;
in
{ pkgs ? import sources.nixpkgs { } }:

pkgs.mkShell {
  packages = with pkgs; [
    cargo
    rustc
    gcc
    clang
  ];
}
