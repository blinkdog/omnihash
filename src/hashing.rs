// hashing.rs
// Copyright 2026 Patrick Meade.
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published
// by the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

use std::io::Read;
use std::sync::Arc;
use std::thread;

use anyhow::{Context, Result, anyhow, bail};
use crossbeam_channel::{Receiver, bounded};

use crate::algorithm::{Algorithm, StreamHasher, make_hasher};

pub const DEFAULT_BUFFER_SIZE: usize = 1024 * 1024;
const CHANNEL_DEPTH: usize = 8;

#[derive(Debug)]
enum WorkItem {
    Chunk(Arc<[u8]>),
    Finish,
}

#[derive(Debug)]
pub struct HashResult {
    pub algorithm: Algorithm,
    pub hex_digest: String,
}

#[derive(Debug)]
pub struct HashOutput {
    pub results: Vec<HashResult>,
    pub bytes_read: u64,
}

pub fn hash_stream_parallel(
    reader: &mut dyn Read,
    algos: &[Algorithm],
    buffer_size: usize,
) -> Result<HashOutput> {
    if buffer_size == 0 {
        bail!("buffer size must be greater than zero");
    }

    if algos.len() == 1 {
        return hash_stream_single(reader, algos[0], buffer_size);
    }

    let mut senders = Vec::with_capacity(algos.len());
    let mut handles = Vec::with_capacity(algos.len());

    for &algo in algos {
        let (tx, rx) = bounded::<WorkItem>(CHANNEL_DEPTH);
        senders.push(tx);
        handles.push(spawn_worker(algo, rx));
    }

    let mut buf = vec![0_u8; buffer_size];
    let mut bytes_read = 0_u64;

    loop {
        let n = reader.read(&mut buf).context("failed to read input")?;
        if n == 0 {
            break;
        }

        let chunk: Arc<[u8]> = Arc::from(buf[..n].to_vec());
        bytes_read = bytes_read
            .checked_add(u64::try_from(n).context("input size overflowed byte counter")?)
            .context("input size overflowed byte counter")?;

        for tx in &senders {
            tx.send(WorkItem::Chunk(Arc::clone(&chunk)))
                .map_err(|_| anyhow!("worker thread disconnected while sending data"))?;
        }
    }

    for tx in &senders {
        tx.send(WorkItem::Finish)
            .map_err(|_| anyhow!("worker thread disconnected before finish"))?;
    }

    drop(senders);

    let mut results = Vec::with_capacity(handles.len());
    for handle in handles {
        let result = handle
            .join()
            .map_err(|_| anyhow!("worker thread panicked"))??;
        results.push(result);
    }

    Ok(HashOutput {
        results,
        bytes_read,
    })
}

fn hash_stream_single(
    reader: &mut dyn Read,
    algo: Algorithm,
    buffer_size: usize,
) -> Result<HashOutput> {
    let mut hasher = make_hasher(algo);
    let mut buf = vec![0_u8; buffer_size];
    let mut bytes_read = 0_u64;

    loop {
        let n = reader.read(&mut buf).context("failed to read input")?;
        if n == 0 {
            break;
        }

        bytes_read = bytes_read
            .checked_add(u64::try_from(n).context("input size overflowed byte counter")?)
            .context("input size overflowed byte counter")?;
        hasher.update(&buf[..n]);
    }

    let result = HashResult {
        algorithm: algo,
        hex_digest: hasher.finalize_hex(),
    };

    Ok(HashOutput {
        results: vec![result],
        bytes_read,
    })
}

fn spawn_worker(algo: Algorithm, rx: Receiver<WorkItem>) -> thread::JoinHandle<Result<HashResult>> {
    thread::spawn(move || run_hash_worker(algo, rx, make_hasher(algo)))
}

fn run_hash_worker(
    algo: Algorithm,
    rx: Receiver<WorkItem>,
    mut hasher: Box<dyn StreamHasher>,
) -> Result<HashResult> {
    while let WorkItem::Chunk(bytes) = rx
        .recv()
        .map_err(|_| anyhow!("input stream closed unexpectedly"))?
    {
        hasher.update(bytes.as_ref());
    }

    Ok(HashResult {
        algorithm: algo,
        hex_digest: hasher.finalize_hex(),
    })
}
