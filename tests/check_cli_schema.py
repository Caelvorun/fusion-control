#!/usr/bin/env python3
"""Validate the actual P1 CLI output and counterexamples against the v1 schema."""

import copy
import json
import pathlib
import subprocess
import sys
import unittest

from jsonschema import Draft202012Validator

ROOT = pathlib.Path(__file__).resolve().parents[1]
VALIDATOR = Draft202012Validator(json.loads(
    (ROOT / "schemas/p1-cli-response.schema.json").read_text(encoding="utf-8")
))
BINARY = pathlib.Path(sys.argv.pop(1)).resolve() if __name__ == "__main__" else ROOT / "target/debug/fusionctl"


def invoke(args, fixture=b""):
    p = subprocess.run([str(BINARY), *args], input=fixture, capture_output=True, check=False)
    return p, json.loads(p.stdout)


class SchemaContractTest(unittest.TestCase):
    def test_meta_schema(self):
        Draft202012Validator.check_schema(VALIDATOR.schema)

    def test_real_cli_success_envelopes(self):
        fixture = (ROOT / "tests/fixtures/kernel.config").read_bytes()
        network_fixture = (ROOT / "tests/fixtures/charon-118-network-cake.config").read_bytes()
        storage_fixture = (ROOT / "tests/fixtures/charon-118-storage-acl.config").read_bytes()
        for args, data in [
            (["status"], b""),
            (["--config-stdin", "feature", "get", "storage.tmpfs_posix_acl"], storage_fixture),
            (["capabilities"], b""),
            (["--config-stdin", "capabilities"], fixture),
            (["--config-stdin", "feature", "get", "vm.virtio_net"], fixture),
            (["--config-stdin", "feature", "get", "container.pid_namespace"], fixture),
            (["--config-stdin", "feature", "get", "network.qdisc_cake"], network_fixture),
            (["--config-stdin", "feature", "get", "memory.zram_writeback"],
             b"CONFIG_ZRAM_WRITEBACK=y\n# CONFIG_ZRAM is not set\n"),
            (["plan", "storage.f2fs_lz4"], b""),
            (["--config-stdin", "plan", "storage.f2fs_lz4"],
             b"CONFIG_F2FS_FS_LZ4=y\n# CONFIG_F2FS_FS_COMPRESSION is not set\n"),
            (["--config-stdin", "plan", "memory.zram_writeback"],
             b"CONFIG_ZRAM_WRITEBACK=y\n# CONFIG_ZRAM is not set\n"),
            (["root", "detect"], b""),
            (["root", "detect", "magisk:manager", "apatch:modules"], b""),
            (["root", "detect", "kernelsu:manager", "kernelsu:manager"], b""),
            (["root", "profile", "--uid", "1000", "--gid", "1000",
              "--groups", "2000,1000,1000",
              "--capabilities", "CAP_NET_RAW,CAP_NET_ADMIN,CAP_NET_RAW",
              "--selinux-context", "u:r:su:s0-s15:c0,c1",
              "--framework", "magisk"], b""),
            (["root", "profile", "--uid", "4294967296", "--gid", "-1",
              "--groups", "10,10,not-a-number",
              "--capabilities", "CAP_NOT_REAL,CAP_NET_RAW",
              "--selinux-context", "u:r:su:s99",
              "--framework", "unknown"], b""),
            (["root", "grants",
              "--grant", "app:shell:allow",
              "--grant", "app:network:deny",
              "--grant", "app:shell:allow"], b""),
            (["root", "grants",
              "--grant", "app:shell:allow",
              "--grant", "app:shell:deny"], b""),
            (["root", "grants"], b""),
            (["root", "modules",
              "--module", "zeta:enabled",
              "--module", "alpha:enabled",
              "--module", "off:disabled",
              "--depends", "zeta:alpha",
              "--conflicts", "off:alpha"], b""),
            (["root", "modules",
              "--module", "a:enabled",
              "--module", "b:enabled",
              "--depends", "a:b",
              "--depends", "b:a"], b""),
            (["root", "modules"], b""),
            (["root", "extensions",
              "--extension", "zeta:enabled",
              "--extension", "alpha:enabled",
              "--extension", "off:disabled",
              "--capability", "zeta:susfs",
              "--capability", "alpha:blacklist"], b""),
            (["root", "extensions",
              "--extension", "a:enabled",
              "--extension", "a:disabled",
              "--capability", "ghost:susfs",
              "--capability", "a:not-real"], b""),
            (["root", "extensions"], b""),
            (["root", "integration",
              "--integration", "zeta:linked",
              "--integration", "alpha:linked",
              "--integration", "off:unlinked",
              "--requires", "zeta:manager-interface",
              "--requires", "alpha:lsposed-status"], b""),
            (["root", "integration",
              "--integration", "a:linked",
              "--integration", "a:unlinked",
              "--integration", "b:unlinked",
              "--requires", "a:manager-interface",
              "--requires", "b:zygisk-status",
              "--requires", "ghost:lsposed-status",
              "--requires", "a:teleport"], b""),
            (["root", "integration"], b""),
            (["root", "audit",
              "--event", "zeta:system:allowed",
              "--event", "alpha:authorization:allowed",
              "--event", "off:module:denied"], b""),
            (["root", "audit",
              "--event", "a:system:allowed",
              "--event", "a:system:denied",
              "--event", "a:system:allowed",
              "--event", "b:teleport:allowed",
              "--event", "c:module:granted",
              "--event", "Bad:system:error"], b""),
            (["root", "audit"], b""),
            (["root", "policy",
              "--rule", "zeta:audit:system",
              "--rule", "alpha:allow:authorization",
              "--rule", "off:deny:module"], b""),
            (["root", "policy",
              "--rule", "a:allow:system",
              "--rule", "a:deny:system",
              "--rule", "a:allow:system",
              "--rule", "b:allow:teleport",
              "--rule", "c:module:granted",
              "--rule", "Bad:deny:error"], b""),
            (["root", "policy"], b""),
        ]:
            with self.subTest(args=args):
                p, response = invoke(args, data)
                self.assertEqual(p.returncode, 0)
                self.assertTrue(response["ok"])
                VALIDATOR.validate(response)

    def test_real_cli_error_envelopes(self):
        for args, data, code in [
            (["apply", "demo"], b"", "invalid_command"),
            (["--config-stdin", "status"], b"", "invalid_command"),
            (["feature", "get", "vm.missing"], b"", "unknown_feature"),
            (["plan"], b"", "invalid_command"),
            (["plan", "vm.missing"], b"", "unknown_feature"),
            (["--config-stdin", "capabilities"], b"\xff", "invalid_encoding"),
            (["--config-stdin", "capabilities"], b"CONFIG_KVM=YES\n", "invalid_config"),
            (["--config-stdin", "capabilities"], b"CONFIG_KVM=y\nCONFIG_KVM=n\n", "conflicting_config"),
            (["--config-stdin", "capabilities"], b" " * (1024 * 1024 + 1), "input_too_large"),
            (["root", "detect", "magisk:unknown"], b"", "unknown_evidence"),
            (["--config-stdin", "root", "detect", "magisk:manager"], b"", "invalid_command"),
            (["root", "profile", "--unknown", "x"], b"", "invalid_command"),
            (["root", "profile", "--uid"], b"", "invalid_command"),
            (["--config-stdin", "root", "profile", "--uid", "0"], b"", "invalid_command"),
            (["root", "grants", "--unknown", "x"], b"", "invalid_command"),
            (["root", "grants", "--grant"], b"", "invalid_command"),
            (["root", "grants", "--grant", "--grant", "app:shell:allow"], b"", "invalid_command"),
            (["--config-stdin", "root", "grants", "--grant", "app:shell:allow"], b"", "invalid_command"),
            (["root", "grants", "--grant", "app:shell:allow", "--config-stdin"], b"", "invalid_command"),
            (["root", "modules", "--unknown", "x"], b"", "invalid_command"),
            (["root", "modules", "--module"], b"", "invalid_command"),
            (["root", "modules", "--module", "--module", "a:enabled"], b"", "invalid_command"),
            (["--config-stdin", "root", "modules", "--module", "a:enabled"], b"", "invalid_command"),
            (["root", "modules", "--module", "a:enabled", "--config-stdin"], b"", "invalid_command"),
            (["root", "extensions", "--unknown", "x"], b"", "invalid_command"),
            (["root", "extensions", "--extension"], b"", "invalid_command"),
            (["root", "extensions", "--capability"], b"", "invalid_command"),
            (["root", "extensions", "--extension", "--capability", "a:susfs"], b"", "invalid_command"),
            (["--config-stdin", "root", "extensions", "--extension", "a:enabled"], b"", "invalid_command"),
            (["root", "extensions", "--config-stdin"], b"", "invalid_command"),
            (["root", "extensions", "--extension", "a:enabled", "--config-stdin"], b"", "invalid_command"),
            (["root", "integration", "--unknown", "x"], b"", "invalid_command"),
            (["root", "integration", "--integration"], b"", "invalid_command"),
            (["root", "integration", "--requires"], b"", "invalid_command"),
            (["root", "integration", "--integration", "--requires", "a:lsposed-status"], b"", "invalid_command"),
            (["--config-stdin", "root", "integration", "--integration", "a:linked"], b"", "invalid_command"),
            (["root", "integration", "--config-stdin"], b"", "invalid_command"),
            (["root", "integration", "--integration", "a:linked", "--config-stdin"], b"", "invalid_command"),
            (["root", "audit", "--unknown", "x"], b"", "invalid_command"),
            (["root", "audit", "--event"], b"", "invalid_command"),
            (["root", "audit", "--event", "--event", "a:system:allowed"], b"", "invalid_command"),
            (["--config-stdin", "root", "audit", "--event", "a:system:allowed"], b"", "invalid_command"),
            (["root", "audit", "--config-stdin"], b"", "invalid_command"),
            (["root", "audit", "--event", "a:system:allowed", "--config-stdin"], b"", "invalid_command"),
            (["root", "policy", "--unknown", "x"], b"", "invalid_command"),
            (["root", "policy", "--rule"], b"", "invalid_command"),
            (["root", "policy", "--rule", "--rule", "a:allow:system"], b"", "invalid_command"),
            (["--config-stdin", "root", "policy", "--rule", "a:allow:system"], b"", "invalid_command"),
            (["root", "policy", "--config-stdin"], b"", "invalid_command"),
            (["root", "policy", "--rule", "a:allow:system", "--config-stdin"], b"", "invalid_command"),
        ]:
            with self.subTest(code=code):
                p, response = invoke(args, data)
                self.assertEqual(p.returncode, 2)
                self.assertEqual(response["error"]["code"], code)
                VALIDATOR.validate(response)

    def test_status_rejects_runtime_claims(self):
        _, status = invoke(["status"])
        for field, value in [("runtime_probe_performed", True),
                             ("runtime_state", "active"),
                             ("registered_capabilities", -1)]:
            with self.subTest(field=field):
                changed = copy.deepcopy(status)
                changed["result"][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))

    def test_plan_rejects_apply_and_runtime_claims(self):
        for args, data in [
            (["plan", "storage.f2fs_lz4"], b""),
            (["--config-stdin", "plan", "storage.f2fs_lz4"],
             b"CONFIG_F2FS_FS_LZ4=y\n# CONFIG_F2FS_FS_COMPRESSION is not set\n"),
        ]:
            with self.subTest(args=args):
                p, response = invoke(args, data)
                self.assertEqual(p.returncode, 0)
                self.assertTrue(response["ok"])
                VALIDATOR.validate(response)
                for field, value in [("applied", True),
                                     ("runtime_probe_performed", True)]:
                    changed = copy.deepcopy(response)
                    changed["result"][field] = value
                    self.assertFalse(VALIDATOR.is_valid(changed))

    def test_root_detection_rejects_runtime_and_ambiguity_claims(self):
        _, single = invoke(["root", "detect", "magisk:manager"])
        _, ambiguous = invoke(["root", "detect", "magisk:manager", "apatch:modules"])
        VALIDATOR.validate(single)
        VALIDATOR.validate(ambiguous)
        for response in (single, ambiguous):
            for field, value in [("runtime_probe_performed", True),
                                 ("ambiguous", not response["result"]["ambiguous"])]:
                changed = copy.deepcopy(response)
                changed["result"][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed), (field, value))
        for response in (single, ambiguous):
            for candidate in response["result"]["candidates"]:
                for state in ("installed", "active"):
                    changed = copy.deepcopy(response)
                    changed["result"]["candidates"][0]["state"] = state
                    self.assertFalse(VALIDATOR.is_valid(changed), state)

    def test_root_profile_rejects_apply_runtime_and_validity_claims(self):
        valid_args = [
            "root", "profile",
            "--uid", "1000", "--gid", "1000",
            "--groups", "2000,1000,1000",
            "--capabilities", "CAP_NET_RAW,CAP_NET_ADMIN",
            "--selinux-context", "u:r:su:s0",
            "--framework", "magisk",
        ]
        invalid_args = [
            "root", "profile",
            "--uid", "4294967296", "--gid", "-1",
            "--groups", "10,not-a-number",
            "--capabilities", "CAP_NOT_REAL",
            "--selinux-context", "u:r:su:s99",
            "--framework", "unknown",
        ]
        _, valid = invoke(valid_args)
        _, invalid = invoke(invalid_args)
        for response in (valid, invalid):
            self.assertTrue(response["ok"])
            VALIDATOR.validate(response)
        for field, value in [("applied", True),
                             ("runtime_probe_performed", True)]:
            with self.subTest(field=field):
                changed = copy.deepcopy(valid)
                changed["result"][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["valid"] = False
        self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(invalid)
        changed["result"]["valid"] = True
        self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["issues"].append({
            "field": "uid",
            "code": "invalid_number",
            "message": "tampered",
        })
        self.assertFalse(VALIDATOR.is_valid(changed))
        for field, value in [("uid", 4294967296),
                             ("framework", "unknown"),
                             ("capabilities", ["CAP_NOT_REAL"]),
                             ("selinux_context", "u:r:su:s99")]:
            with self.subTest(tampered_field=field):
                changed = copy.deepcopy(valid)
                changed["result"]["profile"][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))

    def test_root_grants_rejects_apply_runtime_and_invalid_claims(self):
        valid_args = [
            "root", "grants",
            "--grant", "app:shell:allow",
            "--grant", "app:network:deny",
            "--grant", "app:shell:allow",
        ]
        invalid_args = [
            "root", "grants",
            "--grant", "app:shell:allow",
            "--grant", "app:shell:deny",
            "--grant", "app:kernel:allow",
            "--grant", "bad subject:shell:allow",
        ]
        _, valid = invoke(valid_args)
        _, invalid = invoke(invalid_args)
        for response in (valid, invalid):
            self.assertTrue(response["ok"])
            VALIDATOR.validate(response)
        for field, value in [("applied", True),
                             ("runtime_probe_performed", True)]:
            with self.subTest(field=field):
                changed = copy.deepcopy(valid)
                changed["result"][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["valid"] = False
        self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(invalid)
        changed["result"]["valid"] = True
        self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["issues"].append({
            "field": "grants",
            "entry": None,
            "code": "empty_grants",
            "message": "tampered",
        })
        self.assertFalse(VALIDATOR.is_valid(changed))
        for field, value in [("total", -1), ("allow", -1), ("deny", -1)]:
            with self.subTest(tampered_count=field):
                changed = copy.deepcopy(valid)
                changed["result"]["counts"][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))
        for field, value in [("subject", "bad subject"),
                             ("scope", "kernel"),
                             ("decision", "grant")]:
            with self.subTest(tampered_grant=field):
                changed = copy.deepcopy(valid)
                changed["result"]["grants"][0][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))

    def test_root_modules_rejects_apply_runtime_and_invalid_claims(self):
        valid_args = [
            "root", "modules",
            "--module", "zeta:enabled",
            "--module", "alpha:enabled",
            "--module", "off:disabled",
            "--depends", "zeta:alpha",
            "--conflicts", "off:alpha",
        ]
        invalid_args = [
            "root", "modules",
            "--module", "a:enabled",
            "--module", "a:disabled",
            "--module", "b:disabled",
            "--depends", "a:b",
        ]
        _, valid = invoke(valid_args)
        _, invalid = invoke(invalid_args)
        for response in (valid, invalid):
            self.assertTrue(response["ok"])
            VALIDATOR.validate(response)
        for field, value in [("applied", True),
                             ("runtime_probe_performed", True)]:
            with self.subTest(field=field):
                changed = copy.deepcopy(valid)
                changed["result"][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["valid"] = False
        self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(invalid)
        changed["result"]["valid"] = True
        self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["issues"].append({
            "field": "modules",
            "entry": None,
            "code": "empty_modules",
            "message": "tampered",
        })
        self.assertFalse(VALIDATOR.is_valid(changed))
        for field, value in [("total", -1), ("enabled", -1), ("disabled", -1)]:
            with self.subTest(tampered_count=field):
                changed = copy.deepcopy(valid)
                changed["result"]["counts"][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))
        for field, value in [("id", "bad id"), ("state", "on")]:
            with self.subTest(tampered_module=field):
                changed = copy.deepcopy(valid)
                changed["result"]["modules"][0][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["boot_order"] = ["alpha", "alpha"]
        self.assertFalse(VALIDATOR.is_valid(changed))

    def test_root_extensions_rejects_apply_runtime_and_invalid_claims(self):
        valid_args = [
            "root", "extensions",
            "--extension", "zeta:enabled",
            "--extension", "alpha:enabled",
            "--extension", "off:disabled",
            "--capability", "zeta:susfs",
            "--capability", "alpha:blacklist",
        ]
        invalid_args = [
            "root", "extensions",
            "--extension", "a:enabled",
            "--extension", "a:disabled",
            "--extension", "b:disabled",
            "--capability", "a:susfs",
            "--capability", "ghost:susfs",
            "--capability", "b:not-real",
        ]
        _, valid = invoke(valid_args)
        _, invalid = invoke(invalid_args)
        for response in (valid, invalid):
            self.assertTrue(response["ok"])
            VALIDATOR.validate(response)
        for field, value in [("applied", True),
                             ("runtime_probe_performed", True)]:
            with self.subTest(field=field):
                changed = copy.deepcopy(valid)
                changed["result"][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["valid"] = False
        self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(invalid)
        changed["result"]["valid"] = True
        self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["issues"].append({
            "field": "extensions",
            "entry": None,
            "code": "empty_extensions",
            "message": "tampered",
        })
        self.assertFalse(VALIDATOR.is_valid(changed))
        for field in ("extensions", "enabled", "disabled", "unknown", "capabilities"):
            with self.subTest(tampered_count=field):
                changed = copy.deepcopy(valid)
                changed["result"]["counts"][field] = -1
                self.assertFalse(VALIDATOR.is_valid(changed))
        for field, value in [("id", "Bad"), ("state", "on")]:
            with self.subTest(tampered_extension=field):
                changed = copy.deepcopy(valid)
                changed["result"]["extensions"][0][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))
        for field, value in [("id", "Bad"), ("capability", "teleport")]:
            with self.subTest(tampered_capability=field):
                changed = copy.deepcopy(valid)
                changed["result"]["capabilities"][0][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["extensions"].append(changed["result"]["extensions"][0])
        self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["capabilities"].append(changed["result"]["capabilities"][0])
        self.assertFalse(VALIDATOR.is_valid(changed))

    def test_root_integration_rejects_apply_runtime_and_invalid_claims(self):
        valid_args = [
            "root", "integration",
            "--integration", "zeta:linked",
            "--integration", "alpha:linked",
            "--integration", "off:unlinked",
            "--requires", "zeta:manager-interface",
            "--requires", "alpha:lsposed-status",
        ]
        invalid_args = [
            "root", "integration",
            "--integration", "a:linked",
            "--integration", "a:unlinked",
            "--integration", "b:unlinked",
            "--requires", "a:manager-interface",
            "--requires", "b:zygisk-status",
            "--requires", "ghost:lsposed-status",
            "--requires", "a:teleport",
        ]
        _, valid = invoke(valid_args)
        _, invalid = invoke(invalid_args)
        for response in (valid, invalid):
            self.assertTrue(response["ok"])
            VALIDATOR.validate(response)
        for field, value in [("applied", True),
                             ("runtime_probe_performed", True)]:
            with self.subTest(field=field):
                changed = copy.deepcopy(valid)
                changed["result"][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["valid"] = False
        self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(invalid)
        changed["result"]["valid"] = True
        self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["issues"].append({
            "field": "integrations",
            "entry": None,
            "code": "empty_integrations",
            "message": "tampered",
        })
        self.assertFalse(VALIDATOR.is_valid(changed))
        for field in ("integrations", "linked", "unlinked", "unknown", "requirements"):
            with self.subTest(tampered_count=field):
                changed = copy.deepcopy(valid)
                changed["result"]["counts"][field] = -1
                self.assertFalse(VALIDATOR.is_valid(changed))
        for field, value in [("id", "Bad"), ("state", "attached")]:
            with self.subTest(tampered_integration=field):
                changed = copy.deepcopy(valid)
                changed["result"]["integrations"][0][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))
        for field, value in [("id", "Bad"), ("capability", "teleport")]:
            with self.subTest(tampered_requirement=field):
                changed = copy.deepcopy(valid)
                changed["result"]["requirements"][0][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["integrations"].append(changed["result"]["integrations"][0])
        self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["requirements"].append(changed["result"]["requirements"][0])
        self.assertFalse(VALIDATOR.is_valid(changed))

    def test_root_audit_rejects_apply_runtime_and_invalid_claims(self):
        valid_args = [
            "root", "audit",
            "--event", "zeta:system:allowed",
            "--event", "alpha:authorization:allowed",
            "--event", "off:module:denied",
        ]
        invalid_args = [
            "root", "audit",
            "--event", "a:system:allowed",
            "--event", "a:system:denied",
            "--event", "b:teleport:allowed",
            "--event", "c:module:granted",
            "--event", "Bad:system:error",
        ]
        _, valid = invoke(valid_args)
        _, invalid = invoke(invalid_args)
        for response in (valid, invalid):
            self.assertTrue(response["ok"])
            VALIDATOR.validate(response)
        for field, value in [("applied", True),
                             ("runtime_probe_performed", True)]:
            with self.subTest(field=field):
                changed = copy.deepcopy(valid)
                changed["result"][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["valid"] = False
        self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(invalid)
        changed["result"]["valid"] = True
        self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["issues"].append({
            "field": "events",
            "entry": None,
            "code": "empty_events",
            "message": "tampered",
        })
        self.assertFalse(VALIDATOR.is_valid(changed))
        for field in ("events", "allowed", "denied", "error", "unknown"):
            with self.subTest(tampered_count=field):
                changed = copy.deepcopy(valid)
                changed["result"]["counts"][field] = -1
                self.assertFalse(VALIDATOR.is_valid(changed))
        for field, value in [("id", "Bad"), ("category", "teleport"),
                             ("outcome", "granted")]:
            with self.subTest(tampered_event=field):
                changed = copy.deepcopy(valid)
                changed["result"]["events"][0][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["events"].append(changed["result"]["events"][0])
        self.assertFalse(VALIDATOR.is_valid(changed))

    def test_root_policy_rejects_apply_runtime_and_invalid_claims(self):
        valid_args = [
            "root", "policy",
            "--rule", "zeta:audit:system",
            "--rule", "alpha:allow:authorization",
            "--rule", "off:deny:module",
        ]
        invalid_args = [
            "root", "policy",
            "--rule", "a:allow:system",
            "--rule", "a:deny:system",
            "--rule", "b:allow:teleport",
            "--rule", "c:module:granted",
            "--rule", "Bad:deny:error",
        ]
        _, valid = invoke(valid_args)
        _, invalid = invoke(invalid_args)
        for response in (valid, invalid):
            self.assertTrue(response["ok"])
            VALIDATOR.validate(response)
        for field, value in [("applied", True),
                             ("runtime_probe_performed", True)]:
            with self.subTest(field=field):
                changed = copy.deepcopy(valid)
                changed["result"][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["valid"] = False
        self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(invalid)
        changed["result"]["valid"] = True
        self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["issues"].append({
            "field": "rules",
            "entry": None,
            "code": "empty_rules",
            "message": "tampered",
        })
        self.assertFalse(VALIDATOR.is_valid(changed))
        for field in ("rules", "allow", "deny", "audit"):
            with self.subTest(tampered_count=field):
                changed = copy.deepcopy(valid)
                changed["result"]["counts"][field] = -1
                self.assertFalse(VALIDATOR.is_valid(changed))
        for field, value in [("id", "Bad"), ("effect", "granted"),
                             ("scope", "teleport")]:
            with self.subTest(tampered_rule=field):
                changed = copy.deepcopy(valid)
                changed["result"]["rules"][0][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))
        changed = copy.deepcopy(valid)
        changed["result"]["rules"].append(changed["result"]["rules"][0])
        self.assertFalse(VALIDATOR.is_valid(changed))

    def test_rejects_false_runtime_and_mixed_envelopes(self):
        _, response = invoke(["feature", "get", "vm.kvm"])
        for field, value in [
            ("enabled", True), ("verification", "runtime"), ("state", "unsupported"),
            ("supported", True), ("schema_version", 2),
        ]:
            with self.subTest(field=field):
                changed = copy.deepcopy(response)
                changed["result"][field] = value
                self.assertFalse(VALIDATOR.is_valid(changed))
        # conflict requires supported=true from an explicit config record
        _, conflict = invoke(
            ["--config-stdin", "feature", "get", "memory.zram_writeback"],
            b"CONFIG_ZRAM_WRITEBACK=y\n# CONFIG_ZRAM is not set\n",
        )
        assert conflict["result"]["state"] == "conflict"
        assert conflict["result"]["dependencies"] == ["memory.zram"]
        for field, value in [("supported", False), ("supported", None),
                             ("state", "unsupported")]:
            changed = copy.deepcopy(conflict)
            changed["result"][field] = value
            if field == "supported" and value is None:
                changed["result"]["verification"] = "unknown"
            assert not VALIDATOR.is_valid(changed), (field, value)
        for key in ("request_id", "schema_version"):
            with self.subTest(missing=key):
                changed = copy.deepcopy(response)
                del changed[key]
                self.assertFalse(VALIDATOR.is_valid(changed))
        _, error = invoke(["invalid"])
        response["error"] = error["error"]
        self.assertFalse(VALIDATOR.is_valid(response))
        error["result"] = response["result"]
        self.assertFalse(VALIDATOR.is_valid(error))


if __name__ == "__main__":
    unittest.main()
