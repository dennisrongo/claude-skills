//! Only one copy of the app runs for each data folder. Another one that starts tells the first what it was started for,
//! and ends.

use std::fs::{File, TryLockError};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::Path;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::{names, platform, storage};

const LOCK: &str = "app.lock";
const ADDRESS: &str = "app.json";
/// The first one may still be starting.
const PATIENCE: Duration = Duration::from_secs(5);
const LONGEST: u64 = 1 << 20;

#[derive(Serialize, Deserialize)]
struct Address {
    port: u16,
    token: String,
}

#[derive(Serialize, Deserialize)]
struct Call {
    token: String,
    args: Vec<String>,
}

pub struct First {
    listener: Option<TcpListener>,
    token: String,
    _lock: Option<File>,
}

fn new_token() -> io::Result<String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(io::Error::other)?;
    Ok(format!("{:032x}", u128::from_ne_bytes(bytes)))
}

/// None when another copy runs already, which then knows about `args`.
pub fn first(dir: &Path, args: &[String]) -> Option<First> {
    let lock = match File::create(dir.join(LOCK)).map(|file| (file.try_lock(), file)) {
        Ok((Ok(()), file)) => Some(file),
        Ok((Err(TryLockError::WouldBlock), _)) => {
            platform::let_others_show();
            if let Err(e) = tell(dir, args) {
                log::error!("{} runs already, and does not answer: {e}", names::NAME);
            }
            return None;
        }
        // Better two of them than none.
        Ok((Err(TryLockError::Error(e)), _)) | Err(e) => {
            log::warn!("nothing keeps a second copy away: {e}");
            None
        }
    };
    let open = || -> io::Result<(TcpListener, String)> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let token = new_token()?;
        let address = Address { port: listener.local_addr()?.port(), token: token.clone() };
        platform::write_private(&dir.join(ADDRESS), &serde_json::to_vec(&address)?)?;
        Ok((listener, token))
    };
    let (listener, token) = match open() {
        Ok((listener, token)) => (Some(listener), token),
        Err(e) => {
            log::error!("another copy can't reach this one: {e}");
            (None, String::new())
        }
    };
    Some(First { listener, token, _lock: lock })
}

fn tell(dir: &Path, args: &[String]) -> io::Result<()> {
    let started = Instant::now();
    loop {
        let call = || -> io::Result<()> {
            let address = storage::load_json::<Address>(&dir.join(ADDRESS)).map_err(io::Error::other)?.ok_or(io::ErrorKind::NotFound)?;
            let mut stream = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, address.port).into(), Duration::from_secs(1))?;
            stream.set_read_timeout(Some(PATIENCE))?;
            let mut line = serde_json::to_vec(&Call { token: address.token, args: args.to_vec() })?;
            line.push(b'\n');
            stream.write_all(&line)?;
            stream.read_exact(&mut [0])
        };
        match call() {
            Err(_) if started.elapsed() < PATIENCE => std::thread::sleep(Duration::from_millis(50)),
            done => return done,
        }
    }
}

impl First {
    /// `hear` gets what another copy was started with.
    pub fn listen(self, hear: impl Fn(Vec<String>) + Send + 'static) {
        std::thread::spawn(move || {
            let First { listener, token, _lock } = self;
            for stream in listener.iter().flat_map(TcpListener::incoming).flatten() {
                match read(&stream, &token) {
                    Ok(Some(args)) => {
                        hear(args);
                        let _ = (&stream).write_all(b"1");
                    }
                    Ok(None) => {}
                    Err(e) => log::info!("another copy hung up: {e}"),
                }
            }
            // The lock ends with this thread, so it stays.
            loop {
                std::thread::park();
            }
        });
    }
}

fn read(stream: &TcpStream, token: &str) -> io::Result<Option<Vec<String>>> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut line = Vec::new();
    BufReader::new(stream.take(LONGEST)).read_until(b'\n', &mut line)?;
    Ok(serde_json::from_slice::<Call>(&line).ok().filter(|call| call.token == token).map(|call| call.args))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_second_copy_tells_the_first_and_ends() {
        let dir = tempfile::tempdir().unwrap();
        let (heard, hears) = std::sync::mpsc::channel();
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        first(dir.path(), &args(&["app"])).unwrap().listen(move |args| heard.send(args).unwrap());
        assert!(first(dir.path(), &args(&["app", "--open", "settings"])).is_none());
        assert_eq!(hears.recv().unwrap(), ["app", "--open", "settings"]);
        // Whoever doesn't know the password is not heard.
        let address = storage::load_json::<Address>(&dir.path().join(ADDRESS)).unwrap().unwrap();
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, address.port)).unwrap();
        stream.write_all(b"{\"token\":\"x\",\"args\":[]}\n").unwrap();
        assert!(stream.read_exact(&mut [0]).is_err() && hears.try_recv().is_err());
        assert!(first(tempfile::tempdir().unwrap().path(), &[]).is_some());
    }
}
