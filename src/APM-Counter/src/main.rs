//! Show actions per minute in the tmux status bar.
//!
//! Started by config/plugins.conf with run-shell -b. Counts key and mouse
//! button releases and mirrors the totals into the tmux user options @apm
//! (last 60 seconds) and @apm_avg (average since start).
//!
//! Exits 0 if this tmux server already has a counter, 1 on any failure.

use std::collections::VecDeque;
use std::env;
use std::os::linux::net::SocketAddrExt;
use std::os::unix::net::{SocketAddr, UnixListener};
use std::path::Path;
use std::process::{exit, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use rdev::{listen, Button, EventType};

const WINDOW: Duration = Duration::from_secs(60);
const REFRESH: Duration = Duration::from_secs(1);

struct Counter {
    started: Instant,
    total: u64,
    recent: VecDeque<Instant>,
}

impl Counter {
    fn new(now: Instant) -> Self {
        Counter {
            started: now,
            total: 0,
            recent: VecDeque::new(),
        }
    }

    fn record(&mut self, now: Instant) {
        self.total += 1;
        self.recent.push_back(now);
    }

    /// Actions in the last 60 seconds.
    fn apm(&mut self, now: Instant) -> u64 {
        while let Some(&oldest) = self.recent.front() {
            if now.duration_since(oldest) < WINDOW {
                break;
            }
            self.recent.pop_front();
        }
        self.recent.len() as u64
    }

    /// Average per minute since start. The first minute counts as a whole
    /// one, so a few early key presses do not show up as a huge rate.
    fn average(&self, now: Instant) -> u64 {
        let elapsed = now.duration_since(self.started).max(WINDOW);
        (self.total as f64 * 60.0 / elapsed.as_secs_f64()).round() as u64
    }
}

fn fail(message: &str) -> ! {
    eprintln!("apm_counter: {message}");
    exit(1);
}

/// The server PID is the second field of $TMUX: socket,pid,session.
fn tmux_server_pid() -> Option<String> {
    let tmux = env::var("TMUX").ok()?;
    tmux.rsplit(',').nth(1).map(str::to_owned)
}

/// Use the X display the tmux server was started on.
///
/// run-shell passes on the current session's environment, which after an SSH
/// attach names a forwarded display (or none), not this machine's keyboard.
fn use_server_display() {
    for name in ["DISPLAY", "XAUTHORITY"] {
        let output = Command::new("tmux")
            .args(["show-environment", "-g", name])
            .stderr(Stdio::null())
            .output();
        let value = output.ok().and_then(|out| {
            let line = String::from_utf8(out.stdout).ok()?;
            let (_, value) = line.trim_end().split_once('=')?;
            Some(value.to_owned())
        });
        match value {
            Some(value) => env::set_var(name, value),
            None => env::remove_var(name),
        }
    }
}

fn publish(apm: u64, average: u64) {
    let (apm, average) = (apm.to_string(), average.to_string());
    let _ = Command::new("tmux")
        .args(["set", "-g", "@apm_avg", &average, ";"])
        .args(["set", "-g", "@apm", &apm])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn main() {
    let Some(server_pid) = tmux_server_pid() else {
        fail("must be started from inside tmux");
    };

    // One counter per tmux server: reloading the config keeps the running one
    // and its average. An abstract socket disappears with the process, so it
    // cannot go stale.
    let name = format!("tmux-apm-{server_pid}");
    let _lock = match SocketAddr::from_abstract_name(name)
        .and_then(|address| UnixListener::bind_addr(&address))
    {
        Ok(lock) => lock,
        Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => return,
        Err(error) => fail(&format!("cannot create lock: {error}")),
    };

    use_server_display();

    let counter = Arc::new(Mutex::new(Counter::new(Instant::now())));
    let listener_counter = Arc::clone(&counter);
    thread::spawn(move || {
        let result = listen(move |event| {
            match event.event_type {
                // X reports horizontal scrolling as buttons 6 and 7.
                EventType::ButtonRelease(Button::Unknown(6 | 7)) => (),
                EventType::KeyRelease(_) | EventType::ButtonRelease(_) => {
                    listener_counter.lock().unwrap().record(Instant::now());
                }
                _ => (),
            }
        });
        // listen() only returns when it can no longer receive input.
        fail(&format!("input listener stopped: {result:?}"));
    });

    let server = format!("/proc/{server_pid}");
    let mut shown = None;
    while Path::new(&server).exists() {
        thread::sleep(REFRESH);
        let now = Instant::now();
        let current = {
            let mut counter = counter.lock().unwrap();
            (counter.apm(now), counter.average(now))
        };
        if shown != Some(current) {
            publish(current.0, current.1);
            shown = Some(current);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(seconds: u64) -> Duration {
        Duration::from_secs(seconds)
    }

    #[test]
    fn steady_rate_is_reported_exactly() {
        let start = Instant::now();
        let mut counter = Counter::new(start);
        // Two actions per second for three minutes is 120 APM.
        for half_second in 1..=360 {
            counter.record(start + Duration::from_millis(500 * half_second));
        }
        let now = start + secs(180);
        assert_eq!(counter.apm(now), 120);
        assert_eq!(counter.average(now), 120);
    }

    #[test]
    fn old_actions_leave_apm_but_stay_in_average() {
        let start = Instant::now();
        let mut counter = Counter::new(start);
        for _ in 0..60 {
            counter.record(start);
        }
        assert_eq!(counter.apm(start + secs(59)), 60);
        assert_eq!(counter.apm(start + secs(60)), 0);
        assert_eq!(counter.average(start + secs(120)), 30);
    }

    #[test]
    fn early_actions_do_not_spike() {
        let start = Instant::now();
        let mut counter = Counter::new(start);
        counter.record(start);
        assert_eq!(counter.apm(start + secs(1)), 1);
        assert_eq!(counter.average(start + secs(1)), 1);
    }
}
