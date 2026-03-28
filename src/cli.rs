// cli.rs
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

use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::Parser;
use serde::Serialize;

use crate::algorithm::{ALL_ALGORITHMS, Algorithm};
use crate::hashing::{DEFAULT_BUFFER_SIZE, HashOutput, hash_stream_parallel};

#[derive(Parser, Debug)]
#[command(name = "omnihash")]
#[command(about = "Hash input once with multiple algorithms simultaneously")]
struct Cli {
    /// Hash algorithm(s) to apply. Repeat the flag to select more than one.
    #[arg(short = 'a', long = "algo", value_enum)]
    algos: Vec<Algorithm>,

    /// Emit JSON instead of plain text.
    #[arg(long)]
    json: bool,

    /// Read buffer size in bytes.
    #[arg(long, default_value_t = DEFAULT_BUFFER_SIZE)]
    buffer_size: usize,

    /// Input file. Use '-' or omit to read from stdin.
    input: Option<PathBuf>,
}

#[derive(Serialize)]
struct JsonOutput {
    #[serde(skip_serializing_if = "Option::is_none")]
    filename: Option<String>,
    size: u64,
    hashes: BTreeMap<String, String>,
}

pub fn run() -> Result<()> {
    let cli = Cli::parse();

    let algos = if cli.algos.is_empty() {
        ALL_ALGORITHMS.to_vec()
    } else {
        dedup_algorithms(cli.algos)
    };

    let input_spec = cli.input.as_deref().unwrap_or_else(|| Path::new("-"));
    let input_name = input_spec.display().to_string();
    let json_input = json_input_name(input_spec);
    let mut reader = open_input(input_spec)?;
    let HashOutput {
        results,
        bytes_read,
    } = hash_stream_parallel(&mut reader, &algos, cli.buffer_size)?;

    if cli.json {
        let mut hashes = BTreeMap::new();
        for result in results {
            hashes.insert(result.algorithm.as_str().to_string(), result.hex_digest);
        }

        let output = JsonOutput {
            filename: json_input,
            size: bytes_read,
            hashes,
        };

        println!("{}", serde_json::to_string_pretty(&output)?);
    } else {
        for result in results {
            println!(
                "{}  {}  {}",
                result.hex_digest,
                result.algorithm.as_str(),
                input_name
            );
        }
    }

    Ok(())
}

fn dedup_algorithms(algos: Vec<Algorithm>) -> Vec<Algorithm> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();

    for algo in algos {
        if seen.insert(algo.as_str()) {
            out.push(algo);
        }
    }

    out
}

fn json_input_name(path: &Path) -> Option<String> {
    if path == Path::new("-") {
        None
    } else {
        path.file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .or_else(|| Some(path.display().to_string()))
    }
}

fn open_input(path: &Path) -> Result<Box<dyn Read + Send>> {
    if path == Path::new("-") {
        Ok(Box::new(io::stdin()))
    } else {
        let file = File::open(path)
            .with_context(|| format!("failed to open input file: {}", path.display()))?;
        Ok(Box::new(file))
    }
}
