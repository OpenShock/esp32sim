//! Golden-output tests: the emulator must produce byte-identical console text, audio and
//! instruction counts for the committed demo firmware. This is the regression bar every
//! refactor and every speed change is held to (`docs/decisions.md`, "Performance").
//!
//! They need the ESP32-S3 mask ROM ELF, which ships with ESP-IDF and is not checked in, so they
//! are `#[ignore]`d: run `cargo test --release --workspace -- --include-ignored` (CI does; see
//! `tests/README.md`). Regenerate after an intentional change with `UPDATE_GOLDENS=1`.
#[path = "../../tests/common.rs"]
mod common;
#[path = "../../tests/sd_image.rs"]
mod sd_image;
use common::*;

const BIN: &str = env!("CARGO_BIN_EXE_esp32sim");
const BIN_C3: &str = env!("CARGO_BIN_EXE_esp32sim-c3");
const BIN_C6: &str = env!("CARGO_BIN_EXE_esp32sim-c6");
const FW: &str = "web/wasm/fw/public";

/// Stock ESP-IDF hello_world from the mask ROM through the bootloader into app_main, on UART0.
#[test] #[ignore = "needs the ESP32-S3 mask ROM ELF"]
fn hello_world_s3() {
    let rom = rom("esp32s3_rev0");
    let r = run(BIN, &["--rom", rom.to_str().unwrap(), "--board", "none", "--boot", "rom", "--no-dump", "--console", "uart0",
        "--bootloader", &format!("{FW}/hello-bootloader.bin"), "--ptable", &format!("{FW}/hello-ptable.bin"), "--app", &format!("{FW}/hello_world.bin"), "--max-seconds", "3"]);
    assert!(r.stdout.contains("Hello world!"), "app_main never printed:\n{}", r.stdout);
    expect_text("hello-s3.console.txt", &r.stdout);
    expect_u64("hello-s3.insns", r.insns);
}

/// Through the RTC watchdog reset esp_restart() arms at the end of the countdown and back up
/// from the ROM: the chip-reset path (what survives, what the ROM reports).
#[test] #[ignore = "needs the ESP32-S3 mask ROM ELF"]
fn hello_world_s3_reboot() {
    let rom = rom("esp32s3_rev0");
    let r = run(BIN, &["--rom", rom.to_str().unwrap(), "--board", "none", "--boot", "rom", "--no-dump", "--console", "uart0",
        "--bootloader", &format!("{FW}/hello-bootloader.bin"), "--ptable", &format!("{FW}/hello-ptable.bin"), "--app", &format!("{FW}/hello_world.bin"), "--max-seconds", "12"]);
    assert!(r.stderr.contains("[emu] chip reset at t="), "no reset seen:\n{}", r.stderr);
    assert!(r.stdout.matches("Hello world!").count() >= 2, "the app did not come back after the reset:\n{}", r.stdout);
    expect_text("hello-s3-reboot.console.txt", &r.stdout);
    expect_u64("hello-s3-reboot.insns", r.insns);
}

/// The block profile attributes time to symbols (the ROM's here), and the per-instruction
/// `--profile` (slow path, idle cores stepping) still agrees on the hottest function.
#[test] #[ignore = "needs the ESP32-S3 mask ROM ELF"]
fn hello_world_s3_profiles() {
    let rom = rom("esp32s3_rev0");
    let base = ["--rom", rom.to_str().unwrap(), "--board", "none", "--boot", "rom", "--no-dump", "--console", "none",
        "--bootloader", &format!("{FW}/hello-bootloader.bin"), "--ptable", &format!("{FW}/hello-ptable.bin"), "--app", &format!("{FW}/hello_world.bin"), "--max-seconds", "1"];
    let mut a = base.to_vec(); a.push("--profile-blocks");
    let r = run(BIN, &a);
    let line = r.stderr.lines().skip_while(|l| !l.starts_with("[profile-blocks]")).nth(1).unwrap_or("");
    assert!(line.contains("ets_delay_us"), "hottest function should be the ROM's delay loop, got: {:?}", line);
    let mut b = base.to_vec(); b.push("--profile");
    let r = run(BIN, &b);
    assert!(r.stderr.contains("[profile] top 12 pcs"), "{}", r.stderr);
}

