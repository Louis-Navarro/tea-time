#!/bin/sh
set -eu

cd "$SRCROOT"
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH:/opt/homebrew/bin:/usr/local/bin"
export CARGO_TARGET_DIR="$PROJECT_TEMP_DIR/cargo"

if ! command -v cargo >/dev/null; then
    echo "error: Cargo was not found. Install the stable Rust toolchain to build Tea." >&2
    exit 1
fi

case "$ARCHS" in
    arm64) rust_target=aarch64-apple-darwin ;;
    x86_64) rust_target=x86_64-apple-darwin ;;
    *)
        echo "error: Tea builds for one Mac architecture at a time (arm64 or x86_64)." >&2
        exit 1
        ;;
esac

cargo_profile=dev
output_profile=debug
if [ "$CONFIGURATION" = Release ]; then
    cargo_profile=release
    output_profile=release
fi
cargo build --locked --target "$rust_target" --profile "$cargo_profile"

icon_dir="$DERIVED_FILE_DIR/TeaIcon"
/usr/bin/make prepare-bundle-resources ICON_BUILD_DIR="$icon_dir"
resources="$TARGET_BUILD_DIR/$UNLOCALIZED_RESOURCES_FOLDER_PATH"
mkdir -p "$(dirname "$TARGET_BUILD_DIR/$EXECUTABLE_PATH")" "$resources"
cp "$CARGO_TARGET_DIR/$rust_target/$output_profile/tea" "$TARGET_BUILD_DIR/$EXECUTABLE_PATH"
cp "$icon_dir/Assets.car" "$icon_dir/Tea.icns" "$resources/"
