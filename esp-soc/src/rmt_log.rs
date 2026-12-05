//! Raw RMT transmissions as they left the pins, for a host that decodes pulse timings itself
//! (an OOK radio such as a 433 MHz shock collar transmitter, an IR remote). The board model only
//! sees WS2812 bits (`BoardModel::rmt_frame`); this keeps the durations and levels.

use std::collections::VecDeque;

/// One transmission on one pin. Each symbol is the RMT word: duration0 in bits 0..15, level0 in
/// bit 15, duration1 in bits 16..31, level1 in bit 31; durations count ticks of `tick_ps`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RmtCapture {
    pub seq: u64,
    pub pin: u8,
    /// One RMT tick in picoseconds, from the clock source, the group prescaler and the channel divider.
    pub tick_ps: u64,
    pub symbols: Vec<u32>,
}

/// The most recent `RmtLog::CAP` transmissions, numbered in order.
#[derive(Default)]
pub struct RmtLog { frames: VecDeque<RmtCapture>, next: u64 }

impl RmtLog {
    pub const CAP: usize = 64;
    pub fn push(&mut self, pin: u8, tick_ps: u64, symbols: Vec<u32>) {
        if self.frames.len() == Self::CAP { self.frames.pop_front(); }
        self.frames.push_back(RmtCapture { seq: self.next, pin, tick_ps, symbols });
        self.next += 1;
    }
    /// The number the next transmission will get: a reader that has seen everything holds this.
    pub fn next_seq(&self) -> u64 { self.next }
    /// Transmissions numbered `seq` or later that are still kept.
    pub fn since(&self, seq: u64) -> impl Iterator<Item = &RmtCapture> { self.frames.iter().filter(move |f| f.seq >= seq) }
}

/// The ESP32-S3 / C3 / C6 RMT tick: `RMT_SYS_CONF_REG` selects the source clock (1 APB 80 MHz,
/// 2 RC_FAST 17.5 MHz, 3 XTAL 40 MHz; 0 read as APB) and the fractional group prescaler
/// `DIV_NUM + 1 + A / B`; `div` is the channel's divider.
pub fn s3_tick_ps(sys_conf: u32, div: u32) -> u64 {
    let src_hz = match (sys_conf >> 24) & 3 { 2 => 17_500_000.0, 3 => 40_000_000.0, _ => 80_000_000.0 };
    let (num, a, b) = ((sys_conf >> 4) & 0xff, (sys_conf >> 12) & 0x3f, (sys_conf >> 18) & 0x3f);
    let prescale = f64::from(num + 1) + if b != 0 { f64::from(a) / f64::from(b) } else { 0.0 };
    (1e12 * prescale * f64::from(div.max(1)) / src_hz).round() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_follow_the_source_prescaler_and_divider() {
        assert_eq!(s3_tick_ps(0, 80), 1_000_000, "power-on: APB, no prescale, divider 80 is 1 us");
        assert_eq!(s3_tick_ps((1 << 24) | (1 << 4), 4), 100_000, "APB / 2 / 4 is 100 ns");
        assert_eq!(s3_tick_ps(3 << 24, 40), 1_000_000, "XTAL / 40 is 1 us");
    }

    #[test]
    fn the_log_is_bounded_and_numbered() {
        let mut log = RmtLog::default();
        for i in 0..RmtLog::CAP as u32 + 5 { log.push(1, 1_000_000, vec![i]); }
        assert_eq!(log.next_seq(), RmtLog::CAP as u64 + 5);
        assert_eq!(log.since(0).count(), RmtLog::CAP);
        assert_eq!(log.since(RmtLog::CAP as u64 + 3).map(|f| f.symbols[0]).collect::<Vec<_>>(), [RmtLog::CAP as u32 + 3, RmtLog::CAP as u32 + 4]);
    }
}
