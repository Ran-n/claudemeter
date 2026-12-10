/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:27.654015
+ Revised: 	2026/12/10 08:01:55.388732
*/

//! The first copy's ear: one message at a time, a silent caller dropped after a while.

use std::io::{self, Read};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::{Instance, SHOW, TIMEOUT};

const LOG: &str = "claudemeter::single_instance";
/// The pause after a failed accept, so a persistent error can't spin the listener.
const ACCEPT_BACKOFF: Duration = Duration::from_millis(500);

pub struct Listener {
    instance: Instance,
    port: u16,
    is_stopping: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Listener {
    pub(crate) fn start(instance: Instance, on_show: impl Fn() + Send + 'static) -> io::Result<Self> {
        let server = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
        let port = server.local_addr()?.port();
        std::fs::write(&instance.port_file, port.to_string())?;
        let is_stopping = Arc::new(AtomicBool::new(false));
        let stopping = is_stopping.clone();
        let thread = std::thread::Builder::new()
            .name("single-instance".to_owned())
            .spawn(move || serve(server.incoming(), &stopping, &on_show))?;
        Ok(Self { instance, port, is_stopping, thread: Some(thread) })
    }

    /// Deletes the port file if it is still the one written here.
    fn forget_port(&self) {
        let path = &self.instance.port_file;
        match std::fs::read_to_string(path) {
            Ok(text) if text.trim() == self.port.to_string() => {
                if let Err(error) = std::fs::remove_file(path) {
                    tracing::warn!(target: LOG, %error, "the port file wasn't removed");
                }
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => tracing::warn!(target: LOG, %error, "the port file wasn't read"),
        }
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.is_stopping.store(true, Ordering::Release);
        // Wakes the thread out of its wait for a caller.
        let woken = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, self.port).into(), TIMEOUT);
        match (woken, self.thread.take()) {
            (Ok(_), Some(thread)) => {
                if thread.join().is_err() {
                    tracing::error!(target: LOG, "the listener's thread panicked");
                }
            }
            (Err(error), _) => tracing::warn!(
                target: LOG,
                %error,
                "could not wake the listener; the first copy's listener may still run until its next caller"
            ),
            (Ok(_), None) => {}
        }
        self.forget_port();
        tracing::debug!(target: LOG, "instance lock released");
    }
}

/// Handles callers one at a time until the listener is stopping. A failed accept is logged and
/// followed by [`ACCEPT_BACKOFF`]; the listener keeps going.
fn serve(callers: impl Iterator<Item = io::Result<TcpStream>>, is_stopping: &AtomicBool, on_show: &dyn Fn()) {
    for caller in callers {
        if is_stopping.load(Ordering::Acquire) {
            return;
        }
        match caller {
            Ok(caller) => handle(caller, on_show),
            Err(error) => {
                tracing::warn!(target: LOG, %error, "a second launch could not connect; trying again shortly");
                std::thread::sleep(ACCEPT_BACKOFF);
            }
        }
    }
}

fn handle(caller: TcpStream, on_show: &dyn Fn()) {
    match read_message(caller) {
        Ok(message) if message == SHOW => {
            tracing::info!(target: LOG, "second launch: showing the window");
            // One failed show must not end the listener.
            if catch_unwind(AssertUnwindSafe(on_show)).is_err() {
                tracing::error!(target: LOG, "showing the window for a second launch failed");
            }
        }
        Ok(_) => tracing::warn!(target: LOG, "unknown message ignored"),
        Err(error) => tracing::warn!(target: LOG, %error, "a message was lost"),
    }
}

fn read_message(caller: TcpStream) -> io::Result<Vec<u8>> {
    caller.set_read_timeout(Some(TIMEOUT))?;
    let mut message = Vec::new();
    caller.take(SHOW.len() as u64).read_to_end(&mut message)?;
    Ok(message)
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::io::Write;

    use super::*;

    #[test]
    fn a_failed_accept_does_not_end_the_listener() {
        let server = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let address = server.local_addr().unwrap();
        let mut client = TcpStream::connect(address).unwrap();
        client.write_all(SHOW).unwrap();
        let (accepted, _) = server.accept().unwrap();
        let callers: Vec<io::Result<TcpStream>> = vec![Err(io::Error::other("accept failed")), Ok(accepted)];
        let shown = Cell::new(0);
        serve(callers.into_iter(), &AtomicBool::new(false), &|| shown.set(shown.get() + 1));
        assert_eq!(shown.get(), 1);
    }
}
