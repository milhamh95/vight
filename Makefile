.PHONY: dev release install clean test

# Development: fast iteration with manual .app structure
dev:
	cargo build --release
	mkdir -p Vight.app/Contents/MacOS Vight.app/Contents/Resources
	cp target/release/vight Vight.app/Contents/MacOS/Vight
	cp assets/icon.icns Vight.app/Contents/Resources/ 2>/dev/null || true
	cp Info.plist Vight.app/Contents/
	codesign --sign - --force Vight.app
	@echo "Done: ./Vight.app"

# Release: using cargo-bundle
release:
	cargo bundle --release
	codesign --sign - --force target/release/bundle/osx/Vight.app
	@echo "Done: target/release/bundle/osx/Vight.app"

# Install to /Applications
install: release
	cp -r target/release/bundle/osx/Vight.app /Applications/
	@echo "Installed to /Applications/Vight.app"

# Run tests
test:
	cargo test

clean:
	cargo clean
	rm -rf Vight.app
