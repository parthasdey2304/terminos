use crate::context::extra_user_bin_dirs;
use std::env;
use std::ffi::OsString;
use std::io::{self, IsTerminal, Read, Write};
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

#[cfg(not(windows))]
fn posix_shell() -> &'static str {
    if Path::new("/bin/bash").exists() {
        "/bin/bash"
    } else {
        "/bin/sh"
    }
}

fn augmented_path() -> Option<OsString> {
    let extra = extra_user_bin_dirs();
    let current = env::var_os("PATH");
    if extra.is_empty() {
        return current;
    }
    let mut paths: Vec<std::path::PathBuf> = current
        .as_ref()
        .map(|p| env::split_paths(p).collect())
        .unwrap_or_default();
    for dir in extra {
        if !paths.contains(&dir) {
            paths.push(dir);
        }
    }
    env::join_paths(paths).ok()
}

#[cfg(not(windows))]
fn prepare_shell_command(shell: &str, cmd: &str, colorize_tty: bool) -> String {
    if colorize_tty && shell == "/bin/bash" {
        // Non-interactive `bash -c` skips ~/.bashrc aliases, so enable color defaults for ls/grep.
        format!(
            "ls() {{ command ls --color=auto \"$@\"; }}\ngrep() {{ command grep --color=auto \"$@\"; }}\n{cmd}"
        )
    } else {
        cmd.to_string()
    }
}

pub fn run_command(cmd: &str, cwd: &Path) -> io::Result<ExecResult> {
    let color_allowed = env::var_os("NO_COLOR").is_none();
    let is_tty = io::stdout().is_terminal();

    #[cfg(unix)]
    if is_tty {
        if let Ok(res) = run_command_pty(cmd, cwd, color_allowed) {
            return Ok(res);
        }
    }

    run_command_piped(cmd, cwd, color_allowed && is_tty)
}

#[cfg(windows)]
fn windows_shell() -> &'static str {
    let in_path = env::var_os("PATH")
        .map(|p| env::split_paths(&p).any(|d| d.join("pwsh.exe").is_file()))
        .unwrap_or(false);
    if in_path {
        "pwsh.exe"
    } else {
        "powershell.exe"
    }
}

pub fn run_command_silent_captured(cmd: &str, cwd: &Path) -> io::Result<ExecResult> {
    let color_allowed = env::var_os("NO_COLOR").is_none();
    run_command_piped_opts(cmd, cwd, color_allowed, false)
}

fn run_command_piped(cmd: &str, cwd: &Path, colorize: bool) -> io::Result<ExecResult> {
    run_command_piped_opts(cmd, cwd, colorize, true)
}

fn run_command_piped_opts(
    cmd: &str,
    cwd: &Path,
    colorize: bool,
    forward_stdio: bool,
) -> io::Result<ExecResult> {
    #[cfg(windows)]
    let mut command = {
        let mut c = Command::new(windows_shell());
        c.arg("-NoLogo").arg("-NoProfile").arg("-Command").arg(cmd);
        c
    };
    #[cfg(not(windows))]
    let mut command = {
        let shell = posix_shell();
        let script = prepare_shell_command(shell, cmd, colorize);
        let mut c = Command::new(shell);
        c.arg("-c").arg(script);
        c
    };
    command
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    if let Some(path_val) = augmented_path() {
        command.env("PATH", path_val);
    }
    if colorize {
        apply_color_env(&mut command);
    }

    let mut child = command.spawn()?;
    let child_stdout = child.stdout.take();
    let child_stderr = child.stderr.take();

    let out_handle = thread::spawn(move || read_and_forward(child_stdout, true, forward_stdio));
    let err_handle = thread::spawn(move || read_and_forward(child_stderr, false, forward_stdio));

    let status = child.wait()?;
    let stdout = out_handle.join().unwrap_or_default();
    let stderr = err_handle.join().unwrap_or_default();

    Ok(ExecResult {
        exit_code: status.code().unwrap_or(-1),
        stdout,
        stderr,
    })
}

fn apply_color_env(command: &mut Command) {
    if env::var_os("TERM").is_none() {
        command.env("TERM", "xterm-256color");
    }
    if env::var_os("COLORTERM").is_none() {
        command.env("COLORTERM", "truecolor");
    }
    command.env("CLICOLOR", "1");
    command.env("CLICOLOR_FORCE", "1");
    command.env("FORCE_COLOR", "1");
}

fn read_and_forward<R: Read>(
    reader_opt: Option<R>,
    to_stdout: bool,
    forward_stdio: bool,
) -> String {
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
                if forward_stdio {
                    if to_stdout {
                        let mut out = io::stdout().lock();
                        let _ = out.write_all(slice);
                        let _ = out.flush();
                    } else {
                        let mut err = io::stderr().lock();
                        let _ = err.write_all(slice);
                        let _ = err.flush();
                    }
                }
                append_bounded(&mut captured, slice);
            }
            Err(_) => break,
        }
    }

    String::from_utf8_lossy(&captured).into_owned()
}

