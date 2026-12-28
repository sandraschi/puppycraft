# PuppyCraft -- Known Gaps

**Last reviewed:** 2026-12-28

- [2026-12-28] UI strings in `puppycraft-app` were originally authored in German before the 2026-12-12 `craft-i18n` standard; `@id` command catalogs (`i18n/en.tsv`, `i18n/de.tsv`, `i18n/en-XA.tsv`, `i18n/ar-XB.tsv`) are now present, and migrating all remaining inline German UI widgets to `craft-i18n` lookups is tracked for Tier 2.
- [2026-12-28] `cargo-llvm-cov` is not installed on the local host; coverage gate is skipped in `craft-gates.toml`.
- [2026-12-28] `puppycraft-app` has 0 headless GUI unit tests (core + MCP have 20+ tests); egui headless snapshot tests are tracked for Tier 2.
