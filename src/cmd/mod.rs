mod ping;
mod echo;
mod command;
mod set;
mod get;

pub use ping::Ping;
pub use echo::Echo;
pub use set::Set;
pub use get::Get;

#[derive(Debug)]
pub enum Cmd {
    Ping(Ping),
    Echo(Echo),
    Set(Set),
    Get(Get)
}