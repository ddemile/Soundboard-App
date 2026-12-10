#!/bin/fish

bun tauri build --no-bundle
bun tauri bundle --bundles deb

# sudo debtap -u
debtap src-tauri/target/release/bundle/deb/Soundboard_1.4.4_amd64.deb

# Remove gtk
# Add gst-plugins-base and gst-plugins-good