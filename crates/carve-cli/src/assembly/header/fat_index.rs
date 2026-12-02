//! Check uniqueness and disjoint ranges when a universal directory exceeds
//! the in-memory batch. Each live run holds a different power of two batches,
//! so a u32 member count needs at most 32 files, irrespective of file size.
use std::{
    fs::File,
    io::{self, BufRead, BufReader, BufWriter, Read, Seek, Write},
    ops::Range,
};

// Byte order puts CPU pairs first and intervals in ascending start order.
type Key = [u8; 17];
const BATCH: usize = 8192;

#[derive(Default)]
pub(super) struct Index {
    keys: Vec<Key>,
    runs: Vec<Option<File>>,
}

impl Index {
    pub(super) fn insert(&mut self, cpu: i32, subtype: i32, range: &Range<u64>) -> io::Result<()> {
        let mut key = [0; 17];
        key[1..5].copy_from_slice(&cpu.to_be_bytes());
        key[5..9].copy_from_slice(&subtype.to_be_bytes());
        self.keys.push(key);
        key[0] = 1;
        key[1..9].copy_from_slice(&range.start.to_be_bytes());
        key[9..].copy_from_slice(&range.end.to_be_bytes());
        self.keys.push(key);
        if self.keys.len() == BATCH {
            self.flush()?;
        }
        Ok(())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.keys.sort_unstable();
        let mut file = tempfile::tempfile()?;
        file.write_all(self.keys.as_flattened())?;
        file.rewind()?;
        self.keys.clear();
        for slot in &mut self.runs {
            let Some(older) = slot.take() else {
                *slot = Some(file);
                return Ok(());
            };
            file = merge(older, file)?;
        }
        self.runs.push(Some(file));
        Ok(())
    }

    pub(super) fn valid(mut self) -> io::Result<bool> {
        if !self.keys.is_empty() {
            self.flush()?;
        }
        let mut runs = self.runs.into_iter().flatten();
        let Some(first) = runs.next() else {
            return Ok(true);
        };
        let mut sorted = BufReader::new(runs.try_fold(first, merge)?);
        let mut previous: Option<Key> = None;
        while let Some(key) = read_key(&mut sorted)? {
            if previous.is_some_and(|old| {
                old == key || (old[0] == 1 && key[0] == 1 && key[1..9] < old[9..])
            }) {
                return Ok(false);
            }
            previous = Some(key);
        }
        Ok(true)
    }
}

fn read_key(input: &mut BufReader<File>) -> io::Result<Option<Key>> {
    if input.fill_buf()?.is_empty() {
        return Ok(None);
    }
    let mut key = [0; 17];
    input.read_exact(&mut key)?;
    Ok(Some(key))
}

fn merge(left: File, right: File) -> io::Result<File> {
    let (mut left, mut right) = (BufReader::new(left), BufReader::new(right));
    let mut output = tempfile::tempfile()?;
    {
        let mut out = BufWriter::new(&mut output);
        let (mut a, mut b) = (read_key(&mut left)?, read_key(&mut right)?);
        while let (Some(x), Some(y)) = (a, b) {
            if x <= y {
                out.write_all(&x)?;
                a = read_key(&mut left)?;
            } else {
                out.write_all(&y)?;
                b = read_key(&mut right)?;
            }
        }
        if let Some(key) = a.or(b) {
            out.write_all(&key)?;
            if a.is_some() {
                io::copy(&mut left, &mut out)?;
            } else {
                io::copy(&mut right, &mut out)?;
            }
        }
        out.flush()?;
    }
    output.rewind()?;
    Ok(output)
}
