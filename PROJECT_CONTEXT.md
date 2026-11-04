# Project context

Rust TS Calculator is an original Android calculator built with Tauri 2. The current product combines a Rust engine for add, subtract, multiply, divide, power, modulo, square root, errors, and session history with a TypeScript mobile-first SCI/CS/ENG interface.

The generated Tauri Android project source is committed under `src-tauri/gen/android/`; only its build output is ignored. A fresh clone therefore has the native project scaffolding required for Android builds.

VectorMind Mini is an original embedded small language model. It is a compact word-level transition model trained at startup from a hand-written math and computer-science corpus. It routes out-of-domain prompts, handles exact arithmetic through the engine, and gives bounded concept explanations for binary, hexadecimal, derivatives, integrals, powers, roots, and modulo. It makes no network requests and has no API key.

The repository history is intentional:

- `chore: import verified calculator baseline` — initial verified Rust/TypeScript calculator.
- `feat: redesign calculator for science and engineering workflows` — essential engineering screen and local math copilot UI.
- `feat: embed VectorMind Mini math-CS model` — Rust model, Tauri command, tests, documentation, and verified APK.

The final APK was built as a universal release APK, signed with a development RSA-2048 certificate, and verified with APK Signature Scheme v2/v3. No emulator or physical device was available in the build environment, so live install and screenshots were not claimed.
