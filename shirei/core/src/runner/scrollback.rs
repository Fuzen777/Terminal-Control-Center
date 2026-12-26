//! A run's output as it came, kept so a terminal attached later (after the window was hidden) can replay it.

use std::collections::VecDeque;

/// How much output a run keeps: past this, its oldest bytes go.
pub const SCROLLBACK_CAPACITY: usize = 4 * 1024 * 1024;

/// The last bytes a run wrote, up to a capacity.
#[derive(Debug)]
pub struct Scrollback {
    bytes: VecDeque<u8>,
    capacity: usize,
}

impl Default for Scrollback {
    fn default() -> Self {
        Self::with_capacity(SCROLLBACK_CAPACITY)
    }
}

impl Scrollback {
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            bytes: VecDeque::new(),
            capacity,
        }
    }

    /// Adds `bytes` at the end, dropping the oldest bytes past the capacity.
    pub fn push(&mut self, bytes: &[u8]) {
        let kept = &bytes[bytes.len().saturating_sub(self.capacity)..];
        let overflow = (self.bytes.len() + kept.len()).saturating_sub(self.capacity);
        self.bytes.drain(..overflow);
        self.bytes.extend(kept);
    }

    /// Everything kept, oldest first.
    pub fn contents(&self) -> Vec<u8> {
        self.bytes.iter().copied().collect()
    }

    pub fn clear(&mut self) {
        self.bytes.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_everything_under_the_capacity() {
        let mut scrollback = Scrollback::with_capacity(8);
        scrollback.push(b"abc");
        scrollback.push(b"def");
        assert_eq!(scrollback.contents(), b"abcdef");
    }

    #[test]
    fn drops_the_oldest_bytes_past_the_capacity() {
        let mut scrollback = Scrollback::with_capacity(8);
        scrollback.push(b"abcdef");
        scrollback.push(b"ghij");
        assert_eq!(scrollback.contents(), b"cdefghij");
    }

    #[test]
    fn a_push_larger_than_the_capacity_keeps_its_end() {
        let mut scrollback = Scrollback::with_capacity(4);
        scrollback.push(b"ab");
        scrollback.push(b"0123456789");
        assert_eq!(scrollback.contents(), b"6789");
    }

    #[test]
    fn the_default_capacity_holds() {
        let mut scrollback = Scrollback::default();
        let chunk = vec![b'x'; 1024 * 1024];
        for _ in 0..5 {
            scrollback.push(&chunk);
        }
        assert_eq!(scrollback.contents().len(), SCROLLBACK_CAPACITY);
    }
}
