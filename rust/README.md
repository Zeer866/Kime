# Kime Rust migration

This directory is the isolated starting point for the Rust + Slint application.

## Current scope

- Rust dynamic library crate for the Android NativeActivity backend.
- Slint UI entry screen to validate the UI toolchain.
- No production messaging, identity, storage, encryption, or radio code has been migrated yet.

## Important

The existing Android application in `:app` remains the production app. This scaffold is deliberately not wired into the Android Gradle packaging or release workflows yet, so it cannot replace or produce the Kime APK on its own.

## Next migration stages

1. Build and launch the Slint NativeActivity on an Android device/emulator while preserving the current application ID and minimum Android version.
2. Define stable Rust interfaces for identity, encrypted message envelopes, persistence, and transport.
3. Port and verify protocol/crypto/storage modules with compatibility fixtures before switching any live traffic.
4. Add Android platform adapters for Bluetooth LE, Wi-Fi Aware, permissions, foreground services, and lifecycle.
5. Recreate screens and settings in Slint, then migrate feature-by-feature behind testable boundaries.
6. Switch packaging only after parity tests, upgrade/data migration tests, and release reproducibility checks pass.

The existing Kotlin app must remain available until the Rust implementation passes those gates.