/// hello_world from the C3 mask ROM, with the MAC / reset cause / straps of the real module the
/// boot log was compared against (`hw/c3-hello-world-real.txt`, `docs/esp32c3.md`).
#[test] #[ignore = "needs the ESP32-C3 mask ROM ELF"]
fn hello_world_c3() {
    let rom = rom("esp32c3_rev3");
    let r = run(BIN_C3, &["--rom", rom.to_str().unwrap(), "--boot", "rom", "--flash-mb", "4",
        "--mac", "3c:84:27:b6:a7:1c", "--reset-cause", "0x15", "--strap", "0xd",
        "--bootloader", &format!("{FW}/c3-hello-bootloader.bin"), "--ptable", &format!("{FW}/c3-hello-ptable.bin"), "--app", &format!("{FW}/c3-hello_world.bin"), "--max-seconds", "3"]);
    assert!(r.stdout.contains("Hello world!"), "app_main never printed:\n{}", r.stdout);
    expect_text("hello-c3.console.txt", &r.stdout);
    expect_u64("hello-c3.insns", r.insns);
    // the same run through the one binary
    let r2 = run(BIN, &["--chip", "c3", "--rom", rom.to_str().unwrap(), "--boot", "rom", "--flash-mb", "4",
        "--mac", "3c:84:27:b6:a7:1c", "--reset-cause", "0x15", "--strap", "0xd",
        "--bootloader", &format!("{FW}/c3-hello-bootloader.bin"), "--ptable", &format!("{FW}/c3-hello-ptable.bin"), "--app", &format!("{FW}/c3-hello_world.bin"), "--max-seconds", "3"]);
    assert_eq!(r.stdout, r2.stdout); assert_eq!(r.insns, r2.insns);
}

/// The C3's esp_restart() path: a software CPU reset, back through the ROM with the right cause.
/// In this unmodeled RV32 path the reported count includes idle cycles and survives reset.
/// A reset charges only its executed partial round, so the 12 s count is 12 * 160 MHz;
/// charging a full reset round previously added device time without matching core work.
#[test] #[ignore = "needs the ESP32-C3 mask ROM ELF"]
fn hello_world_c3_reboot() {
    let rom = rom("esp32c3_rev3");
    let r = run(BIN_C3, &["--rom", rom.to_str().unwrap(), "--boot", "rom", "--flash-mb", "4",
        "--mac", "3c:84:27:b6:a7:1c", "--reset-cause", "0x15", "--strap", "0xd",
        "--bootloader", &format!("{FW}/c3-hello-bootloader.bin"), "--ptable", &format!("{FW}/c3-hello-ptable.bin"), "--app", &format!("{FW}/c3-hello_world.bin"), "--max-seconds", "12"]);
    assert!(r.stderr.contains("[emu] chip reset at t="), "no reset seen:\n{}", r.stderr);
    assert!(r.stdout.matches("Hello world!").count() >= 2, "the app did not come back after the reset:\n{}", r.stdout);
    expect_text("hello-c3-reboot.console.txt", &r.stdout);
    expect_u64("hello-c3-reboot.insns", r.insns);
}

/// hello_world from the C6 mask ROM, with the MAC / reset cause / straps of the Waveshare
/// ESP32-C6-LCD-1.47 the boot log was compared against (`hw/c6-hello-world-real.txt`,
/// `docs/esp32c6.md`).
#[test] #[ignore = "needs the ESP32-C6 mask ROM ELF"]
fn hello_world_c6() {
    let rom = rom("esp32c6_rev0");
    let r = run(BIN_C6, &["--rom", rom.to_str().unwrap(), "--boot", "rom", "--flash-mb", "4",
        "--mac", "dc:1e:d5:6e:8c:dc", "--reset-cause", "0x15", "--strap", "0x6e",
        "--bootloader", &format!("{FW}/c6-hello-bootloader.bin"), "--ptable", &format!("{FW}/c6-hello-ptable.bin"), "--app", &format!("{FW}/c6-hello_world.bin"), "--max-seconds", "3"]);
    assert!(r.stdout.contains("Hello world!"), "app_main never printed:\n{}", r.stdout);
    expect_text("hello-c6.console.txt", &r.stdout);
    expect_u64("hello-c6.insns", r.insns);
    // the same run through the one binary
    let r2 = run(BIN, &["--chip", "c6", "--rom", rom.to_str().unwrap(), "--boot", "rom", "--flash-mb", "4",
        "--mac", "dc:1e:d5:6e:8c:dc", "--reset-cause", "0x15", "--strap", "0x6e",
        "--bootloader", &format!("{FW}/c6-hello-bootloader.bin"), "--ptable", &format!("{FW}/c6-hello-ptable.bin"), "--app", &format!("{FW}/c6-hello_world.bin"), "--max-seconds", "3"]);
    assert_eq!(r.stdout, r2.stdout); assert_eq!(r.insns, r2.insns);
}

