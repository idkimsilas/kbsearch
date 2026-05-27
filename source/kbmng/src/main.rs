pub mod app;
pub mod cli;
pub mod constants;
pub mod logger;

#[tokio::main]
async fn main() {
    logger::initialize();
    kb_shared::cache::initialize();

    if let Err(e) = app::initialize() {
        errorln!("{}", e);
        std::process::exit(1);
    }

    if let Err(e) = cli::parse().await {
        errorln!("{}", e);
        std::process::exit(1);
    }
}
