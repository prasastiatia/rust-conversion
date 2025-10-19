use anyhow::Result;
use clap::{Parser, Subcommand};
use unitconv::{list_units, show_history, convert_and_save};

#[derive(Parser)]
#[command(name = "unitconv")]
#[command(about = "Aplikasi konversi satuan via CLI (Rust + anyhow)")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Convert {
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
        #[arg(long)]
        value: f64,
    },
    List,
    History,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Convert { from, to, value } => convert_and_save(&from, &to, value)?,
        Commands::List => list_units(),
        Commands::History => show_history()?,
    };

    Ok(())
}
