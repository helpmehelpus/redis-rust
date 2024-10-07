mod ping;
mod echo;
mod command;
mod set;
mod get;
mod config_get;
mod keys;
mod info;

pub use ping::Ping;
pub use echo::Echo;
pub use set::Set;
pub use get::Get;
pub use config_get::ConfigGet;
pub use keys::Keys;
pub use info::Info;

#[derive(Debug)]
pub enum Cmd {
    Ping(Ping),
    Echo(Echo),
    Set(Set),
    Get(Get),
    ConfigGet(ConfigGet),
    Keys(Keys),
    Info(Info)
}