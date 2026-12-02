//! Runtime mobile-companion settings shape.
//!
//! Mirrored on disk by `freally-settings::MobileSettings` (stringly
//! typed so the settings crate stays free of axum / rustls /
//! reqwest). The Tauri runner converts via
//! [`crate::settings_bridge`].

use serde::{Deserialize, Serialize};

use crate::pairing::PairingRecord;

/// Top-level mobile settings. Off by default — a fresh install
/// ships with `pair_enabled = false` and the runner skips
/// registering the desktop peer-id with PeerJS until the user
/// flips the toggle on in Settings → Mobile.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct MobileSettings {
    /// Master toggle for new-device enrolment. When `true`, the
    /// Settings → Mobile panel shows the pairing QR + accepts new
    /// pairing handshakes. Off by default so a fresh install
    /// ships with no possibility of unintended pairings.
    pub pair_enabled: bool,
    /// "Always connect to mobile app" — when `true`, the runner
    /// registers the persisted `desktop_peer_id` with the PeerJS
    /// broker every time Freally File Manager launches, so already-paired
    /// phones can connect anytime the desktop is running.
    ///
    /// **Auto-connect requires at least one paired device.** If
    /// `auto_connect = true` but `pairings` is empty, the runner
    /// surfaces the first-launch onboarding flow (install QR +
    /// "Pair a phone first" prompt) instead of registering with
    /// the broker — there's no point announcing a peer-id that
    /// nothing on the LAN is going to dial. Flipping the toggle
    /// on with no pairings doesn't auto-register; the desktop
    /// shows the callout, the user installs the PWA + completes
    /// the pairing handshake, and from then on every launch
    /// auto-connects.
    pub auto_connect: bool,
    /// PeerJS broker URL. Empty string means the public default
    /// (`0.peerjs.com`); production deployments override with a
    /// self-hosted broker.
    pub peerjs_broker: String,
    /// Stable PeerJS peer-id the desktop registers under.
    /// Persisted across launches so already-paired phones can
    /// reconnect without re-pairing.
    pub desktop_peer_id: String,
    /// Persisted records of every device that has completed
    /// pairing.
    pub pairings: Vec<PairingRecord>,
}

impl MobileSettings {
    /// Drop a pairing record. No-op when the key isn't present.
    pub fn revoke(&mut self, key: &[u8; 32]) {
        self.pairings.retain(|p| &p.phone_public_key != key);
    }
}

/// Validate a PeerJS broker URL/host before the PWA's PeerJS
/// adapter dials it. Empty = use the upstream default. Otherwise
/// require a bare hostname or `https://`-only URL — refuse
/// `http://`, custom schemes, embedded paths/queries, and any
/// shape that could let a settings-import payload route the
/// signaling channel through an attacker-controlled server.
///
/// Returns `Ok(())` when the broker is acceptable, `Err(reason)`
/// otherwise.
pub fn validate_peerjs_broker(raw: &str) -> Result<(), String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    // Reject obvious URL-injection shapes: control chars, embedded
    // whitespace, path/query/fragment characters, user-info `@`,
    // backslash, embedded NUL.
    if trimmed.chars().any(|c| {
        c.is_control()
            || c.is_whitespace()
            || matches!(c, '@' | '\\' | '?' | '#' | '<' | '>' | '"' | '\'')
    }) {
        return Err("A broker address cannot contain spaces or any of @ \\ ? # < > \" '".into());
    }
    // Two acceptable shapes: a bare hostname (no scheme) or an
    // explicit `https://` URL whose authority matches a hostname.
    if let Some(rest) = trimmed.strip_prefix("https://") {
        // Same authority rules either side of the scheme — otherwise
        // `https://99999` slips through a check that `99999` fails. A
        // trailing `/` is the only path allowed: everything after the
        // first `/` was dropped unread, so `https://0.peerjs.com/../evil`
        // passed (Gemini's review, S-66).
        let authority = rest.strip_suffix('/').unwrap_or(rest);
        if authority.contains('/') {
            return Err("A broker address is a host, with no path after it".into());
        }
        validate_authority(authority)
    } else if trimmed.contains("://") {
        Err("A broker address must start with https:// if it gives a scheme".into())
    } else {
        validate_authority(trimmed)
    }
}

