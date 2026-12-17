slint::include_modules!();

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(app: android_activity::AndroidApp) {
    slint::android::init(app);

    let app = MainWindow::new().expect("failed to create Kime window");
    app.run().expect("Kime UI event loop failed");
}
