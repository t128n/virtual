#![forbid(unsafe_code)]

use clap::{Args, Parser, Subcommand};

#[derive(Args, Debug, Clone)]
pub struct ServeArgs {
    #[arg(long, env = "VIRTUAL_LISTEN", default_value = "127.0.0.1:7777")]
    pub listen: String,

    #[arg(long, env = "VIRTUAL_TOKEN")]
    pub token: Option<String>,

    #[arg(long)]
    pub config: Option<std::path::PathBuf>,
}

#[derive(Args, Debug, Clone)]
pub struct ClientArgs {
    #[arg(long, env = "VIRTUAL_URL", default_value = "http://127.0.0.1:7777")]
    pub url: String,

    #[arg(long, env = "VIRTUAL_TOKEN")]
    pub token: Option<String>,
}

#[derive(Parser, Debug)]
#[command(name = "virtual", about = "Always-on-top scriptable screen overlay built on Rune")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    #[command(flatten)]
    pub serve: ServeArgs,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Run the virtual overlay daemon (default)
    Serve(ServeArgs),
    /// List active surfaces from a running virtual daemon
    List(ClientArgs),
    /// Upsert a surface by id from JSON (or @file.json)
    Put {
        id: String,
        json: String,
        #[command(flatten)]
        client: ClientArgs,
    },
    /// Remove a surface by id
    Rm {
        id: String,
        #[command(flatten)]
        client: ClientArgs,
    },
    /// Stream SSE events from a running virtual daemon
    Events(ClientArgs),
}
