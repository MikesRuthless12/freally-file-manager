//! Roadmap 17.5aj — THE COPY CHAIN (owner, 2026-11-22: *"when you do multiple copying processes
//! and it opens my app with it being the default copying process, can we chain multiple small
//! versions of the app one after the other from top to bottom so that they are all 3
//! connected"*; *"maximize each individual one to see the entire file list or restore it to go
//! back to the 3 chained together"*; *"when one ends it should remove that part of the chain"*).
//!
//! Every copy Freally takes from Explorer (a paste, a drag handed over, the chooser answered
//! "Freally") gets a small panel of its own, never the full window. The panels hang edge to edge,
//! top to bottom, one width, from the top right of the screen; dragging any panel's bar moves the
//! whole chain. **Expand** shows that job in the main window with its file list (the chain closes
//! up around it); **Back to the chain** puts it back in its place. A panel whose copy ended
//! cleanly leaves after saying Done; one with errors, skipped files or conflicts stays until the
//! person closes it; a cancelled one leaves (the panel's page decides, `src/lib/chain.ts`). The
//! chain closes up as each one leaves.
//!
//! Positions are logical pixels. The panels are moved by the page's own drag ([`chain_drag`]),
//! never by the system's, so no move the app makes comes back as one the person made.

use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};

use serde::Serialize;
use tauri::{AppHandle, Emitter, LogicalPosition, Manager, WebviewUrl, WebviewWindowBuilder};

/// Every panel's window label is this and its job's id (its capability is `chain.json`).
pub const PANEL_PREFIX: &str = "chain-";
/// A panel's size, logical pixels.
pub const PANEL_WIDTH: f64 = 440.0;
pub const PANEL_HEIGHT: f64 = 150.0;
/// From the work area's top right corner to the first panel.
const MARGIN: f64 = 16.0;
/// Sent to every window when the chain changes: [`ChainDto`].
pub const EVENT_CHAIN_CHANGED: &str = "chain-changed";
/// Sent to the main window by Expand: the job to show (`{ id }`).
pub const EVENT_CHAIN_FOCUS: &str = "chain-focus-job";
/// The main window's label.
const MAIN: &str = "main";

#[derive(Default)]
struct Chain {
    /// The chained jobs, top to bottom.
    order: Vec<u64>,
    /// Those shown in the main window just now (Expand): out of the chain until restored.
    expanded: HashSet<u64>,
    /// The first panel's top left corner, once the chain has one.
    anchor: Option<(f64, f64)>,
    /// The job whose Expand brought up a hidden main window: Back to the chain hides it again.
    main_shown_for: Option<u64>,
}

static CHAIN: LazyLock<Mutex<Chain>> = LazyLock::new(|| Mutex::new(Chain::default()));

/// What the windows are told: the chained jobs, and which are expanded.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChainDto {
    pub members: Vec<u64>,
    pub expanded: Vec<u64>,
}

/// A job's panel label.
pub fn label(job: u64) -> String {
    format!("{PANEL_PREFIX}{job}")
}

/// The job a panel label names, if it is one.
pub fn job_of(label: &str) -> Option<u64> {
    label.strip_prefix(PANEL_PREFIX)?.parse().ok()
}

/// Where each panel sits: top to bottom from `anchor`, `step` apart, the expanded ones left out
/// (the chain closes up around them, and around any that left).
pub fn layout(
    anchor: (f64, f64),
    step: f64,
    order: &[u64],
    expanded: &HashSet<u64>,
) -> Vec<(u64, (f64, f64))> {
    order
        .iter()
        .filter(|job| !expanded.contains(job))
        .enumerate()
        .map(|(at, &job)| (job, (anchor.0, anchor.1 + step * at as f64)))
        .collect()
}

/// The first panel's place: the work area's top right corner, a margin in.
pub fn first_anchor(work_origin: (f64, f64), work_size: (f64, f64)) -> (f64, f64) {
    (
        work_origin.0 + work_size.0 - PANEL_WIDTH - MARGIN,
        work_origin.1 + MARGIN,
    )
}

/// The anchor after a drag of `(dx, dy)`, kept on screen: the chain's top left corner stays
/// inside the work area, so its bar can always be reached again.
pub fn dragged(
    anchor: (f64, f64),
    dx: f64,
    dy: f64,
    work_origin: (f64, f64),
    work_size: (f64, f64),
) -> (f64, f64) {
    let max_x = (work_origin.0 + work_size.0 - PANEL_WIDTH).max(work_origin.0);
    let max_y = (work_origin.1 + work_size.1 - PANEL_HEIGHT).max(work_origin.1);
    (
        (anchor.0 + dx).clamp(work_origin.0, max_x),
        (anchor.1 + dy).clamp(work_origin.1, max_y),
    )
}

