//! Derives the version shown by `hypb --version` from the git tags, since the
//! manifest carries no version of its own. Releases are cut by tagging, so
//! `git describe` is the single source of truth.
//!
//! Set `HYPB_VERSION` to override it (handy in build environments without a
//! git checkout); otherwise a tree without tags or git falls back to `0.0.0`.

use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=HYPB_VERSION");
    println!("cargo:rerun-if-changed=.git/HEAD");
    println!("cargo:rerun-if-changed=.git/refs/tags");

    println!("cargo:rustc-env=HYPB_VERSION={}", version());
}

fn version() -> String {
    match std::env::var("HYPB_VERSION") {
        Ok(version) if !version.is_empty() => return version,
        _ => {}
    }
    described().unwrap_or_else(|| "0.0.0".to_owned())
}

/// `v0.2.0` on a tag, `0.2.0-3-gabc1234` three commits past it, with `-dirty`
/// for uncommitted changes, and the bare commit hash when no tag is reachable.
fn described() -> Option<String> {
    let output = Command::new("git")
        .args(["describe", "--tags", "--dirty", "--always"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let version = String::from_utf8(output.stdout).ok()?.trim().to_owned();
    if version.is_empty() {
        return None;
    }
    let stripped = version
        .strip_prefix('v')
        .or_else(|| version.strip_prefix('V'))
        .unwrap_or(&version);
    Some(stripped.to_owned())
}
