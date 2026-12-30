use std::process::Command;

#[test]
fn prints_its_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_photo-cli"))
        .output()
        .expect("photo-cli should start");

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        format!("photo-cli {}", env!("CARGO_PKG_VERSION"))
    );
}