fn snapshot(chain: &Chain) -> ChainDto {
    ChainDto {
        members: chain.order.clone(),
        expanded: chain
            .order
            .iter()
            .copied()
            .filter(|job| chain.expanded.contains(job))
            .collect(),
    }
}

/// The primary screen's work area in logical pixels (the whole screen where it can't be read).
fn work_area(app: &AppHandle) -> ((f64, f64), (f64, f64)) {
    match app.primary_monitor() {
        Ok(Some(monitor)) => {
            let scale = monitor.scale_factor();
            let area = monitor.work_area();
            (
                (
                    f64::from(area.position.x) / scale,
                    f64::from(area.position.y) / scale,
                ),
                (
                    f64::from(area.size.width) / scale,
                    f64::from(area.size.height) / scale,
                ),
            )
        }
        _ => ((0.0, 0.0), (1280.0, 720.0)),
    }
}

/// Every panel to its place, the expanded ones hidden; then every window told.
fn relayout(app: &AppHandle) {
    let (places, hidden, dto) = {
        let Ok(chain) = CHAIN.lock() else {
            return;
        };
        (
            chain
                .anchor
                .map(|anchor| layout(anchor, PANEL_HEIGHT, &chain.order, &chain.expanded))
                .unwrap_or_default(),
            chain.expanded.iter().copied().collect::<Vec<_>>(),
            snapshot(&chain),
        )
    };
    for (job, (x, y)) in places {
        if let Some(panel) = app.get_webview_window(&label(job)) {
            let _ = panel.set_position(LogicalPosition::new(x, y));
            let _ = panel.show();
        }
    }
    for job in hidden {
        if let Some(panel) = app.get_webview_window(&label(job)) {
            let _ = panel.hide();
        }
    }
    let _ = app.emit(EVENT_CHAIN_CHANGED, dto);
}

/// A panel for each of `job_ids` (a copy Freally took from Explorer), at the foot of the chain.
/// Async: a window made from a synchronous command, which Tauri runs on the main thread,
/// deadlocks on Windows (as `dropstack_toggle_window`).
#[tauri::command]
pub async fn chain_open(app: AppHandle, job_ids: Vec<u64>) -> Result<(), String> {
    let work = work_area(&app);
    for job in job_ids {
        // Its place is known before its window exists, so it never shows anywhere else.
        let place = {
            let mut chain = CHAIN.lock().map_err(|_| "chain lock poisoned")?;
            if chain.order.contains(&job) {
                continue;
            }
            let anchor = *chain
                .anchor
                .get_or_insert_with(|| first_anchor(work.0, work.1));
            chain.order.push(job);
            layout(anchor, PANEL_HEIGHT, &chain.order, &chain.expanded)
                .into_iter()
                .find(|(j, _)| *j == job)
                .map(|(_, at)| at)
                .unwrap_or(anchor)
        };
        if app.get_webview_window(&label(job)).is_some() {
            continue;
        }
        let built =
            WebviewWindowBuilder::new(&app, label(job), WebviewUrl::App("chain.html".into()))
                .title("Freally File Manager")
                .inner_size(PANEL_WIDTH, PANEL_HEIGHT)
                .position(place.0, place.1)
                .resizable(false)
                .maximizable(false)
                .decorations(false)
                .focused(false)
                .build();
        if let Err(e) = built {
            // No panel: the copy shows in the main window, as before the chain, never unseen
            // (the closeout's review, 2026-12-05).
            forget(&app, job);
            show_in_main(&app, job);
            return Err(e.to_string());
        }
    }
    relayout(&app);
    Ok(())
}

/// The chain as it stands (a window that opens later asks).
#[tauri::command]
pub fn chain_state() -> ChainDto {
    CHAIN
        .lock()
        .map(|chain| snapshot(&chain))
        .unwrap_or(ChainDto {
            members: Vec::new(),
            expanded: Vec::new(),
        })
}

