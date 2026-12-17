pub mod domain;
pub mod profile_store;

use domain::Profile;

slint::include_modules!();

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("failed to initialize Slint Android backend");

    let app = MainWindow::new().expect("failed to create Kime window");
    let weak_app = app.as_weak();

    app.on_save_profile(move |name, status| {
        let result = Profile::new(name.to_string()).and_then(|mut profile| {
            profile.set_status(status.to_string())?;
            Ok(profile)
        });

        if let Some(app) = weak_app.upgrade() {
            let message = match result {
                Ok(profile) => format!(
                    "Perfil validado: {}. Estado: {}. Aún no se ha guardado.",
                    profile.display_name,
                    if profile.status.is_empty() { "Sin estado" } else { &profile.status }
                ),
                Err(error) => format!("Revisa el perfil: {error:?}"),
            };
            app.set_feedback_text(message.into());
        }
    });

    app.run().expect("Kime UI event loop failed");
}