/// The C6's esp_restart() path: a software CPU reset through LP_AON, back through the ROM with
/// the right cause and the ROM's `Saved PC` line.
/// As on the C3, partial-reset accounting preserves the 12 * 160 MHz reported count.
#[test] #[ignore = "needs the ESP32-C6 mask ROM ELF"]
fn hello_world_c6_reboot() {
    let rom = rom("esp32c6_rev0");
    let r = run(BIN_C6, &["--rom", rom.to_str().unwrap(), "--boot", "rom", "--flash-mb", "4",
        "--mac", "dc:1e:d5:6e:8c:dc", "--reset-cause", "0x15", "--strap", "0x6e",
        "--bootloader", &format!("{FW}/c6-hello-bootloader.bin"), "--ptable", &format!("{FW}/c6-hello-ptable.bin"), "--app", &format!("{FW}/c6-hello_world.bin"), "--max-seconds", "12"]);
    assert!(r.stderr.contains("[emu] chip reset at t="), "no reset seen:\n{}", r.stderr);
    assert!(r.stdout.matches("Hello world!").count() >= 2, "the app did not come back after the reset:\n{}", r.stdout);
    assert!(r.stdout.contains("rst:0xc (SW_CPU)") && r.stdout.contains("Saved PC:0x4001975a"), "the second boot banner differs from silicon:\n{}", r.stdout);
    expect_text("hello-c6-reboot.console.txt", &r.stdout);
    expect_u64("hello-c6-reboot.insns", r.insns);
}

/// A stock IDF example built for the S3 (examples/usb-sd-s3/README.md): the project directory
/// from `var`, its app `name`, and the run's extra arguments.
fn s3_example(var: &str, name: &str, flash_mb: &str, extra: &[&str]) -> Run {
    let dir = std::env::var(var).unwrap_or_else(|_| panic!("{var}=/path/to/the example project (built for esp32s3) is required for this test"));
    let b = format!("{dir}/build"); let rom = rom("esp32s3_rev0");
    let mut args = vec!["--rom".to_string(), rom.to_str().unwrap().to_string(), "--board".into(), "none".into(), "--boot".into(), "rom".into(), "--no-dump".into(),
        "--flash-mb".into(), flash_mb.into(), "--bootloader".into(), format!("{b}/bootloader/bootloader.bin"),
        "--ptable".into(), format!("{b}/partition_table/partition-table.bin"), "--app".into(), format!("{b}/{name}.bin")];
    args.extend(extra.iter().map(|s| s.to_string()));
    run(BIN, &args.iter().map(|s| s.as_str()).collect::<Vec<_>>())
}

fn usb_host_log(r: &Run) -> String { r.stderr.lines().filter(|l| l.starts_with("[usb-host]")).map(|l| format!("{l}\n")).collect() }

/// IDF's sdmmc example on the S3: slot 1 routed through the GPIO matrix to the example's pins,
/// four lines, FatFs on the card; the files it leaves are read back from the image.
#[test] #[ignore = "set S3_SDMMC_DIR=/path/to/sdmmc (IDF v5.5.4 examples/storage/sd_card/sdmmc built for esp32s3); needs the ESP32-S3 mask ROM ELF"]
fn external_s3_sdmmc() {
    let card = tmp("sdcard-s3.img");
    sd_image::fat32(&card, 64 << 20, 512, "").unwrap();
    let r = s3_example("S3_SDMMC_DIR", "sd_card", "2", &["--sd-rw", card.to_str().unwrap(), "--max-seconds", "1"]);
    for line in ["Using SDMMC peripheral", "SSR: bus_width=4", "Read from file: 'Nihao SIMSD!'", "Card unmounted"] {
        assert!(r.stdout.contains(line), "missing {line:?} in:\n{}", r.stdout);
    }
    let files = sd_image::Volume::open(&card).unwrap().root_files();
    let want: Vec<(String, Vec<u8>)> = vec![("NIHAO.TXT".into(), b"Nihao SIMSD!\n".to_vec()), ("FOO.TXT".into(), b"Hello SIMSD!\n".to_vec())];
    assert_eq!(files, want, "the files the example left on the card");
}

