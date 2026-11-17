//! The Linux catch on a real X server (Xvfb in the Linux container, or a
//! desktop): a window named like Nautilus in front, Ctrl+V pressed (XTEST)
//! is caught; a window named like a terminal in front, Ctrl+V reaches it
//! untouched. Runs only where `DISPLAY` is set; skipped (and says so)
//! elsewhere.
#![cfg(target_os = "linux")]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use freally_paste_catch::{Catcher, Caught};
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{
    AtomEnum, ConnectionExt, CreateWindowAux, EventMask, PropMode, WindowClass,
};
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::wrapper::ConnectionExt as _;

#[derive(Clone, Default)]
struct Seen {
    caught: Arc<AtomicUsize>,
    last: Arc<Mutex<Option<Caught>>>,
}

impl Catcher for Seen {
    fn wants(&self) -> bool {
        true
    }
    fn caught(&self, paste: Caught) {
        *self.last.lock().unwrap() = Some(paste);
        self.caught.fetch_add(1, Ordering::SeqCst);
    }
}

fn atom(conn: &impl Connection, name: &str) -> u32 {
    conn.intern_atom(false, name.as_bytes())
        .unwrap()
        .reply()
        .unwrap()
        .atom
}

/// A window of the given class, made the active one (Xvfb has no window
/// manager: `_NET_ACTIVE_WINDOW` is set here, as one would).
fn front_window(conn: &impl Connection, root: u32, class: &str, title: &str) -> u32 {
    let win = conn.generate_id().unwrap();
    conn.create_window(
        x11rb::COPY_DEPTH_FROM_PARENT,
        win,
        root,
        0,
        0,
        200,
        100,
        0,
        WindowClass::INPUT_OUTPUT,
        0,
        &CreateWindowAux::new().event_mask(EventMask::KEY_PRESS),
    )
    .unwrap();
    let wm_class = format!("{class}\0{class}\0");
    conn.change_property8(
        PropMode::REPLACE,
        win,
        AtomEnum::WM_CLASS,
        AtomEnum::STRING,
        wm_class.as_bytes(),
    )
    .unwrap();
    let name = atom(conn, "_NET_WM_NAME");
    let utf8 = atom(conn, "UTF8_STRING");
    conn.change_property8(PropMode::REPLACE, win, name, utf8, title.as_bytes())
        .unwrap();
    conn.map_window(win).unwrap();
    let active = atom(conn, "_NET_ACTIVE_WINDOW");
    conn.change_property32(PropMode::REPLACE, root, active, AtomEnum::WINDOW, &[win])
        .unwrap();
    conn.set_input_focus(
        x11rb::protocol::xproto::InputFocus::POINTER_ROOT,
        win,
        x11rb::CURRENT_TIME,
    )
    .unwrap();
    conn.sync().unwrap();
    win
}

fn press_ctrl_v(conn: &impl Connection, root: u32) {
    let map = conn
        .get_keyboard_mapping(
            conn.setup().min_keycode,
            conn.setup().max_keycode - conn.setup().min_keycode + 1,
        )
        .unwrap()
        .reply()
        .unwrap();
    let per = usize::from(map.keysyms_per_keycode);
    let v = map
        .keysyms
        .chunks(per)
        .position(|s| s.contains(&0x76))
        .unwrap() as u8
        + conn.setup().min_keycode;
    let ctrl = map
        .keysyms
        .chunks(per)
        .position(|s| s.contains(&0xffe3))
        .unwrap() as u8
        + conn.setup().min_keycode;
    for (kind, code) in [(2u8, ctrl), (2, v), (3, v), (3, ctrl)] {
        conn.xtest_fake_input(kind, code, x11rb::CURRENT_TIME, root, 0, 0, 0)
            .unwrap();
    }
    conn.sync().unwrap();
}

fn wait(mut until: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(5);
    while Instant::now() < end {
        if until() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

#[test]
fn ctrl_v_in_a_file_manager_is_caught_and_anywhere_else_passes_on() {
    if std::env::var_os("DISPLAY").is_none() {
        eprintln!("SKIPPED: no X display (run under Xvfb)");
        return;
    }
    let seen = Seen::default();
    let catcher = seen.clone();
    std::thread::spawn(move || {
        let _ = freally_paste_catch::run(catcher);
    });
    std::thread::sleep(Duration::from_millis(500));

    let (conn, screen) = x11rb::connect(None).unwrap();
    let root = conn.setup().roots[screen].root;

    // A file manager in front, its title a folder: caught, with that folder.
    let here = std::env::temp_dir();
    let _fm = front_window(
        &conn,
        root,
        "org.gnome.Nautilus",
        &format!("{} - Files", here.display()),
    );
    press_ctrl_v(&conn, root);
    assert!(
        wait(|| seen.caught.load(Ordering::SeqCst) == 1),
        "Ctrl+V in Nautilus was not caught"
    );
    assert_eq!(
        seen.last
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .destination
            .as_deref(),
        Some(here.as_path())
    );

    // A terminal in front: not caught, and the key reaches it.
    let term = front_window(&conn, root, "gnome-terminal-server", "Terminal");
    press_ctrl_v(&conn, root);
    let mut reached = false;
    let end = Instant::now() + Duration::from_secs(5);
    while Instant::now() < end && !reached {
        while let Some(event) = conn.poll_for_event().unwrap() {
            if let Event::KeyPress(k) = event
                && k.event == term
            {
                reached = true;
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(
        seen.caught.load(Ordering::SeqCst),
        1,
        "a terminal's Ctrl+V was caught"
    );
    assert!(reached, "the terminal never got its Ctrl+V back");
}
