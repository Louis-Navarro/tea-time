.PHONY: package
package:
	cargo test --locked --release
	cargo build --locked --release
	mkdir -p Tea.app/Contents/MacOS Tea.app/Contents/Resources target dist
	set -eu; \
	icons=$$(mktemp -d target/tea-icons.XXXXXX); \
	trap 'rm -r "$$icons"' EXIT; \
	mkdir -p "$$icons/Tea.icon/Assets"; \
	cp macos/Tea-icon.json "$$icons/Tea.icon/icon.json"; \
	sed -e '/id="tile"/d' -e 's/width="512" height="512"/width="1024" height="1024"/' \
		icon.svg > "$$icons/Tea.icon/Assets/cup.svg"; \
	xcrun actool "$$icons/Tea.icon" --compile "$$icons" \
		--output-format human-readable-text --warnings --errors \
		--output-partial-info-plist "$$icons/icons.plist" --app-icon Tea \
		--enable-on-demand-resources NO --development-region en \
		--platform macosx --target-device mac --minimum-deployment-target 11.0; \
	cp "$$icons/Assets.car" "$$icons/Tea.icns" Tea.app/Contents/Resources/; \
	cp Info.plist Tea.app/Contents/; \
	/usr/libexec/PlistBuddy -c "Merge $$icons/icons.plist" Tea.app/Contents/Info.plist
	cp target/release/tea Tea.app/Contents/MacOS/
	codesign --force --sign - Tea.app
	codesign --verify --strict Tea.app
	ditto -c -k --keepParent Tea.app dist/Tea.zip
