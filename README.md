# Rust TS Calculator + VectorMind Mini

A self-contained Tauri 2 Android calculator for science, engineering, and computer-science workflows. Rust owns the calculation engine, errors, history, and embedded VectorMind Mini model. TypeScript owns the mobile-first interface.

## Highlights

The calculator supports addition, subtraction, multiplication, division, powers, modulo, and square root with explicit divide-by-zero, modulo-by-zero, and negative-square-root errors. The screen is organized around a large result display, SCI/CS/ENG modes, A/B input lanes, an engineering keypad, and session history.

VectorMind Mini is an original offline small language model. It is a compact word-level transition model trained at startup from a hand-written mathematics and computer-science micro-corpus. It uses a strict math/engineering/CS domain router, exact calculator paths for arithmetic, and bounded deterministic concept completion for number bases, derivatives, integrals, roots, and powers. It does not call a hosted model and contains no API key.

## Repository navigation

`engine/` contains the standalone Rust engine and VectorMind model. `src-tauri/` contains the Tauri commands and Android bridge. `src/` contains the TypeScript UI. `tests/` contains TypeScript tests. `docs/verification/` contains build logs, APK metadata, checksums, and signature evidence. `AGENTS.md` and `PROJECT_CONTEXT.md` are the continuation instructions for a fresh coding session.

## Requirements

For the normal test and web build: Node.js 22 or newer, npm, Rust stable, and Cargo. For Android: Java 21, Android SDK command-line tools, Android platform/build tools, an Android NDK, and the Tauri CLI provided by the project dependencies. The verified environment used Android SDK platform 37, build-tools 35.0.0, NDK 27.2.12479018, and Java 21.

## Install and test

```sh
npm ci
npm test
cargo test --manifest-path engine/Cargo.toml
npm run build
```

The Rust test command includes the calculator regression tests and VectorMind Mini model tests. The TypeScript suite covers display formatting, input validation, math-AI compatibility behavior, and domain/error cases.

## Android build

The generated Tauri Android project is committed under `src-tauri/gen/android/`, so a fresh clone does not need to recreate native project scaffolding. Configure `JAVA_HOME`, `ANDROID_HOME`/`ANDROID_SDK_ROOT`, and `NDK_HOME`, then run:

```sh
npm ci
npm run build
npx tauri android build --apk
```

The universal APK is produced under `src-tauri/gen/android/app/build/outputs/apk/universal/release/`. Verify an APK with:

```sh
aapt dump badging path/to/app.apk
apksigner verify --verbose path/to/app.apk
```

The checked-in development APK is `rust-ts-calculator-release.apk`. Its checksum is recorded in `docs/verification/SHA256SUMS`. The APK is signed with a development certificate for experiment distribution; it is not a Play Store production signing key.

## CI and dependency maintenance

GitHub Actions runs the TypeScript tests, Rust tests, and frontend build on pushes and pull requests. Dependabot is configured for npm, Cargo, and GitHub Actions updates. Android release builds remain a deliberate manual/release workflow because they require Android SDK and signing choices.

## Revision history

The Git history preserves the experiment's stages: the verified calculator baseline, the science/engineering UI redesign, VectorMind Mini integration, repository-root cleanup, checksum correction, and final repository hygiene.

## Limitations

VectorMind Mini is not a general-purpose language model. It is intentionally small, offline, deterministic, and domain-constrained. Exact arithmetic is handled by the Rust engine rather than generated text. The project has a signed APK and reproducible build instructions; live installation and screenshots were not verified in the original environment because no emulator or physical device was available.

## License

The repository is released under the MIT License. See `LICENSE` and `NOTICE.md` for licensing and attribution details.
