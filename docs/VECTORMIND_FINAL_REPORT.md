# VectorMind Mini — final handoff

## What was built

The calculator now contains an original embedded small language model named **VectorMind Mini**. It is a compact word-level next-token model implemented in Rust and trained at application startup from a hand-written mathematics and computer-science micro-corpus.

The model has four layers:

1. A small transition model built from the original corpus.
2. A strict math/engineering/CS domain router.
3. Exact calculator paths for arithmetic, roots, powers, modulo, and domain errors.
4. Bounded deterministic concept completion for short explanations.

The TypeScript UI calls the Rust model through the Tauri command `vector_mind_reply`. No API key is embedded, and the model makes no network requests.

## Modder workflow

- **Intake:** Existing Rust/Tauri calculator and mobile-first engineering UI were identified as the target.
- **Recon:** Rust engine, Tauri command boundary, TypeScript UI, and tests were inspected.
- **Baseline:** Before this mod, TypeScript tests passed 6/6, Rust engine tests passed 2/2, and the Vite build passed.
- **Plan:** Add a self-contained offline model, preserve the existing calculation engine, keep the AI math/CS-only, and expose it through one Rust command.
- **Implement:** Added `engine/src/model.rs`, exported `VectorMind`, connected it to Tauri state, changed the UI to call the Rust model, and documented the design.
- **Verify:** Model tests, regression tests, frontend build, Android build, APK signing, package inspection, and signature verification were completed.
- **Hand over:** Source archive, patch, signed APK, plan, and build logs are provided below.

## Verification

Final results:

- VectorMind Rust tests: **4 passed, 0 failed**
- Existing TypeScript tests: **6 passed, 0 failed**
- Vite production build: **passed**
- Tauri Android build: **passed** for aarch64, armv7, i686, and x86_64 native libraries
- APK package: `com.example.rusttscalculator`
- APK version: `0.1.0`
- Signed APK size: **33,978,858 bytes**
- APK signature: verified with APK Signature Scheme v2 and v3
- Certificate SHA-256: `18b93e344d78eac1c14e2446c700941c007619754dc60ac8769c2fd5bd07ef86`

The model tests cover corpus training, transition construction, square-root solving, divide-by-zero handling, number-system explanations, and rejection of non-math prompts.

## Deliverables

- [Signed VectorMind Mini APK](/home/ubuntu/work/rust-ts-calculator/rust-ts-calculator-release.apk)
- [VectorMind Mini source archive](/home/ubuntu/work/rust-ts-calculator-vectormind-source.tar.gz)
- [VectorMind Mini patch](/home/ubuntu/work/vectormind-mini.patch)
- [VectorMind implementation plan](/home/ubuntu/work/rust-ts-calculator/VECTORMIND_PLAN.md)
- [Android build log](/home/ubuntu/work/vectormind_final_android_build.log)
- [Final Rust tests](/home/ubuntu/work/vectormind_final_rust_tests.log)
- [Final TypeScript tests](/home/ubuntu/work/vectormind_final_ts_tests.log)
- [APK signature verification](/home/ubuntu/work/vectormind_final_apk_signature.log)

## Honest limitations

VectorMind Mini is intentionally not a general-purpose LLM. It is a small offline domain model designed for this calculator. It does not have broad world knowledge, conversational memory, or a remote inference service. Exact arithmetic is handled by the calculator engine rather than generated text. No emulator or physical device was available in the build environment, so live installation and screenshots were not verified.
