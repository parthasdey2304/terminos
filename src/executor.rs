use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;

const MAX_CAPTURE_BYTES: usize = 16_384;

#[derive(Debug, Clone)]
pub struct ExecResult {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

fn posix_shell() -> &'static str {
    if Path::new("/bin/bash").exists() {
        "/bin/bash"
    } else {
        "/bin/sh"
    }
}

pub fn run_command(cmd: &str, cwd: &Path) -> io::Result<ExecResult> {
    let shell = posix_shell();
    let mut child = Command::new(shell)
        .arg("-c")
        .arg(cmd)
        .current_dir(cwd)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let child_stdout = child.stdout.take();
    let child_stderr = child.stderr.take();

    let out_handle = thread::spawn(move || read_and_forward(child_stdout, true));
    let err_handle = thread::spawn(move || read_and_forward(child_stderr, false));

    let status = child.wait()?;
    let stdout = out_handle.join().unwrap_or_default();
    let stderr = err_handle.join().unwrap_or_default();

    Ok(ExecResult {
        exit_code: status.code().unwrap_or(-1),
        stdout,
        stderr,
    })
}

fn read_and_forward<R: Read>(reader_opt: Option<R>, to_stdout: bool) -> String {
    let Some(mut reader) = reader_opt else {
        return String::new();
    };
    let mut captured = Vec::new();
    let mut buf = [0u8; 4096];

    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                let slice = &buf[..n];
                if to_stdout {
                    let mut out = io::stdout().lock();
                    let _ = out.write_all(slice);
                    let _ = out.flush();
                } else {
                    let mut err = io::stderr().lock();
                    let _ = err.write_all(slice);
                    let _ = err.flush();
                }
                if captured.len() < MAX_CAPTURE_BYTES {
                    let room = MAX_CAPTURE_BYTES - captured.len();
                    let take = room.min(n);
                    captured.extend_from_slice(&slice[..take]);
                }
            }
            Err(_) => break,
        }
    }

    String::from_utf8_lossy(&captured).into_owned()
}
