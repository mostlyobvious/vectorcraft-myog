{ pkgs, ... }:
{
  packages = [
    pkgs.cargo-mutants
    pkgs.nixfmt
  ];

  languages.rust = {
    enable = true;
    channel = "stable";
    targets = [ "wasm32-unknown-unknown" ];
  };

  # A native build of the plug-in is empty, so Clippy checks it for WebAssembly and the tests natively.
  enterTest = ''
    cargo fmt --check
    nixfmt --check devenv.nix
    CARGO_BUILD_WARNINGS=deny cargo clippy --target wasm32-unknown-unknown
    CARGO_BUILD_WARNINGS=deny cargo clippy --tests
    cargo test
  '';
}
