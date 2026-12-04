#![forbid(unsafe_code)]

use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(name = "virtual", about = "Always-on-top scriptable screen overlay built on Rune")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    #[arg(long, env = "VIRTUAL_LISTEN", default_value = "127.0.0.1:7777")]
    pub listen: String,

    #[arg(long, env = "VIRTUAL_TOKEN")]
    pub token: Option<String>,

    #[arg(long)]
    pub config: Option<std::path::PathBuf>,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Run the virtual overlay daemon (default)
    Serve {
        #[arg(long, env = "VIRTUAL_LISTEN", default_value = "127.0.0.1:7777")]
        listen: String,
        #[arg(long, env = "VIRTUAL_TOKEN")]
        token: Option<String>,
        #[arg(long)]
        config: Option<std::path::PathBuf>,
    },
    /// List active surfaces from a running virtual daemon
    List {
        #[arg(long, env = "VIRTUAL_URL", default_value = "http://127.0.0.1:7777")]
        url: String,
        #[arg(long, env = "VIRTUAL_TOKEN")]
        token: Option<String>,
    },
    /// Upsert a surface by id from JSON (or @file.json)
    Put {
        id: String,
        json: String,
        #[arg(long, env = "VIRTUAL_URL", default_value = "http://127.0.0.1:7777")]
        url: String,
        #[arg(long, env = "VIRTUAL_TOKEN")]
        token: Option<String>,
    },
    /// Remove a surface by id
    Rm {
        id: String,
        #[arg(long, env = "VIRTUAL_URL", default_value = "http://127.0.0.1:7777")]
        url: String,
        #[arg(long, env = "VIRTUAL_TOKEN")]
        token: Option<String>,
    },
    /// Stream SSE events from a running virtual daemon
    Events {
        #[arg(long, env = "VIRTUAL_URL", default_value = "http://127.0.0.1:7777")]
        url: String,
        #[arg(long, env = "VIRTUAL_TOKEN")]
        token: Option<String>,
    },
}
