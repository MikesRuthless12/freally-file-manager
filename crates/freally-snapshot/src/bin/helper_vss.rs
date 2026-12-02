//! `freally-helper-vss` — elevated Windows Volume Shadow Copy helper.
//!
//! The main `freally-ui` process spawns this binary via
//! `Start-Process -Verb RunAs` when it needs a VSS snapshot but does
//! not itself hold an Administrator token. The helper runs at High
//! integrity level (via UAC consent), opens the two named pipes whose
//! names it received on the command line, and serves the JSON-RPC
//! protocol defined in `freally_snapshot::rpc`.
//!
//! Wire:
//! - `--rpc-stdin=\\.\pipe\...-in` — the helper *reads* requests from
//!   this pipe. From the main process's point of view, it *writes* to
//!   this pipe (sends requests).
//! - `--rpc-stdout=\\.\pipe\...-out` — the helper *writes* responses
//!   here.
//!
//! On non-Windows platforms `main()` prints an explanatory error and
//! exits non-zero so nothing silently ships a no-op binary.

#[cfg(not(windows))]
fn main() {
    eprintln!("freally-helper-vss is Windows-only");
    std::process::exit(2);
}

#[cfg(windows)]
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let rpc_stdin = pick_arg(&args, "--rpc-stdin=");
    let rpc_stdout = pick_arg(&args, "--rpc-stdout=");
    let (rpc_stdin, rpc_stdout) = match (rpc_stdin, rpc_stdout) {
        (Some(a), Some(b)) => (a, b),
        _ => {
            eprintln!(
                "usage: freally-helper-vss --rpc-stdin=<pipe> --rpc-stdout=<pipe>\n\
                 (invoked by the main freally process; not a user-facing tool)"
            );
            std::process::exit(2);
        }
    };

    let rt = match tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    {
        Ok(r) => r,
        Err(e) => {
            eprintln!("freally-helper-vss: tokio runtime init failed: {e}");
            std::process::exit(3);
        }
    };

    // Elevated: open nothing but the local pipe pair the app made (S-3).
    if !windows_main::rpc_pipes_ok(&rpc_stdin, &rpc_stdout) {
        eprintln!("freally-helper-vss: refusing pipes with an unexpected name shape");
        std::process::exit(2);
    }

    std::process::exit(rt.block_on(windows_main::run(rpc_stdin, rpc_stdout)));
}

#[cfg(windows)]
fn pick_arg(args: &[String], prefix: &str) -> Option<String> {
    args.iter()
        .find_map(|a| a.strip_prefix(prefix).map(|s| s.to_string()))
}

