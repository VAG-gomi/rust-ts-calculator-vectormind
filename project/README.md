# Rust TS Calculator

An original Android calculator implementation using Tauri 2: Rust owns arithmetic, error rules, and in-memory session history; TypeScript renders the interface and validates UI input. It does not copy the Python project.

## Behavior

The engine supports add, subtract, multiply, divide, power, modulo, and square root. Divide-by-zero, modulo-by-zero, and negative square-root inputs return clean errors. Successful calculations are recorded in the current session; an empty session displays `No calculations in session history.`

## Tests

With Node 22+ and Rust installed:

```sh
npm install
npm test
cargo test --manifest-path src-tauri/Cargo.toml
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
