use app::App;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, Layer};

mod app;
mod audio;
mod dickcord;
mod interface;
mod state;

fn main() {
    let log_file_path = std::env::temp_dir().join("pulseshitter.log");
    let (tracing_non_blocking_file, _guard) =
        tracing_appender::non_blocking(std::fs::File::create(&log_file_path).unwrap());
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::fmt::layer()
                .with_writer(tracing_non_blocking_file)
                .with_filter(
                    tracing_subscriber::EnvFilter::builder()
                        .with_default_directive(
                            tracing_subscriber::filter::LevelFilter::INFO.into(),
                        )
                        .from_env_lossy(),
                ),
        )
        .init();

    let app = App::new();

    match app {
        Ok(app) => app.run_tui(),
        Err(err) => {
            eprintln!(
                "pulseshitter failed to start. please verify that \
                 you have all the required components installed."
            );
            eprintln!("error: {}", err);
        }
    }
}
