# Boards

A board is anything implementing `esp_soc::BoardModel` (re-exported as `esp32s3::board::BoardModel`;
the C6's boards live in `esp32c6::board`):

```rust
pub trait BoardModel {
    fn name(&self) -> &'static str;
    fn gpio_changes(&mut self, changes: &[(u8, bool)]) {}      // output edges, in order
    fn gpio_output_at(&mut self, cycle: VirtualCycle, changes: &[(u8, bool)], enabled: u64, output: u64) {}
    fn uses_spi_pins(&self) -> bool                          // opt in to route decoding
    fn spi_transfer_pins(&mut self, host: u8, pins: SpiPins, tx: &[u8], rx_len: usize) -> Vec<u8>
    fn rmt_frame(&mut self, pin: u8, bits: &[bool]) {}       // a decoded RMT transmission
    fn spi_transfer(&mut self, host: u8, tx: &[u8], rx_len: usize) -> Vec<u8>
    fn uses_uart_pins(&self) -> bool                         // opt in to UART routes and polling
    fn uart_tx(&mut self, cycle: VirtualCycle, route: UartRoute, byte: u8) {}
    fn uart_rx(&mut self, cycle: VirtualCycle) -> Vec<UartInput>
    fn i2c_devices(&mut self) -> Vec<(u8, u8, Box<dyn I2cDevice>)> // (bus, address, device)
    fn display(&self) -> Option<(u32, u32, Vec<u16>, u64)>    // for the UI/PNG: w, h, RGB565, change counter
    fn leds(&self) -> Option<(&[[u8; 3]], u64)>               // LED ring/strip colours, change counter
    fn touch(&mut self, x: u16, y: u16, down: bool) {}
    fn touch_at(&mut self, _cycle: VirtualCycle, x: u16, y: u16, down: bool) {
        self.touch(x, y, down);                                // default for untimed boards
    }
    fn uses_gpio_edges(&self) -> bool                         // false for boards without timed GPIO input
    fn next_deadline(&self) -> Option<VirtualCycle>           // next autonomous board transition
    fn advance_to(&mut self, cycle: VirtualCycle)                    // advance through due transitions
    fn take_edges(&mut self) -> Vec<BoardEdge>                // timestamped GPIO input edges
    fn input_levels(&self) -> Vec<(u8, bool)>                  // current board-driven input levels
    fn named_pin(&self, name: &str) -> Option<u8>           // `btn1`, `sw`... for scripts and the UI
    fn encoder(&self) -> Option<(u8, u8)>                    // rotary encoder CLK/DT, for `knob`
    fn report(&self) -> String                               // end-of-run statistics
    fn set_camera_picture(&mut self, p: Picture) {}
    fn camera_frame(&mut self) -> Option<(u32, u32, Arc<Vec<u8>>)>   // YUYV at sensor size
    fn camera_preview(&self, w: u32, h: u32) -> Option<Vec<u8>>       // RGB for the UI
    fn guest_reset(&mut self, cycle: VirtualCycle, cause: u32) {}    // the guest left a chip reset
}
```

`gpio_output_at` includes output-enable changes and emulated bus cycles. Its default calls
`gpio_changes` for level changes. `uses_spi_pins` enables `spi_transfer_pins`, whose `SpiPins`
contains physical SCLK/MOSI/CS masks and a MISO pin. `I2cDevice::pins` optionally binds
a device to (SDA, SCL); fixed devices keep their controller-only behavior.
`esp_soc::pins::ChipPins` decodes GPIO matrix and IO_MUX routes.

After assigning or replacing `bus.board`, call `bus.attach_board_devices()` to
attach devices and refresh cached board capabilities. The board persists across a chip reset;
every chip's reboot path calls `guest_reset` with the reset cause before attaching it again, and
not at power-on. `uses_gpio_edges` defaults
to true; `NoBoard` returns false so C3 skips its deadline and edge callbacks.

The SoC model produces the events; the board interprets them. `make_board(name)` maps the
`--board` argument to an implementation.

## `custom` — bare S3 with the parts you wire on it

Not a board of its own: `--board custom --device SPEC` (repeatable) starts from the SoC with no
preset peripherals and attaches exactly the devices named. Every spec is `BUS:ADDR:MODEL` for I2C
(bus 0 or 1, address 0x08 to 0x77, decimal or `0x` hex), `PIN:LEDS:ws2812`,
`SCLK:MOSI:CS:DC:st7735`, `ili9341`, `ili9486` or `ili9488`, `SCLK:MOSI:CS:RS:nt7534`, or
`HOST:WIDTH:HEIGHT:XOFF:co5300` for a QSPI panel.

Models, and where they answer:

| Model | Bus | Notes |
| --- | --- | --- |
| `ina226` | I2C 0x40 to 0x4f | current and power monitor |
| `amg8833` | I2C 0x68 or 0x69 | 8 × 8 thermal array |
| `max30100` | I2C 0x57 | pulse oximeter and heart-rate sensor |
| `bmp180` | I2C 0x77 | pressure and temperature |
| `ms5611`, `ms5837` | I2C 0x77/0x76 (MS5611), 0x76 (MS5837) | pressure and temperature |
| `bmp280` | I2C 0x76 or 0x77 | pressure and temperature, integer compensation path |
| `bmp388`, `bmp390` | I2C 0x76 or 0x77 | pressure and temperature, floating-point compensation |
| `bmi160` | I2C 0x68 or 0x69 | IMU; follows `--imu-motion` |
| `bma400` | I2C 0x14 or 0x15 | 12-bit accelerometer; follows `--imu-motion` |
| `bmi270` | I2C 0x68 or 0x69 | IMU; follows `--imu-motion` |
| `bmm150` | I2C 0x10 to 0x13 | magnetometer; follows `--imu-motion` |
| `qmc5883l`, `qmc5883p` | I2C 0x0d, 0x2c | magnetometers; follow `--imu-motion` |
| `lis2mdl` | I2C 0x1e | magnetometer; follows `--imu-motion` |
| `lsm303dlhc-accel`, `lsm303dlhc-mag` | I2C 0x19, 0x1E | two dies of the LSM303DLHC; specify each separately; follow `--imu-motion` |
| `aht10` | I2C 0x38 or 0x39 | temperature and humidity; E1 initialises, six-byte frame without a CRC; 0x39 is a breakout's ADR pin pulled high (the manual gives only 0x38) |
| `aht20` | I2C 0x38 | temperature and humidity, CRC-checked frame |
| `aht21` | I2C 0x38 | the AHT20's protocol and frame |
| `tcs34725` | I2C 0x29 | RGBC counts, integration time and gain |
| `max30102` | I2C 0x57 | red/IR optical FIFO, sample rate and LED amplitude; SparkFun's default three-LED setup assumes a MAX30105, so select two LEDs for MAX30102 |
| `htu21d`, `sht21`, `si7021` | I2C 0x40 | temperature and humidity, CRC-checked frame |
| `lsm6ds3` | I2C 0x6A or 0x6B | IMU with a die temperature; follows `--imu-motion` |
| `mpu6500`, `mpu6886`, `mpu9250` | I2C 0x68 or 0x69 | Accelerometer, gyro and die temperature; follows `--imu-motion`. MPU-6886 resets asleep with PWR_MGMT_1 = 0x41 and CONFIG = 0x80 (DS-000193 rev 1.1 §7). MPU-9250 also attaches an AK8963 at 0x0c, reachable with INT_PIN_CFG.BYPASS_EN; its auxiliary master and FIFO are not modelled. Bypass-based compass access works with SparkFun, hideakitai and asukiaaa; bolderflight and InvenSense DMP use the unmodelled auxiliary master. FIFO-based calibration in the SparkFun and hideakitai MPU-9250 libraries fails: the count stays zero, causing integer division by zero or NaN biases. |
| `lis3dh`, `lis2dw12` | I2C 0x18 or 0x19 | Three-axis accelerometers; follow `--imu-motion` |
| `ft5x06` | I2C 0x38 to 0x3E | touch panel points |
| `sh1106` | I2C 0x3C or 0x3D | 128×64 monochrome OLED; the glass shows GDDRAM columns 2..129 |
| `ws2812` | any output pin | addressable strip on an RMT channel |
| `st7735` / `ili9341` | three output pins + D/C | 160×80 / 240×320 panel |
| `ili9486` / `ili9488` | three output pins + D/C | 320×480 panel; SPI uses three-byte RGB666 even if COLMOD 0x55 is requested (ILI9486_SPEC_V001 §7.7.2; ILI9488_IDT_V100_20121128 §4.7.2.2); SPI-to-16-bit front ends are not modelled |
| `nt7534` | three output pins + RS | 128×64 monochrome LCD; the glass shows GDDRAM columns 1..128 |
| `co5300` | GP-SPI host | QSPI panel with its geometry |

Two rules the CLI enforces, because the board has one slot for each: no two devices may share a
(bus, address), and no second panel of a kind (a second `st7735`, `ili9341`, `ili9486`, `ili9488`, `nt7534`, `sh1106` or
`co5300`) — a duplicate used to replace the first silently.

**Software or hardware SPI, on the same wires.** `st7735`, `ili9341`, `ili9486`, `ili9488` and `nt7534` take their
SCLK/MOSI/CS wires toggled by software, or a GP-SPI host routed onto them through the GPIO matrix or
IO_MUX (Adafruit's two-pin hardware-SPI constructors, for one): a transaction
reaches the panel when the host's clock and data land on its SCLK and MOSI and its CS is asserted,
whether the controller drives CS or the sketch does with a GPIO. D/C (RS) is always a GPIO; the bus
delivers its edges before each transaction. Nothing is read back on MISO.
`examples/custom-ili9341-spi` draws on an `ili9341` over SPI2. A strip still needs an RMT channel and
a `co5300` a GP-SPI host in quad mode.

`--imu-motion 1` works on a bare board: the board stores the guest clock, and the sensor model
samples the shared script at `cycle / CPU_HZ`, so a run is deterministic and a driver polling at any
rate sees the same motion. `--buslog FILE` records the GPIO edges, the GP-SPI transactions and the
decoded bytes of each CS pulse; without it nothing is recorded and no `[buslog]` line is printed.

## `none` — bare module

No devices; console only. For stock ESP-IDF projects (`examples/hello_world`).

## Adding a board

The worked example is in [adding.md](adding.md#a-board-a-device-with-things-wired-to-the-chip):
`impl BoardModel` (GPIO edges, RMT frames, SPI transactions, LCD frames in; display, LEDs, camera preview,
named pins, encoder, report out), I2C devices as `I2cDevice`, one arm in `make_board`, a run script
under `examples/<board>/` and a row in this file. The page switches its layout on the `board`
message (`web/run.html`).
