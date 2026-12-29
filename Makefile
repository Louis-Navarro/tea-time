.PHONY: package prepare-bundle-resources

ICON_BUILD_DIR ?= $(CURDIR)/target/tea-icons
MACOSX_DEPLOYMENT_TARGET ?= 11.0

package:
	cargo test --locked --release
	cargo build --locked --release
	mkdir -p Tea.app/Contents/MacOS Tea.app/Contents/Resources target dist
	set -eu; \
	icons=$$(mktemp -d "$(CURDIR)/target/tea-icons.XXXXXX"); \
	trap 'rm -r "$$icons"' EXIT; \
	$(MAKE) prepare-bundle-resources ICON_BUILD_DIR="$$icons"; \
	cp "$$icons/Assets.car" "$$icons/Tea.icns" Tea.app/Contents/Resources/; \
	cp "$$icons/Info.plist" Tea.app/Contents/
	cp target/release/tea Tea.app/Contents/MacOS/
	codesign --force --sign - Tea.app
	codesign --verify --strict Tea.app
	ditto -c -k --keepParent Tea.app dist/Tea.zip

prepare-bundle-resources:
	mkdir -p "$(ICON_BUILD_DIR)/Tea.icon/Assets"
	cp macos/Tea-icon.json "$(ICON_BUILD_DIR)/Tea.icon/icon.json"
	sed -e '/id="tile"/d' -e 's/width="512" height="512"/width="1024" height="1024"/' \
		icon.svg > "$(ICON_BUILD_DIR)/Tea.icon/Assets/cup.svg"
	xcrun actool "$(ICON_BUILD_DIR)/Tea.icon" --compile "$(ICON_BUILD_DIR)" \
		--output-format human-readable-text --warnings --errors \
		--output-partial-info-plist "$(ICON_BUILD_DIR)/icons.plist" --app-icon Tea \
		--enable-on-demand-resources NO --development-region en \
		--platform macosx --target-device mac --minimum-deployment-target "$(MACOSX_DEPLOYMENT_TARGET)"
	cp Info.plist "$(ICON_BUILD_DIR)/Info.plist"
	cd "$(ICON_BUILD_DIR)" && /usr/libexec/PlistBuddy -c 'Merge icons.plist' Info.plist

dmg:
	STAGE=$$(mktemp -d -t tea-dmg);\
	ditto builds/Tea.app "$$STAGE/Tea.app";\
	ln -s /Applications "$$STAGE/Applications";\
	rm -f builds/Tea.dmg;\
	hdiutil create -volname Tea -srcfolder "$$STAGE" -format UDZO builds/Tea.dmg