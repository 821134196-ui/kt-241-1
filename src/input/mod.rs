use serde::{Deserialize, Serialize};

pub mod stdin_source;
pub mod file_source;
pub mod tail_source;
pub mod detect;

pub use stdin_source::StdinSource;
pub use file_source::FileSource;
pub use tail_source::TailSource;
pub use detect::{FormatDetector, LogFormat};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum InputType {
    Stdin,
    File(String),
    Directory(String),
    Tail(String),
}

impl Default for InputType {
    fn default() -> Self {
        InputType::Stdin
    }
}
