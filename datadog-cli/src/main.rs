use clap::Parser;
use datadog_cli::{run, Cli};
use datadog_mcp::{output::OutputFormat, state::ServerState};
use std::process::ExitCode;
use tracing_subscriber::EnvFilter;

fn main() -> ExitCode {
    let cli = Cli::parse();
    if let Some(profile) = &cli.profile {
        // Read by the credential loader; set before any threads start.
        std::env::set_var("DD_PROFILE", profile);
    }
    tracing_subscriber::fmt()
        .with_env_filter(
            // Tool failures are already printed; the server's own failure log would repeat them.
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("warn,datadog_mcp::response=off")),
        )
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::FAILURE;
        }
    };
    let outcome = runtime.block_on(run(cli, |options| {
        Ok(ServerState::deferred(OutputFormat::Json, options))
    }));
    match outcome {
        Ok(rendered) => {
            if !rendered.stdout.is_empty() {
                println!("{}", rendered.stdout);
            }
            if let Some(stderr) = rendered.stderr {
                eprintln!("{stderr}");
            }
            ExitCode::from(u8::try_from(rendered.exit_code).unwrap_or(1))
        }
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
