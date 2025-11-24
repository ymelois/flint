mod reader;
mod writer;

pub use reader::FrameReader;
pub use writer::FrameWriter;

#[derive(Debug)]
pub enum Frame<'frame_ref> {
    Ref { data: &'frame_ref [u8] },
    Owned { data: Vec<u8> },
    LegacyRef { data: &'frame_ref [u8] },
    LegacyOwned { data: Vec<u8> },
}

impl<'frame_ref> Frame<'frame_ref> {
    #[must_use]
    pub fn new_ref(data: &'frame_ref [u8]) -> Self {
        Self::Ref {
            data,
        }
    }

    #[must_use]
    pub fn new_owned(data: Vec<u8>) -> Self {
        Self::Owned {
            data,
        }
    }

    #[must_use]
    pub fn is_legacy(&self) -> bool {
        matches!(self, Frame::LegacyRef { .. } | Frame::LegacyOwned { .. })
    }

    #[must_use]
    pub fn data(&self) -> &[u8] {
        match self {
            Frame::Ref {
                data,
            } => data,
            Frame::Owned {
                data,
            } => data.as_slice(),
            Frame::LegacyRef {
                data,
            } => data,
            Frame::LegacyOwned {
                data,
            } => data.as_slice(),
        }
    }
}

impl<'frame_ref> AsRef<Frame<'frame_ref>> for Frame<'frame_ref> {
    fn as_ref(&self) -> &Frame<'frame_ref> { self }
}

impl<'frame_ref> AsMut<Frame<'frame_ref>> for Frame<'frame_ref> {
    fn as_mut(&mut self) -> &mut Frame<'frame_ref> { self }
}
