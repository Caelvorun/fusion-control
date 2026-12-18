use serde::Serialize;

const MAX_KPM_BACKENDS: usize = 16;
const KPM_BACKEND_IDS: [&str; 4] = [
    "existing-runtime",
    "image-patched",
    "lkm",
    "native-builtin",
];
const KPM_BACKEND_STATES: [&str; 4] = ["active", "available", "unavailable", "unknown"];

#[derive(Debug, Serialize)]
pub struct KpmBackendIssue {
    pub field: &'static str,
    /// Index of the offending entry within the backends list, or `None`
    /// for list-level issues.
    pub entry: Option<usize>,
    pub code: &'static str,
    pub message: &'static str,
}

#[derive(Debug, Serialize)]
pub struct KpmBackendEcho {
    pub id: &'static str,
    pub state: &'static str,
}

#[derive(Debug, Serialize)]
pub struct KpmBackendCounts {
    pub backends: usize,
    pub active: usize,
    pub available: usize,
    pub unavailable: usize,
    pub unknown: usize,
}

#[derive(Debug, Serialize)]
pub struct KpmBackendValidation {
    pub kind: &'static str,
    pub applied: bool,
    pub runtime_probe_performed: bool,
    pub valid: bool,
    pub active_backend: Option<&'static str>,
    pub backends: Vec<KpmBackendEcho>,
    pub counts: KpmBackendCounts,
    pub issues: Vec<KpmBackendIssue>,
}

fn push_kpm_backend_issue(
    issues: &mut Vec<KpmBackendIssue>,
    field: &'static str,
    entry: Option<usize>,
    code: &'static str,
    message: &'static str,
) {
    issues.push(KpmBackendIssue {
        field,
        entry,
        code,
        message,
    });
}

fn canonical_kpm_backend_id(value: &str) -> Option<&'static str> {
    KPM_BACKEND_IDS.iter().copied().find(|id| *id == value)
}

fn canonical_kpm_backend_state(value: &str) -> Option<&'static str> {
    KPM_BACKEND_STATES
        .iter()
        .copied()
        .find(|state| *state == value)
}

