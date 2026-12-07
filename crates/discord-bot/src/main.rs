//! discord-bot command line: `serve` runs the local test endpoint, `commands` prints the
//! command definitions that Discord's registration takes. It never calls Discord, holds no
//! bot token, and deploys nothing.

use std::path::PathBuf;
use std::process::ExitCode;

use discord_bot::{App, Fetch, PublicKey, commands, server};

const USAGE: &str = "usage:
  discord-bot commands
  discord-bot serve [--root <repo checkout>] [--addr <host:port>]   (env DISCORD_PUBLIC_KEY: 64 hex characters)
The server listens on 127.0.0.1:8787 by default. POST /interactions.";

/// The real attachment download is not part of this build: /nclint answers with this text.
struct NoDownload;

impl Fetch for NoDownload {
    fn fetch(&self, _url: &str, _max: usize) -> Result<Vec<u8>, String> {
        Err("attachment download is not set up on this server".into())
    }
}

fn serve(args: &[String]) -> Result<(), String> {
    let mut root = PathBuf::from(".");
    let mut addr = "127.0.0.1:8787".to_string();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--root" => root = it.next().ok_or("--root needs a directory")?.into(),
            "--addr" => addr = it.next().ok_or("--addr needs host:port")?.clone(),
            other => return Err(format!("unknown option `{other}`")),
        }
    }
    let key = std::env::var("DISCORD_PUBLIC_KEY")
        .map_err(|_| "set DISCORD_PUBLIC_KEY (the application's public key)")?;
    let app = App::load(&root, PublicKey::from_hex(&key)?, Box::new(NoDownload))?;
    let srv =
        tiny_http::Server::http(&addr).map_err(|e| format!("cannot listen on {addr}: {e}"))?;
    eprintln!("listening on http://{addr}/interactions");
    server::serve(&app, &srv);
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("commands") => {
            println!("{}", commands());
            Ok(())
        }
        Some("serve") => serve(&args[1..]),
        _ => Err(USAGE.to_string()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("discord-bot: {e}");
            ExitCode::from(2)
        }
    }
}
