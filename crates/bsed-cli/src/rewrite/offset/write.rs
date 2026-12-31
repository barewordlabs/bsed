use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};

use crate::platform::io as file_io;
use anyhow::{Context, Result};

use super::OffsetEdit;
use crate::{
    args::Destination,
    files,
    input::WindowInput,
    rewrite::{
        EditFile,
        source::{Source, with_prepared_source},
    },
};

impl OffsetEdit<'_> {
    fn check_write(&self, source: &Source, in_place: bool) -> Result<bool> {
        self.check_instructions(|anchor| {
            let mut reader = &source.file;
            reader.seek(SeekFrom::Start(source.origin + anchor))?;
            Ok(reader)
        })?;
        let width = self.end - self.start;
        let may_be_noop = in_place && width == self.replacement.bytes.len() as u64;
        if self.expected.is_some() || may_be_noop {
            // The byte guard and an equal-width replacement both come from argv.
            // An arbitrary --remove length never determines an allocation.
            let len = self
                .expected
                .map_or(self.replacement.bytes.len(), <[u8]>::len);
            let mut before = vec![0; len];
            let mut input = &source.file;
            input.seek(SeekFrom::Start(source.origin + self.start))?;
            input.read_exact(&mut before)?;
            self.check_bytes(&before)?;
            return Ok(may_be_noop && before == self.replacement.bytes);
        }
        Ok(false)
    }

    fn stage(&self, source: &Source, dest: &File, size: u64) -> Result<()> {
        let mut buf = vec![0; 128 * 1024];
        source.copy_range(0..self.start, dest, 0, &mut buf)?;
        file_io::write_all_at(dest, self.start, &self.replacement.bytes)?;
        let tail = self.start + self.replacement.bytes.len() as u64;
        source.copy_range(self.end..source.len, dest, tail, &mut buf)?;
        dest.set_len(size)?;
        source.recheck()
    }

    fn stdout(&self, source: &Source, size: u64, out: &mut dyn Write) -> Result<()> {
        if !source.private() {
            // A mutable source must pass its final change check before stdout
            // sees even the prefix. The unlinked stage can retain sparse holes.
            let mut stage = tempfile::tempfile()?;
            self.stage(source, &stage, size)?;
            stage.rewind()?;
            io::copy(&mut stage, out)?;
        } else {
            // The complete pipe is already private and checked.
            let mut file = &source.file;
            file.rewind()?;
            io::copy(&mut file.take(self.start), out)?;
            out.write_all(&self.replacement.bytes)?;
            file.seek(SeekFrom::Start(self.end))?;
            io::copy(&mut file, out)?;
        }
        Ok(())
    }
}

pub(super) fn apply<'a>(
    path: &Path,
    prepared: Option<files::PreparedInput>,
    editing: Option<EditFile>,
    dest: &Destination,
    out: &mut dyn Write,
    resolve: impl FnOnce(&mut WindowInput<&File>, u64) -> Result<OffsetEdit<'a>>,
) -> Result<()> {
    with_prepared_source(path, prepared, editing, dest, |source, editing| {
        let mut input = WindowInput::seekable(&source.file, source.origin, source.len)?;
        let plan = resolve(&mut input, source.len)?;
        let size = plan.output_size(source.len)?;
        let noop = plan.check_write(source, dest.in_place)?;
        source.recheck()?;
        if let Some(edit) = editing {
            if noop {
                return edit.check_current();
            }
            return edit.replace_with(|stage| plan.stage(source, stage, size));
        }
        let output = dest
            .output
            .as_deref()
            .context("missing output for offset patch")?;
        if files::stdin_path(output) {
            plan.stdout(source, size, out)
        } else {
            files::named_output(output, source.permissions.clone(), |stage, _| {
                plan.stage(source, stage, size)?;
                Ok(true)
            })
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rewrite::EditFile;

    #[test]
    fn change_after_staging_refuses_publication_and_removes_stage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("original");
        std::fs::write(&path, b"old").unwrap();
        let edit = EditFile::open(&path).unwrap();
        let result = edit.replace_with(|mut stage| {
            stage.write_all(b"patch")?;
            file_io::write_all_at(&edit.file, 0, b"external")?;
            Ok(())
        });
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("changed since it was opened")
        );
        drop(edit);
        assert_eq!(std::fs::read(path).unwrap(), b"external");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