/// IDF's tusb_serial_device example on the S3: TinyUSB takes the internal PHY from
/// USB-Serial-JTAG, the host enumerates it at full speed and the CDC-ACM port echoes a line.
#[test] #[ignore = "set S3_TUSB_SERIAL_DIR=/path/to/tusb_serial_device (IDF v5.5.4, built for esp32s3); needs the ESP32-S3 mask ROM ELF"]
fn external_s3_usb_cdc() {
    let r = s3_example("S3_TUSB_SERIAL_DIR", "tusb_serial_device", "2", &["--usb-host", "examples/usb-sd-s3/cdc.txt", "--max-seconds", "1"]);
    let host = usb_host_log(&r);
    for line in ["port reset: Full speed", "device 303a:4001", "EP0 64 bytes", "interface 1: class 0a/00/00, endpoints 02 (64 bytes) 82 (64 bytes)",
                 "CDC: sent \"hello from the host\"", "CDC: 21 bytes received", "script done"] {
        assert!(host.contains(line), "missing {line:?} in the host's log:\n{host}");
    }
    assert!(r.stdout.contains("Line state changed on channel 0: DTR:1, RTS:1") && r.stdout.contains("|hello from the h|"), "{}", r.stdout);
}

/// IDF's tusb_msc example with its SD card storage on the S3: both blocks at once, the card
/// exposed over USB mass storage, a FAT32 file written and read back by the host.
#[test] #[ignore = "set S3_TUSB_MSC_SD_DIR=/path/to/tusb_msc (IDF v5.5.4, CONFIG_EXAMPLE_STORAGE_MEDIA_SDMMC=y, built for esp32s3); needs the ESP32-S3 mask ROM ELF"]
fn external_s3_usb_msc_sd() {
    let card = tmp("usbmsc-s3.img");
    sd_image::fat32(&card, 64 << 20, 512, "").unwrap();
    let r = s3_example("S3_TUSB_MSC_SD_DIR", "tusb_msc", "4", &["--sd-rw", card.to_str().unwrap(), "--usb-host", "examples/usb-sd-s3/msc-sd.txt", "--max-seconds", "2"]);
    let host = usb_host_log(&r);
    for line in ["port reset: Full speed", "device 303a:4002", "interface 0: class 08/06/50, endpoints 01 (64 bytes) 81 (64 bytes)",
                 "READ CAPACITY: 131072 blocks of 512 bytes", "fat-read FILE0001.BIN: 262144 bytes", "matches what was written", "verify 16 blocks at 131056: all a5", "script done"] {
        assert!(host.contains(line), "missing {line:?} in the host's log:\n{host}");
    }
    let files = sd_image::Volume::open(&card).unwrap().root_files();
    assert_eq!(files.iter().map(|f| f.0.as_str()).collect::<Vec<_>>(), ["FILE0001.BIN"]);
    assert!(files[0].1 == esp_soc::usb_host::fat32::file_bytes("FILE0001.BIN", 1 << 18), "the file on the card is the one the host wrote");
}

/// The WiFi station (`examples/c6-wifi-station`, built with ESP-IDF 5.5.4 for each chip with the
/// emulator's default network and no display, `sdkconfig.ci.defaults`): the unmodified WiFi
/// library scans, finds the virtual access point, joins it through the WPA2 four-way handshake,
/// takes a DHCP lease and gets five of five gateway pings answered. The station's own lines are
/// the same on every chip and are what the board prints against a real network; the console and
/// the instruction count pin the run bit for bit, and the end-of-run counts pin the radio traffic
/// and the interrupts (on the C3 and C6 the instruction count is the cycle count, so a change in
/// the WiFi model's timing shows only in the interrupt count). This is the bar for changes to the
/// WiFi model.
fn wifi_station(chip: &str, bin: &str, rom_name: &str, extra: &[&str]) {
    let rom = rom(rom_name);
    let mut args = vec!["--rom", rom.to_str().unwrap(), "--boot", "rom", "--flash-mb", "4", "--console", "usb", "--no-dump"];
    let (bl, pt, app) = (format!("{FW}/{chip}-wifi-bootloader.bin"), format!("{FW}/{chip}-wifi-ptable.bin"), format!("{FW}/{chip}-wifi_station.bin"));
    args.extend(["--bootloader", &bl, "--ptable", &pt, "--app", &app, "--wifi", "ssid=esp32sim,psk=esp32sim-pass", "--net", "none", "--max-seconds", "14"]);
    args.extend(extra);
    let r = run(bin, &args);
    assert!(!r.stdout.contains("Guru Meditation") && !r.stdout.contains("assert failed"), "the app panicked:\n{}", r.stdout);
    let station: String = r.stdout.lines().filter_map(|l| l.split_once("station: ").map(|(_, rest)| rest.trim_end_matches("\u{1b}[0m"))).map(|l| format!("{l}\n")).collect();
    assert!(station.contains("GOT_IP ip=10.0.2.15") && station.contains("PING done sent=5 received=5"), "the station did not get through:\n{}\n{}", station, r.stderr);
    expect_text(&format!("wifi-station-{chip}.station.txt"), &station);
    expect_text(&format!("wifi-station-{chip}.console.txt"), &r.stdout);
    let events = r.stderr.lines().find(|l| l.starts_with("[emu] stop:")).and_then(|l| l.rsplit_once("); ")).map_or("", |(_, e)| e);
    let report: String = std::iter::once(events).chain(r.stderr.lines().filter(|l| l.starts_with("[emu] wifi:") || l.starts_with("[emu] net:"))).map(|l| format!("{l}\n")).collect();
    expect_text(&format!("wifi-station-{chip}.report.txt"), &report);
    expect_u64(&format!("wifi-station-{chip}.insns"), r.insns);
}

