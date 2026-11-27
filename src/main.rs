mod cmd;
mod platform;

use clap::Parser;
use clap::Subcommand;

#[derive(Debug, Parser)]
#[command(version)]
struct Command {
  #[clap(subcommand)]
  command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
  /// Run the agent runtime
  #[clap(name = "serve")]
  Serve(cmd::serve::ServeCommand),
  /// Update the binary to the latest release
  #[clap(name = "upgrade", visible_aliases = ["up", "u"])]
  Upgrade(cmd::upgrade::UpgradeCommand),
  /// Manage adapters
  #[clap(name = "adapters", subcommand)]
  Adapters(AdaptersCommands),
}

#[derive(Debug, Subcommand)]
enum AdaptersCommands {
  /// Serve adapters
  #[clap(name = "serve")]
  Serve(cmd::adapters_serve::AdaptersServeCommand),
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
  match Command::parse().command {
    Commands::Serve(args) => cmd::serve::main(&args).await,
    Commands::Upgrade(args) => cmd::upgrade::main(&args),
    Commands::Adapters(AdaptersCommands::Serve(args)) => cmd::adapters_serve::main(&args).await,
  }
}
