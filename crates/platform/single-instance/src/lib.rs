/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:27.615201
+ Revised: 	2026/12/10 12:52:41.388251
*/

//! One running copy per user. The first holds a lock file and listens on a loopback port; a later
//! launch finds the lock taken and asks the first to show its window.

mod listener;

use std::fs::{File, TryLockError};
use std::io::{self, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub use listener::{Listener, Unheard};

const SHOW: &[u8] = b"show\n";
/// How long the other copy may take to take or say something.
const TIMEOUT: Duration = Duration::from_secs(3);

/// The lock, held until dropped.
pub struct Instance {
    _lock: File,
    port_file: PathBuf,
}

/// What starting found.
pub enum Start {
    First(Instance),
    /// Another copy runs already.
    Another,
}

impl Instance {
    /// Takes the lock at `lock_file`, unless another copy holds it.
    pub fn acquire(lock_file: &Path) -> io::Result<Start> {
        if let Some(folder) = lock_file.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let file = File::options().create(true).truncate(false).write(true).open(lock_file)?;
        match file.try_lock() {
            Ok(()) => {
                let port_file = port_file(lock_file);
                // Holding the lock, any port file is a crashed copy's: a later launch mustn't call its port.
                match std::fs::remove_file(&port_file) {
                    Ok(()) => tracing::info!(target: "claudemeter::single_instance", "an old copy's port file removed"),
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                    Err(error) => {
                        tracing::warn!(target: "claudemeter::single_instance", %error, "an old copy's port file wasn't removed")
                    }
                }
                Ok(Start::First(Self { _lock: file, port_file }))
            }
            Err(TryLockError::WouldBlock) => Ok(Start::Another),
            Err(TryLockError::Error(error)) => Err(error),
        }
    }

    /// Runs `on_show` (on the listener's thread) whenever a later launch asks for the window. The
    /// listener takes the lock with it: its port goes before the lock does. One that can't start
    /// still hands the lock back, to be held all the same.
    pub fn listen(self, on_show: impl Fn() + Send + 'static) -> Result<Listener, Unheard> {
        Listener::start(self, on_show)
    }
}

/// Asks the copy holding `lock_file` to show its window.
pub fn ask_to_show(lock_file: &Path) -> io::Result<()> {
    let text = std::fs::read_to_string(port_file(lock_file))?;
    let port: u16 = text.trim().parse().map_err(|_| io::Error::from(io::ErrorKind::InvalidData))?;
    let mut stream = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port).into(), TIMEOUT)?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    stream.write_all(SHOW)
}

fn port_file(lock_file: &Path) -> PathBuf {
    lock_file.with_extension("port")
}

#[cfg(test)]
mod tests;
