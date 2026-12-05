#!/bin/sh
# Copy an OpenShock firmware build into web/openshock/hubs/<hub>/ for the embed page, and the
# chip's mask ROM into web/wasm/fw/ when it is missing.
#   tools/openshock-firmware.sh [FIRMWARE_BUILD_DIR] [HUB]
#   default: ../Firmware/build/OpenShock-Core-V2 core-v2
set -e
cd "$(dirname "$0")/.."
build="${1:-../Firmware/build/OpenShock-Core-V2}"
hub="${2:-core-v2}"
out="web/openshock/hubs/$hub"
[ -f "$build/firmware.bin" ] || { echo "no firmware.bin in $build: build the firmware first (cmake --build --preset ...)" >&2; exit 1; }
mkdir -p "$out"
cp "$build/bootloader/bootloader.bin" "$build/partition_table/partition-table.bin" \
   "$build/firmware.bin" "$build/ota_data_initial.bin" "$build/www.bin" "$out/"
[ -f "$out/wifi.txt" ] || printf '%s\n' '2.0 serial networks [{"ssid":"OpenShock-Sim","password":"openshock"}]' > "$out/wifi.txt"
if [ ! -f web/wasm/fw/esp32s3_rev0_rom.elf ]; then
  rom="$(ls "${IDF_TOOLS_PATH:-/c/Espressif/tools}"/esp-rom-elfs/*/esp32s3_rev0_rom.elf 2>/dev/null | tail -1)"
  if [ -n "$rom" ]; then cp "$rom" web/wasm/fw/; else echo "no ESP32-S3 ROM found: run tools/fetch-rom-elfs.sh" >&2; fi
fi
ls -la "$out"
