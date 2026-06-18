use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    let output = Command::new("pkg-config")
        .args(["--libs", "libnautilus-extension-4"])
        .output()
        .expect("failed to run pkg-config");

    if !output.status.success() {
        panic!(
            "pkg-config --libs libnautilus-extension-4 failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    for token in String::from_utf8_lossy(&output.stdout).split_whitespace() {
        if let Some(path) = token.strip_prefix("-L") {
            println!("cargo:rustc-link-search=native={path}");
        } else if let Some(lib) = token.strip_prefix("-l") {
            println!("cargo:rustc-link-lib={lib}");
        }
    }
}
