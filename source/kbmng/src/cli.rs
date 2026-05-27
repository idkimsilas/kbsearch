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
    Bundle {
        #[arg(
            long,
            default_value_t = constants::DEFAULT_COMPRESSION_LEVEL,
            help = "Specify the compression level (0-9) for the output bundle file, defaults to 6 if not specified"
        )]
        compression: u32,

        #[arg(long, help = "Bundle description")]
        desc: Option<String>,

        #[arg(long, help = "Input folder to bundle")]
        input: String,

        #[arg(long, help = "Path to where to store the output bundle file")]
        output: String,
    },
    Import {
        #[arg(long, help = "Path to the input bundle file")]
        input: String,

        #[arg(long, help = "Name of the bundle to import into the KB")]
        bundle_name: String,
    },
    List,
    Remove {
        #[arg(long, help = "Name of the bundle to remove from the KB")]
        bundle_name: String,
    },
}

pub async fn parse() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Bundle {
            compression,
            desc,
            input,
            output,
        } => {
            if compression > 9 {
                anyhow::bail!("compression level must be between 0 and 9");
            }

            app::bundle::bundle(compression, desc, input, output).await?;
        }
        Commands::Import { input, bundle_name } => {
            app::import::import_bundle(input, bundle_name)?;
        }
        Commands::List => {
            app::list::list_bundles()?;
        }
        Commands::Remove { bundle_name } => {
            app::remove::remove_bundle(bundle_name)?;
        }
    }

    Ok(())
}
