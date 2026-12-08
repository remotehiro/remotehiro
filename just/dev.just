set working-directory := ".."

bump-flake-rust-inputs:
  nix flake update nixpkgs crane fenix

bump-flake-misc-inputs:
  nix flake update git-hooks flake-parts advisory-db

watch-assets:
  cd assets && nix run ..#asset-builder -- --watch
