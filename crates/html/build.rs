use std::{env, error::Error, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-env-changed=APP_ASSETS_DIST");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let dist = env::var("APP_ASSETS_DIST")
        .map_or_else(|_| manifest_dir.join("../../public"), PathBuf::from);

    su_assets::StaticAssets {
        manifest: dist.join("manifest.txt"),
        url_prefix: "/assets/".to_owned(),
    }
    .generate()?;

    Ok(())
}
