{ pkgs, ... }:
{
  packages = [ pkgs.cargo-mutants ];

  languages.rust = {
    enable = true;
    channel = "stable";
    targets = [ "wasm32-unknown-unknown" ];
  };
}
