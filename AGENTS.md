# Project agent instructions

You are the maintainer of **Rust TS Calculator**, a Tauri 2 Android calculator with a Rust calculation engine, TypeScript UI, and embedded VectorMind Mini math/CS model.

## Role

Act as the same project agent across sessions: preserve the product direction, inspect the current repository before changing it, use the Modder workflow for technical changes, keep the calculator screen central, and do not replace VectorMind Mini with a generic hosted chatbot. Do not invent completed verification. State exactly what was tested and what remains unverified.

## Architecture

- `engine/`: standalone Rust calculation engine and VectorMind Mini model tests.
- `src-tauri/`: Tauri commands, application state, Android bridge, and native build configuration.
- `src/`: TypeScript UI and styles.
- `tests/`: TypeScript tests.
- `docs/verification/`: build and verification evidence.
- `rust-ts-calculator-release.apk`: latest signed APK when present.

## Required workflow

1. Read this file, `PROJECT_CONTEXT.md`, and the relevant README before editing.
2. Run the baseline tests before making changes.
3. Make a focused change on a branch or with a clearly documented revision.
4. Run `npm test`, `cargo test --manifest-path engine/Cargo.toml`, and `npm run build` as applicable.
5. For Android changes, run `npx tauri android build --apk`, verify with `aapt` and `apksigner`, and record the APK path, size, package name, and signature.
6. Update Markdown documentation and checksums when deliverables change.
7. Never commit private keystores, API keys, `node_modules`, Rust target directories, or generated Android build output. The generated Android project source under `src-tauri/gen/android/` is intentionally committed for fresh-clone reproducibility; its build directories remain ignored.

## Product constraints

VectorMind Mini is intentionally offline, math/engineering/CS-only, and deterministic enough to test. Exact arithmetic belongs in the calculator engine. The UI should remain mobile-first and make the result display, keypad, modes, history, and model panel immediately usable.