/// The panel's bar dragged by `(dx, dy)` logical pixels (or moved by the arrow keys): the whole
/// chain moves with it.
#[tauri::command]
pub fn chain_drag(app: AppHandle, dx: f64, dy: f64) -> Result<(), String> {
    if !dx.is_finite() || !dy.is_finite() {
        return Err("not a distance".into());
    }
    let work = work_area(&app);
    {
        let mut chain = CHAIN.lock().map_err(|_| "chain lock poisoned")?;
        let Some(anchor) = chain.anchor else {
            return Ok(());
        };
        chain.anchor = Some(dragged(anchor, dx, dy, work.0, work.1));
    }
    relayout(&app);
    Ok(())
}

/// Expand `job`: the one copy shown in the main window (another expanded before it goes back to
/// the chain). A main window the chain brought up stays up for the copy it now shows.
fn expand(chain: &mut Chain, job: u64, main_visible: bool) -> Result<(), String> {
    if !chain.order.contains(&job) {
        return Err(format!("job {job} is not in the chain"));
    }
    let brought_up = chain.main_shown_for.is_some() || !main_visible;
    chain.expanded.clear();
    chain.expanded.insert(job);
    chain.main_shown_for = brought_up.then_some(job);
    Ok(())
}

/// Back to the chain: `None` when `job` was not expanded, else whether the main window goes back
/// out of sight (the chain brought it up for this copy).
fn restore(chain: &mut Chain, job: u64) -> Option<bool> {
    if !chain.expanded.remove(&job) {
        return None;
    }
    let hide = chain.main_shown_for == Some(job);
    if hide {
        chain.main_shown_for = None;
    }
    Some(hide)
}

/// Expand: the job in the main window with its file list; the chain closes up around it.
#[tauri::command]
pub fn chain_expand(app: AppHandle, job: u64) -> Result<(), String> {
    let main = app
        .get_webview_window(MAIN)
        .ok_or("the main window is gone")?;
    {
        let mut chain = CHAIN.lock().map_err(|_| "chain lock poisoned")?;
        expand(&mut chain, job, main.is_visible().unwrap_or(true))?;
    }
    relayout(&app);
    show_in_main(&app, job);
    Ok(())
}

/// The main window up, in front, on `job`.
fn show_in_main(app: &AppHandle, job: u64) {
    if let Some(main) = app.get_webview_window(MAIN) {
        let _ = main.show();
        let _ = main.unminimize();
        let _ = main.set_focus();
    }
    let _ = app.emit_to(MAIN, EVENT_CHAIN_FOCUS, serde_json::json!({ "id": job }));
}

/// Back to the chain: the job's panel in its place again. A main window brought up by its Expand
/// goes back out of sight.
#[tauri::command]
pub fn chain_restore(app: AppHandle, job: u64) -> Result<(), String> {
    let hide_main = {
        let mut chain = CHAIN.lock().map_err(|_| "chain lock poisoned")?;
        let Some(hide) = restore(&mut chain, job) else {
            return Ok(());
        };
        hide
    };
    relayout(&app);
    if hide_main && let Some(main) = app.get_webview_window(MAIN) {
        let _ = main.hide();
    }
    if let Some(panel) = app.get_webview_window(&label(job)) {
        let _ = panel.set_focus();
    }
    Ok(())
}

/// The panel leaves the chain (its copy ended, or the person closed it); the chain closes up.
#[tauri::command]
pub fn chain_leave(app: AppHandle, job: u64) -> Result<(), String> {
    forget(&app, job);
    if let Some(panel) = app.get_webview_window(&label(job)) {
        let _ = panel.close();
    }
    Ok(())
}

/// Out of the chain, whatever closed its panel (the page, Alt+F4, the job removed).
pub fn forget(app: &AppHandle, job: u64) {
    let changed = match CHAIN.lock() {
        Ok(mut chain) => {
            let before = chain.order.len();
            chain.order.retain(|j| *j != job);
            chain.expanded.remove(&job);
            if chain.main_shown_for == Some(job) {
                chain.main_shown_for = None;
            }
            // An empty chain starts again at the top right.
            if chain.order.is_empty() {
                chain.anchor = None;
            }
            chain.order.len() != before
        }
        Err(_) => false,
    };
    if changed {
        relayout(app);
    }
}

