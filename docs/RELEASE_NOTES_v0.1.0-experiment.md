# Rust TS Calculator v0.1.0-experiment

This release packages the complete experiment repository: calculator engine, engineering UI, VectorMind Mini model, tests, committed Android scaffolding, CI configuration, and signed universal APK.

The APK is a development-signed experiment artifact. Its package is `com.example.rusttscalculator`, its version is `0.1.0`, and its checksum is in `docs/verification/SHA256SUMS`.

The repository was verified from a clean clone with TypeScript tests, Rust tests, frontend build, APK checksum, APK package inspection, and APK signature verification. Live Android installation was not tested because no emulator or physical device was available.
