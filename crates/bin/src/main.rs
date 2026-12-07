use tracing_subscriber::filter::LevelFilter;

fn main() {
    tracing_subscriber::fmt()
        .with_max_level(LevelFilter::INFO)
        .init();

    // NOTE: This is so that I can get rid of tokio macros 8)
    // https://docs.rs/tokio/latest/tokio/attr.main.html#set-the-name-of-the-runtime
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("failed to build tokio runtime")
        .block_on(async {
            if let Err(err) = server::run().await {
                tracing::error!("failed to run server. reason: {err:#?}");
            }
        });
}