#[test] #[ignore = "needs the ESP32-S3 mask ROM ELF"]
fn wifi_station_s3() { wifi_station("s3", BIN, "esp32s3_rev0", &["--board", "none"]); }

#[test] #[ignore = "needs the ESP32-C3 mask ROM ELF"]
fn wifi_station_c3() { wifi_station("c3", BIN_C3, "esp32c3_rev3", &[]); }

/// The committed image, no ELF and no stub: the PHY blob's baseband calibration (`bb_init`) runs
/// to completion against the modelled baseband status fields (docs/esp32c6.md, #203).
#[test] #[ignore = "needs the ESP32-C6 mask ROM ELF"]
fn wifi_station_c6() { wifi_station("c6", BIN_C6, "esp32c6_rev0", &[]); }

/// The guest controller owns the advertising schedule and handles every END IRQ.
#[test] #[ignore = "needs the ESP32-C3 mask ROM ELF fetched by CI"]
fn ble_advertiser_c3() {
    let rom = rom("esp32c3_rev3");
    let r = run(BIN_C3, &["--rom", rom.to_str().unwrap(), "--boot", "rom", "--flash-mb", "4", "--no-dump",
        "--bootloader", &format!("{FW}/c3-ble-bootloader.bin"), "--ptable", &format!("{FW}/c3-ble-ptable.bin"),
        "--app", &format!("{FW}/c3-ble-advertiser.bin"), "--ble", "full", "--ble-observe", "--max-seconds", "2"]);
    assert!(r.stdout.contains("advertiser: STARTED"), "{}", r.stdout);
    assert!(!r.stdout.contains("assert") && !r.stderr.contains("[ble-error]"), "{}\n{}", r.stdout, r.stderr);
    assert!(r.stderr.contains("0 exceptions"), "{}", r.stderr);
    let packets: Vec<_> = r.stderr.lines().filter(|line| line.starts_with("[ble-air]")).collect();
    assert!(packets.len() >= 51 && packets.len().is_multiple_of(3), "must wrap the 16-entry event table");
    for event in packets.as_chunks::<3>().0 {
        for (line, channel) in event.iter().zip([37, 38, 39]) {
            assert!(line.contains(&format!("channel={channel} type=ADV_SCAN_IND")), "{line}");
            assert!(line.contains("name=\"esp32sim\"") && line.contains("service=180f"), "{line}");
        }
    }
    expect_text("ble-advertiser-c3.console.txt", &r.stdout);
    let events = r.stderr.lines().find(|l| l.starts_with("[emu] stop:")).and_then(|l| l.rsplit_once("); ")).map_or("", |(_, e)| e);
    let report: String = std::iter::once(events).chain(r.stderr.lines().filter(|l| l.starts_with("  core") || l.starts_with("[ble-config]")))
        .map(|l| format!("{l}\n")).collect();
    expect_text("ble-advertiser-c3.report.txt", &report);
    expect_text("ble-advertiser-c3.observer.txt", &(packets.join("\n") + "\n"));
    expect_u64("ble-advertiser-c3.insns", r.insns);
}


