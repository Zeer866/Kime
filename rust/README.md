# Kime Rust migration

This directory is the isolated starting point for the Rust + Slint application.

## Current scope

- Rust dynamic library crate for Slint Android NativeActivity.
- Initial Slint screen used to validate the UI toolchain.
- First portable domain models for profiles, conversation summaries, and message drafts, with input validation and unit tests.
- Cargo Android packaging metadata for an installable arm64 prototype.
- GitHub Actions workflow that builds and uploads the prototype APK.
- No production messaging, identity, storage, encryption, or radio code has been migrated yet. The domain models are provisional UI-facing types and are not the production database or encrypted wire format.

## Build the Android prototype

The prototype targets Android API 29+ and arm64:

```sh
rustup target add aarch64-linux-android
cargo install cargo-apk2 --version 1.6.0
cd rust
cargo apk2 build --target aarch64-linux-android --lib
```

The debug APK is generated under `rust/target/debug/apk/` and is intended only for prototype testing. GitHub Actions runs the same build on pushes to `rust-migration` and uploads the APK as the `kime-rust-prototype-arm64` artifact.

The prototype uses the temporary package ID `app.getknit.knit.rustprototype`. This is intentional: installing it cannot overwrite the production Kotlin app or share its private data. Do not change it to `app.getknit.knit` until the full migration, data compatibility, signing, and upgrade tests are complete.

## Important

The existing Android application in `:app` remains the production app. The Rust APK is only a UI/toolchain proof; it is not a replacement Kime messenger and currently has no chat, profile, encryption, persistence, Bluetooth, Wi-Fi Aware, or mesh functionality.

## Next migration stages

1. Launch and exercise the Slint prototype on a real Android device; verify lifecycle, touch, rendering, and memory.
2. Define stable Rust interfaces for identity, encrypted message envelopes, persistence, and transport.
3. Port and verify protocol/crypto/storage modules with compatibility fixtures before switching any live traffic.
4. Add Android platform adapters for Bluetooth LE, Wi-Fi Aware, permissions, foreground services, and lifecycle.
5. Recreate screens and settings in Slint, then migrate feature-by-feature behind testable boundaries.
6. Switch packaging only after parity tests, upgrade/data migration tests, signing continuity, and release reproducibility checks pass.

The existing Kotlin app must remain available until the Rust implementation passes those gates.

## Local profile storage prototype

`src/profile_store.rs` provides a platform-neutral JSON profile store with validated reads and atomic replacement writes. The platform layer must pass an app-private file path before using it. This prototype store is separate from the production Kotlin DataStore/identity implementation; it is not yet connected to the Slint screen and must not be used to migrate production identity keys or existing user data. Unit tests cover a missing profile, a save/load round trip, and invalid stored data.

## Slint profile screen integration

The Android prototype now loads and saves the editable display name and status through `ProfileStore`, using `AndroidApp::internal_data_path()` for an app-private `kime-profile.json` file. The Slint fields are bound to component properties so Rust can populate them on launch. This storage belongs only to the separate `app.getknit.knit.rustprototype` package; it is not shared with the production Kotlin app, is not encrypted, and does not migrate identity keys or existing profile records.

## Profile customization

The prototype profile now includes a short bio (up to 160 characters) and a validated accent-color preset. Both values are saved and restored with the display name and status. Older prototype JSON profiles remain readable because the new fields have defaults. Supported colors: `#32B8A6`, `#5B8DEF`, `#A879E8`, `#E49A45`, and `#E56B8A`. Avatar selection is not included yet; it needs a dedicated Android image-picker and safe app-private image-copy flow.