#[cfg(windows)]
mod windows_main {
    use freally_snapshot::rpc::{self, Request, Response};
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeClient};

    /// Whether `stdin` / `stdout` are exactly the local pipe pair
    /// `vss::make_pipe_names` produces: `\\.\pipe\freally-vss-<id>-in` and
    /// `-out`, one id of 64 hex digits (32 in its fallback) in both. This
    /// process runs elevated, so a tampered argv must not point it at another
    /// machine over SMB, a file, or a system pipe (Gemini's review, S-3).
    pub(super) fn rpc_pipes_ok(stdin: &str, stdout: &str) -> bool {
        let id_of = |name: &str, end: &str| -> Option<String> {
            Some(
                name.strip_prefix(r"\\.\pipe\freally-vss-")?
                    .strip_suffix(end)?
                    .to_owned(),
            )
        };
        match (id_of(stdin, "-in"), id_of(stdout, "-out")) {
            (Some(a), Some(b)) => {
                a == b
                    && (a.len() == 64 || a.len() == 32)
                    && a.chars().all(|c| c.is_ascii_hexdigit())
            }
            _ => false,
        }
    }

    /// powershell with no console window of its own (one flashed up for
    /// every snapshot otherwise; the owner, 2026-11-17).
    #[cfg(not(feature = "vss-com"))]
    fn hide_console(cmd: &mut std::process::Command) -> &mut std::process::Command {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000) // CREATE_NO_WINDOW
    }

    /// The longest request line read. A request names a volume or a shadow
    /// id, so 64 KiB is room to spare.
    const MAX_REQUEST_BYTES: u64 = 64 * 1024;

    /// One request line, read no further than [`MAX_REQUEST_BYTES`];
    /// `Ok(None)` at EOF, and a longer line is an error that ends the
    /// loop (its shadows released). The line was read whole, as long as
    /// the peer liked, by an elevated process (Gemini's review, S-71).
    async fn read_request<R: tokio::io::AsyncBufRead + Unpin>(
        reader: &mut R,
    ) -> std::io::Result<Option<String>> {
        use tokio::io::AsyncReadExt;
        let mut line = String::new();
        let n = (&mut *reader)
            .take(MAX_REQUEST_BYTES + 1)
            .read_line(&mut line)
            .await?;
        if n == 0 {
            return Ok(None);
        }
        if line.len() as u64 > MAX_REQUEST_BYTES {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "request line over the limit",
            ));
        }
        Ok(Some(line))
    }

    pub(super) async fn run(in_pipe: String, out_pipe: String) -> i32 {
        let (reader, writer) = match connect_pipes(&in_pipe, &out_pipe).await {
            Ok(pair) => pair,
            Err(e) => {
                eprintln!("freally-helper-vss: pipe connect failed: {e}");
                return 4;
            }
        };
        let mut reader = BufReader::new(reader);
        let mut writer = writer;

        // Track shadow IDs we minted so we can best-effort-release on
        // EOF — the main process can die without sending `release` +
        // `shutdown` (e.g. `taskkill`), and leaking shadow copies is
        // ugly at scale.
        let mut owned: Vec<String> = Vec::new();

        // Bound consecutive malformed-JSON lines so a hijacked pipe
        // peer can't keep an elevated helper alive (and its owned
        // shadow copies mounted) indefinitely by streaming
        // garbage. Exit after MAX_BAD requests in a row; reset the
        // counter on every successful parse.
        const MAX_BAD: u32 = 5;
        let mut consecutive_bad: u32 = 0;
        loop {
            let line = match read_request(&mut reader).await {
                Ok(Some(line)) => line,
                // EOF. The main process closed the pipe without an
                // explicit shutdown — release everything we still own.
                Ok(None) => break,
                Err(e) => {
                    eprintln!("freally-helper-vss: read_line: {e}");
                    break;
                }
            };
            let req: Request = match serde_json::from_str(line.trim()) {
                Ok(r) => {
                    consecutive_bad = 0;
                    r
                }
                Err(e) => {
                    consecutive_bad = consecutive_bad.saturating_add(1);
                    let resp = Response::err(format!("bad request: {e}"));
                    let _ = write_response(&mut writer, &resp).await;
                    if consecutive_bad >= MAX_BAD {
                        eprintln!(
                            "freally-helper-vss: {consecutive_bad} consecutive malformed requests, exiting"
                        );
                        break;
                    }
                    continue;
                }
            };
            let (resp, exit) = handle(req, &mut owned).await;
            if write_response(&mut writer, &resp).await.is_err() {
                break;
            }
            if exit {
                break;
            }
        }

        // Best-effort cleanup of anything still owned.
        for id in owned.drain(..) {
            let _ = release_shadow(&id);
        }
        0
    }

    async fn connect_pipes(
        in_pipe: &str,
        out_pipe: &str,
    ) -> std::io::Result<(NamedPipeClient, NamedPipeClient)> {
        let reader = connect_one(in_pipe).await?;
        let writer = connect_one(out_pipe).await?;
        Ok((reader, writer))
    }

    async fn connect_one(name: &str) -> std::io::Result<NamedPipeClient> {
        // A tiny retry loop handles the window between the server
        // calling `CreateNamedPipeW` and the helper connecting. In
        // practice the parent creates the server ends before
        // Start-Process, but a stray `ERROR_PIPE_BUSY` still happens.
        for _ in 0..50 {
            match ClientOptions::new().open(name) {
                Ok(c) => return Ok(c),
                Err(e) if e.raw_os_error() == Some(231) /* PIPE_BUSY */ => {
                    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                }
                Err(e) => return Err(e),
            }
        }
        Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "named pipe still busy after 5 s",
        ))
    }

    async fn write_response(writer: &mut NamedPipeClient, resp: &Response) -> std::io::Result<()> {
        let line = serde_json::to_string(resp)
            .map_err(|e| std::io::Error::other(format!("encode: {e}")))?;
        writer.write_all(line.as_bytes()).await?;
        writer.write_all(b"\n").await?;
        writer.flush().await?;
        Ok(())
    }

    async fn handle(req: Request, owned: &mut Vec<String>) -> (Response, bool) {
        match req {
            Request::Hello { version } => {
                if version == rpc::PROTOCOL_VERSION {
                    let mut r = Response::ok();
                    r.version = Some(rpc::PROTOCOL_VERSION);
                    (r, false)
                } else {
                    (
                        Response::err(format!(
                            "protocol mismatch: got {version}, want {}",
                            rpc::PROTOCOL_VERSION
                        )),
                        false,
                    )
                }
            }
            Request::Create { volume } => match create_shadow(&volume) {
                Ok((id, dev)) => {
                    owned.push(id.clone());
                    let mut r = Response::ok();
                    r.shadow_id = Some(id);
                    r.device_path = Some(dev);
                    r.volume = Some(volume);
                    (r, false)
                }
                Err(msg) => (Response::err(msg), false),
            },
            // Only a shadow copy this helper made may be released: the caller
            // must not be able to delete an arbitrary System Restore point
            // through an elevated process (Gemini's review, S-3).
            Request::Release { shadow_id } if !owned.contains(&shadow_id) => (
                Response::err("refusing to release a shadow copy: not a snapshot this helper made"),
                false,
            ),
            Request::Release { shadow_id } => match release_shadow(&shadow_id) {
                Ok(()) => {
                    owned.retain(|id| id != &shadow_id);
                    (Response::ok(), false)
                }
                Err(msg) => (Response::err(msg), false),
            },
            Request::Shutdown => (Response::ok(), true),
        }
    }

    // VSS create / release primitives. With `vss-com` (default), the
    // helper goes straight to `IVssBackupComponents` via the lib's
    // re-exported COM port — same primitive the in-process snapshot
    // path uses. With `--no-default-features` we fall back to the
    // PowerShell + `Get-WmiObject Win32_ShadowCopy` shellout. Either
    // way the validation gates are unconditional: no path through
    // here lets a crafted volume string or shadow_id reach the
    // privileged backend without the shape check fronting it.

    #[cfg(feature = "vss-com")]
    fn create_shadow(volume: &str) -> Result<(String, String), String> {
        if !is_valid_drive_root(volume) {
            return Err(format!(
                "refusing to shadow non-drive-root volume {volume:?}; expected `X:\\\\`"
            ));
        }
        freally_snapshot::vss_com::create_shadow_via_com(volume)
    }

    #[cfg(not(feature = "vss-com"))]
    fn create_shadow(volume: &str) -> Result<(String, String), String> {
        // Validate the volume identifier before interpolation. The
        // pipe peer is the unprivileged caller (or, in a future
        // squat-attack scenario, an attacker — see the snapshot
        // helper review). Allow only the canonical Windows
        // drive-root shape `[A-Z]:\`; reject anything else with a
        // typed error so the elevated WMI call never sees a
        // crafted argument.
        if !is_valid_drive_root(volume) {
            return Err(format!(
                "refusing to shadow non-drive-root volume {volume:?}; expected `X:\\\\`"
            ));
        }
        let script = format!(
            concat!(
                "$ErrorActionPreference='Stop';",
                "$v='{vol}';",
                "$r=(Get-WmiObject -List Win32_ShadowCopy).Create($v,'ClientAccessible');",
                "if($r.ReturnValue -ne 0){{throw \"Create returned $($r.ReturnValue)\"}};",
                "$s=Get-WmiObject Win32_ShadowCopy | Where-Object {{ $_.ID -eq $r.ShadowID }};",
                "if(-not $s){{throw 'shadow not found after Create'}};",
                "Write-Output \"$($s.ID)`t$($s.DeviceObject)\""
            ),
            vol = ps_escape(volume),
        );
        // Absolute path defends against PATH hijack: the helper
        // inherits CWD from the elevation spawn (typically the
        // Tauri app's CWD, which on first launch can be the user's
        // Downloads folder). Windows' default lookup includes CWD
        // before %SystemRoot%\System32, so a `powershell.exe`
        // dropped into Downloads would otherwise execute at High
        // integrity.
        let out = hide_console(&mut std::process::Command::new(powershell_exe()))
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .output()
            .map_err(|e| format!("spawn powershell: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "powershell VSS create failed (code {:?}): {}",
                out.status.code(),
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let line = line.trim();
            if let Some((id, dev)) = line.split_once('\t') {
                return Ok((id.to_string(), dev.to_string()));
            }
        }
        Err(format!("could not parse shadow ID + device from: {text:?}"))
    }

    #[cfg(feature = "vss-com")]
    fn release_shadow(shadow_id: &str) -> Result<(), String> {
        if !is_valid_guid_brace(shadow_id) {
            return Err(format!(
                "refusing to release non-GUID shadow_id {shadow_id:?}"
            ));
        }
        freally_snapshot::vss_com::release_shadow_via_com(shadow_id)
    }

    #[cfg(not(feature = "vss-com"))]
    fn release_shadow(shadow_id: &str) -> Result<(), String> {
        // Reject anything that isn't the WMI GUID shape
        // `{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}` (case
        // insensitive). Defence-in-depth: even if a crafted pipe
        // peer slipped a script-fragment-bearing string past the
        // ps_escape doubling (which only handles `'`, not
        // newlines), the GUID shape leaves no room for one.
        if !is_valid_guid_brace(shadow_id) {
            return Err(format!(
                "refusing to release non-GUID shadow_id {shadow_id:?}"
            ));
        }
        let script = format!(
            concat!(
                "$ErrorActionPreference='Stop';",
                "$id='{id}';",
                "$s=Get-WmiObject Win32_ShadowCopy | Where-Object {{ $_.ID -eq $id }};",
                "if($s){{ $s.Delete() }}"
            ),
            id = ps_escape(shadow_id),
        );
        let out = hide_console(&mut std::process::Command::new(powershell_exe()))
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .output()
            .map_err(|e| format!("spawn powershell: {e}"))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(format!(
                "powershell VSS delete failed (code {:?}): {}",
                out.status.code(),
                String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    }

    /// Resolve the absolute path to PowerShell. Falls back to
    /// `%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe`
    /// when the env var is missing.
    #[cfg(not(feature = "vss-com"))]
    fn powershell_exe() -> String {
        let sysroot = std::env::var("SystemRoot")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| r"C:\Windows".to_string());
        format!(r"{sysroot}\System32\WindowsPowerShell\v1.0\powershell.exe")
    }

    /// Reject anything not matching `[A-Za-z]:\` exactly.
    fn is_valid_drive_root(s: &str) -> bool {
        let bytes = s.as_bytes();
        bytes.len() == 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\'
    }

    /// Accept `{` + 32 hex digits with 4 hyphens + `}` (Win32
    /// `Win32_ShadowCopy.ID` shape). Hyphen positions are 8/4/4/4/12.
    fn is_valid_guid_brace(s: &str) -> bool {
        let bytes = s.as_bytes();
        if bytes.len() != 38 {
            return false;
        }
        if bytes[0] != b'{' || bytes[37] != b'}' {
            return false;
        }
        for (i, &b) in bytes[1..37].iter().enumerate() {
            let want_hyphen = matches!(i, 8 | 13 | 18 | 23);
            if want_hyphen {
                if b != b'-' {
                    return false;
                }
            } else if !b.is_ascii_hexdigit() {
                return false;
            }
        }
        true
    }

    #[cfg(not(feature = "vss-com"))]
    fn ps_escape(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        for c in s.chars() {
            // Every quote PowerShell reads as single, the curly ones too, doubled.
            if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
                out.push(c);
            }
            out.push(c);
        }
        out
    }

    #[cfg(test)]
    mod guard_tests {
        use super::*;

        /// S-71 (Gemini, 2026-12-01): a request line was read whole,
        /// however long.
        #[tokio::test]
        async fn a_request_line_past_the_cap_is_refused() {
            let mut wire = vec![b'a'; MAX_REQUEST_BYTES as usize + 10];
            wire.push(b'\n');
            assert!(read_request(&mut BufReader::new(&wire[..])).await.is_err());
            let ok = b"{\"op\":\"x\"}\n";
            let line = read_request(&mut BufReader::new(&ok[..])).await.unwrap();
            assert_eq!(line.as_deref(), Some("{\"op\":\"x\"}\n"));
            assert!(
                read_request(&mut BufReader::new(&b""[..]))
                    .await
                    .unwrap()
                    .is_none()
            );
        }

        /// S-3 (Gemini, 2026-12-01): the elevated helper opens only the local
        /// pipe pair the app made, both with one id; anything else (another
        /// machine over SMB, a file, a system pipe, a mismatched pair) is
        /// refused before it is opened.
        #[test]
        fn only_the_apps_own_pipe_pair_is_opened() {
            let id = "ab".repeat(32);
            let (inp, outp) = (
                format!(r"\\.\pipe\freally-vss-{id}-in"),
                format!(r"\\.\pipe\freally-vss-{id}-out"),
            );
            assert!(rpc_pipes_ok(&inp, &outp));
            let short = "cd".repeat(16);
            assert!(rpc_pipes_ok(
                &format!(r"\\.\pipe\freally-vss-{short}-in"),
                &format!(r"\\.\pipe\freally-vss-{short}-out")
            ));
            for (a, b) in [
                (
                    format!(r"\\attacker\pipe\freally-vss-{id}-in"),
                    outp.clone(),
                ),
                (
                    inp.clone(),
                    format!(r"\\attacker\pipe\freally-vss-{id}-out"),
                ),
                (format!(r"\\.\pipe\freally-vss-{id}-out"), outp.clone()),
                (
                    inp.clone(),
                    format!(r"\\.\pipe\freally-vss-{}-out", "ef".repeat(32)),
                ),
                (
                    format!(r"\\.\pipe\freally-vss-{}-in", "zz".repeat(32)),
                    outp.clone(),
                ),
                (r"C:\Windows\Temp\x".to_string(), outp.clone()),
                (r"\\.\pipe\lsass".to_string(), outp.clone()),
            ] {
                assert!(!rpc_pipes_ok(&a, &b), "{a} / {b}");
            }
        }

        /// S-3: Release deletes only a shadow copy this helper made, never an
        /// arbitrary System Restore point named by the caller.
        #[test]
        fn release_refuses_a_shadow_it_did_not_make() {
            let rt = tokio::runtime::Builder::new_current_thread()
                .build()
                .unwrap();
            let mut owned = vec!["{11111111-1111-1111-1111-111111111111}".to_string()];
            let (resp, exit) = rt.block_on(handle(
                Request::Release {
                    shadow_id: "{22222222-2222-2222-2222-222222222222}".to_string(),
                },
                &mut owned,
            ));
            assert!(!resp.ok && !exit);
            assert!(
                resp.message
                    .unwrap_or_default()
                    .contains("not a snapshot this helper made")
            );
            assert_eq!(owned.len(), 1, "what it made is still tracked");
        }
    }

    #[cfg(all(test, not(feature = "vss-com")))]
    mod tests {
        /// PowerShell ends a single-quoted string at any of its four single
        /// quotes, the curly ones too: each doubled, as `'` is.
        #[test]
        fn every_quote_powershell_reads_as_single_is_doubled() {
            assert_eq!(super::ps_escape("it's"), "it''s");
            for q in ['\u{2018}', '\u{2019}', '\u{201A}', '\u{201B}'] {
                assert_eq!(
                    super::ps_escape(&format!("a{q}b")),
                    format!("a{q}{q}b"),
                    "{q:?}"
                );
            }
        }
    }
}
