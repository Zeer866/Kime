pub mod domain;
pub mod profile_store;

use domain::Profile;
use profile_store::ProfileStore;
use std::path::PathBuf;

slint::include_modules!();

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: slint::android::AndroidApp) {
    // Android provides this directory inside the app sandbox. It is not shared
    // with the Kotlin production package or other applications.
    let profile_path: Option<PathBuf> = app
        .internal_data_path()
        .map(|directory| directory.join("kime-profile.json"));

    slint::android::init(app).expect("failed to initialize Slint Android backend");

    let app = MainWindow::new().expect("failed to create Kime window");
    let store = profile_path.map(ProfileStore::new);
    let weak_app = app.as_weak();

    if let Some(window) = weak_app.upgrade() {
        match store.as_ref().map(ProfileStore::load) {
            Some(Ok(Some(profile))) => {
                window.set_profile_name(profile.display_name.into());
                window.set_profile_status(profile.status.into());
                window.set_profile_bio(profile.bio.into());
                window.set_profile_accent_color(profile.accent_color.into());
                window.set_feedback_text("Perfil local cargado.".into());
            }
            Some(Ok(None)) => {
                window.set_feedback_text("Crea tu perfil y pulsa Guardar perfil.".into());
            }
            Some(Err(error)) => {
                window.set_feedback_text(format!("No se pudo cargar el perfil: {error:?}").into());
            }
            None => {
                window.set_feedback_text("Android no proporcionó el directorio privado de la app.".into());
            }
        }
    }

    app.on_save_profile(move |name, status, bio, accent_color| {
        let result = Profile::new(name.to_string()).and_then(|mut profile| {
            profile.set_status(status.to_string())?;
            profile.set_bio(bio.to_string())?;
            profile.set_accent_color(accent_color.to_string())?;
            Ok(profile)
        });

        let message = match result {
            Ok(profile) => match store.as_ref() {
                Some(store) => match store.save(&profile) {
                    Ok(()) => format!("Perfil guardado: {} · {}.", profile.display_name, profile.accent_color),
                    Err(error) => format!("No se pudo guardar el perfil: {error:?}"),
                },
                None => "No se encontró el almacenamiento privado de Android.".to_owned(),
            },
            Err(error) => format!("Revisa el perfil: {error:?}"),
        };

        if let Some(window) = weak_app.upgrade() {
            window.set_feedback_text(message.into());
        }
    });

    app.run().expect("Kime UI event loop failed");
}
