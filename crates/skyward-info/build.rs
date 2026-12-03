//! The version a build carries: the workspace's, and a fork's own revision
//! of it as a fourth number where the build is given one, such as 0.5.1.1.
//! A fork that publishes its own builds of a release numbers them apart from
//! the release itself, so that a phone can tell the two apart and is offered
//! the next one.

use std::env;

fn main() {
    println!("cargo:rerun-if-env-changed=SKYWARD_REVISION");
    let base = env::var("CARGO_PKG_VERSION").expect("cargo gives the package's version");
    let version = match env::var("SKYWARD_REVISION") {
        Ok(revision) if !revision.trim().is_empty() => {
            let revision = revision.trim();
            assert!(
                revision.bytes().all(|b| b.is_ascii_digit()),
                "SKYWARD_REVISION is {revision:?}, which is not a number"
            );
            format!("{base}.{revision}")
        }
        _ => base,
    };
    println!("cargo:rustc-env=SKYWARD_VERSION={version}");
}
