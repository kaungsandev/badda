pub mod app;
pub mod core;
pub mod features;

/// Process entry point.
///
/// Boot order (`docs/PROJECT_SPECIFICATION.md` §5): `lib::run` →
/// `app::build` → `app::state::mount` → `app::window::create`, with
/// `features::register` supplying the builder extensions.
pub fn run() {
    core::logging::init();

    let builder = tauri::Builder::default()
        .invoke_handler(app::ipc::handler())
        .setup(|app| {
            app::build(app).map_err(|error| Box::new(error) as Box<dyn std::error::Error>)?;
            Ok(())
        });

    let builder = features::register(builder);

    if let Err(error) = builder.run(tauri::generate_context!()) {
        tracing::error!(%error, "badda stopped with an error");
    }
}
