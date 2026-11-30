//! `fconc-core::det`: the toolchain pin (plan §12.4, IR-28 G04).
//!
//! `NumericProfile` (FMT-NUMPROF-1) and P5A's `SubstrateBlock` carry a [`ToolchainPin`]; so does every gate record
//! (FMT-GATEREC-1). The rest of `det` (deterministic math, `FmaPolicy`, `ReductionOrder`) is later M0 work (BD-005).

/// Which Rust release channel built the code. On the wire it is the Rust variant name (ADR-GUARD-07).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ToolchainChannel {
    /// A stable release, such as `1.95.0`.
    Stable,
    /// A beta release.
    Beta,
    /// A nightly; its `version` is the commit date.
    Nightly,
}

impl ToolchainChannel {
    /// The wire name: the Rust variant name.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stable => "Stable",
            Self::Beta => "Beta",
            Self::Nightly => "Nightly",
        }
    }

    /// Parses a wire name. Any other spelling is refused.
    #[must_use]
    pub fn from_wire(s: &str) -> Option<Self> {
        match s {
            "Stable" => Some(Self::Stable),
            "Beta" => Some(Self::Beta),
            "Nightly" => Some(Self::Nightly),
            _ => None,
        }
    }
}

/// The compiler a result was produced with (plan §12.4).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ToolchainPin {
    /// Release channel.
    pub channel: ToolchainChannel,
    /// The rustc release (`1.95.0`), or the nightly's commit date (`2026-08-25`).
    pub version: String,
    /// Target triple, such as `aarch64-apple-darwin`.
    pub target: String,
}

impl ToolchainPin {
    /// The compiler that built this crate, as `build.rs` read it from `rustc -vV`.
    #[must_use]
    pub fn current() -> Self {
        Self::from_rustc_release(env!("FCONC_RUSTC_RELEASE"), env!("FCONC_RUSTC_COMMIT_DATE"), env!("FCONC_TARGET"))
    }

    /// Builds a pin from `rustc -vV` fields: `release` (`1.95.0`, `1.96.0-beta.3`, `1.101.0-nightly`), the commit
    /// date and the target triple.
    #[must_use]
    pub fn from_rustc_release(release: &str, commit_date: &str, target: &str) -> Self {
        let (channel, version) = if release.contains("-nightly") || release.contains("-dev") {
            (ToolchainChannel::Nightly, commit_date.to_owned())
        } else if release.contains("-beta") {
            (ToolchainChannel::Beta, release.to_owned())
        } else {
            (ToolchainChannel::Stable, release.to_owned())
        };
        Self { channel, version, target: target.to_owned() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channels_from_rustc_release_lines() {
        let s = ToolchainPin::from_rustc_release("1.95.0", "2026-04-14", "aarch64-apple-darwin");
        assert_eq!((s.channel, s.version.as_str()), (ToolchainChannel::Stable, "1.95.0"));
        let b = ToolchainPin::from_rustc_release("1.96.0-beta.3", "2026-05-01", "x86_64-unknown-linux-gnu");
        assert_eq!((b.channel, b.version.as_str()), (ToolchainChannel::Beta, "1.96.0-beta.3"));
        let n = ToolchainPin::from_rustc_release("1.101.0-nightly", "2026-10-23", "aarch64-apple-darwin");
        assert_eq!((n.channel, n.version.as_str()), (ToolchainChannel::Nightly, "2026-10-23"));
    }

    #[test]
    fn wire_names_round_trip_and_refuse_others() {
        for c in [ToolchainChannel::Stable, ToolchainChannel::Beta, ToolchainChannel::Nightly] {
            assert_eq!(ToolchainChannel::from_wire(c.as_str()), Some(c));
        }
        assert_eq!(ToolchainChannel::from_wire("stable"), None);
    }

    /// The pin names the compiler that really built the crate. Under `rust-toolchain.toml` that is stable 1.95.0;
    /// this test fails if the workspace is built with anything else, which is the point of the pin.
    #[test]
    fn current_pin_is_the_workspace_toolchain() {
        let p = ToolchainPin::current();
        assert_eq!(p.channel, ToolchainChannel::Stable, "built with {p:?}");
        assert_eq!(p.version, "1.95.0", "built with {p:?}");
        assert!(!p.target.is_empty());
    }
}
