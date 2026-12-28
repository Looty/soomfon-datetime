//! The real exe against a fake host.
//! `SLOW=1 cargo test --release --test host -- --nocapture` also waits for a minute tick and
//! prints the private working set.

use base64::Engine;
use deck_plugin_sdk::serde_json::{Value, json};
use soomfon_datetime::clock::LocalTime;
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};
use tungstenite::{Message, WebSocket};

struct Plugin(Child);

impl Drop for Plugin {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn send(ws: &mut WebSocket<TcpStream>, event: &str, context: &str, settings: Value) {
    let payload = json!({ "settings": settings });
    let msg = json!({ "event": event, "action": "com.soomfondatetime.clock", "context": context, "payload": payload });
    ws.send(Message::text(msg.to_string())).unwrap();
}

fn next(ws: &mut WebSocket<TcpStream>, timeout: Duration) -> Option<Value> {
    // Polled: on Windows a socket whose read timed out may not be usable afterwards.
    let deadline = Instant::now() + timeout;
    loop {
        match ws.read() {
            Ok(Message::Text(text)) => return Some(deck_plugin_sdk::serde_json::from_str(&text).unwrap()),
            Ok(other) => panic!("unexpected frame: {other:?}"),
            Err(tungstenite::Error::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if Instant::now() >= deadline {
                    return None;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(e) => panic!("connection lost: {e}"),
        }
    }
}

/// The exe and its images in a `.sdPlugin` folder of their own, as installed.
fn install() -> PathBuf {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("com.soomfondatetime.sdPlugin");
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("com.soomfondatetime.sdPlugin");
    std::fs::create_dir_all(folder.join("images")).unwrap();
    std::fs::copy(source.join("images/icon.png"), folder.join("images/icon.png")).unwrap();
    let exe = folder.join("soomfon-datetime.exe");
    std::fs::copy(env!("CARGO_BIN_EXE_soomfon-datetime"), &exe).unwrap();
    let _ = std::fs::remove_file(folder.join("log.txt"));
    exe
}

/// The images for `count` keys, by context.
fn images(ws: &mut WebSocket<TcpStream>, count: usize) -> std::collections::BTreeMap<String, String> {
    (0..count)
        .map(|_| {
            let m = next(ws, Duration::from_secs(10)).expect("an image");
            assert_eq!(m["event"], "setImage");
            let image = m["payload"]["image"].as_str().unwrap();
            let data = image.strip_prefix("data:image/png;base64,").unwrap();
            let png = base64::engine::general_purpose::STANDARD.decode(data).unwrap();
            // IHDR: width and height, the size of the icon.
            assert_eq!(png[16..24], [0, 0, 0, 144, 0, 0, 0, 144]);
            (m["context"].as_str().unwrap().into(), image.into())
        })
        .collect()
}

fn quiet(ws: &mut WebSocket<TcpStream>) {
    // A minute boundary may legitimately redraw, so stay clear of one.
    while LocalTime::now().second >= 57 {
        std::thread::sleep(Duration::from_millis(500));
        while next(ws, Duration::from_millis(100)).is_some() {}
    }
    assert_eq!(next(ws, Duration::from_millis(1500)), None);
}

#[test]
fn appear_settings_press_wake_disappear() {
    // Keeps the image comparisons inside one minute.
    while LocalTime::now().second >= 50 {
        std::thread::sleep(Duration::from_millis(500));
    }
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    let exe = install();
    let mut plugin = Plugin(
        Command::new(&exe)
            .args(["-port", &port, "-pluginUUID", "test.uuid", "-registerEvent", "registerPlugin", "-info", "{}"])
            .spawn()
            .unwrap(),
    );
    let mut ws = tungstenite::accept(listener.accept().unwrap().0).unwrap();
    ws.get_ref().set_nonblocking(true).unwrap();
    let register = next(&mut ws, Duration::from_secs(5)).unwrap();
    assert_eq!(register, json!({ "event": "registerPlugin", "uuid": "test.uuid" }));

    send(&mut ws, "willAppear", "a", json!({ "timeFormat": "24h", "language": "he" }));
    let first = images(&mut ws, 1)["a"].clone();
    send(&mut ws, "willAppear", "b", json!({ "timeFormat": "12h" }));
    let both = images(&mut ws, 2);
    assert_eq!(both["a"], first);
    assert_ne!(both["b"], first);

    send(&mut ws, "didReceiveSettings", "a", json!({ "timeFormat": "12h" }));
    let same = images(&mut ws, 2);
    assert_eq!(same["a"], same["b"]);

    send(&mut ws, "keyDown", "a", json!({}));
    images(&mut ws, 2);
    ws.send(Message::text(r#"{"event":"systemDidWakeUp"}"#)).unwrap();
    images(&mut ws, 2);

    send(&mut ws, "willDisappear", "b", json!({}));
    send(&mut ws, "keyDown", "a", json!({}));
    assert_eq!(images(&mut ws, 1).keys().collect::<Vec<_>>(), ["a"]);
    quiet(&mut ws);

    if std::env::var_os("SLOW").is_some() {
        slow(&mut ws, plugin.0.id());
    }

    drop(ws);
    let start = Instant::now();
    while plugin.0.try_wait().unwrap().is_none() {
        assert!(start.elapsed() < Duration::from_secs(5), "plugin outlived the host");
        std::thread::sleep(Duration::from_millis(50));
    }
    let log = std::fs::read_to_string(exe.with_file_name("log.txt")).unwrap_or_default();
    assert_eq!(log, "", "the plugin logged errors");
}

fn private_working_set(pid: u32) -> String {
    let query = format!(
        "(Get-CimInstance Win32_PerfRawData_PerfProc_Process -Filter 'IDProcess={pid}').WorkingSetPrivate / 1MB"
    );
    let out = Command::new("powershell.exe").args(["-NoProfile", "-Command", &query]).output().unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn slow(ws: &mut WebSocket<TcpStream>, pid: u32) {
    send(ws, "didReceiveSettings", "a", json!({ "timeFormat": "24h", "language": "he" }));
    images(ws, 1);
    for round in [5, 50, 500] {
        for _ in 0..round {
            send(ws, "keyDown", "a", json!({}));
            images(ws, 1);
        }
        std::thread::sleep(Duration::from_secs(2));
        while next(ws, Duration::from_millis(100)).is_some() {}
        println!("private working set after {round} more redraws: {} MB", private_working_set(pid));
    }
    assert!(next(ws, Duration::from_secs(62)).is_some(), "no redraw on the minute");
    let t = LocalTime::now();
    println!("minute tick at :{:02}.{:03}", t.second, t.millis);
    assert!(t.second == 0, "tick was late");
    println!("private working set after the tick: {} MB", private_working_set(pid));
}
