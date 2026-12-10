/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:25.383892
+ Revised: 	2026/12/10 12:34:53.562190
*/

//! Steps 2–4 of a download: request the program, stream it into a temporary file while hashing,
//! stop on cancel, size, stall or time, then flush.

use std::io::{Read, Write};
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use tempfile::NamedTempFile;

use super::{DownloadError, DownloadJob, LOG, Progress, Watch};
use crate::install::DOWNLOAD_PREFIX;
use crate::signature::hashes::{Digests, Hasher};

type Chunks = mpsc::Receiver<std::io::Result<Vec<u8>>>;

/// Chunks the reader may get ahead of the writer before it waits: a few, so a slow disk
/// backpressures the network read instead of buffering the whole download in memory.
const READ_AHEAD: usize = 4;

fn disk(error: std::io::Error) -> DownloadError {
    DownloadError::Disk(error.to_string())
}

pub(super) fn stream(
    job: DownloadJob<'_>,
    watch: Watch<'_>,
    progress: &mut dyn FnMut(Progress),
) -> Result<(NamedTempFile, Digests), DownloadError> {
    let (folder, limits) = (job.folder, watch.limits);
    let body = job.http.open(&job.offer.binary.url, "application/octet-stream")?;
    if body.length.is_some_and(|length| length > limits.max_bytes) {
        return Err(DownloadError::TooLarge);
    }
    std::fs::create_dir_all(folder).map_err(disk)?;
    let mut file = tempfile::Builder::new().prefix(DOWNLOAD_PREFIX).tempfile_in(folder).map_err(disk)?;
    let chunks = read_in_background(body.reader, limits.chunk).map_err(|error| {
        tracing::error!(target: LOG, %error, "could not start the download reader");
        DownloadError::Interrupted
    })?;
    let mut meter = Meter::new(body.length, progress);
    let mut hasher = Hasher::new();
    copy(&chunks, &mut meter, watch, |chunk| {
        hasher.update(chunk);
        file.write_all(chunk).map_err(disk)
    })?;
    if body.length.is_some_and(|length| length != meter.received) {
        return Err(DownloadError::Truncated);
    }
    file.as_file_mut().sync_all().map_err(disk)?;
    Ok((file, hasher.finish()))
}

/// Hands each chunk to `write` until the body ends, checking the limits between chunks.
fn copy(
    chunks: &Chunks,
    meter: &mut Meter,
    watch: Watch<'_>,
    mut write: impl FnMut(&[u8]) -> Result<(), DownloadError>,
) -> Result<(), DownloadError> {
    let Watch { limits, cancel } = watch;
    let started = Instant::now();
    loop {
        if cancel.load(Ordering::SeqCst) {
            return Err(DownloadError::Cancelled);
        }
        let left = limits.total.checked_sub(started.elapsed()).ok_or(DownloadError::TookTooLong)?;
        // A short wait keeps Cancel quick; a stall is measured from the last data.
        match chunks.recv_timeout(left.min(Duration::from_millis(250))) {
            Ok(chunk) => {
                // The cause is logged here: the user sees only "incomplete" (Truncated).
                let chunk = chunk.map_err(|error| {
                    tracing::warn!(target: LOG, %error, "the download's connection broke off");
                    DownloadError::Truncated
                })?;
                if meter.add(chunk.len() as u64) > limits.max_bytes {
                    return Err(DownloadError::TooLarge);
                }
                write(&chunk)?;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => meter.idle_check(limits.stall)?,
            Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}

/// Reads on its own thread, so a read that never returns can't stop the stall and cancel checks.
/// Reads the body on its own thread; an `Err` means that thread couldn't be started.
fn read_in_background(mut reader: Box<dyn Read + Send>, chunk: usize) -> std::io::Result<Chunks> {
    let (sender, receiver) = mpsc::sync_channel(READ_AHEAD);
    std::thread::Builder::new().name("claudemeter-update-read".to_owned()).spawn(move || {
        let mut buffer = vec![0u8; chunk];
        loop {
            let piece = match reader.read(&mut buffer) {
                Ok(0) => return,
                Ok(read) => Ok(buffer[..read].to_vec()),
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(error) => Err(error),
            };
            let failed = piece.is_err();
            if sender.send(piece).is_err() || failed {
                return;
            }
        }
    })?;
    Ok(receiver)
}

/// Counts bytes, reports progress steps and notices a stall.
struct Meter<'a> {
    length: Option<u64>,
    received: u64,
    last_step: Option<u64>,
    last_data: Instant,
    progress: &'a mut dyn FnMut(Progress),
}

impl<'a> Meter<'a> {
    fn new(length: Option<u64>, progress: &'a mut dyn FnMut(Progress)) -> Self {
        Self { length, received: 0, last_step: None, last_data: Instant::now(), progress }
    }

    fn add(&mut self, bytes: u64) -> u64 {
        self.received += bytes;
        self.last_data = Instant::now();
        let (step, report) = match self.length.filter(|length| *length > 0) {
            Some(length) => {
                let percent = (self.received.min(length) * 100 / length) as u8;
                (u64::from(percent), Progress::Percent(percent))
            }
            None => (self.received / (1024 * 1024), Progress::Bytes(self.received)),
        };
        if self.last_step != Some(step) {
            self.last_step = Some(step);
            (self.progress)(report);
        }
        self.received
    }

    fn idle_check(&self, stall: Duration) -> Result<(), DownloadError> {
        if self.last_data.elapsed() >= stall {
            tracing::warn!(target: LOG, "the download stalled");
            Err(DownloadError::Stalled)
        } else {
            Ok(())
        }
    }
}
