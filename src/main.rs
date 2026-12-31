//! The `kage` command: signs this computer in to Kage, and opens workspaces over SSH and in VS Code.
//!
//! - `login`: signing in through the browser, so no key is ever typed or pasted.
//! - `api`: Kage's API.
//! - `config`: what is kept on this computer, readable only by its owner.
//! - `mcp`: a sandbox's tools, for agents.
//! - `ssh`: the entry in the person's SSH settings that makes `<workspace>.<sandbox>.kage` a host.
//! - `proxy`: what that entry runs, which carries SSH to the workspace.

mod api;
mod config;
mod login;
mod mcp;
mod proxy;
mod ssh;
mod target;

use clap::{Parser, Subcommand};
use target::Target;

pub type Result<T> = std::result::Result<T, String>;

#[derive(Parser)]
#[command(name = "kage", version, about = "Open your Kage workspaces over SSH and in VS Code")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Sign in through your browser
    Login,
    /// Sign out and forget this computer's key
    Logout,
    /// Show which team this computer is signed in to
    Whoami,
    /// List your sandboxes and their workspaces
    #[command(alias = "ls")]
    List,
    /// Open a shell in a workspace, or run a command in it
    Ssh {
        /// The workspace, such as blog-demo/web
        target: Target,
        /// A command to run instead of opening a shell
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        command: Vec<String>,
    },
    /// Open a workspace in VS Code
    Code {
        /// The workspace, such as blog-demo/web
        target: Target,
    },
    /// Let an agent work in a sandbox. The agent runs this itself.
    #[command(
        long_about = "Let an agent work in a sandbox and all its workspaces, through MCP over stdin and stdout. Add it to your agent, such as:\n\n  claude mcp add blog-demo -- kage mcp blog-demo"
    )]
    Mcp {
        /// The sandbox, such as blog-demo
        sandbox: String,
    },
    /// Start a stopped sandbox
    Start { sandbox: String },
    /// Stop a sandbox
    Stop { sandbox: String },
    /// Carry SSH to a workspace. ssh runs this itself.
    #[command(hide = true)]
    Proxy { host: String },
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    match run(Cli::parse().command).await {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("kage: {e}");
            std::process::ExitCode::FAILURE
        }
    }
}

async fn run(command: Command) -> Result<()> {
    match command {
        Command::Login => login::login().await?,
        Command::Logout => login::logout().await?,
        Command::Whoami => {
            let me = api::Client::signed_in()?.me().await?;
            println!("Signed in to {} as {}", me.team.name, me.key.name);
        }
        Command::List => list(&api::Client::signed_in()?.sandboxes().await?),
        Command::Ssh { target, command } => {
            login::first().await?;
            ssh::setup()?;
            return Err(ssh::open(&target, &command));
        }
        Command::Code { target } => {
            login::first().await?;
            ssh::setup()?;
            proxy::wake(&api::Client::signed_in()?, &target).await?;
            ssh::open_in_vscode(&target)?;
            println!("Opening {}/{} in VS Code. It needs the Remote - SSH extension.", target.sandbox, target.workspace);
        }
        Command::Mcp { sandbox } => {
            if let Some((name, _)) = sandbox.split_once('/') {
                return Err(format!("an agent connects to the whole sandbox: kage mcp {name}"));
            }
            target::check(&sandbox)?;
            mcp::run(sandbox).await?;
            // As with the proxy below: stdin's thread would keep the runtime from ending.
            std::process::exit(0);
        }
        Command::Start { sandbox } => {
            target::check(&sandbox)?;
            api::Client::signed_in()?.power(&sandbox, "start").await?;
            println!("Starting {sandbox}");
        }
        Command::Stop { sandbox } => {
            target::check(&sandbox)?;
            api::Client::signed_in()?.power(&sandbox, "stop").await?;
            println!("Stopping {sandbox}");
        }
        Command::Proxy { host } => {
            proxy::run(&Target::from_host(&host)?).await?;
            // tokio reads stdin on a thread that can't be interrupted, so waiting for the runtime to end would hang.
            std::process::exit(0);
        }
    }
    Ok(())
}

fn list(sandboxes: &[api::Sandbox]) {
    if sandboxes.is_empty() {
        println!("No sandboxes yet.");
        return;
    }
    let mut rows = vec![("WORKSPACE".to_string(), "STATUS")];
    for s in sandboxes {
        if s.workspaces.is_empty() {
            rows.push((s.name.clone(), &s.status));
        }
        rows.extend(s.workspaces.iter().map(|w| (format!("{}/{}", s.name, w.name), s.status.as_str())));
    }
    let width = rows.iter().map(|r| r.0.len()).max().unwrap_or(0);
    for (name, status) in rows {
        println!("{name:width$}  {status}");
    }
}
