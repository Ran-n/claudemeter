/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:31.090546
+ Revised: 	2026/12/10 14:32:47.646349
*/

//! Work on the updater's own named threads, never the UI thread or the shared pool.

use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::Duration;

use gpui_kit::AsyncApp;

/// How often the UI looks for a thread's messages.
const POLL: Duration = Duration::from_millis(100);

/// Runs `work` on a thread named `name`; it reports through the sender it is given.
pub(crate) fn spawn<T: Send + 'static>(
    name: &str,
    work: impl FnOnce(mpsc::Sender<T>) + Send + 'static,
) -> std::io::Result<(JoinHandle<()>, mpsc::Receiver<T>)> {
    let (sender, receiver) = mpsc::channel();
    let handle = std::thread::Builder::new().name(name.to_owned()).spawn(move || work(sender))?;
    Ok((handle, receiver))
}

/// Hands `message` to the UI thread. A send fails only when nobody is listening any more (the
/// window or the updater is gone), which ends the work's purpose, so that is logged, not raised.
pub(crate) fn tell<T>(sender: &mpsc::Sender<T>, message: T) {
    if sender.send(message).is_err() {
        tracing::debug!(target: "claudemeter::update", "a worker's message had nobody left to read it");
    }
}

/// What arrived since the last look; `None` once the thread is gone and nothing is left.
pub(crate) async fn next_batch<T>(receiver: &mpsc::Receiver<T>, cx: &mut AsyncApp) -> Option<Vec<T>> {
    loop {
        let mut batch = Vec::new();
        loop {
            match receiver.try_recv() {
                Ok(message) => batch.push(message),
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => return if batch.is_empty() { None } else { Some(batch) },
            }
        }
        if !batch.is_empty() {
            return Some(batch);
        }
        cx.background_executor().timer(POLL).await;
    }
}