/// Validates caller-supplied KPM backend descriptors: `id:state` abstract
/// syntax tokens. This is pure syntax and mutual-exclusion validation: it
/// performs no filesystem, kernel, process, network or device probing, applies
/// nothing, and claims no backend availability or device state. Backends and
/// states are fixed allowlists; identical entries deduplicate, conflicting
/// states for one backend are reported rather than last-wins while retaining
/// the first accepted state, and at most one backend may be active.
pub fn validate_kpm_backend(backends: &[&str]) -> KpmBackendValidation {
    let mut issues = Vec::new();
    if backends.is_empty() {
        push_kpm_backend_issue(
            &mut issues,
            "backends",
            None,
            "empty_backends",
            "At least one KPM backend is required.",
        );
    }
    if backends.len() > MAX_KPM_BACKENDS {
        push_kpm_backend_issue(
            &mut issues,
            "backends",
            None,
            "too_many_backends",
            "At most 16 KPM backend entries are accepted.",
        );
    }
    let mut normalized: Vec<KpmBackendEcho> = Vec::new();
    for (index, raw) in backends.iter().enumerate() {
        let mut segments = raw.split(':');
        let (Some(id_raw), Some(state_raw), None) =
            (segments.next(), segments.next(), segments.next())
        else {
            push_kpm_backend_issue(
                &mut issues,
                "backend",
                Some(index),
                "malformed_backend",
                "KPM backend must be id:state.",
            );
            continue;
        };
        let id = canonical_kpm_backend_id(id_raw);
        if id.is_none() {
            push_kpm_backend_issue(
                &mut issues,
                "id",
                Some(index),
                "unknown_backend",
                "KPM backend id must be existing-runtime, native-builtin, lkm or image-patched.",
            );
        }
        let state = canonical_kpm_backend_state(state_raw);
        if state.is_none() {
            push_kpm_backend_issue(
                &mut issues,
                "state",
                Some(index),
                "unknown_state",
                "KPM backend state must be active, available, unavailable or unknown.",
            );
        }
        let (Some(id), Some(state)) = (id, state) else {
            continue;
        };
        if let Some(existing) = normalized.iter().find(|entry| entry.id == id) {
            if existing.state != state {
                push_kpm_backend_issue(
                    &mut issues,
                    "state",
                    Some(index),
                    "conflicting_state",
                    "Conflicting states for the same KPM backend id.",
                );
            }
        } else {
            normalized.push(KpmBackendEcho { id, state });
        }
    }
    normalized.sort_by_key(|entry| entry.id);
    let active = normalized
        .iter()
        .filter(|entry| entry.state == "active")
        .count();
    let available = normalized
        .iter()
        .filter(|entry| entry.state == "available")
        .count();
    let unavailable = normalized
        .iter()
        .filter(|entry| entry.state == "unavailable")
        .count();
    let unknown = normalized
        .iter()
        .filter(|entry| entry.state == "unknown")
        .count();
    let active_backend = if active > 1 {
        push_kpm_backend_issue(
            &mut issues,
            "backends",
            None,
            "multiple_active_backends",
            "At most one KPM backend may be active.",
        );
        None
    } else {
        normalized
            .iter()
            .find(|entry| entry.state == "active")
            .map(|entry| entry.id)
    };
    let backend_count = normalized.len();
    let valid = issues.is_empty();
    KpmBackendValidation {
        kind: "kpm_backend_validation",
        applied: false,
        runtime_probe_performed: false,
        valid,
        active_backend,
        counts: KpmBackendCounts {
            backends: backend_count,
            active,
            available,
            unavailable,
            unknown,
        },
        backends: normalized,
        issues,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kpm_backend_valid_list_is_sorted_and_selects_single_active() {
        let result = validate_kpm_backend(&[
            "native-builtin:available",
            "existing-runtime:active",
            "lkm:unavailable",
            "image-patched:unknown",
        ]);
        assert!(result.valid);
        assert!(result.issues.is_empty());
        assert_eq!(result.kind, "kpm_backend_validation");
        assert!(!result.applied);
        assert!(!result.runtime_probe_performed);
        assert_eq!(result.active_backend, Some("existing-runtime"));
        let echo: Vec<_> = result
            .backends
            .iter()
            .map(|entry| (entry.id, entry.state))
            .collect();
        assert_eq!(
            echo,
            [
                ("existing-runtime", "active"),
                ("image-patched", "unknown"),
                ("lkm", "unavailable"),
                ("native-builtin", "available"),
            ]
        );
        assert_eq!(result.counts.backends, 4);
        assert_eq!(result.counts.active, 1);
        assert_eq!(result.counts.available, 1);
        assert_eq!(result.counts.unavailable, 1);
        assert_eq!(result.counts.unknown, 1);
    }

    #[test]
    fn kpm_backend_deduplicates_exact_entries() {
        let result = validate_kpm_backend(&[
            "lkm:active",
            "lkm:active",
            "native-builtin:available",
            "native-builtin:available",
        ]);
        assert!(result.valid);
        assert!(result.issues.is_empty());
        assert_eq!(result.active_backend, Some("lkm"));
        assert_eq!(result.backends.len(), 2);
        assert_eq!(result.counts.backends, 2);
        assert_eq!(result.counts.active, 1);
        assert_eq!(result.counts.available, 1);
    }

    #[test]
    fn kpm_backend_allows_zero_active_backends() {
        let result = validate_kpm_backend(&["lkm:available", "image-patched:unavailable"]);
        assert!(result.valid);
        assert!(result.issues.is_empty());
        assert_eq!(result.active_backend, None);
        assert_eq!(result.counts.active, 0);
        assert_eq!(result.counts.available, 1);
        assert_eq!(result.counts.unavailable, 1);
    }

    #[test]
    fn kpm_backend_rejects_multiple_active_backends() {
        let result = validate_kpm_backend(&["existing-runtime:active", "lkm:active"]);
        assert!(!result.valid);
        assert_eq!(result.active_backend, None);
        assert_eq!(result.counts.active, 2);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "backends");
        assert_eq!(result.issues[0].entry, None);
        assert_eq!(result.issues[0].code, "multiple_active_backends");
    }

    #[test]
    fn kpm_backend_conflicting_state_retains_first_without_last_wins() {
        let result = validate_kpm_backend(&[
            "native-builtin:active",
            "native-builtin:available",
            "lkm:unavailable",
        ]);
        assert!(!result.valid);
        assert_eq!(result.active_backend, Some("native-builtin"));
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "state");
        assert_eq!(result.issues[0].entry, Some(1));
        assert_eq!(result.issues[0].code, "conflicting_state");
        let native = result
            .backends
            .iter()
            .find(|entry| entry.id == "native-builtin")
            .unwrap();
        assert_eq!(native.state, "active");
    }

    #[test]
    fn kpm_backend_rejects_unknown_backend_and_state() {
        let result = validate_kpm_backend(&["custom-kpm:active", "lkm:loaded"]);
        assert!(!result.valid);
        assert!(result.backends.is_empty());
        assert_eq!(result.issues.len(), 2);
        assert_eq!(result.issues[0].field, "id");
        assert_eq!(result.issues[0].entry, Some(0));
        assert_eq!(result.issues[0].code, "unknown_backend");
        assert_eq!(result.issues[1].field, "state");
        assert_eq!(result.issues[1].entry, Some(1));
        assert_eq!(result.issues[1].code, "unknown_state");
    }

    #[test]
    fn kpm_backend_rejects_malformed_entry_shape() {
        for raw in ["", "lkm", "lkm:active:extra"] {
            let result = validate_kpm_backend(&[raw]);
            assert!(!result.valid, "{raw:?}");
            assert!(result.backends.is_empty(), "{raw:?}");
            assert_eq!(result.issues.len(), 1, "{raw:?}");
            assert_eq!(result.issues[0].field, "backend", "{raw:?}");
            assert_eq!(result.issues[0].entry, Some(0), "{raw:?}");
            assert_eq!(result.issues[0].code, "malformed_backend", "{raw:?}");
        }
    }

    #[test]
    fn kpm_backend_rejects_empty_list() {
        let result = validate_kpm_backend(&[]);
        assert!(!result.valid);
        assert!(result.backends.is_empty());
        assert_eq!(result.active_backend, None);
        assert_eq!(result.counts.backends, 0);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "backends");
        assert_eq!(result.issues[0].entry, None);
        assert_eq!(result.issues[0].code, "empty_backends");
    }

    #[test]
    fn kpm_backend_accepts_cap_and_rejects_over_cap() {
        let specs = vec!["lkm:available"; MAX_KPM_BACKENDS];
        let result = validate_kpm_backend(&specs);
        assert!(result.valid);
        assert_eq!(result.counts.backends, 1);

        let over = vec!["lkm:available"; MAX_KPM_BACKENDS + 1];
        let result = validate_kpm_backend(&over);
        assert!(!result.valid);
        assert_eq!(result.issues.len(), 1);
        assert_eq!(result.issues[0].field, "backends");
        assert_eq!(result.issues[0].entry, None);
        assert_eq!(result.issues[0].code, "too_many_backends");
    }
}