fn append_bounded(captured: &mut Vec<u8>, slice: &[u8]) {
    if captured.len() < MAX_CAPTURE_BYTES {
        let room = MAX_CAPTURE_BYTES - captured.len();
        let take = room.min(slice.len());
        captured.extend_from_slice(&slice[..take]);
    }
}

#[cfg(unix)]
fn run_command_pty(cmd: &str, cwd: &Path, colorize: bool) -> io::Result<ExecResult> {
    use std::ffi::{CStr, CString};
    use std::os::raw::{c_char, c_int, c_ulong, c_ushort, c_void};
    use std::os::unix::process::CommandExt;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct WinSize {
        ws_row: c_ushort,
        ws_col: c_ushort,
        ws_xpixel: c_ushort,
        ws_ypixel: c_ushort,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct PollFd {
        fd: c_int,
        events: i16,
        revents: i16,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct TermiosRaw {
        c_iflag: u32,
        c_oflag: u32,
        c_cflag: u32,
        c_lflag: u32,
        c_line: u8,
        c_cc: [u8; 32],
        c_ispeed: u32,
        c_ospeed: u32,
    }

    const O_RDWR: c_int = 2;
    const O_NOCTTY: c_int = 0o400;
    const STDIN_FILENO: c_int = 0;
    const STDOUT_FILENO: c_int = 1;
    const STDERR_FILENO: c_int = 2;
    const TCSANOW: c_int = 0;
    const POLLIN: i16 = 0x0001;
    const TIOCSCTTY: c_ulong = 0x540E;
    const TIOCGWINSZ: c_ulong = 0x5413;
    const TIOCSWINSZ: c_ulong = 0x5414;
    const EIO: c_int = 5;
    const EINTR: c_int = 4;

    extern "C" {
        fn posix_openpt(flags: c_int) -> c_int;
        fn grantpt(fd: c_int) -> c_int;
        fn unlockpt(fd: c_int) -> c_int;
        fn ptsname_r(fd: c_int, buf: *mut c_char, buflen: usize) -> c_int;
        fn open(path: *const c_char, oflag: c_int, ...) -> c_int;
        fn close(fd: c_int) -> c_int;
        fn dup2(oldfd: c_int, newfd: c_int) -> c_int;
        fn setsid() -> c_int;
        fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
        fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
        fn write(fd: c_int, buf: *const c_void, count: usize) -> isize;
        fn pipe(fds: *mut c_int) -> c_int;
        fn poll(fds: *mut PollFd, nfds: c_ulong, timeout: c_int) -> c_int;
        fn tcgetattr(fd: c_int, termios_p: *mut TermiosRaw) -> c_int;
        fn tcsetattr(fd: c_int, optional_actions: c_int, termios_p: *const TermiosRaw) -> c_int;
        fn cfmakeraw(termios_p: *mut TermiosRaw);
    }

    struct FdGuard(c_int);
    impl Drop for FdGuard {
        fn drop(&mut self) {
            if self.0 >= 0 {
                unsafe {
                    close(self.0);
                }
            }
        }
    }

    struct RawTermGuard {
        fd: c_int,
        orig: TermiosRaw,
        active: bool,
    }
    impl Drop for RawTermGuard {
        fn drop(&mut self) {
            if self.active {
                unsafe {
                    tcsetattr(self.fd, TCSANOW, &self.orig);
                }
            }
        }
    }

    let master_fd = unsafe { posix_openpt(O_RDWR | O_NOCTTY) };
    if master_fd < 0 {
        return Err(io::Error::last_os_error());
    }
    let master = FdGuard(master_fd);

    if unsafe { grantpt(master.0) } != 0 || unsafe { unlockpt(master.0) } != 0 {
        return Err(io::Error::last_os_error());
    }

    let mut name_buf = [0 as c_char; 128];
    if unsafe { ptsname_r(master.0, name_buf.as_mut_ptr(), name_buf.len()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let slave_name = unsafe { CStr::from_ptr(name_buf.as_ptr()) };
    let slave_cstr = CString::new(slave_name.to_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid pty path"))?;

    let slave_fd = unsafe { open(slave_cstr.as_ptr(), O_RDWR | O_NOCTTY) };
    if slave_fd < 0 {
        return Err(io::Error::last_os_error());
    }
    let mut slave = FdGuard(slave_fd);

    let mut ws = WinSize {
        ws_row: 24,
        ws_col: 80,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    if unsafe { ioctl(STDOUT_FILENO, TIOCGWINSZ, &mut ws) } == 0 {
        unsafe {
            ioctl(slave.0, TIOCSWINSZ, &ws);
        }
    }

    let _raw_guard = if io::stdin().is_terminal() {
        let mut orig = TermiosRaw {
            c_iflag: 0,
            c_oflag: 0,
            c_cflag: 0,
            c_lflag: 0,
            c_line: 0,
            c_cc: [0; 32],
            c_ispeed: 0,
            c_ospeed: 0,
        };
        if unsafe { tcgetattr(STDIN_FILENO, &mut orig) } == 0 {
            let mut raw = orig;
            unsafe { cfmakeraw(&mut raw) };
            // Keep post-processed output on parent stdout? We don't set STDOUT raw, only STDIN flags.
            raw.c_oflag = orig.c_oflag;
            let active = unsafe { tcsetattr(STDIN_FILENO, TCSANOW, &raw) } == 0;
            Some(RawTermGuard {
                fd: STDIN_FILENO,
                orig,
                active,
            })
        } else {
            None
        }
    } else {
        None
    };

    let shell = posix_shell();
    let script = prepare_shell_command(shell, cmd, colorize);
    let mut command = Command::new(shell);
    command.arg("-c").arg(script).current_dir(cwd);
    if let Some(path_val) = augmented_path() {
        command.env("PATH", path_val);
    }
    if colorize {
        apply_color_env(&mut command);
    }

    let m_fd_child = master.0;
    let s_fd_child = slave.0;
    unsafe {
        command.pre_exec(move || {
            if setsid() < 0 {
                return Err(io::Error::last_os_error());
            }
            if ioctl(s_fd_child, TIOCSCTTY, 0) < 0 {
                return Err(io::Error::last_os_error());
            }
            if dup2(s_fd_child, STDIN_FILENO) < 0
                || dup2(s_fd_child, STDOUT_FILENO) < 0
                || dup2(s_fd_child, STDERR_FILENO) < 0
            {
                return Err(io::Error::last_os_error());
            }
            if s_fd_child > STDERR_FILENO {
                close(s_fd_child);
            }
            if m_fd_child > STDERR_FILENO {
                close(m_fd_child);
            }
            Ok(())
        });
    }

    let mut child = command.spawn()?;
    // Parent closes slave fd so EOF fires on master when child exits
    unsafe {
        close(slave.0);
    }
    slave.0 = -1;

    // Optional stdin forwarding thread with stop-pipe so it never blocks after child finishes
    let mut stop_fds = [-1 as c_int; 2];
    let stdin_thread = if io::stdin().is_terminal() && unsafe { pipe(stop_fds.as_mut_ptr()) } == 0 {
        let stop_rd = stop_fds[0];
        let stop_wr = stop_fds[1];
        let m_fd = master.0;
        let handle = thread::spawn(move || {
            let mut pfds = [
                PollFd {
                    fd: STDIN_FILENO,
                    events: POLLIN,
                    revents: 0,
                },
                PollFd {
                    fd: stop_rd,
                    events: POLLIN,
                    revents: 0,
                },
            ];
            let mut in_buf = [0u8; 1024];
            loop {
                pfds[0].revents = 0;
                pfds[1].revents = 0;
                let rc = unsafe { poll(pfds.as_mut_ptr(), 2, -1) };
                if rc < 0 {
                    let err = io::Error::last_os_error();
                    if err.raw_os_error() == Some(EINTR) {
                        continue;
                    }
                    break;
                }
                if pfds[1].revents != 0 {
                    break;
                }
                if (pfds[0].revents & POLLIN) != 0 {
                    let n = unsafe {
                        read(
                            STDIN_FILENO,
                            in_buf.as_mut_ptr() as *mut c_void,
                            in_buf.len(),
                        )
                    };
                    if n <= 0 {
                        break;
                    }
                    let mut written = 0usize;
                    let total = n as usize;
                    while written < total {
                        let w = unsafe {
                            write(
                                m_fd,
                                in_buf[written..total].as_ptr() as *const c_void,
                                total - written,
                            )
                        };
                        if w <= 0 {
                            break;
                        }
                        written += w as usize;
                    }
                }
            }
            unsafe {
                close(stop_rd);
            }
        });
        Some((stop_wr, handle))
    } else {
        None
    };

    let mut captured = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        let n = unsafe { read(master.0, buf.as_mut_ptr() as *mut c_void, buf.len()) };
        if n > 0 {
            let slice = &buf[..n as usize];
            {
                let mut out = io::stdout().lock();
                let _ = out.write_all(slice);
                let _ = out.flush();
            }
            append_bounded(&mut captured, slice);
        } else if n == 0 {
            break;
        } else {
            let err = io::Error::last_os_error();
            match err.raw_os_error() {
                Some(EINTR) => continue,
                Some(EIO) => break,
                _ => break,
            }
        }
    }

    if let Some((stop_wr, handle)) = stdin_thread {
        let byte: [u8; 1] = [1];
        unsafe {
            write(stop_wr, byte.as_ptr() as *const c_void, 1);
            close(stop_wr);
        }
        let _ = handle.join();
    }

    let status = child.wait()?;
    let output = String::from_utf8_lossy(&captured).into_owned();
    let exit_code = status.code().unwrap_or(-1);
    let (stdout, stderr) = if exit_code == 0 {
        (output, String::new())
    } else {
        (String::new(), output)
    };

    Ok(ExecResult {
        exit_code,
        stdout,
        stderr,
    })
}
