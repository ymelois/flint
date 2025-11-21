mod custom_status;
mod handle_compression;
mod handle_encryption;
mod handle_stage;
mod passthrough;

pub use self::custom_status::custom_status;
pub use self::handle_compression::handle_compression;
pub use self::handle_encryption::handle_encryption;
pub use self::handle_stage::handle_stage;
pub use self::passthrough::passthrough;

pub enum Status {
    Pass,
    Continue,
    Break,
}
