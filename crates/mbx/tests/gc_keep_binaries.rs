use std::fs;
use std::process::Command;

#[test]
fn configured_binary_protection_survives_automatic_and_plain_gc() {
    let home = tempfile::tempdir().unwrap();
    let cache = home.path().join("cache");
    let targets = cache.join("targets/v1");
    let program = targets.join("app/debug/client");
    fs::create_dir_all(program.parent().unwrap()).unwrap();
    fs::write(&program, b"client").unwrap();
    let record = serde_json::json!({
        "version": 1, "workspace_root": home.path(), "updated_secs": 1
    });
    fs::write(targets.join("app.json"), record.to_string()).unwrap();

    let sweep = |keep: bool, args: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_mbx"))
            .env_clear()
            .env("HOME", home.path())
            .env("MBX_CACHE_DIR", &cache)
            .env("MBX_TARGET_MAX_SIZE", "1B")
            .env("MBX_TARGET_KEEP_BINARIES", keep.to_string())
            .env("MBX_GC_MIN_FREE_SIZE", "none")
            .arg("gc")
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(program.exists(), keep);
    };
    sweep(true, &["--automatic"]);
    sweep(true, &[]);
    // The same target must actually be eligible for eviction.
    sweep(false, &[]);
}
