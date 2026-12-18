use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};

fn invoke(args: &[&str], data: &[u8]) -> (Option<i32>, Value) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fusionctl"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(data).unwrap();
    let result = child.wait_with_output().unwrap();
    (
        result.status.code(),
        serde_json::from_slice(&result.stdout).unwrap(),
    )
}

#[test]
fn kpm_backend_validates_sorted_and_selects_single_active() {
    let (exit, reply) = invoke(
        &[
            "kpm",
            "backend",
            "--backend",
            "native-builtin:available",
            "--backend",
            "existing-runtime:active",
            "--backend",
            "lkm:unavailable",
            "--backend",
            "existing-runtime:active",
        ],
        b"",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    let result = &reply["result"];
    assert_eq!(result["kind"], "kpm_backend_validation");
    assert_eq!(result["applied"], false);
    assert_eq!(result["runtime_probe_performed"], false);
    assert_eq!(result["valid"], true);
    assert_eq!(result["active_backend"], "existing-runtime");
    assert_eq!(result["issues"], serde_json::json!([]));
    assert_eq!(
        result["backends"],
        serde_json::json!([
            {"id": "existing-runtime", "state": "active"},
            {"id": "lkm", "state": "unavailable"},
            {"id": "native-builtin", "state": "available"},
        ])
    );
    assert_eq!(
        result["counts"],
        serde_json::json!({
            "backends": 3,
            "active": 1,
            "available": 1,
            "unavailable": 1,
            "unknown": 0,
        })
    );
}

#[test]
fn kpm_backend_reports_issues_and_keeps_the_success_envelope() {
    let (exit, reply) = invoke(
        &[
            "kpm",
            "backend",
            "--backend",
            "existing-runtime:active",
            "--backend",
            "existing-runtime:available",
            "--backend",
            "lkm:active",
            "--backend",
            "custom:available",
            "--backend",
            "image-patched:loaded",
        ],
        b"",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    let result = &reply["result"];
    assert_eq!(result["kind"], "kpm_backend_validation");
    assert_eq!(result["applied"], false);
    assert_eq!(result["runtime_probe_performed"], false);
    assert_eq!(result["valid"], false);
    assert_eq!(result["active_backend"], serde_json::Value::Null);
    let issues = result["issues"].as_array().unwrap();
    for (field, entry, code) in [
        ("state", Some(1u64), "conflicting_state"),
        ("id", Some(3), "unknown_backend"),
        ("state", Some(4), "unknown_state"),
        ("backends", None, "multiple_active_backends"),
    ] {
        assert!(
            issues.iter().any(|issue| {
                issue["field"] == field && issue["entry"].as_u64() == entry && issue["code"] == code
            }),
            "{field} {entry:?} {code}"
        );
    }

    let (exit, reply) = invoke(&["kpm", "backend"], b"");
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    assert_eq!(reply["result"]["valid"], false);
    assert_eq!(
        reply["result"]["issues"][0],
        serde_json::json!({
            "field": "backends",
            "entry": null,
            "code": "empty_backends",
            "message": "At least one KPM backend is required.",
        })
    );
}

#[test]
fn kpm_backend_rejects_unknown_flags_missing_values_and_config_stdin() {
    for args in [
        &["kpm", "backend", "--unknown", "x"][..],
        &["kpm", "backend", "--backend"][..],
        &["kpm", "backend", "--backend", "--backend", "lkm:active"][..],
        &[
            "--config-stdin",
            "kpm",
            "backend",
            "--backend",
            "lkm:active",
        ][..],
        &["kpm", "backend", "--config-stdin"][..],
        &[
            "kpm",
            "backend",
            "--backend",
            "lkm:active",
            "--config-stdin",
        ][..],
    ] {
        let (exit, reply) = invoke(args, b"");
        assert_eq!(exit, Some(2), "{args:?}");
        assert_eq!(reply["ok"], false, "{args:?}");
        assert_eq!(reply["error"]["code"], "invalid_command", "{args:?}");
        assert!(reply.get("result").is_none(), "{args:?}");
    }
}
