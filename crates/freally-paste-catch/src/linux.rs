//! Linux (X11): a grab of Ctrl+V on the root window.
//!
//! While a known file manager or the desktop is in front and the app wants
//! the paste, it is kept and handed over; otherwise the key is given back:
//! the grab is let go, Ctrl+V sent again (XTEST) to whatever is in front,
//! and the grab taken again. Wayland has no such grab: `run` says so.

use std::sync::Arc;

use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, GrabMode, KeyPressEvent, ModMask, Window};
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::wrapper::ConnectionExt as _;

use super::{CatchError, Catcher, Caught, folder_in_title, is_file_manager};

/// X keysym for `v`.
const XK_V: u32 = 0x0076;
/// `KeyPress` / `KeyRelease` for XTEST.
const KEY_PRESS: u8 = 2;
const KEY_RELEASE: u8 = 3;

/// Ctrl, with or without Caps Lock and Num Lock (Mod2), so the grab holds
/// whatever those are.
fn ctrl_variants() -> [ModMask; 4] {
    let ctrl = ModMask::CONTROL;
    [
        ctrl,
        ctrl | ModMask::LOCK,
        ctrl | ModMask::M2,
        ctrl | ModMask::LOCK | ModMask::M2,
    ]
}

fn atom(conn: &impl Connection, name: &str) -> Option<u32> {
    conn.intern_atom(false, name.as_bytes())
        .ok()?
        .reply()
        .ok()
        .map(|r| r.atom)
}

fn property(conn: &impl Connection, window: Window, name: u32, kind: u32) -> Option<Vec<u8>> {
    let reply = conn
        .get_property(false, window, name, kind, 0, 4096)
        .ok()?
        .reply()
        .ok()?;
    Some(reply.value)
}

fn active_window(conn: &impl Connection, root: Window) -> Option<Window> {
    let net_active = atom(conn, "_NET_ACTIVE_WINDOW")?;
    let value = property(conn, root, net_active, AtomEnum::WINDOW.into())?;
    let bytes: [u8; 4] = value.get(..4)?.try_into().ok()?;
    Some(u32::from_ne_bytes(bytes))
}

fn wm_class(conn: &impl Connection, window: Window) -> String {
    property(
        conn,
        window,
        AtomEnum::WM_CLASS.into(),
        AtomEnum::STRING.into(),
    )
    .map(|v| String::from_utf8_lossy(&v).into_owned())
    .unwrap_or_default()
}

fn title(conn: &impl Connection, window: Window) -> String {
    let utf8 = atom(conn, "UTF8_STRING");
    let name = atom(conn, "_NET_WM_NAME");
    match (name, utf8) {
        (Some(name), Some(utf8)) => property(conn, window, name, utf8),
        _ => None,
    }
    .or_else(|| {
        property(
            conn,
            window,
            AtomEnum::WM_NAME.into(),
            AtomEnum::STRING.into(),
        )
    })
    .map(|v| String::from_utf8_lossy(&v).into_owned())
    .unwrap_or_default()
}

fn v_keycode(conn: &impl Connection) -> Option<u8> {
    let setup = conn.setup();
    let (min, max) = (setup.min_keycode, setup.max_keycode);
    let map = conn
        .get_keyboard_mapping(min, max - min + 1)
        .ok()?
        .reply()
        .ok()?;
    let per = usize::from(map.keysyms_per_keycode);
    map.keysyms
        .chunks(per.max(1))
        .position(|syms| syms.contains(&XK_V))
        .and_then(|i| u8::try_from(i).ok())
        .map(|i| min + i)
}

fn grab(conn: &impl Connection, root: Window, key: u8, on: bool) {
    for mods in ctrl_variants() {
        let _ = if on {
            conn.grab_key(false, root, mods, key, GrabMode::ASYNC, GrabMode::ASYNC)
                .map(|c| c.ignore_error())
        } else {
            conn.ungrab_key(key, root, mods).map(|c| c.ignore_error())
        };
    }
    let _ = conn.flush();
}

/// Give the key back: Ctrl+V again to what is in front, the grab off
/// meanwhile.
fn pass_on(conn: &impl Connection, root: Window, key: u8, ctrl_key: u8) {
    grab(conn, root, key, false);
    for (kind, code) in [
        (KEY_PRESS, ctrl_key),
        (KEY_PRESS, key),
        (KEY_RELEASE, key),
        (KEY_RELEASE, ctrl_key),
    ] {
        let _ = conn
            .xtest_fake_input(kind, code, x11rb::CURRENT_TIME, root, 0, 0, 0)
            .map(|c| c.ignore_error());
    }
    let _ = conn.sync();
    grab(conn, root, key, true);
}

fn ctrl_keycode(conn: &impl Connection) -> Option<u8> {
    let map = conn.get_modifier_mapping().ok()?.reply().ok()?;
    let per = usize::from(map.keycodes_per_modifier());
    // Index 2 is Control in the modifier map.
    map.keycodes
        .get(2 * per..3 * per)?
        .iter()
        .copied()
        .find(|k| *k != 0)
}

pub fn run(catcher: impl Catcher) -> Result<(), CatchError> {
    if std::env::var_os("WAYLAND_DISPLAY").is_some() && std::env::var_os("DISPLAY").is_none() {
        return Err(CatchError::Unsupported(
            "Wayland lets no app watch another's keys",
        ));
    }
    let (conn, screen) = x11rb::connect(None).map_err(|e| CatchError::Failed(e.to_string()))?;
    let root = conn
        .setup()
        .roots
        .get(screen)
        .ok_or(CatchError::Failed("no screen".to_string()))?
        .root;
    let key =
        v_keycode(&conn).ok_or(CatchError::Failed("no V key on this keyboard".to_string()))?;
    let ctrl_key = ctrl_keycode(&conn).ok_or(CatchError::Failed(
        "no Ctrl key on this keyboard".to_string(),
    ))?;
    let catcher = Arc::new(catcher);
    grab(&conn, root, key, true);
    loop {
        let event = conn
            .wait_for_event()
            .map_err(|e| CatchError::Failed(e.to_string()))?;
        let Event::KeyPress(KeyPressEvent { detail, .. }) = event else {
            continue;
        };
        if detail != key {
            continue;
        }
        let front = active_window(&conn, root);
        let in_file_manager = front.is_some_and(|w| is_file_manager(&wm_class(&conn, w)));
        if in_file_manager && catcher.wants() {
            let destination = front.and_then(|w| folder_in_title(&title(&conn, w)));
            let catcher = Arc::clone(&catcher);
            std::thread::spawn(move || {
                catcher.caught(Caught {
                    destination,
                    is_move: false,
                })
            });
        } else {
            pass_on(&conn, root, key, ctrl_key);
        }
    }
}
