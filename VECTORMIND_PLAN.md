# VectorMind Mini — Modder plan

## Intake

The existing calculator already has a mobile-first engineering UI and a TypeScript template helper called a local copilot. The challenge is to replace that helper with a genuinely embedded, original small language model that is useful for math and computer-science questions only.

## Recon and baseline

The UI asks the model from `src/main.ts`; Rust commands live in `src-tauri/src/lib.rs`; the standalone calculation engine is `engine/`. Before editing, TypeScript tests passed 6/6, Rust engine tests passed 2/2, and the Vite build passed.

## Plan

Use a small word-level next-token model trained at startup from an original math/CS micro-corpus. Add a strict domain router and exact solver for arithmetic, roots, and domain errors. Keep generation bounded and deterministic so the APK stays small and behavior is testable. Expose the model through a Tauri command; do not embed an API key or contact a hosted model.

## Implementation

`engine/src/model.rs` contains the model, corpus, routing, exact arithmetic responses, bounded completion, and unit tests. `src-tauri/src/lib.rs` owns the model in application state and exposes `vector_mind_reply`. `src/main.ts` calls the Rust model instead of the old TypeScript template helper. The rest of the calculator engine and UI remain intact.

## Verification

The model has tests for corpus training, transition construction, math responses, binary/CS explanations, negative-domain behavior, divide-by-zero, and non-math rejection. Existing TypeScript and calculator tests remain part of the regression suite. The Android APK is rebuilt and signature/package verified.

## Rollback and limits

Rollback by restoring `rust-ts-calculator-source-updated.tar.gz` from before this model change or applying `vectormind-mini.patch` in reverse. VectorMind Mini is not a general-purpose LLM: it is a deliberately small, offline, domain-constrained model with deterministic generation and exact calculator paths. That constraint is a safety and product choice, not a hidden limitation.
