//! One Recipe Box per user, like the original: a second launch hands its command line to the
//! running window and quits (original: Main 0x06000bd5, per-user Mutex 0x06000bca, IPC channel
//! 0x06000bcd/0x06000bce; the running window restores and activates itself in 0x06000bd8).
//!
//! Here the "channel" is a localhost socket; its port and a random token are written to a file in
//! the user's own data folder, so only this user's launches can reach it.

use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

fn info_path() -> PathBuf {
    let user = std::env::var("USERNAME").or_else(|_| std::env::var("USER")).unwrap_or_default();
    let safe: String = user.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    crate::storage::data_dir().join(format!("instance-{}.txt", safe))
}

fn new_token() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let mut h = RandomState::new().build_hasher();
    h.write_u64(crate::model::now_secs());
    h.write_u32(std::process::id());
    format!("{:016x}{:08x}", h.finish(), std::process::id())
}

/// Try to hand `args` to an already running Recipe Box. True = it took them (so quit).
pub fn signal_running(args: &[String]) -> bool {
    let Ok(text) = std::fs::read_to_string(info_path()) else { return false };
    let mut lines = text.lines();
    let (Some(port), Some(token)) = (lines.next().and_then(|p| p.trim().parse::<u16>().ok()), lines.next()) else { return false };
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(mut s) = TcpStream::connect_timeout(&addr, Duration::from_millis(400)) else { return false };
    let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
    let mut msg = format!("{}\n", token.trim());
    for a in args {
        msg.push_str(&a.replace('\n', " "));
        msg.push('\n');
    }
    msg.push_str("\u{4}\n");
    if s.write_all(msg.as_bytes()).is_err() {
        return false;
    }
    let mut reply = String::new();
    BufReader::new(s).read_line(&mut reply).is_ok() && reply.trim() == "ok"
}

/// True when another Recipe Box window is open and answering (connects, sends nothing).
pub fn is_running() -> bool {
    let Ok(text) = std::fs::read_to_string(info_path()) else { return false };
    let Some(port) = text.lines().next().and_then(|p| p.trim().parse::<u16>().ok()) else { return false };
    TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), Duration::from_millis(300)).is_ok()
}

/// Become the running instance: listen for later launches. Each message is that launch's
/// arguments (without the program name).
pub fn listen() -> Option<Receiver<Vec<String>>> {
    let listener = TcpListener::bind(("127.0.0.1", 0)).ok()?;
    let port = listener.local_addr().ok()?.port();
    let token = new_token();
    let path = info_path();
    if let Some(p) = path.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    std::fs::write(&path, format!("{}\n{}\n", port, token)).ok()?;
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for conn in listener.incoming().flatten() {
            let _ = conn.set_read_timeout(Some(Duration::from_secs(2)));
            let mut reader = BufReader::new(match conn.try_clone() {
                Ok(c) => c,
                Err(_) => continue,
            });
            let mut first = String::new();
            if reader.read_line(&mut first).is_err() || first.trim() != token {
                continue; // not one of this user's launches
            }
            let mut args = vec![];
            for line in (&mut reader).lines().map_while(Result::ok) {
                if line == "\u{4}" {
                    break;
                }
                args.push(line);
            }
            let mut c = conn;
            let _ = c.write_all(b"ok\n");
            if tx.send(args).is_err() {
                break;
            }
        }
    });
    Some(rx)
}

#[cfg(test)]
mod tests {
    #[test]
    fn second_launch_reaches_the_first() {
        // uses the real per-user info file; restore whatever was there afterwards
        let path = super::info_path();
        let saved = std::fs::read_to_string(&path).ok();
        let rx = super::listen().expect("listen");
        assert!(super::signal_running(&["https://example.com/soup".to_string()]));
        let got = rx.recv_timeout(std::time::Duration::from_secs(3)).unwrap();
        assert_eq!(got, vec!["https://example.com/soup".to_string()]);
        match saved {
            Some(t) => {
                let _ = std::fs::write(&path, t);
            }
            None => {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
}
