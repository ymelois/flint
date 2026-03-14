//! Non-advancing buffer wrapper for speculative reads.

use bytes::Buf;

/// A buffer wrapper that tracks reads without advancing the underlying buffer.
///
/// Call [`PeekBuf::commit`] to advance the inner buffer by the number of bytes
/// read.
pub struct PeekBuf<'buf, B: Buf> {
    /// The underlying buffer.
    inner: &'buf mut B,
    /// Number of bytes read so far.
    consumed: usize,
}

impl<'buf, B: Buf> PeekBuf<'buf, B> {
    /// Create a new `PeekBuf` wrapping the given buffer.
    pub fn new(inner: &'buf mut B) -> Self {
        Self {
            inner,
            consumed: 0,
        }
    }

    /// Returns the number of bytes read from the buffer so far.
    #[must_use]
    pub fn consumed(&self) -> usize { self.consumed }

    /// Advance the inner buffer by the number of bytes read.
    pub fn commit(self) { self.inner.advance(self.consumed); }
}

impl<B: Buf> Buf for PeekBuf<'_, B> {
    fn remaining(&self) -> usize { self.inner.remaining().saturating_sub(self.consumed) }
    fn chunk(&self) -> &[u8] { &self.inner.chunk()[self.consumed..] }
    fn advance(
        &mut self,
        cnt: usize,
    ) {
        self.consumed = self.consumed.saturating_add(cnt);
    }
}
