# Kime migration to Rust + Slint

## Goal

Move Kime's application logic and user interface to Rust, using Slint for the interface, without losing compatibility with existing installations.

## Safety constraints

- Keep the current `main` branch and Kotlin/Compose application unchanged during the migration.
- Preserve the application ID `app.getknit.knit`, Android minimum API 29, signing identity, and user data.
- Do not change the encrypted wire format, key derivation, message framing, or database format without an explicit compatibility and migration design.
- Keep Android-specific platform integration behind narrow adapters. Android permissions, Bluetooth LE, Wi-Fi Aware, foreground services, audio, and lifecycle still require Android platform APIs; Rust does not remove those platform requirements.
- Never ship a Rust APK until it can open/migrate existing user data and interoperate with the current mesh protocol.

## Phases

1. **Toolchain proof:** compile and launch the isolated Slint NativeActivity on Android; validate supported ABIs, API floor, app lifecycle, and packaging.
2. **Core contracts:** define Rust interfaces and golden test vectors for identity, message envelopes, persistence, and transports.
3. **Portable core:** port pure protocol, serialization, cryptographic orchestration, and domain logic in independently tested modules.
4. **Platform adapters:** implement Android radio, permission, background execution, notification, audio, and file adapters.
5. **Slint UI parity:** recreate onboarding, chats, profiles, calls, diagnostics, and advanced settings; add accessibility and localization.
6. **Data and release migration:** test upgrades from Kotlin builds, preserve the existing app ID/signing key, verify backups and rollback, and only then change release packaging.

## Current status

The `rust-migration` branch contains only an initial Rust/Slint scaffold. It is not a full port, it is not integrated into the production Android build, and it does not generate a replacement APK yet.
