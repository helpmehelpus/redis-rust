mod ping;
mod echo;
mod command;

pub use ping::Ping;
pub use echo::Echo;
pub use command::Command;

#[derive(Debug)]
pub enum Cmd {
    Command(Command),
    Ping(Ping),
    Echo(Echo)
}