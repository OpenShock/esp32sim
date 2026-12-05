#!/bin/sh
# Everything the page's demos need that is not committed, fetched into web/ exactly as the Pages
# workflow does (it runs this script):
#   - the classic ESP32, ESP32-S3, C3 and C6 mask ROM ELFs (Apache-2.0, espressif/esp-rom-elfs, pinned by
#     release and SHA-256; tools/fetch-rom-elfs.sh) into web/wasm/fw/: every demo boots from the ROM;
#   - xterm.js for the Terminal tab (MIT, pinned; tools/fetch-web-vendor.sh);
#   - the official MicroPython ESP32_GENERIC v1.29.0 image (MIT, micropython.org, pinned by SHA-256;
#     tools/fetch-micropython.sh), which the classic PSRAM test boots.
# The module itself comes from tools/wasm-build.sh.
#   tools/fetch-demo-assets.sh
set -e
cd "$(dirname "$0")/.."
[ $# -eq 0 ] || { echo "usage: $0" >&2; exit 2; }
FW=web/wasm/fw

tools/fetch-rom-elfs.sh "$FW"

tools/fetch-web-vendor.sh

tools/fetch-micropython.sh "$FW"

ls -la "$FW"/*_rom.elf
