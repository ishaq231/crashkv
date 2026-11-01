
use std::io;

pub type Result<T> = std::result::Result<T, io::Error>;

pub trait Storage {
    fn append(&mut self, name: &str, data: &[u8]) -> Result<()>;
    fn sync(&mut self, name: &str) -> Result<()>;
    fn read(&self, name: &str) -> Result<Vec<u8>>;
}