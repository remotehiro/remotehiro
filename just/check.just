set working-directory := ".."

clippy:
  cargo clippy --workspace --all-targets

fmt:
  cargo fmt
