# UI redesign Modder plan

**Goal:** Replace the generic form UI with an essential mobile-first CS/engineering calculator screen and add a math-only AI copilot, without changing the Rust arithmetic engine or shipping an API key.

**Method:** Targeted TypeScript/CSS/UI changes at the presentation layer, retaining the Tauri/Rust command boundary. The copilot is intentionally local and math-only; non-math prompts are rejected.

**Files touched:** `src/main.ts`, `src/style.css`, `src/logic.ts`, and `tests/logic.test.ts`.

**Rollback:** Apply `/home/ubuntu/work/rust-ts-calculator-ui-redesign.patch` in reverse, or restore `/home/ubuntu/work/rust-ts-calculator-source-baseline.tar.gz`.

**Success measurement:** Six TypeScript tests pass, Rust engine tests remain green, Vite production build passes, the rebuilt APK is signed and package-verified, and the screen visibly contains mode switching, keypad, result display, session history, and the math-only AI panel.