fn crypto_tls(chip: &str, bin: &str, rom_name: &str) {
    let rom = rom(rom_name);
    let r = run(bin, &["--rom", rom.to_str().unwrap(), "--boot", "rom", "--flash-mb", "4", "--no-dump",
        "--bootloader", &format!("{FW}/{chip}-crypto-tls-bootloader.bin"),
        "--ptable", &format!("{FW}/{chip}-crypto-tls-ptable.bin"), "--app", &format!("{FW}/{chip}-crypto-tls.bin"),
        "--wifi", "ssid=esp32sim,psk=esp32sim-pass", "--net", "none", "--max-seconds", "10"]);
    assert!(r.stdout.contains("TLS GOT_IP 10.0.2.15"), "{}", r.stdout);
    assert!(r.stdout.contains("TLS PASS TLSv1.2 TLS-ECDHE-PSK-WITH-AES-128-CBC-SHA256 bidirectional=256"), "{}", r.stdout);
    assert!(!r.stdout.contains("FAIL") && !r.stdout.contains("assert") && r.stderr.contains("0 exceptions"), "{}\n{}", r.stdout, r.stderr);
    expect_text(&format!("crypto-tls-{chip}.console.txt"), &r.stdout);
    let events = r.stderr.lines().find(|l| l.starts_with("[emu] stop:")).and_then(|l| l.rsplit_once("); ")).map_or("", |(_, e)| e);
    let report: String = std::iter::once(events).chain(r.stderr.lines().filter(|l| l.starts_with("  core") || l.starts_with("[emu] wifi:") || l.starts_with("[emu] net:")))
        .map(|l| format!("{l}\n")).collect();
    expect_text(&format!("crypto-tls-{chip}.report.txt"), &report);
}

#[test] #[ignore = "needs the ESP32-C3 mask ROM ELF fetched by CI"]
fn crypto_tls_c3() { crypto_tls("c3", BIN_C3, "esp32c3_rev3"); }

#[test] #[ignore = "needs the ESP32-C6 mask ROM ELF fetched by CI"]
fn crypto_tls_c6() { crypto_tls("c6", BIN_C6, "esp32c6_rev0"); }
/// The stock countdown includes 10 through 0: eleven one-second delays per reset.
#[test]
#[ignore = "needs the ESP32 ECO3 mask ROM ELF"]
fn classic_reset_clock_and_flash_size() {
    let rom = rom("esp32_rev300");
    let r = run(BIN, &["--chip", "esp32", "--rom", rom.to_str().unwrap(), "--board", "esp32dev", "--boot", "rom", "--no-dump", "--console", "uart0", "--flash-mb", "16",
        "--bootloader", &format!("{FW}/classic-hello-bootloader.bin"), "--ptable", &format!("{FW}/classic-hello-ptable.bin"), "--app", &format!("{FW}/classic-hello_world.bin"), "--max-seconds", "25"]);
    let resets: Vec<f64> = r.stderr.lines().filter_map(|l| l.strip_prefix("[emu] chip reset at t="))
        .map(|s| s.split_once('s').unwrap().0.parse().unwrap()).collect();
    assert_eq!(resets.len(), 2, "{}", r.stderr);
    for interval in [resets[0], resets[1] - resets[0]] { assert!((11.0..11.1).contains(&interval), "{resets:?}"); }
    assert_eq!(r.stdout.matches("Detected size(16384k)").count(), 3, "{}", r.stdout);
    assert!(!r.stdout.contains("Detected size(8192k)"));
    assert_eq!(r.stdout.matches("Restarting now.").count(), 2);
    assert!(r.stderr.contains("[emu] stop: Halted"), "{}", r.stderr);
    assert!(!r.stdout.contains("ESP_ERR_FLASH_SIZE_NOT_MATCH"), "{}", r.stdout);
}

/// The guest as a WiFi access point (`examples/wifi-softap`, built with ESP-IDF 5.5.4 for the
/// classic ESP32): the virtual station of `--wifi-sta` follows its beacons, joins it through the
/// WPA2 four-way handshake as the supplicant, and takes a lease from the guest's own DHCP server.
/// The firmware's lines say so from its side (`JOINED`, `LEASED`); the console and the instruction
/// count pin the run bit for bit, and the end-of-run lines the radio traffic.
#[test]
#[ignore = "needs the ESP32 ECO3 mask ROM ELF"]
fn wifi_softap_classic() {
    let rom = rom("esp32_rev300");
    let r = run(BIN, &["--chip", "esp32", "--rom", rom.to_str().unwrap(), "--board", "esp32dev", "--boot", "rom", "--no-dump", "--console", "uart0",
        "--bootloader", &format!("{FW}/classic-softap-bootloader.bin"), "--ptable", &format!("{FW}/classic-softap-ptable.bin"), "--app", &format!("{FW}/classic-wifi_softap.bin"),
        "--wifi-sta", "ssid=esp32sim-ap,psk=esp32sim-pass", "--max-seconds", "6"]);
    assert!(!r.stdout.contains("Guru Meditation") && !r.stdout.contains("assert failed"), "the app panicked:\n{}", r.stdout);
    let softap: String = r.stdout.lines().filter_map(|l| l.split_once("softap: ").map(|(_, rest)| rest)).map(|l| format!("{l}\n")).collect();
    assert!(softap.contains("JOINED mac=02:53:54:41:00:01 aid=1") && softap.contains("LEASED ip=192.168.4.2"), "the station did not get through:\n{}\n{}", softap, r.stderr);
    expect_text("wifi-softap-classic.softap.txt", &softap);
    expect_text("wifi-softap-classic.console.txt", &r.stdout);
    let events = r.stderr.lines().find(|l| l.starts_with("[emu] stop:")).and_then(|l| l.rsplit_once("); ")).map_or("", |(_, e)| e);
    let report: String = std::iter::once(events).chain(r.stderr.lines().filter(|l| l.starts_with("[emu] wifi")))
        .map(|l| format!("{l}\n")).collect();
    expect_text("wifi-softap-classic.report.txt", &report);
    expect_u64("wifi-softap-classic.insns", r.insns);
}

