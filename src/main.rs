#![forbid(unsafe_code)]

use std::collections::HashMap;

use clap::Parser;
use virtual_core::app::{is_rune_tooling_invocation, run_daemon};
use virtual_core::cli::{Cli, Command, ServeArgs};
use virtual_core::model::SurfaceSpec;
use virtual_core::showcase::run_showcase;
use virtual_core::store::SurfaceStore;

fn preload_config(store: &SurfaceStore, path: &std::path::Path) -> Result<(), String> {
    let raw = std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let map: HashMap<String, SurfaceSpec> =
        serde_json::from_str(&raw).map_err(|e| format!("parse {}: {e}", path.display()))?;
    for (id, spec) in map {
        store.upsert(id, spec);
    }
    Ok(())
}

fn auth_header(req: reqwest::RequestBuilder, token: Option<&str>) -> reqwest::RequestBuilder {
    if let Some(t) = token {
        req.bearer_auth(t)
    } else {
        req
    }
}

fn run_cli_client(cmd: Command) -> Result<(), String> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    let client = reqwest::Client::new();

    rt.block_on(async move {
        match cmd {
            Command::List(c) => {
                let resp = auth_header(
                    client.get(format!("{}/v1/surfaces", c.url)),
                    c.token.as_deref(),
                )
                .send()
                .await
                .map_err(|e| e.to_string())?;
                println!("{}", resp.text().await.map_err(|e| e.to_string())?);
                Ok(())
            }
            Command::Put { id, json, client: c } => {
                let body = if let Some(path) = json.strip_prefix('@') {
                    std::fs::read_to_string(path).map_err(|e| e.to_string())?
                } else {
                    json
                };
                let parsed: serde_json::Value =
                    serde_json::from_str(&body).map_err(|e| format!("invalid JSON: {e}"))?;
                let resp = auth_header(
                    client
                        .put(format!("{}/v1/surfaces/{id}", c.url))
                        .json(&parsed),
                    c.token.as_deref(),
                )
                .send()
                .await
                .map_err(|e| e.to_string())?;
                let status = resp.status();
                let text = resp.text().await.map_err(|e| e.to_string())?;
                if !status.is_success() {
                    return Err(format!("HTTP {status}: {text}"));
                }
                println!("{text}");
                Ok(())
            }
            Command::Rm { id, client: c } => {
                let resp = auth_header(
                    client.delete(format!("{}/v1/surfaces/{id}", c.url)),
                    c.token.as_deref(),
                )
                .send()
                .await
                .map_err(|e| e.to_string())?;
                if !resp.status().is_success() {
                    return Err(format!("HTTP {}", resp.status()));
                }
                Ok(())
            }
            Command::Events(c) => {
                let mut resp = auth_header(
                    client.get(format!("{}/v1/events", c.url)),
                    c.token.as_deref(),
                )
                .send()
                .await
                .map_err(|e| e.to_string())?;
                while let Some(chunk) = resp.chunk().await.map_err(|e| e.to_string())? {
                    print!("{}", String::from_utf8_lossy(&chunk));
                }
                Ok(())
            }
            Command::Serve(_) => unreachable!(),
        }
    })
}

fn start_serve(args: ServeArgs) {
    let store = SurfaceStore::new();
    if let Some(cfg) = &args.config
        && let Err(e) = preload_config(&store, cfg)
    {
        eprintln!("virtual: {e}");
        std::process::exit(1);
    }
    run_daemon(args.listen, args.token, store);
}

fn main() {
    if is_rune_tooling_invocation() {
        run_showcase();
        return;
    }

    let cli = Cli::parse();
    match cli.command {
        None => start_serve(cli.serve),
        Some(Command::Serve(args)) => start_serve(args),
        Some(other) => {
            if let Err(e) = run_cli_client(other) {
                eprintln!("virtual: {e}");
                std::process::exit(1);
            }
        }
    }
}
