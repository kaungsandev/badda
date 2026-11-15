use tracing_subscriber::EnvFilter;

/// Initialise logging exactly once, from the process entry point (D12).
///
/// The filter comes from `RUST_LOG` when set, otherwise `badda=info`. A
/// second initialisation is ignored instead of panicking, so tests and future
/// entry paths stay safe.
pub fn init() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("badda=info"));

    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();
}
