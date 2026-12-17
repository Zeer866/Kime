pub mod domain;

slint::include_modules!();

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("failed to initialize Slint Android backend");

    let app = MainWindow::new().expect("failed to create Kime window");
    app.run().expect("Kime UI event loop failed");
}