/// A panel's window was destroyed (closed by any means): its job leaves the chain.
pub fn on_destroyed(app: &AppHandle, window_label: &str) {
    if let Some(job) = job_of(window_label) {
        forget(app, job);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_panels_label_names_its_job_and_nothing_else_is_one() {
        assert_eq!(label(42), "chain-42");
        assert_eq!(job_of("chain-42"), Some(42));
        assert_eq!(job_of("main"), None);
        assert_eq!(job_of("chain-"), None);
        assert_eq!(job_of("chain-x"), None);
        assert_eq!(job_of("paste-chooser"), None);
    }

    #[test]
    fn three_copies_hang_top_to_bottom_edge_to_edge() {
        let at = layout((100.0, 20.0), PANEL_HEIGHT, &[7, 8, 9], &HashSet::new());
        assert_eq!(
            at,
            vec![
                (7, (100.0, 20.0)),
                (8, (100.0, 20.0 + PANEL_HEIGHT)),
                (9, (100.0, 20.0 + 2.0 * PANEL_HEIGHT)),
            ]
        );
    }

    #[test]
    fn the_chain_closes_up_around_an_expanded_or_departed_panel() {
        let expanded: HashSet<u64> = [8].into_iter().collect();
        assert_eq!(
            layout((0.0, 0.0), 10.0, &[7, 8, 9], &expanded),
            vec![(7, (0.0, 0.0)), (9, (0.0, 10.0))]
        );
        // 3, 2, 1, 0: each leaving moves the rest up.
        assert_eq!(
            layout((0.0, 0.0), 10.0, &[9], &HashSet::new()),
            vec![(9, (0.0, 0.0))]
        );
        assert!(layout((0.0, 0.0), 10.0, &[], &HashSet::new()).is_empty());
    }

    #[test]
    fn the_first_panel_hangs_in_the_top_right_corner_of_the_work_area() {
        assert_eq!(
            first_anchor((0.0, 0.0), (1920.0, 1040.0)),
            (1920.0 - PANEL_WIDTH - MARGIN, MARGIN)
        );
        // A second screen to the left of the primary one, its origin negative.
        assert_eq!(
            first_anchor((-1280.0, 0.0), (1280.0, 680.0)),
            (-PANEL_WIDTH - MARGIN, MARGIN)
        );
    }

    #[test]
    fn a_drag_moves_the_chain_and_never_off_the_screen() {
        let work = ((0.0, 0.0), (1920.0, 1040.0));
        assert_eq!(
            dragged((1000.0, 100.0), -40.0, 25.0, work.0, work.1),
            (960.0, 125.0)
        );
        assert_eq!(
            dragged((10.0, 10.0), -500.0, -500.0, work.0, work.1),
            (0.0, 0.0)
        );
        assert_eq!(
            dragged((1000.0, 100.0), 5000.0, 5000.0, work.0, work.1),
            (1920.0 - PANEL_WIDTH, 1040.0 - PANEL_HEIGHT)
        );
    }

    fn chained(order: &[u64]) -> Chain {
        Chain {
            order: order.to_vec(),
            anchor: Some((0.0, 0.0)),
            ..Chain::default()
        }
    }

    /// Found by the closeout's review (2026-12-05): A expanded (the hidden main window brought up),
    /// then B; A sent back hid the main window while B was still out of the chain, so B had
    /// neither its panel nor the window. One copy is shown in the main window at a time: expanding
    /// another sends the first back, and the window stays up for the one shown.
    #[test]
    fn expanding_a_second_copy_sends_the_first_back_and_the_window_stays_for_it() {
        let mut chain = chained(&[1, 2]);
        expand(&mut chain, 1, false).unwrap();
        expand(&mut chain, 2, true).unwrap();
        assert_eq!(chain.expanded, [2].into_iter().collect());
        assert_eq!(
            restore(&mut chain, 1),
            None,
            "1 is back in the chain already"
        );
        assert_eq!(
            restore(&mut chain, 2),
            Some(true),
            "the window the chain brought up goes"
        );
        assert!(chain.expanded.is_empty());
    }

    #[test]
    fn a_window_the_person_had_open_stays_open() {
        let mut chain = chained(&[1]);
        expand(&mut chain, 1, true).unwrap();
        assert_eq!(restore(&mut chain, 1), Some(false));
    }

    #[test]
    fn only_a_chained_copy_expands() {
        let mut chain = chained(&[1]);
        assert!(expand(&mut chain, 9, false).is_err());
        assert!(chain.expanded.is_empty() && chain.main_shown_for.is_none());
    }

    #[test]
    fn the_windows_are_told_the_members_in_order_and_which_are_expanded() {
        let chain = Chain {
            order: vec![3, 1, 2],
            expanded: [2, 3].into_iter().collect(),
            anchor: Some((0.0, 0.0)),
            main_shown_for: None,
        };
        assert_eq!(
            snapshot(&chain),
            ChainDto {
                members: vec![3, 1, 2],
                expanded: vec![3, 2],
            }
        );
    }
}
