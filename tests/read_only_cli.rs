use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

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
fn fixture_queries_return_protocol_envelopes() {
    let (exit, value) = invoke(
        &["--config-stdin", "feature", "get", "vm.virtio_net"],
        include_bytes!("fixtures/kernel.config"),
    );
    assert_eq!(exit, Some(0));
    assert_eq!(value["ok"], true);
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["result"]["supported"], true);
    assert!(value["result"]["enabled"].is_null());
    assert_eq!(value["result"]["verification"], "config");
}

#[test]
fn no_input_does_not_probe_the_host() {
    let (exit, value) = invoke(&["capabilities"], b"");
    assert_eq!(exit, Some(0));
    let rows = value["result"].as_array().unwrap();
    assert_eq!(rows.len(), 38);
    assert!(rows
        .iter()
        .all(|row| row["supported"].is_null() && row["verification"] == "unknown"));
}

#[test]
fn rejects_mutations_and_keeps_error_envelopes_stable() {
    for (args, code) in [
        (&["apply", "arbitrary"][..], "invalid_command"),
        (&["feature", "get", "vm.unknown"], "unknown_feature"),
    ] {
        let (exit, value) = invoke(args, b"");
        assert_eq!(exit, Some(2));
        assert_eq!(value["ok"], false);
        assert_eq!(value["error"]["code"], code);
        assert!(value.get("result").is_none());
    }
}

#[test]
fn isolated_fourk_image_config_covers_the_required_options_without_runtime_claims() {
    let (exit, value) = invoke(
        &["--config-stdin", "capabilities"],
        include_bytes!("fixtures/fusion-4k-image.config"),
    );
    assert_eq!(exit, Some(0));
    let rows = value["result"].as_array().unwrap();
    for id in [
        "kernel.page_4k",
        "container.sysv_ipc",
        "container.posix_mqueue",
        "container.ipc_namespace",
        "container.cgroup_pids",
        "container.cgroup_device",
        "container.checkpoint_restore",
        "container.bridge_netfilter",
        "container.netfilter_addrtype",
        "container.devtmpfs",
        "vm.virtio_mmio",
        "vm.vhost_net",
        "container.pid_namespace",
        "container.user_namespace",
        "vm.virtio_net",
    ] {
        let row = rows.iter().find(|row| row["id"] == id).unwrap();
        assert_eq!(row["supported"], true, "{id}");
        assert_eq!(row["verification"], "config", "{id}");
        assert_eq!(row["state"], "unknown", "{id}");
        assert!(row["enabled"].is_null(), "{id}");
    }
    let kvm = rows.iter().find(|row| row["id"] == "vm.kvm").unwrap();
    assert!(kvm["supported"].is_null());
    assert_eq!(kvm["verification"], "unknown");
}

