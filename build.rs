use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=.git/HEAD");
    println!("cargo:rerun-if-changed=build.rs");
    let revision = Command::new("git").args(["rev-parse", "HEAD"]).output();
    if let Ok(output) = revision
        && output.status.success()
    {
        println!(
            "cargo:rustc-env=THORNE_REVISION={}",
            String::from_utf8_lossy(&output.stdout).trim()
        );
    }
}
