use crate::app::agentic;

pub mod app;
pub mod cli;
pub mod constants;

fn main() {
    kb_shared::cache::initialize();

    if let Err(e) = app::initialize() {
        agentic::display_fatal_error(e);
        std::process::exit(1);
    }

    if let Err(e) = cli::parse() {
        agentic::display_fatal_error(e);
        std::process::exit(1);
    }
}