#[test]
fn status_is_local_metadata_and_does_not_read_stdin() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_fusionctl"))
        .arg("status")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    // Hold the pipe open without writing. A status implementation that reads
    // stdin would block here; there is no racing write to a closed pipe.
    let stdin = child.stdin.take().unwrap();
    let start = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() >= Duration::from_secs(10) {
            child.kill().ok();
            child.wait().unwrap();
            panic!("status waited for stdin");
        }
        thread::sleep(Duration::from_millis(10));
    }
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    let exit = output.status.code();
    let response: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(exit, Some(0));
    assert_eq!(response["result"]["kind"], "status");
    assert_eq!(response["result"]["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(response["result"]["runtime_probe_performed"], false);
    assert_eq!(response["result"]["runtime_state"], "unknown");
    let (_, registry) = invoke(&["capabilities"], b"");
    let count = registry["result"].as_array().unwrap().len() as u64;
    assert_eq!(response["result"]["registered_capabilities"], count);
    let (exit, response) = invoke(&["--config-stdin", "status"], b"");
    assert_eq!(exit, Some(2));
    assert_eq!(response["error"]["code"], "invalid_command");
}

#[test]
fn charon_zram_options_report_build_support_only() {
    let (exit, value) = invoke(
        &["--config-stdin", "capabilities"],
        include_bytes!("fixtures/charon-118-memory-lz4.config"),
    );
    assert_eq!(exit, Some(0));
    let rows = value["result"].as_array().unwrap();
    for (id, supported) in [
        ("memory.swap", true),
        ("memory.zram", true),
        ("memory.zram_writeback", true),
        ("memory.zram_multi_comp", true),
        ("memory.zram_lz4_default", true),
        ("memory.zswap", false),
    ] {
        let row = rows.iter().find(|row| row["id"] == id).unwrap();
        assert_eq!(row["supported"], supported, "{id}");
        assert_eq!(row["verification"], "config", "{id}");
        assert!(row["enabled"].is_null(), "{id}");
        assert_eq!(
            row["state"],
            if supported { "unknown" } else { "unsupported" }
        );
    }
}

#[test]
fn a_missing_or_disabled_config_flag_is_not_an_active_algorithm() {
    for (input, supported, verification) in [
        (&b"CONFIG_ZRAM=m\n"[..], Value::Null, "unknown"),
        (
            &b"CONFIG_ZRAM=m\n# CONFIG_ZRAM_DEF_COMP_LZ4 is not set\n"[..],
            Value::Bool(false),
            "config",
        ),
    ] {
        let (exit, value) = invoke(
            &[
                "--config-stdin",
                "feature",
                "get",
                "memory.zram_lz4_default",
            ],
            input,
        );
        assert_eq!(exit, Some(0));
        assert_eq!(value["result"]["supported"], supported);
        assert_eq!(value["result"]["verification"], verification);
        assert!(value["result"]["enabled"].is_null());
    }
}

#[test]
fn charon_stock_and_cake_config_keep_runtime_unknown() {
    for (input, cake) in [
        (
            &include_bytes!("fixtures/charon-118-network-stock.config")[..],
            false,
        ),
        (
            &include_bytes!("fixtures/charon-118-network-cake.config")[..],
            true,
        ),
    ] {
        let (exit, value) = invoke(&["--config-stdin", "capabilities"], input);
        assert_eq!(exit, Some(0));
        let rows = value["result"].as_array().unwrap();
        for (id, supported) in [
            ("network.tcp_cubic", true),
            ("network.tcp_bbr", true),
            ("network.qdisc_cake", cake),
            ("network.qdisc_fq", true),
            ("network.qdisc_fq_codel", true),
            ("network.qdisc_pie", false),
        ] {
            let row = rows.iter().find(|row| row["id"] == id).unwrap();
            assert_eq!(row["supported"], supported, "{id}");
            assert_eq!(row["verification"], "config", "{id}");
            assert!(row["enabled"].is_null(), "{id}");
            assert_eq!(
                row["state"],
                if supported { "unknown" } else { "unsupported" },
                "{id}",
            );
        }
    }
}

#[test]
fn missing_and_conflicting_cake_flags_do_not_claim_support() {
    let args = &["--config-stdin", "feature", "get", "network.qdisc_cake"];
    let (exit, value) = invoke(args, b"CONFIG_NET_SCH_FQ=y\n");
    assert_eq!(exit, Some(0));
    assert!(value["result"]["supported"].is_null());
    assert!(value["result"]["enabled"].is_null());
    assert_eq!(value["result"]["verification"], "unknown");
    let (exit, value) = invoke(
        args,
        b"CONFIG_NET_SCH_CAKE=m\n# CONFIG_NET_SCH_CAKE is not set\n",
    );
    assert_eq!(exit, Some(2));
    assert_eq!(value["error"]["code"], "conflicting_config");
}

#[test]
fn stock_and_tmpfs_lab_configs_only_report_storage_build_support() {
    for (input, opt_in) in [
        (
            &include_bytes!("fixtures/charon-118-storage-stock.config")[..],
            false,
        ),
        (
            &include_bytes!("fixtures/charon-118-storage-acl.config")[..],
            true,
        ),
    ] {
        let (exit, reply) = invoke(&["--config-stdin", "capabilities"], input);
        assert_eq!(exit, Some(0));
        let rows = reply["result"].as_array().unwrap();
        for (id, supported) in [
            ("storage.f2fs", true),
            ("storage.f2fs_compression", true),
            ("storage.f2fs_lzo", true),
            ("storage.f2fs_lzo_rle", true),
            ("storage.f2fs_lz4", true),
            ("storage.f2fs_lz4hc", true),
            ("storage.f2fs_zstd", true),
            ("storage.tmpfs", true),
            ("storage.tmpfs_posix_acl", opt_in),
            ("storage.tmpfs_xattr", opt_in),
        ] {
            let row = rows.iter().find(|row| row["id"] == id).unwrap();
            assert_eq!(row["supported"], supported, "{id}");
            assert_eq!(row["verification"], "config", "{id}");
            assert_eq!(
                row["state"],
                if supported { "unknown" } else { "unsupported" },
                "{id}",
            );
            assert!(row["enabled"].is_null(), "{id}");
        }
    }
}

#[test]
fn tmpfs_subfeatures_are_not_inferred_from_a_filesystem_flag() {
    let args = &["--config-stdin", "feature", "get", "storage.tmpfs_xattr"];
    let (exit, reply) = invoke(args, b"CONFIG_TMPFS=y\n");
    assert_eq!(exit, Some(0));
    assert!(reply["result"]["supported"].is_null());
    assert!(reply["result"]["enabled"].is_null());
    assert_eq!(reply["result"]["verification"], "unknown");
    let (exit, reply) = invoke(
        args,
        b"CONFIG_TMPFS_XATTR=y\n# CONFIG_TMPFS_XATTR is not set\n",
    );
    assert_eq!(exit, Some(2));
    assert_eq!(reply["error"]["code"], "conflicting_config");
}

#[test]
fn dependency_conflict_is_reported_without_runtime_claims() {
    let (exit, reply) = invoke(
        &["--config-stdin", "feature", "get", "storage.f2fs_lz4"],
        b"CONFIG_F2FS_FS_LZ4=y\n# CONFIG_F2FS_FS is not set\n",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["result"]["supported"], true);
    assert!(reply["result"]["enabled"].is_null());
    assert_eq!(reply["result"]["verification"], "config");
    assert_eq!(reply["result"]["state"], "conflict");
    assert_eq!(
        reply["result"]["dependencies"],
        serde_json::json!(["storage.f2fs_compression"])
    );

    // A dependency with no record is unknown, not a conflict.
    let (exit, reply) = invoke(
        &["--config-stdin", "feature", "get", "storage.f2fs_lz4"],
        b"CONFIG_F2FS_FS_LZ4=y\n",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["result"]["state"], "unknown");
}

#[test]
fn root_detect_classifies_caller_asserted_evidence_without_probing() {
    let (exit, reply) = invoke(&["root", "detect", "magisk:manager", "apatch:modules"], b"");
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    let result = &reply["result"];
    assert_eq!(result["kind"], "root_detection");
    assert_eq!(result["runtime_probe_performed"], false);
    assert_eq!(result["ambiguous"], true);
    let candidates = result["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 9);
    for (id, token) in [("magisk", "magisk:manager"), ("apatch", "apatch:modules")] {
        let candidate = candidates
            .iter()
            .find(|candidate| candidate["id"] == id)
            .unwrap();
        assert_eq!(candidate["state"], "asserted");
        assert_eq!(candidate["matched_evidence"], serde_json::json!([token]));
    }
    let kernelsu = candidates
        .iter()
        .find(|candidate| candidate["id"] == "kernelsu")
        .unwrap();
    assert_eq!(kernelsu["state"], "none");
    assert_eq!(kernelsu["matched_evidence"], serde_json::json!([]));
}

#[test]
fn root_detect_accepts_no_evidence_and_deduplicates_tokens() {
    let (exit, reply) = invoke(&["root", "detect"], b"");
    assert_eq!(exit, Some(0));
    assert_eq!(reply["result"]["kind"], "root_detection");
    assert_eq!(reply["result"]["ambiguous"], false);
    assert!(reply["result"]["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .all(|candidate| candidate["state"] == "none"
            && candidate["matched_evidence"] == serde_json::json!([])));

    let (exit, reply) = invoke(
        &["root", "detect", "kernelsu:manager", "kernelsu:manager"],
        b"",
    );
    assert_eq!(exit, Some(0));
    let kernelsu = reply["result"]["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|candidate| candidate["id"] == "kernelsu")
        .unwrap();
    assert_eq!(kernelsu["state"], "asserted");
    assert_eq!(
        kernelsu["matched_evidence"],
        serde_json::json!(["kernelsu:manager"])
    );
}

#[test]
fn root_detect_rejects_unknown_evidence_and_config_stdin() {
    let (exit, reply) = invoke(&["root", "detect", "magisk:unknown"], b"");
    assert_eq!(exit, Some(2));
    assert_eq!(reply["ok"], false);
    assert_eq!(reply["error"]["code"], "unknown_evidence");
    assert!(reply.get("result").is_none());

    let (exit, reply) = invoke(&["--config-stdin", "root", "detect", "magisk:manager"], b"");
    assert_eq!(exit, Some(2));
    assert_eq!(reply["ok"], false);
    assert_eq!(reply["error"]["code"], "invalid_command");
    assert!(reply.get("result").is_none());
}

#[test]
fn root_profile_validates_and_normalizes_caller_fields_without_applying() {
    let (exit, reply) = invoke(
        &[
            "root",
            "profile",
            "--uid",
            "1000",
            "--gid",
            "1000",
            "--groups",
            "2000,1000,1000",
            "--capabilities",
            "CAP_NET_RAW,CAP_NET_ADMIN,CAP_NET_RAW",
            "--selinux-context",
            "u:r:su:s0-s15:c0,c1",
            "--framework",
            "magisk",
        ],
        b"",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    let result = &reply["result"];
    assert_eq!(result["kind"], "root_profile_validation");
    assert_eq!(result["applied"], false);
    assert_eq!(result["runtime_probe_performed"], false);
    assert_eq!(result["valid"], true);
    assert_eq!(result["issues"], serde_json::json!([]));
    assert_eq!(result["profile"]["uid"], 1000);
    assert_eq!(result["profile"]["gid"], 1000);
    assert_eq!(result["profile"]["groups"], serde_json::json!([1000, 2000]));
    assert_eq!(
        result["profile"]["capabilities"],
        serde_json::json!(["CAP_NET_ADMIN", "CAP_NET_RAW"])
    );
    assert_eq!(result["profile"]["selinux_context"], "u:r:su:s0-s15:c0,c1");
    assert_eq!(result["profile"]["framework"], "magisk");
}

#[test]
fn root_profile_reports_field_issues_but_keeps_the_success_envelope() {
    let (exit, reply) = invoke(
        &[
            "root",
            "profile",
            "--uid",
            "4294967296",
            "--gid",
            "-1",
            "--groups",
            "10,10,not-a-number",
            "--capabilities",
            "CAP_NOT_REAL,CAP_NET_RAW",
            "--selinux-context",
            "u:r:su:s99",
            "--framework",
            "unknown",
        ],
        b"",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    let result = &reply["result"];
    assert_eq!(result["kind"], "root_profile_validation");
    assert_eq!(result["applied"], false);
    assert_eq!(result["runtime_probe_performed"], false);
    assert_eq!(result["valid"], false);
    assert_eq!(result["profile"]["uid"], serde_json::Value::Null);
    assert_eq!(result["profile"]["gid"], serde_json::Value::Null);
    assert_eq!(result["profile"]["groups"], serde_json::json!([10]));
    assert_eq!(
        result["profile"]["capabilities"],
        serde_json::json!(["CAP_NET_RAW"])
    );
    assert_eq!(
        result["profile"]["selinux_context"],
        serde_json::Value::Null
    );
    assert_eq!(result["profile"]["framework"], serde_json::Value::Null);
    let issues = result["issues"].as_array().unwrap();
    for field in [
        "uid",
        "gid",
        "groups",
        "capabilities",
        "selinux_context",
        "framework",
    ] {
        assert!(
            issues.iter().any(|issue| issue["field"] == field),
            "{field}"
        );
    }
}

#[test]
fn root_profile_rejects_unknown_flags_missing_values_and_config_stdin() {
    for args in [
        &["root", "profile", "--unknown", "x"][..],
        &["root", "profile", "--uid"][..],
        &["root", "profile", "--uid", "--gid"][..],
        &["--config-stdin", "root", "profile", "--uid", "0"][..],
        &["root", "profile", "--config-stdin"][..],
    ] {
        let (exit, reply) = invoke(args, b"");
        assert_eq!(exit, Some(2), "{args:?}");
        assert_eq!(reply["ok"], false, "{args:?}");
        assert_eq!(reply["error"]["code"], "invalid_command", "{args:?}");
        assert!(reply.get("result").is_none(), "{args:?}");
    }
}

#[test]
fn root_grants_validates_sorts_deduplicates_and_counts_without_applying() {
    let (exit, reply) = invoke(
        &[
            "root",
            "grants",
            "--grant",
            "zeta:shell:allow",
            "--grant",
            "alpha:network:deny",
            "--grant",
            "alpha:filesystem:allow",
            "--grant",
            "zeta:shell:allow",
        ],
        b"",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    let result = &reply["result"];
    assert_eq!(result["kind"], "root_grants_validation");
    assert_eq!(result["applied"], false);
    assert_eq!(result["runtime_probe_performed"], false);
    assert_eq!(result["valid"], true);
    assert_eq!(result["issues"], serde_json::json!([]));
    assert_eq!(
        result["grants"],
        serde_json::json!([
            {"subject": "alpha", "scope": "filesystem", "decision": "allow"},
            {"subject": "alpha", "scope": "network", "decision": "deny"},
            {"subject": "zeta", "scope": "shell", "decision": "allow"},
        ])
    );
    assert_eq!(
        result["counts"],
        serde_json::json!({"total": 3, "allow": 2, "deny": 1})
    );
}

#[test]
fn root_grants_reports_entry_issues_and_keeps_the_success_envelope() {
    let (exit, reply) = invoke(
        &[
            "root",
            "grants",
            "--grant",
            "app:shell:allow",
            "--grant",
            "app:shell:deny",
            "--grant",
            "app:kernel:allow",
            "--grant",
            "app:network:grant",
            "--grant",
            "bad subject:shell:allow",
            "--grant",
            "app:shell",
        ],
        b"",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    let result = &reply["result"];
    assert_eq!(result["kind"], "root_grants_validation");
    assert_eq!(result["applied"], false);
    assert_eq!(result["runtime_probe_performed"], false);
    assert_eq!(result["valid"], false);
    assert_eq!(
        result["grants"],
        serde_json::json!([
            {"subject": "app", "scope": "shell", "decision": "allow"}
        ])
    );
    assert_eq!(
        result["counts"],
        serde_json::json!({"total": 1, "allow": 1, "deny": 0})
    );
    let issues = result["issues"].as_array().unwrap();
    for (entry, field, code) in [
        (1u64, "decision", "conflicting_decision"),
        (2, "scope", "unknown_scope"),
        (3, "decision", "invalid_decision"),
        (4, "subject", "invalid_subject"),
        (5, "grant", "malformed_grant"),
    ] {
        assert!(
            issues.iter().any(|issue| {
                issue["entry"].as_u64() == Some(entry)
                    && issue["field"] == field
                    && issue["code"] == code
            }),
            "{entry} {field} {code}"
        );
    }

    let (exit, reply) = invoke(&["root", "grants"], b"");
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    assert_eq!(reply["result"]["valid"], false);
    assert_eq!(
        reply["result"]["issues"][0],
        serde_json::json!({
            "field": "grants",
            "entry": null,
            "code": "empty_grants",
            "message": "At least one grant is required.",
        })
    );
}

#[test]
fn root_grants_rejects_unknown_flags_missing_values_and_config_stdin() {
    for args in [
        &["root", "grants", "--unknown", "x"][..],
        &["root", "grants", "--grant"][..],
        &["root", "grants", "--grant", "--grant", "app:shell:allow"][..],
        &[
            "--config-stdin",
            "root",
            "grants",
            "--grant",
            "app:shell:allow",
        ][..],
        &["root", "grants", "--config-stdin"][..],
        &[
            "root",
            "grants",
            "--grant",
            "app:shell:allow",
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

#[test]
fn root_modules_validates_boot_order_and_counts_without_applying() {
    let (exit, reply) = invoke(
        &[
            "root",
            "modules",
            "--module",
            "zeta:enabled",
            "--module",
            "alpha:enabled",
            "--module",
            "off:disabled",
            "--module",
            "zeta:enabled",
            "--depends",
            "zeta:alpha",
            "--conflicts",
            "off:alpha",
        ],
        b"",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    let result = &reply["result"];
    assert_eq!(result["kind"], "root_modules_validation");
    assert_eq!(result["applied"], false);
    assert_eq!(result["runtime_probe_performed"], false);
    assert_eq!(result["valid"], true);
    assert_eq!(result["issues"], serde_json::json!([]));
    assert_eq!(
        result["modules"],
        serde_json::json!([
            {"id": "alpha", "state": "enabled"},
            {"id": "off", "state": "disabled"},
            {"id": "zeta", "state": "enabled"},
        ])
    );
    assert_eq!(
        result["dependencies"],
        serde_json::json!([{"module": "zeta", "depends_on": "alpha"}])
    );
    assert_eq!(
        result["conflicts"],
        serde_json::json!([{"first": "alpha", "second": "off"}])
    );
    assert_eq!(result["boot_order"], serde_json::json!(["alpha", "zeta"]));
    assert_eq!(
        result["counts"],
        serde_json::json!({"total": 3, "enabled": 2, "disabled": 1})
    );
}

#[test]
fn root_modules_reports_issues_and_keeps_the_success_envelope() {
    let (exit, reply) = invoke(
        &[
            "root",
            "modules",
            "--module",
            "a:enabled",
            "--module",
            "a:disabled",
            "--module",
            "b:disabled",
            "--depends",
            "a:b",
            "--depends",
            "a:ghost",
            "--conflicts",
            "a:a",
        ],
        b"",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    let result = &reply["result"];
    assert_eq!(result["kind"], "root_modules_validation");
    assert_eq!(result["applied"], false);
    assert_eq!(result["runtime_probe_performed"], false);
    assert_eq!(result["valid"], false);
    assert_eq!(result["boot_order"], serde_json::json!([]));
    let issues = result["issues"].as_array().unwrap();
    for (field, entry, code) in [
        ("state", Some(1u64), "conflicting_state"),
        ("dependency", Some(0), "disabled_dependency"),
        ("dependency", Some(1), "unknown_module"),
        ("conflict", Some(0), "self_conflict"),
    ] {
        assert!(
            issues.iter().any(|issue| {
                issue["field"] == field && issue["entry"].as_u64() == entry && issue["code"] == code
            }),
            "{field} {entry:?} {code}"
        );
    }

    let (exit, reply) = invoke(&["root", "modules"], b"");
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    assert_eq!(reply["result"]["valid"], false);
    assert_eq!(
        reply["result"]["issues"][0],
        serde_json::json!({
            "field": "modules",
            "entry": null,
            "code": "empty_modules",
            "message": "At least one module is required.",
        })
    );
}

#[test]
fn root_modules_rejects_unknown_flags_missing_values_and_config_stdin() {
    for args in [
        &["root", "modules", "--unknown", "x"][..],
        &["root", "modules", "--module"][..],
        &["root", "modules", "--depends"][..],
        &["root", "modules", "--module", "--module", "a:enabled"][..],
        &["--config-stdin", "root", "modules", "--module", "a:enabled"][..],
        &["root", "modules", "--config-stdin"][..],
        &["root", "modules", "--module", "a:enabled", "--config-stdin"][..],
    ] {
        let (exit, reply) = invoke(args, b"");
        assert_eq!(exit, Some(2), "{args:?}");
        assert_eq!(reply["ok"], false, "{args:?}");
        assert_eq!(reply["error"]["code"], "invalid_command", "{args:?}");
        assert!(reply.get("result").is_none(), "{args:?}");
    }
}

#[test]
fn root_extensions_validates_sorted_and_counts_without_applying() {
    let (exit, reply) = invoke(
        &[
            "root",
            "extensions",
            "--extension",
            "zeta:enabled",
            "--extension",
            "alpha:enabled",
            "--extension",
            "off:disabled",
            "--extension",
            "zeta:enabled",
            "--capability",
            "zeta:susfs",
            "--capability",
            "alpha:blacklist",
        ],
        b"",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    let result = &reply["result"];
    assert_eq!(result["kind"], "root_extensions_validation");
    assert_eq!(result["applied"], false);
    assert_eq!(result["runtime_probe_performed"], false);
    assert_eq!(result["valid"], true);
    assert_eq!(result["issues"], serde_json::json!([]));
    assert_eq!(
        result["extensions"],
        serde_json::json!([
            {"id": "alpha", "state": "enabled"},
            {"id": "off", "state": "disabled"},
            {"id": "zeta", "state": "enabled"},
        ])
    );
    assert_eq!(
        result["capabilities"],
        serde_json::json!([
            {"id": "alpha", "capability": "blacklist"},
            {"id": "zeta", "capability": "susfs"},
        ])
    );
    assert_eq!(
        result["counts"],
        serde_json::json!({
            "extensions": 3,
            "enabled": 2,
            "disabled": 1,
            "unknown": 0,
            "capabilities": 2,
        })
    );
}

#[test]
fn root_extensions_reports_issues_and_keeps_the_success_envelope() {
    let (exit, reply) = invoke(
        &[
            "root",
            "extensions",
            "--extension",
            "a:enabled",
            "--extension",
            "a:disabled",
            "--extension",
            "b:disabled",
            "--capability",
            "a:susfs",
            "--capability",
            "b:susfs",
            "--capability",
            "ghost:blacklist",
            "--capability",
            "a:teleport",
        ],
        b"",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    let result = &reply["result"];
    assert_eq!(result["kind"], "root_extensions_validation");
    assert_eq!(result["applied"], false);
    assert_eq!(result["runtime_probe_performed"], false);
    assert_eq!(result["valid"], false);
    let issues = result["issues"].as_array().unwrap();
    for (field, entry, code) in [
        ("state", Some(1u64), "conflicting_state"),
        ("capability", Some(1), "disabled_extension"),
        ("capability", Some(2), "unknown_extension"),
        ("capability", Some(3), "invalid_capability"),
    ] {
        assert!(
            issues.iter().any(|issue| {
                issue["field"] == field && issue["entry"].as_u64() == entry && issue["code"] == code
            }),
            "{field} {entry:?} {code}"
        );
    }

    let (exit, reply) = invoke(&["root", "extensions"], b"");
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    assert_eq!(reply["result"]["valid"], false);
    assert_eq!(
        reply["result"]["issues"][0],
        serde_json::json!({
            "field": "extensions",
            "entry": null,
            "code": "empty_extensions",
            "message": "At least one extension is required.",
        })
    );
}

#[test]
fn root_extensions_rejects_unknown_flags_missing_values_and_config_stdin() {
    for args in [
        &["root", "extensions", "--unknown", "x"][..],
        &["root", "extensions", "--extension"][..],
        &["root", "extensions", "--capability"][..],
        &[
            "root",
            "extensions",
            "--extension",
            "--capability",
            "a:susfs",
        ][..],
        &[
            "--config-stdin",
            "root",
            "extensions",
            "--extension",
            "a:enabled",
        ][..],
        &["root", "extensions", "--config-stdin"][..],
        &[
            "root",
            "extensions",
            "--extension",
            "a:enabled",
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

#[test]
fn root_integration_validates_sorted_and_counts_without_applying() {
    let (exit, reply) = invoke(
        &[
            "root",
            "integration",
            "--integration",
            "zeta:linked",
            "--integration",
            "alpha:linked",
            "--integration",
            "off:unlinked",
            "--integration",
            "zeta:linked",
            "--requires",
            "zeta:manager-interface",
            "--requires",
            "alpha:lsposed-status",
        ],
        b"",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    let result = &reply["result"];
    assert_eq!(result["kind"], "root_integration_validation");
    assert_eq!(result["applied"], false);
    assert_eq!(result["runtime_probe_performed"], false);
    assert_eq!(result["valid"], true);
    assert_eq!(result["issues"], serde_json::json!([]));
    assert_eq!(
        result["integrations"],
        serde_json::json!([
            {"id": "alpha", "state": "linked"},
            {"id": "off", "state": "unlinked"},
            {"id": "zeta", "state": "linked"},
        ])
    );
    assert_eq!(
        result["requirements"],
        serde_json::json!([
            {"id": "alpha", "capability": "lsposed-status"},
            {"id": "zeta", "capability": "manager-interface"},
        ])
    );
    assert_eq!(
        result["counts"],
        serde_json::json!({
            "integrations": 3,
            "linked": 2,
            "unlinked": 1,
            "unknown": 0,
            "requirements": 2,
        })
    );
}

#[test]
fn root_integration_reports_issues_and_keeps_the_success_envelope() {
    let (exit, reply) = invoke(
        &[
            "root",
            "integration",
            "--integration",
            "a:linked",
            "--integration",
            "a:unlinked",
            "--integration",
            "b:unlinked",
            "--requires",
            "a:manager-interface",
            "--requires",
            "b:zygisk-status",
            "--requires",
            "ghost:lsposed-status",
            "--requires",
            "a:teleport",
        ],
        b"",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    let result = &reply["result"];
    assert_eq!(result["kind"], "root_integration_validation");
    assert_eq!(result["applied"], false);
    assert_eq!(result["runtime_probe_performed"], false);
    assert_eq!(result["valid"], false);
    let issues = result["issues"].as_array().unwrap();
    for (field, entry, code) in [
        ("state", Some(1u64), "conflicting_state"),
        ("requirement", Some(1), "unlinked_integration"),
        ("requirement", Some(2), "unknown_integration"),
        ("requirement", Some(3), "invalid_capability"),
    ] {
        assert!(
            issues.iter().any(|issue| {
                issue["field"] == field && issue["entry"].as_u64() == entry && issue["code"] == code
            }),
            "{field} {entry:?} {code}"
        );
    }

    let (exit, reply) = invoke(&["root", "integration"], b"");
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    assert_eq!(reply["result"]["valid"], false);
    assert_eq!(
        reply["result"]["issues"][0],
        serde_json::json!({
            "field": "integrations",
            "entry": null,
            "code": "empty_integrations",
            "message": "At least one integration is required.",
        })
    );
}

#[test]
fn root_integration_rejects_unknown_flags_missing_values_and_config_stdin() {
    for args in [
        &["root", "integration", "--unknown", "x"][..],
        &["root", "integration", "--integration"][..],
        &["root", "integration", "--requires"][..],
        &[
            "root",
            "integration",
            "--integration",
            "--requires",
            "a:manager-interface",
        ][..],
        &[
            "--config-stdin",
            "root",
            "integration",
            "--integration",
            "a:linked",
        ][..],
        &["root", "integration", "--config-stdin"][..],
        &[
            "root",
            "integration",
            "--integration",
            "a:linked",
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

#[test]
fn root_audit_validates_sorted_and_counts_without_applying() {
    let (exit, reply) = invoke(
        &[
            "root",
            "audit",
            "--event",
            "zeta:system:allowed",
            "--event",
            "alpha:authorization:allowed",
            "--event",
            "off:module:denied",
            "--event",
            "zeta:system:allowed",
        ],
        b"",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    let result = &reply["result"];
    assert_eq!(result["kind"], "root_audit_validation");
    assert_eq!(result["applied"], false);
    assert_eq!(result["runtime_probe_performed"], false);
    assert_eq!(result["valid"], true);
    assert_eq!(result["issues"], serde_json::json!([]));
    assert_eq!(
        result["events"],
        serde_json::json!([
            {"id": "alpha", "category": "authorization", "outcome": "allowed"},
            {"id": "off", "category": "module", "outcome": "denied"},
            {"id": "zeta", "category": "system", "outcome": "allowed"},
        ])
    );
    assert_eq!(
        result["counts"],
        serde_json::json!({
            "events": 3,
            "allowed": 2,
            "denied": 1,
            "error": 0,
            "unknown": 0,
        })
    );
}

#[test]
fn root_audit_reports_issues_and_keeps_the_success_envelope() {
    let (exit, reply) = invoke(
        &[
            "root",
            "audit",
            "--event",
            "a:system:allowed",
            "--event",
            "a:system:denied",
            "--event",
            "b:teleport:allowed",
            "--event",
            "c:module:granted",
            "--event",
            "Bad:authorization:error",
        ],
        b"",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    let result = &reply["result"];
    assert_eq!(result["kind"], "root_audit_validation");
    assert_eq!(result["applied"], false);
    assert_eq!(result["runtime_probe_performed"], false);
    assert_eq!(result["valid"], false);
    let issues = result["issues"].as_array().unwrap();
    for (field, entry, code) in [
        ("outcome", Some(1u64), "conflicting_outcome"),
        ("category", Some(2), "unknown_category"),
        ("outcome", Some(3), "unknown_outcome"),
        ("id", Some(4), "invalid_id"),
    ] {
        assert!(
            issues.iter().any(|issue| {
                issue["field"] == field && issue["entry"].as_u64() == entry && issue["code"] == code
            }),
            "{field} {entry:?} {code}"
        );
    }
    assert_eq!(result["events"].as_array().unwrap().len(), 1);
    assert_eq!(result["events"][0]["outcome"], "allowed");

    let (exit, reply) = invoke(&["root", "audit"], b"");
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    assert_eq!(reply["result"]["valid"], false);
    assert_eq!(
        reply["result"]["issues"][0],
        serde_json::json!({
            "field": "events",
            "entry": null,
            "code": "empty_events",
            "message": "At least one audit event is required.",
        })
    );
}

#[test]
fn root_audit_rejects_unknown_flags_missing_values_and_config_stdin() {
    for args in [
        &["root", "audit", "--unknown", "x"][..],
        &["root", "audit", "--event"][..],
        &["root", "audit", "--event", "--event", "a:system:allowed"][..],
        &[
            "--config-stdin",
            "root",
            "audit",
            "--event",
            "a:system:allowed",
        ][..],
        &["root", "audit", "--config-stdin"][..],
        &[
            "root",
            "audit",
            "--event",
            "a:system:allowed",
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

#[test]
fn root_policy_validates_sorted_and_counts_without_applying() {
    let (exit, reply) = invoke(
        &[
            "root",
            "policy",
            "--rule",
            "zeta:audit:system",
            "--rule",
            "alpha:allow:authorization",
            "--rule",
            "off:deny:module",
            "--rule",
            "zeta:audit:system",
        ],
        b"",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    let result = &reply["result"];
    assert_eq!(result["kind"], "root_policy_validation");
    assert_eq!(result["applied"], false);
    assert_eq!(result["runtime_probe_performed"], false);
    assert_eq!(result["valid"], true);
    assert_eq!(result["issues"], serde_json::json!([]));
    assert_eq!(
        result["rules"],
        serde_json::json!([
            {"id": "alpha", "effect": "allow", "scope": "authorization"},
            {"id": "off", "effect": "deny", "scope": "module"},
            {"id": "zeta", "effect": "audit", "scope": "system"},
        ])
    );
    assert_eq!(
        result["counts"],
        serde_json::json!({
            "rules": 3,
            "allow": 1,
            "deny": 1,
            "audit": 1,
        })
    );
}

#[test]
fn root_policy_reports_issues_and_keeps_the_success_envelope() {
    let (exit, reply) = invoke(
        &[
            "root",
            "policy",
            "--rule",
            "a:allow:system",
            "--rule",
            "a:deny:system",
            "--rule",
            "b:allow:teleport",
            "--rule",
            "c:module:granted",
            "--rule",
            "Bad:deny:authorization",
        ],
        b"",
    );
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    let result = &reply["result"];
    assert_eq!(result["kind"], "root_policy_validation");
    assert_eq!(result["applied"], false);
    assert_eq!(result["runtime_probe_performed"], false);
    assert_eq!(result["valid"], false);
    let issues = result["issues"].as_array().unwrap();
    for (field, entry, code) in [
        ("effect", Some(1u64), "conflicting_effect"),
        ("scope", Some(2), "unknown_scope"),
        ("effect", Some(3), "unknown_effect"),
        ("id", Some(4), "invalid_id"),
    ] {
        assert!(
            issues.iter().any(|issue| {
                issue["field"] == field && issue["entry"].as_u64() == entry && issue["code"] == code
            }),
            "{field} {entry:?} {code}"
        );
    }
    assert_eq!(result["rules"].as_array().unwrap().len(), 1);
    assert_eq!(result["rules"][0]["effect"], "allow");

    let (exit, reply) = invoke(&["root", "policy"], b"");
    assert_eq!(exit, Some(0));
    assert_eq!(reply["ok"], true);
    assert_eq!(reply["result"]["valid"], false);
    assert_eq!(
        reply["result"]["issues"][0],
        serde_json::json!({
            "field": "rules",
            "entry": null,
            "code": "empty_rules",
            "message": "At least one policy rule is required.",
        })
    );
}

#[test]
fn root_policy_rejects_unknown_flags_missing_values_and_config_stdin() {
    for args in [
        &["root", "policy", "--unknown", "x"][..],
        &["root", "policy", "--rule"][..],
        &["root", "policy", "--rule", "--rule", "a:allow:system"][..],
        &[
            "--config-stdin",
            "root",
            "policy",
            "--rule",
            "a:allow:system",
        ][..],
        &["root", "policy", "--config-stdin"][..],
        &[
            "root",
            "policy",
            "--rule",
            "a:allow:system",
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
