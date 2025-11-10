mod reader;
mod writer;

pub use reader::FrameReader;
pub use writer::FrameWriter;

#[derive(Debug)]
pub struct Frame {
    pub data: Vec<u8>,
}

impl Frame {
    pub fn new(data: Vec<u8>) -> Self {
        Self {
            data,
        }
    }
}