/// The same access point on the S3, C3 and C6 (`examples/wifi-softap` built with ESP-IDF 5.5.4 for
/// each, `{chip}-softap-*`, `{chip}-wifi_softap.bin`): the virtual station joins through the WPA2
/// four-way handshake and takes a lease from the guest's DHCP server; the console on USB
/// Serial/JTAG, as for the station goldens. The firmware's lines, the console, the radio counts
/// and the instruction count are pinned.
fn wifi_softap(chip: &str, bin: &str, rom_name: &str, extra: &[&str]) {
    let rom = rom(rom_name);
    let (bl, pt, app) = (format!("{FW}/{chip}-softap-bootloader.bin"), format!("{FW}/{chip}-softap-ptable.bin"), format!("{FW}/{chip}-wifi_softap.bin"));
    let mut args = vec!["--rom", rom.to_str().unwrap(), "--boot", "rom", "--flash-mb", "4", "--console", "usb", "--no-dump",
        "--bootloader", &bl, "--ptable", &pt, "--app", &app, "--wifi-sta", "ssid=esp32sim-ap,psk=esp32sim-pass", "--max-seconds", "6"];
    args.extend(extra);
    let r = run(bin, &args);
    assert!(!r.stdout.contains("Guru Meditation") && !r.stdout.contains("assert failed"), "the app panicked:\n{}", r.stdout);
    let softap: String = r.stdout.lines().filter_map(|l| l.split_once("softap: ").map(|(_, rest)| rest)).map(|l| format!("{l}\n")).collect();
    assert!(softap.contains("JOINED mac=02:53:54:41:00:01 aid=1") && softap.contains("LEASED ip=192.168.4.2"), "the station did not get through:\n{}\n{}", softap, r.stderr);
    expect_text(&format!("wifi-softap-{chip}.softap.txt"), &softap);
    expect_text(&format!("wifi-softap-{chip}.console.txt"), &r.stdout);
    let events = r.stderr.lines().find(|l| l.starts_with("[emu] stop:")).and_then(|l| l.rsplit_once("); ")).map_or("", |(_, e)| e);
    let report: String = std::iter::once(events).chain(r.stderr.lines().filter(|l| l.starts_with("[emu] wifi")))
        .map(|l| format!("{l}\n")).collect();
    expect_text(&format!("wifi-softap-{chip}.report.txt"), &report);
    expect_u64(&format!("wifi-softap-{chip}.insns"), r.insns);
}

#[test] #[ignore = "needs the ESP32-S3 mask ROM ELF"]
fn wifi_softap_s3() { wifi_softap("s3", BIN, "esp32s3_rev0", &["--board", "none"]); }

#[test] #[ignore = "needs the ESP32-C3 mask ROM ELF"]
fn wifi_softap_c3() { wifi_softap("c3", BIN_C3, "esp32c3_rev3", &[]); }

#[test] #[ignore = "needs the ESP32-C6 mask ROM ELF"]
fn wifi_softap_c6() { wifi_softap("c6", BIN_C6, "esp32c6_rev0", &[]); }

