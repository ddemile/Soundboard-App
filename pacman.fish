#!/bin/fish

bun tauri build --no-bundle
bun tauri bundle --bundles deb

# sudo debtap -u
debtap src-tauri/target/release/bundle/deb/Soundboard_1.5.0_amd64.deb

# Remove gtk