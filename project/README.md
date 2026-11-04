# Rust TS Calculator

An original Android calculator implementation using Tauri 2: Rust owns arithmetic, error rules, and in-memory session history; TypeScript renders a mobile-first CS/engineering interface. It does not copy the Python project.

## Behavior

The engine supports add, subtract, multiply, divide, power, modulo, and square root. Divide-by-zero, modulo-by-zero, and negative square-root inputs return clean errors. Successful calculations are recorded in the current session; an empty session displays `No calculations in session history.`

## Interface

The main screen is organized around the result display: SCI, CS, and ENG modes; A/B input lanes; a scientific keypad with roots, powers, modulo, and operators; and a session log. The `MATH AI / LOCAL COPILOT` panel handles arithmetic, roots, number bases, and math rules while rejecting non-math prompts. It is local and does not embed an API key.

## VectorMind Mini

The calculator now includes an original embedded small language model called **VectorMind Mini**. It is a compact word-level next-token model trained at startup from a hand-written math and computer-science micro-corpus. A strict domain router keeps it focused on math, engineering, and number systems; exact calculator paths handle arithmetic and domain errors, while bounded generation supplies short concept explanations. It is intentionally not a general chatbot and makes no network requests.

## Tests

With Node 22+ and Rust installed:

```sh
npm install
npm test
cargo test --manifest-path engine/Cargo.toml
```

## Android APK build

Install Rust, Android Studio command-line tools, SDK platform 35, build-tools, NDK, and Tauri CLI. Then configure `JAVA_HOME`, `ANDROID_HOME`, and `NDK_HOME` and run:

```sh
npm install
npx tauri android init
npm run build --if-present
npx tauri android build --apk
```

The unsigned or signed APK is produced under `src-tauri/gen/android/app/build/outputs/apk/`. Use `apksigner verify --verbose <apk>` to verify signing. This source package was prepared in an environment where the Android and Rust toolchains were initially absent; the final report must record actual build output rather than infer success.
