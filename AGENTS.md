# Tea

- `app/` is both the Git root and the only Cargo crate. Run Git, Cargo, and Make there. The shared `Tea` Xcode scheme builds the same Rust binary through `macos/build-xcode.sh`, one Mac architecture at a time.
- Follow the clean-room rule in `capture/README.md`: use the user's descriptions and supplied references in `reference/`; do not inspect `/Applications/Clockify Desktop.app`.

## Verification and packaging

- From `app/`, run `cargo test --locked --release`. For one test, append `ledger::offline_session` (persistence and billing) or `screens_and_filters` (headless egui). Both use paths under `app/target/`; create that directory if you redirect Cargo's target directory.
- Even tests require macOS `sips`: `build.rs` generates the embedded logo from `app/icon.svg` and the Rust palette from `app/colours.css`. Edit those inputs, not the generated files.
- `make package` runs the tests, builds the release binary, and creates an ad-hoc-signed `app/Tea.app` and `app/dist/Tea.zip`. Both Make and Xcode use `prepare-bundle-resources` for the bundle icon; it needs Xcode's Icon Composer-capable `actool`. The separate `make dmg` recipe expects `app/builds/Tea.app` and currently expands `$STAGE` to `TAGE` instead of using a temporary staging directory.

## App and data

- `app/src/main.rs` owns the egui entry point, UI, and save loop; `app/src/ledger.rs` owns the JSON model, timer, billing, and CSV export. Project and tag names are stored directly in entries; renames go through `Ledger::update`. Saved entries carry their own rates.
- Keep the legacy `$HOME/Library/Application Support/Tempo Local/` path: it holds `ledger.json` and the single-instance `session.lock`. For manual testing with scratch data, launch the executable directly with a temporary `HOME`.
