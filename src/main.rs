mod app;
mod behavior;
mod config;
mod ipc;
mod state;
mod theme;

use clap::{Parser, Subcommand};
use ipc::protocol::IpcEvent;

#[derive(Parser)]
#[command(name = "yui", about = "Cute AI agent companion for your desktop")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Send a notification to the running yui instance
    Notify {
        /// Agent name (e.g. "claude-code")
        #[arg(long)]
        agent: Option<String>,

        /// New agent state: idle, thinking, working, waiting, completed
        #[arg(long)]
        state: Option<String>,

        /// Event type: state_change, agent_start, agent_stop, notification
        #[arg(long)]
        event: Option<String>,

        /// Message to display in speech bubble
        #[arg(long)]
        message: Option<String>,

        /// Notification level: info, warn, error
        #[arg(long, default_value = "info")]
        level: String,
    },
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("yui=info")
        .init();

    let cli = Cli::parse();

    match cli.command {
        Some(Commands::Notify {
            agent,
            state,
            event,
            message,
            level,
        }) => {
            let ipc_event = build_event(agent, state, event, message, level);
            if let Err(e) = ipc::client::send_event(&ipc_event) {
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        }
        None => {
            let config = config::Config::load();
            tracing::info!("Starting yui desktop pet");
            if let Err(e) = app::run(config) {
                eprintln!("Error: {e}");
                std::process::exit(1);
            }
        }
    }
}

fn build_event(
    agent: Option<String>,
    state: Option<String>,
    event: Option<String>,
    message: Option<String>,
    level: String,
) -> IpcEvent {
    let event_type = event.unwrap_or_else(|| {
        if state.is_some() {
            "state_change".into()
        } else {
            "notification".into()
        }
    });

    IpcEvent {
        agent,
        event: event_type,
        state,
        message,
        level: Some(level),
    }
}
