use std::io::Result;

use tokio::io::AsyncRead;

pub trait AsyncPeek: AsyncRead + Unpin {
    fn peek(&mut self) -> impl Future<Output = Result<u8>>;
}