/// The guest as an access point and a station at once (`examples/wifi-apsta`, ESP-IDF 5.5.4,
/// `{chip}-wifi_apsta.bin` with `wifi-softap`'s bootloader and partition table, which it builds
/// byte for byte): `--wifi-sta`'s virtual station joins the guest's access point through the WPA2
/// handshake and takes a lease from its DHCP server, while the guest's station joins `--wifi`'s
/// access point, takes a lease from the virtual network and has its gateway answer five pings.
/// The firmware's lines say so from both sides; the console, the radio counts of both and the
/// instruction count are pinned.
fn wifi_apsta(chip: &str, bin: &str, rom_name: &str, args: &[&str]) {
    let rom = rom(rom_name);
    let (bl, pt, app) = (format!("{FW}/{chip}-softap-bootloader.bin"), format!("{FW}/{chip}-softap-ptable.bin"), format!("{FW}/{chip}-wifi_apsta.bin"));
    let mut all = vec!["--rom", rom.to_str().unwrap(), "--boot", "rom", "--no-dump", "--bootloader", &bl, "--ptable", &pt, "--app", &app,
        "--wifi", "ssid=esp32sim,psk=esp32sim-pass", "--wifi-sta", "ssid=esp32sim-ap,psk=esp32sim-pass", "--max-seconds", "10"];
    all.extend(args);
    let r = run(bin, &all);
    assert!(!r.stdout.contains("Guru Meditation") && !r.stdout.contains("assert failed"), "the app panicked:\n{}", r.stdout);
    let apsta: String = r.stdout.lines().filter_map(|l| l.split_once("apsta: ").map(|(_, rest)| rest.trim_end_matches("\u{1b}[0m"))).map(|l| format!("{l}\n")).collect();
    for want in ["JOINED mac=02:53:54:41:00:01 aid=1", "LEASED ip=192.168.4.2", "UPLINK GOT_IP ip=10.0.2.15", "PING done sent=5 received=5"] {
        assert!(apsta.contains(want), "no {want}:\n{}\n{}", apsta, r.stderr);
    }
    expect_text(&format!("wifi-apsta-{chip}.apsta.txt"), &apsta);
    expect_text(&format!("wifi-apsta-{chip}.console.txt"), &r.stdout);
    let events = r.stderr.lines().find(|l| l.starts_with("[emu] stop:")).and_then(|l| l.rsplit_once("); ")).map_or("", |(_, e)| e);
    let report: String = std::iter::once(events).chain(r.stderr.lines().filter(|l| l.starts_with("[emu] wifi") || l.starts_with("[emu] net:")))
        .map(|l| format!("{l}\n")).collect();
    expect_text(&format!("wifi-apsta-{chip}.report.txt"), &report);
    expect_u64(&format!("wifi-apsta-{chip}.insns"), r.insns);
}

#[test] #[ignore = "needs the ESP32 ECO3 mask ROM ELF"]
fn wifi_apsta_classic() { wifi_apsta("classic", BIN, "esp32_rev300", &["--chip", "esp32", "--board", "esp32dev", "--console", "uart0"]); }

#[test] #[ignore = "needs the ESP32-S3 mask ROM ELF"]
fn wifi_apsta_s3() { wifi_apsta("s3", BIN, "esp32s3_rev0", &["--flash-mb", "4", "--console", "usb", "--board", "none"]); }

#[test] #[ignore = "needs the ESP32-C3 mask ROM ELF"]
fn wifi_apsta_c3() { wifi_apsta("c3", BIN_C3, "esp32c3_rev3", &["--flash-mb", "4", "--console", "usb"]); }

#[test] #[ignore = "needs the ESP32-C6 mask ROM ELF"]
fn wifi_apsta_c6() { wifi_apsta("c6", BIN_C6, "esp32c6_rev0", &["--flash-mb", "4", "--console", "usb"]); }

/// Classic ECO3 ROM, stock IDF bootloader and hello_world application.
#[test]
#[ignore = "needs the ESP32 ECO3 mask ROM ELF"]
fn hello_world_classic() {
    let rom = rom("esp32_rev300");
    let r = run(BIN, &["--chip", "esp32", "--rom", rom.to_str().unwrap(), "--board", "esp32dev", "--boot", "rom", "--no-dump", "--console", "uart0",
        "--bootloader", &format!("{FW}/classic-hello-bootloader.bin"), "--ptable", &format!("{FW}/classic-hello-ptable.bin"), "--app", &format!("{FW}/classic-hello_world.bin"), "--max-seconds", "3"]);
    for text in ["ets Jul 29 2019", "2nd stage bootloader", "Hello world!"] { assert!(r.stdout.contains(text), "missing {text}: {}", r.stdout); }
    expect_text("hello-classic.console.txt", &r.stdout);
    let events = r.stderr.lines().find(|l| l.starts_with("[emu] stop:")).and_then(|l| l.rsplit_once("); ")).map_or("", |(_, e)| e);
    let report: String = std::iter::once(events).chain(r.stderr.lines().filter(|l| l.starts_with("  core")))
        .map(|l| format!("{l}\n")).collect();
    expect_text("hello-classic.report.txt", &report);
}
