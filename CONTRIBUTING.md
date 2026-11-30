# Contributing

1. Fork and clone.
2. Run `make check` (fmt + clippy + tests) before pushing.
3. Keep `#![deny(clippy::unwrap_used)]` and zero clippy warnings.
4. Add tests for new behavior.
5. Open a PR against `main`.