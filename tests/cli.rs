use std::process::Command;
fn run(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_helldeck"))
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}
#[test]
fn mission_catalog_includes_verified_codes() {
    let s = run(&["catalog"]);
    for (id, code) in [
        ("hellbomb", "DULDURDU"),
        ("seismic-probe", "UULRDD"),
        ("super-earth-flag", "DUDU"),
        ("upload-data", "LRUUU"),
    ] {
        assert!(
            s.lines()
                .any(|l| l.starts_with(&format!("{id}\tmission\t{code}\t"))),
            "missing {id}"
        );
    }
}

#[test]
fn status_is_offline_after_controller_crash() {
    let dir = tempfile::tempdir().unwrap();
    drop(std::os::unix::net::UnixListener::bind(dir.path().join("helldeck-status.sock")).unwrap());
    let out = Command::new(env!("CARGO_BIN_EXE_helldeck"))
        .args(["status", "--json"])
        .env("XDG_RUNTIME_DIR", dir.path())
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap(),
        serde_json::json!({
            "running":false, "connected":false, "armed":false, "focused":false,
            "loadout":["", "", "", ""]
        })
    );
}
