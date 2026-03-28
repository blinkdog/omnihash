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
use md5::Md5;
use serde::Serialize;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};

pub const DEFAULT_BUFFER_SIZE: usize = 1024 * 1024;
const CHANNEL_DEPTH: usize = 8;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, clap::ValueEnum, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Algorithm {
    Md5,
    Sha1,
    Sha256,
    Sha512,
    Blake3,
}

impl Algorithm {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Md5 => "md5",
            Self::Sha1 => "sha1",
            Self::Sha256 => "sha256",
            Self::Sha512 => "sha512",
            Self::Blake3 => "blake3",
        }
    }
}

pub const ALL_ALGORITHMS: &[Algorithm] = &[
    Algorithm::Md5,
    Algorithm::Sha1,
    Algorithm::Sha256,
    Algorithm::Sha512,
    Algorithm::Blake3,
];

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

    results.sort_by_key(|r| algorithm_sort_key(r.algorithm));
    Ok(HashOutput {
        results,
        bytes_read,
    })
}

fn algorithm_sort_key(algo: Algorithm) -> u8 {
    match algo {
        Algorithm::Md5 => 0,
        Algorithm::Sha1 => 1,
        Algorithm::Sha256 => 2,
        Algorithm::Sha512 => 3,
        Algorithm::Blake3 => 4,
    }
}

fn spawn_worker(algo: Algorithm, rx: Receiver<WorkItem>) -> thread::JoinHandle<Result<HashResult>> {
    thread::spawn(move || match algo {
        Algorithm::Md5 => run_digest_worker(algo, rx, Md5::new()),
        Algorithm::Sha1 => run_digest_worker(algo, rx, Sha1::new()),
        Algorithm::Sha256 => run_digest_worker(algo, rx, Sha256::new()),
        Algorithm::Sha512 => run_digest_worker(algo, rx, Sha512::new()),
        Algorithm::Blake3 => run_blake3_worker(algo, rx),
    })
}

fn run_digest_worker<D>(
    algo: Algorithm,
    rx: Receiver<WorkItem>,
    mut hasher: D,
) -> Result<HashResult>
where
    D: Digest,
{
    while let WorkItem::Chunk(bytes) = rx
        .recv()
        .map_err(|_| anyhow!("input stream closed unexpectedly"))?
    {
        hasher.update(bytes.as_ref());
    }

    let digest = hasher.finalize();
    let hex_digest = digest
        .iter()
        .map(|byte| format!("{:02x}", byte))
        .collect::<String>();
    Ok(HashResult {
        algorithm: algo,
        hex_digest,
    })
}

fn run_blake3_worker(algo: Algorithm, rx: Receiver<WorkItem>) -> Result<HashResult> {
    let mut hasher = blake3::Hasher::new();

    while let WorkItem::Chunk(bytes) = rx
        .recv()
        .map_err(|_| anyhow!("input stream closed unexpectedly"))?
    {
        hasher.update(bytes.as_ref());
    }

    Ok(HashResult {
        algorithm: algo,
        hex_digest: hasher.finalize().to_hex().to_string(),
    })
}
