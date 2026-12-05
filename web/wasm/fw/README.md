# Firmware for the WebAssembly build

Put images here for `run.html?wasm&fw=<name>`, described by `<name>.json`:

```json
{ "board": "none", "flash_mb": 8, "psram_mb": 2, "wifi": "ssid=esp32sim,psk=esp32sim-pass", "stubs": ["esp_wifi_start=0"],
  "files": { "rom": "esp32s3_rev0_rom.elf", "bootloader": "bootloader.bin", "ptable": "partition-table.bin",
             "app": "app.bin", "elf": ["app.elf"] },
  "flash_at": { "0x310000": "data.bin" } }
```

`kind` names: `rom`, `bootloader`, `ptable`, `app`, `elf` (one or a list), `flash` (whole image),
`script`, `picture`. `flash_at` writes files into flash at hex offsets (a data partition's contents, or
a combined bootloader + partition table + app image at its offset, as the MicroPython demo does). `terminal: true` opens the page on the xterm.js terminal tab (UART0) instead of the plain console log. `line_hint` is the example shown in the console's line box (default: a plain line); the tab title is the demo's name from `demos.json`. `stubs` are `NAME[=value]` function stubs — resolved through the ELF, or through a `symbols` map (`{"NAME": "0xaddr"}`) when no ELF is shipped; `wifi` an AP spec, or a list of them (several joinable access points, the CLI's repeated `--wifi`), and `wifi_nearby` a list of `--wifi-nearby` specs (networks around them that a scan lists). With WiFi the page shows its Network panel (the station's frames); `netmon_open: true` opens it at once, and `min_net_frames` makes `tools/wasm-test.mjs` require that many of those frames. `console` (`usb`, `uart0` or `term`) picks the console tab the firmware prints on. `demos.json` lists the manifests the page offers as links. Everything else in this directory is git-ignored except `public/` (hello_world, our own code, and the WiFi station of `examples/c6-wifi-station`, our own code, built for the S3, C3 and C6 as the WiFi goldens' input; the binaries also contain ESP-IDF, Espressif's WiFi, PHY and coexistence libraries and third-party code such as FreeRTOS, lwIP, Mbed TLS, wpa_supplicant and newlib, with their licences in `wifi-station-NOTICE.txt`) and the manifests: the mask ROM
is Espressif's and firmware is whoever built it — host them only where you may.

The committed `public/c3-ble-*` files are the C3 NimBLE advertiser and GATT server from
`examples/c3-ble-advertiser` and `examples/c3-ble-server`, with linked firmware licences in
`public/c3-ble-NOTICE.txt`. Pages deploys these with the rest of `web/`.

The native-only `public/classic-psram-idf-{bootloader,ptable,app}.bin` inputs
exercise genuine ESP-IDF 4.4.7 unicore PSRAM startup and allocator code.
[Recipe, configuration and hashes](../../../docs/fixtures/classic-psram-idf/README.md),
`classic-psram-idf-NOTICE.txt` and `classic-psram-idf-licenses.txt` accompany them.
They do not expose a browser demo or qualify classic PSRAM under WASM.

`c6-wifi.json` runs the committed C6 build of the WiFi station of `examples/c6-wifi-station` (`public/c6-wifi-*`) on a bare C6
with two access points and three networks around them: the scan lists all five, the station joins
the first, takes its lease and pings the gateway, and the Network panel opens on its frames.