/// Check a `host[:port]` authority is somewhere the phone can actually
/// reach a broker.
///
/// Two separate failures were possible here, and the field caught
/// neither. The character-class check this replaced let anything
/// alphanumeric through, so `99999` and `dddddd` were accepted. And a
/// well-formed host that is not under `peerjs.com` — `broker.example.com`,
/// `192.168.1.10:9000`, `localhost:9000` — was accepted too, then never
/// connected: the phone app ships
/// `connect-src 'self' wss://*.peerjs.com https://*.peerjs.com`, so its
/// own Content Security Policy blocks the dial before a packet leaves.
/// Saving one looked like it worked and silently could not.
///
/// So the rule is the CSP: `peerjs.com` or a subdomain of it, with an
/// optional port. Self-hosting elsewhere — which
/// `docs/PEERJS_REPLACEMENT_PLAN.md` recommends over trusting the public
/// broker — additionally needs the mobile app rebuilt with a CSP naming
/// that host; until then this refusal is the honest answer rather than a
/// setting that appears to take effect.
fn validate_authority(authority: &str) -> Result<(), String> {
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => (h, Some(p)),
        None => (authority, None),
    };

    if let Some(p) = port {
        match p.parse::<u32>() {
            Ok(n) if (1..=65535).contains(&n) => {}
            _ => return Err(format!("Port {p:?} is not between 1 and 65535")),
        }
    }

    if host.is_empty() {
        return Err("The broker address has no hostname".into());
    }
    if host.contains("..") {
        return Err("A broker address cannot contain `..`".into());
    }
    for label in host.split('.') {
        if label.is_empty() {
            return Err(format!("{host:?} has an empty part between dots"));
        }
        if label.starts_with('-') || label.ends_with('-') {
            return Err(format!("{host:?} has a part starting or ending with `-`"));
        }
        if let Some(c) = label
            .chars()
            .find(|c| !(c.is_ascii_alphanumeric() || *c == '-'))
        {
            return Err(format!("A broker address cannot contain {c:?}"));
        }
    }

    if host == PEERJS_DOMAIN || host.ends_with(&format!(".{PEERJS_DOMAIN}")) {
        return Ok(());
    }
    Err(format!(
        "{host:?} is not a broker this app can reach — use \
         `0.peerjs.com` or another {PEERJS_DOMAIN} host, or leave it blank \
         for the default"
    ))
}

/// The only domain the mobile app's Content Security Policy permits a
/// broker connection to. Changing this means changing
/// `apps/freally-mobile/src-tauri/tauri.conf.json` too, or the setting
/// goes back to accepting addresses the phone silently cannot dial.
const PEERJS_DOMAIN: &str = "peerjs.com";

#[cfg(test)]
mod broker_validation_tests {
    use super::validate_peerjs_broker as v;

    #[test]
    fn accepts_the_brokers_the_phone_app_can_reach() {
        for ok in [
            "",                      // blank = upstream default
            "0.peerjs.com",          // the placeholder
            "peerjs.com",            // the apex
            "1.peerjs.com",          // another subdomain
            "my-broker.peerjs.com",  // hyphen in a label
            "0.peerjs.com:9000",     // explicit port
            "https://0.peerjs.com",  // explicit https
            "https://0.peerjs.com/", // trailing slash
        ] {
            assert!(v(ok).is_ok(), "expected {ok:?} to be accepted: {:?}", v(ok));
        }
    }

    /// The two brokers Settings → Mobile offers.
    ///
    /// `*.peerjs.com` is a wildcard DNS record, so every `<n>.peerjs.com`
    /// resolves and this validator — which checks policy, not liveness —
    /// accepts all of them. Probing 0–100 over HTTPS in Aug 2026, only
    /// `0` and `1` answer with `{"name":"PeerJS Server",…}`; the rest
    /// accept no connection. That gap is why the panel offers a
    /// two-item list rather than a text box or a numeric stepper: an
    /// address can pass every check available offline and still reach
    /// nothing.
    #[test]
    fn accepts_both_public_brokers() {
        for broker in ["", "0.peerjs.com", "1.peerjs.com"] {
            assert!(v(broker).is_ok(), "{broker:?} should be accepted");
        }
    }

