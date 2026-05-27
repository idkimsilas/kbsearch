use clap::{Parser, Subcommand};

use crate::{app, constants};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    List,
    Glob {
        #[arg(long, help = "Name of the bundle to glob search in")]
        bundle_name: String,

        #[arg(long, help = "Pattern to glob search for")]
        pattern: String,
    },
    Read {
        #[arg(long, help = "Name of the bundle to read from")]
        bundle_name: String,

        #[arg(long, help = "Name of the file to read")]
        filename: String,

        #[arg(long, help = "Optional offset to read from")]
        offset: Option<usize>,

        #[arg(long, help = "Optional length to read")]
        limit: Option<usize>,
    },
    Grep {
        #[arg(long, help = "Name of the bundle to grep search in")]
        bundle_name: String,

        #[arg(long, help = "Pattern to grep search for")]
        pattern: String,

        #[arg(
            long,
            help = "Optional glob pattern to filter files before grep searching"
        )]
        glob_filter: Option<String>,
    },
    SimilarGrep {
        #[arg(long, help = "Name of the bundle to similar grep search in")]
        bundle_name: String,

        #[arg(long, help = "Text to similar grep search for")]
        search_text: String,

        #[arg(
            long,
            help = "Optional minimum TF-IDF score for matches, default is 0.5",
            default_value_t = constants::TFIDF_MIN_SCORE
        )]
        min_tf_idf_score: f32,

        #[arg(
            long,
            help = "Optional minimum BM25 score for matches, default is 0.5",
            default_value_t = constants::BM25_MIN_SCORE
        )]
        min_bm25_score: f32,

        #[arg(long, help = "Optional limit for the number of results", default_value_t = constants::SEARCH_LIMIT)]
        limit: usize,

        #[arg(
            long,
            help = "Optional glob pattern to filter files before similar grep searching"
        )]
        glob_filter: Option<String>,
    },
}

pub fn parse() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::List => {
            app::list::list_bundles()?;
        }
        Commands::Glob {
            bundle_name,
            pattern,
        } => {
            app::glob::glob(&bundle_name, &pattern)?;
        }
        Commands::Read {
            bundle_name,
            filename: file_name,
            offset,
            limit,
        } => {
            app::read::read_file(&bundle_name, &file_name, offset, limit)?;
        }
        Commands::Grep {
            bundle_name,
            pattern,
            glob_filter,
        } => {
            app::grep::grep(&bundle_name, &pattern, glob_filter)?;
        }
        Commands::SimilarGrep {
            bundle_name,
            search_text,
            min_tf_idf_score,
            min_bm25_score,
            limit,
            glob_filter,
        } => {
            app::similar_grep::grep(
                &bundle_name,
                &search_text,
                min_tf_idf_score,
                min_bm25_score,
                limit,
                glob_filter,
            )?;
        }
    }

    Ok(())
}
