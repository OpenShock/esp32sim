//! Boards around the ESP32-S3. The SoC model emits generic events (GPIO edges, RMT symbol
//! streams, SPI bytes, LCD_CAM frames, I2S samples); a `BoardModel` interprets them as the
//! devices wired to the pins. The device models live in `esp_soc::devices`; a bare module with
//! devices wired by `--device` is `esp_soc::board::ConfigurableBoard` (`--board custom`).
//!
//! - `NoBoard`: a bare module, nothing on the pins (any ESP32-S3 firmware, console only)
//! - `openshock::OpenShockBoard`: the S3 boards OpenShock firmware targets (`openshock::BOARDS`)
pub mod openshock;

pub use esp_soc::board::{Board, BoardEdge, BoardModel, NoBoard, VirtualCycle};

/// Board by name: `none` (alias `bare`), the bare module, or one of `openshock::BOARDS`.
pub fn make_board(name: &str) -> Option<Board> {
    match name {
        "none" | "bare" => Some(Box::new(NoBoard)),
        _ => openshock::BOARDS.iter().find(|p| p.name == name).map(|p| Box::new(openshock::OpenShockBoard::new(p)) as Board),
    }
}