    /// A host that merely *contains* the domain must not pass. Both of
    /// these are the standard way a suffix check gets bypassed, and both
    /// would route the pairing channel through someone else's server.
    /// S-66 (Gemini, 2026-12-01): everything after the first `/` of an
    /// `https://` address was dropped unread, so a path was accepted.
    #[test]
    fn rejects_an_https_address_with_a_path() {
        for bad in [
            "https://0.peerjs.com/../../evil",
            "https://0.peerjs.com/x",
            "https://0.peerjs.com//",
        ] {
            assert!(v(bad).is_err(), "expected {bad:?} to be refused");
        }
    }

    #[test]
    fn rejects_hosts_that_only_look_like_the_domain() {
        assert!(v("evilpeerjs.com").is_err());
        assert!(v("peerjs.com.evil.example").is_err());
        assert!(v("peerjs.com.evil.example:443").is_err());
        assert!(v("https://peerjs.com.evil.example").is_err());
    }

    /// Well-formed, resolvable, and still unusable: the phone app's CSP
    /// allows `wss://*.peerjs.com` only, so these connect nowhere.
    #[test]
    fn rejects_hosts_the_phone_apps_csp_blocks() {
        for blocked in [
            "broker.example.com",
            "my-broker.example.co.uk:9000",
            "192.168.1.10:9000",
            "localhost",
            "localhost:9000",
            "https://broker.example.com",
        ] {
            assert!(v(blocked).is_err(), "expected {blocked:?} to be rejected");
        }
    }

    /// The reported case: typing junk into Settings → Mobile was
    /// accepted, then failed silently when PeerJS tried to dial it.
    #[test]
    fn rejects_text_that_is_not_an_address() {
        for bad in [
            "99999",  // reported
            "dddddd", // reported
            "broker",
            "foo.123",
            "1.2.3.4.5.99999",
            "-lead.peerjs.com",  // label may not start with `-`
            "trail-.peerjs.com", // …or end with one
            "https://99999",     // must fail either side of the scheme
        ] {
            assert!(v(bad).is_err(), "expected {bad:?} to be rejected");
        }
    }

    #[test]
    fn keeps_refusing_the_injection_shapes_it_always_did() {
        for bad in [
            "http://broker.example.com",  // downgrade
            "ws://broker.example.com",    // custom scheme
            "user@evil.example.com",      // user-info
            "broker.example.com/../evil", // path traversal
            "broker.example.com?x=1",     // query
            "broker .example.com",        // embedded space
        ] {
            assert!(v(bad).is_err(), "expected {bad:?} to be rejected");
        }
    }

    #[test]
    fn rejects_an_out_of_range_port() {
        assert!(v("0.peerjs.com:0").is_err());
        assert!(v("0.peerjs.com:70000").is_err());
        assert!(v("0.peerjs.com:http").is_err());
    }

    /// The message is what the user sees in the toast, so it has to say
    /// what to type instead rather than just "invalid".
    #[test]
    fn the_error_names_an_acceptable_value() {
        for bad in ["dddddd", "broker.example.com"] {
            let msg = v(bad).unwrap_err();
            assert!(
                msg.contains("0.peerjs.com"),
                "message for {bad:?} does not say what to type instead: {msg}"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_through_toml() {
        let s = MobileSettings {
            pair_enabled: true,
            auto_connect: true,
            peerjs_broker: "0.peerjs.com".into(),
            desktop_peer_id: "DESKTOP-PEER-12345".into(),
            pairings: vec![PairingRecord {
                label: "Mike's iPhone".into(),
                phone_public_key: [7u8; 32],
                paired_at: 1_700_000_000,
                push_target: None,
            }],
        };
        let toml = toml::to_string(&s).expect("ser");
        let back: MobileSettings = toml::from_str(&toml).expect("de");
        assert_eq!(s, back);
    }

    #[test]
    fn revoke_drops_matching_key() {
        let mut s = MobileSettings {
            pairings: vec![
                PairingRecord {
                    label: "Alice".into(),
                    phone_public_key: [1u8; 32],
                    paired_at: 1,
                    push_target: None,
                },
                PairingRecord {
                    label: "Bob".into(),
                    phone_public_key: [2u8; 32],
                    paired_at: 2,
                    push_target: None,
                },
            ],
            ..MobileSettings::default()
        };
        s.revoke(&[1u8; 32]);
        assert_eq!(s.pairings.len(), 1);
        assert_eq!(s.pairings[0].label, "Bob");
    }
}
