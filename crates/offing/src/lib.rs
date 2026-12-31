//! Offing Rust port scaffold.

pub mod differential;
pub mod port;
pub mod replay_data;
pub mod types;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Unimplemented {
    pub module: &'static str,
    pub function: &'static str,
}

impl std::fmt::Display for Unimplemented {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "{}: {} is still a stub",
            self.module, self.function
        )
    }
}

impl std::error::Error for Unimplemented {}

pub type StubResult<T> = Result<T, Unimplemented>;

fn stub<T>(module: &'static str, function: &'static str) -> StubResult<T> {
    Err(Unimplemented { module, function })
}
