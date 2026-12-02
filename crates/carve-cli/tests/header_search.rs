use std::{
    io::{self, Read, Write},
    path::Path,
    process::{Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

use tempfile::tempdir;

// Give the child a real pipe and leave the producer open. The duplicated reader
// lets us assert exactly where the child stopped, including buffered read-ahead.
fn open_pipe(dir: &Path, args: &[&str], supplied: &[u8], status: i32) -> Output {
    let (mut reader, mut writer) = io::pipe().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_carve"))
        .current_dir(dir)
        .args(args)
        .stdin(Stdio::from(reader.try_clone().unwrap()))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    const TAIL: &[u8] = b"remaining pipe data";
    writer.write_all(supplied).unwrap();
    writer.write_all(TAIL).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() >= deadline {
            child.kill().unwrap();
            let _ = child.wait();
            panic!("{args:?} waited for more bytes with its complete header and window available");
        }
        thread::sleep(Duration::from_millis(10));
    }
    drop(writer);
    let output = child.wait_with_output().unwrap();
    assert_eq!(
        output.status.code(),
        Some(status),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut tail = Vec::new();
    reader.read_to_end(&mut tail).unwrap();
    assert_eq!(
        tail, TAIL,
        "{args:?} consumed bytes past the header and search window"
    );
    output
}

#[test]
fn fixed_search_and_dump_leave_the_tail_of_an_open_pipe() {
    let tmp = tempdir().unwrap();
    for (args, expected) in [
        (vec!["-F", "A", "--hex"], &b"41\n"[..]),
        (vec!["4?", "--hex"], &b"41\n"[..]),
        (vec!["extract", "--literal", "A"], &b"A"[..]),
        (vec!["dump", "--raw"], &b"A"[..]),
    ] {
        let args = [args.as_slice(), &["-s", "2", "--length", "1", "-"]].concat();
        assert_eq!(open_pipe(tmp.path(), &args, b"xxA", 0).stdout, expected);
    }
}
