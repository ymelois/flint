mod compression_handler;
mod encryption_handler;
mod legacy_handler;
mod passthrough;
mod stage_handler;
mod status_handler;

pub use self::compression_handler::compression_handler;
pub use self::encryption_handler::encryption_handler;
pub use self::legacy_handler::legacy_handler;
pub use self::passthrough::passthrough;
pub use self::stage_handler::stage_handler;
pub use self::status_handler::status_handler;

pub enum Status {
    Pass,
    Continue,
    Break,
}
