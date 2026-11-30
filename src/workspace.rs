#[cfg(unix)]
use crate::config::load_config;
#[cfg(unix)]
use crate::context::redact_secrets;
#[cfg(unix)]
use crate::memory::{strip_ansi, MemoryStore};
#[cfg(unix)]
use crate::models::{find_model_by_id, ALLOWED_MODELS};
#[cfg(unix)]
use crate::rate_limit::current_usage;
#[cfg(unix)]
use crate::ui::Palette;
use std::path::Path;
use std::process::ExitCode;

#[cfg(unix)]
pub fn run_workspace(db_path: &Path) -> ExitCode {
    use std::collections::VecDeque;
    use std::env;
    use std::ffi::{CStr, CString};
    use std::fs;
    use std::io::{self, Write};
    use std::os::raw::{c_char, c_int, c_ulong, c_ushort, c_void};
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::process::CommandExt;
    use std::process::Command;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    const HEADER_ROWS: u16 = 3;
    const MAX_LOG_BYTES: usize = 1600;
    const MAX_LOG_CHARS: usize = 1200;

    const O_RDWR: c_int = 2;
    const O_NOCTTY: c_int = 0o400;
    const STDIN_FILENO: c_int = 0;
    const STDOUT_FILENO: c_int = 1;
    const STDERR_FILENO: c_int = 2;
    const TCSANOW: c_int = 0;
    const POLLIN: i16 = 0x0001;
    const POLLHUP: i16 = 0x0010;
    const TIOCSCTTY: c_ulong = 0x540E;
    const TIOCGWINSZ: c_ulong = 0x5413;
    const TIOCSWINSZ: c_ulong = 0x5414;
    const EINTR: c_int = 4;
    const EIO: c_int = 5;
    const SIGUSR1: c_int = 10;
    const SIGWINCH: c_int = 28;

    static RESIZE_PENDING: AtomicBool = AtomicBool::new(false);
    static REDRAW_PENDING: AtomicBool = AtomicBool::new(false);

    extern "C" fn on_sigwinch(_sig: c_int) {
        RESIZE_PENDING.store(true, Ordering::SeqCst);
    }

    extern "C" fn on_sigusr1(_sig: c_int) {
        REDRAW_PENDING.store(true, Ordering::SeqCst);
    }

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
        fn poll(fds: *mut PollFd, nfds: c_ulong, timeout: c_int) -> c_int;
        fn tcgetattr(fd: c_int, termios_p: *mut TermiosRaw) -> c_int;
        fn tcsetattr(fd: c_int, optional_actions: c_int, termios_p: *const TermiosRaw) -> c_int;
        fn cfmakeraw(termios_p: *mut TermiosRaw);
        fn signal(sig: c_int, handler: extern "C" fn(c_int)) -> usize;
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

    struct ScreenGuard {
        log_path: std::path::PathBuf,
    }
    impl Drop for ScreenGuard {
        fn drop(&mut self) {
            let mut out = io::stdout().lock();
            // Reset scroll region and exit alternate screen cleanly
            let _ = out.write_all(b"\x1b[r\x1b[?1049l\x1b[?25h");
            let _ = out.flush();
            let _ = fs::remove_file(&self.log_path);
        }
    }

    fn query_winsize() -> WinSize {
        let mut ws = WinSize {
            ws_row: 24,
            ws_col: 80,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        unsafe {
            ioctl(STDOUT_FILENO, TIOCGWINSZ, &mut ws);
        }
        if ws.ws_row < 6 {
            ws.ws_row = 24;
        }
        if ws.ws_col < 20 {
            ws.ws_col = 80;
        }
        ws
    }

    fn draw_header(p: &Palette, db_path: &Path, ws: WinSize, first_draw: bool) {
        let cfg = load_config();
        let active = find_model_by_id(&cfg.active_model).unwrap_or(&ALLOWED_MODELS[0]);
        let lim = cfg.limits_for(active.id);
        let (rpm_used, tpm_used) = MemoryStore::open_at(db_path)
            .map(|s| current_usage(s.conn(), active.id))
            .unwrap_or((0, 0));

        let cwd = env::current_dir()
            .map(|d| d.display().to_string())
            .unwrap_or_else(|_| ".".to_string());
        let cols = ws.ws_col as usize;
        let top_row = HEADER_ROWS + 1;
        let bot_row = ws.ws_row.max(top_row);

        let mut buf = String::new();
        if first_draw {
            buf.push_str("\x1b[?1049h\x1b[2J");
        } else {
            buf.push_str("\x1b7");
        }

        // Row 1: TERMINOS badge + model + access + RPM/TPM
        let row1_plain = format!(
            " TERMINOS  |  {}  |  {}  |  {}/{} RPM · {}/{} TPM",
            active.display_name,
            cfg.access_mode.display_name(),
            rpm_used,
            lim.rpm,
            tpm_used,
            lim.tpm
        );
        let row1_colored = format!(
            " {}  {}  {}  {}  {}  {}  {}  {}/{} RPM · {}/{} TPM",
            p.wrap("1;38;5;231;48;5;25", " TERMINOS "),
            p.slate("|"),
            p.emerald(active.display_name),
            p.slate("|"),
            p.amber(cfg.access_mode.display_name()),
            p.slate("|"),
            p.slate("limits:"),
            rpm_used,
            lim.rpm,
            tpm_used,
            lim.tpm
        );
        let _ = row1_plain;

        // Row 2: cwd + quick commands hint
        let hint = "terminos \"<task>\"  ·  terminos /model  ·  terminos /access  ·  exit";
        let max_cwd = cols.saturating_sub(hint.len() + 12).max(12);
        let short_cwd = if cwd.chars().count() > max_cwd {
            let tail: String = cwd
                .chars()
                .rev()
                .take(max_cwd.saturating_sub(3))
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            format!("...{tail}")
        } else {
            cwd
        };
        let row2 = format!(
            " {} {}   {} {}",
            p.cyan_cmd("cwd:"),
            p.silver(&short_cwd),
            p.slate("|"),
            p.slate(hint)
        );

        // Row 3: separator rule
        let rule = "─".repeat(cols.max(1));
        let row3 = p.steel_bold(&rule);

        buf.push_str(&format!("\x1b[1;1H\x1b[2K{row1_colored}"));
        buf.push_str(&format!("\x1b[2;1H\x1b[2K{row2}"));
        buf.push_str(&format!("\x1b[3;1H\x1b[2K{row3}"));

        // Configure DECSTBM scrolling region below header
        buf.push_str(&format!("\x1b[{top_row};{bot_row}r"));
        if first_draw {
            buf.push_str(&format!("\x1b[{top_row};1H"));
        } else {
            buf.push_str("\x1b8");
        }

        let mut out = io::stdout().lock();
        let _ = out.write_all(buf.as_bytes());
        let _ = out.flush();
    }

    fn flush_session_log(log_path: &Path, ring: &VecDeque<u8>) {
        let raw_bytes: Vec<u8> = ring.iter().copied().collect();
        let raw_text = String::from_utf8_lossy(&raw_bytes);
        let clean = strip_ansi(&raw_text);
        let normalized = clean.replace('\r', "");
        let redacted = redact_secrets(&normalized);
        let chars: Vec<char> = redacted.chars().collect();
        let tail: String = if chars.len() > MAX_LOG_CHARS {
            chars[chars.len() - MAX_LOG_CHARS..].iter().collect()
        } else {
            redacted
        };
        let _ = fs::write(log_path, tail);
        let _ = fs::set_permissions(log_path, fs::Permissions::from_mode(0o600));
    }

    let p = Palette::new();
    let runtime_dir = env::var_os("XDG_RUNTIME_DIR")
        .map(std::path::PathBuf::from)
        .filter(|d| d.is_dir())
        .unwrap_or_else(env::temp_dir);
    let log_path = runtime_dir.join(format!("terminos_session_{}.log", std::process::id()));
    let _ = fs::write(&log_path, "");
    let _ = fs::set_permissions(&log_path, fs::Permissions::from_mode(0o600));

    let _screen_guard = ScreenGuard {
        log_path: log_path.clone(),
    };

    let master_fd = unsafe { posix_openpt(O_RDWR | O_NOCTTY) };
    if master_fd < 0 {
        eprintln!(
            "{}",
            p.crimson("[terminos] failed to allocate workspace PTY.")
        );
        return ExitCode::from(1);
    }
    let master = FdGuard(master_fd);

    if unsafe { grantpt(master.0) } != 0 || unsafe { unlockpt(master.0) } != 0 {
        eprintln!(
            "{}",
            p.crimson("[terminos] failed to initialize workspace PTY.")
        );
        return ExitCode::from(1);
    }

    let mut name_buf = [0 as c_char; 128];
    if unsafe { ptsname_r(master.0, name_buf.as_mut_ptr(), name_buf.len()) } != 0 {
        eprintln!("{}", p.crimson("[terminos] ptsname_r failed."));
        return ExitCode::from(1);
    }
    let slave_name = unsafe { CStr::from_ptr(name_buf.as_ptr()) };
    let Ok(slave_cstr) = CString::new(slave_name.to_bytes()) else {
        return ExitCode::from(1);
    };

    let slave_fd = unsafe { open(slave_cstr.as_ptr(), O_RDWR | O_NOCTTY) };
    if slave_fd < 0 {
        return ExitCode::from(1);
    }
    let mut slave = FdGuard(slave_fd);

    let mut ws = query_winsize();
    let mut child_ws = ws;
    child_ws.ws_row = ws.ws_row.saturating_sub(HEADER_ROWS).max(4);
    unsafe {
        ioctl(slave.0, TIOCSWINSZ, &child_ws);
    }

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
    let raw_guard = if unsafe { tcgetattr(STDIN_FILENO, &mut orig) } == 0 {
        let mut raw = orig;
        unsafe { cfmakeraw(&mut raw) };
        let active = unsafe { tcsetattr(STDIN_FILENO, TCSANOW, &raw) } == 0;
        Some(RawTermGuard {
            fd: STDIN_FILENO,
            orig,
            active,
        })
    } else {
        None
    };

    unsafe {
        signal(SIGWINCH, on_sigwinch);
        signal(SIGUSR1, on_sigusr1);
    }

    draw_header(&p, db_path, ws, true);

    let shell = env::var("SHELL")
        .ok()
        .filter(|s| !s.trim().is_empty() && Path::new(s).exists())
        .unwrap_or_else(|| {
            if Path::new("/bin/bash").exists() {
                "/bin/bash".to_string()
            } else {
                "/bin/sh".to_string()
            }
        });

    let mut cmd = Command::new(&shell);
    cmd.env("TERMINOS_WORKSPACE", "1")
        .env("TERMINOS_WORKSPACE_PID", std::process::id().to_string())
        .env("TERMINOS_SESSION_LOG", &log_path);

    let m_fd_child = master.0;
    let s_fd_child = slave.0;
    unsafe {
        cmd.pre_exec(move || {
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

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            drop(raw_guard);
            eprintln!(
                "{}",
                p.crimson(&format!("[terminos] failed to spawn shell {shell}: {e}"))
            );
            return ExitCode::from(1);
        }
    };

    unsafe {
        close(slave.0);
    }
    slave.0 = -1;

    let mut ring: VecDeque<u8> = VecDeque::with_capacity(MAX_LOG_BYTES);
    let mut dirty = false;
    let mut last_flush = Instant::now();
    let mut pfds = [
        PollFd {
            fd: STDIN_FILENO,
            events: POLLIN,
            revents: 0,
        },
        PollFd {
            fd: master.0,
            events: POLLIN,
            revents: 0,
        },
    ];
    let mut buf = [0u8; 4096];

    loop {
        if RESIZE_PENDING.swap(false, Ordering::SeqCst) {
            ws = query_winsize();
            child_ws = ws;
            child_ws.ws_row = ws.ws_row.saturating_sub(HEADER_ROWS).max(4);
            unsafe {
                ioctl(master.0, TIOCSWINSZ, &child_ws);
            }
            draw_header(&p, db_path, ws, false);
        }

        if REDRAW_PENDING.swap(false, Ordering::SeqCst) {
            draw_header(&p, db_path, ws, false);
        }

        pfds[0].revents = 0;
        pfds[1].revents = 0;
        let rc = unsafe { poll(pfds.as_mut_ptr(), 2, 200) };
        if rc < 0 {
            let err = io::Error::last_os_error();
            if err.raw_os_error() == Some(EINTR) {
                continue;
            }
            break;
        }

        if (pfds[0].revents & POLLIN) != 0 {
            let n = unsafe { read(STDIN_FILENO, buf.as_mut_ptr() as *mut c_void, buf.len()) };
            if n <= 0 {
                break;
            }
            let mut written = 0usize;
            let total = n as usize;
            while written < total {
                let w = unsafe {
                    write(
                        master.0,
                        buf[written..total].as_ptr() as *const c_void,
                        total - written,
                    )
                };
                if w <= 0 {
                    break;
                }
                written += w as usize;
            }
        }

        if (pfds[1].revents & POLLIN) != 0 {
            let n = unsafe { read(master.0, buf.as_mut_ptr() as *mut c_void, buf.len()) };
            if n > 0 {
                let slice = &buf[..n as usize];
                {
                    let mut out = io::stdout().lock();
                    let _ = out.write_all(slice);
                    let _ = out.flush();
                }
                for &b in slice {
                    if ring.len() >= MAX_LOG_BYTES {
                        ring.pop_front();
                    }
                    ring.push_back(b);
                }
                dirty = true;
            } else if n == 0 {
                break;
            } else {
                let err = io::Error::last_os_error();
                if err.raw_os_error() == Some(EIO) {
                    break;
                }
            }
        } else if (pfds[1].revents & POLLHUP) != 0 {
            break;
        }

        if dirty && last_flush.elapsed() >= Duration::from_millis(200) {
            flush_session_log(&log_path, &ring);
            dirty = false;
            last_flush = Instant::now();
        }
    }

    if dirty {
        flush_session_log(&log_path, &ring);
    }

    let status = child.wait();
    drop(raw_guard);
    let code = status.ok().and_then(|s| s.code()).unwrap_or(0);
    if code == 0 {
        ExitCode::SUCCESS
    } else {
        let byte = (code & 0xff) as u8;
        ExitCode::from(if byte == 0 { 1 } else { byte })
    }
}

#[cfg(not(unix))]
pub fn run_workspace(_db_path: &Path) -> ExitCode {
    ExitCode::from(1)
}
