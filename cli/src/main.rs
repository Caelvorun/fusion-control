use fusion_control::{
    capabilities, classify_root_evidence, feature, plan, registered_capabilities, ProbeError,
    MAX_CONFIG_BYTES, SCHEMA_VERSION,
};
use serde_json::{json, Value};
use std::io::{self, Read};
use std::process::ExitCode;

fn run(args: &[String], input: impl Read) -> Result<Value, ProbeError> {
    let (read_config, args) = if args.first().is_some_and(|arg| arg == "--config-stdin") {
        (true, &args[1..])
    } else {
        (false, args)
    };
    if !read_config && matches!(args, [only] if only == "status") {
        return Ok(json!({
            "kind": "status",
            "version": env!("CARGO_PKG_VERSION"),
            "registered_capabilities": registered_capabilities(),
            "runtime_probe_performed": false,
            "runtime_state": "unknown",
        }));
    }
    enum Target<'a> {
        Capabilities,
        Feature(&'a str),
        Plan(&'a [String]),
        RootDetect(&'a [String]),
    }
    let target = match args {
        [only] if only == "capabilities" => Target::Capabilities,
        [first, second, id] if first == "feature" && second == "get" => Target::Feature(id),
        [first, second, rest @ ..] if first == "root" && second == "detect" => {
            if read_config || rest.iter().any(|arg| arg == "--config-stdin") {
                return Err(ProbeError::InvalidCommand);
            }
            Target::RootDetect(rest)
        }
        [first, rest @ ..] if first == "plan" => {
            if rest.is_empty() {
                return Err(ProbeError::InvalidCommand);
            }
            Target::Plan(rest)
        }
        _ => return Err(ProbeError::InvalidCommand),
    };
    let mut data = Vec::new();
    let config = if read_config {
        input
            .take((MAX_CONFIG_BYTES + 1) as u64)
            .read_to_end(&mut data)
            .map_err(|_| ProbeError::ReadFailed)?;
        Some(data.as_slice())
    } else {
        None
    };
    Ok(match target {
        Target::Capabilities => json!(capabilities(config)?),
        Target::Feature(id) => json!(feature(id, config)?),
        Target::Plan(ids) => {
            let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
            json!(plan(&ids, config)?)
        }
        Target::RootDetect(evidence) => {
            let evidence: Vec<&str> = evidence.iter().map(String::as_str).collect();
            json!(classify_root_evidence(&evidence)?)
        }
    })
}

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let args = args
        .into_iter()
        .map(|s| s.into_string().map_err(|_| ProbeError::InvalidCommand))
        .collect::<Result<Vec<_>, _>>();
    let result = args.and_then(|args| run(&args, io::stdin().lock()));
    let (ok, payload) = match result {
        Ok(value) => (true, json!({"result": value})),
        Err(error) => (
            false,
            json!({"error": {
                "code": error.code(),
                "message": error.message(),
                "recoverable": true,
            }}),
        ),
    };
    let mut envelope = json!({"schema_version": SCHEMA_VERSION, "request_id": null, "ok": ok});
    envelope
        .as_object_mut()
        .unwrap()
        .extend(payload.as_object().unwrap().clone());
    println!("{envelope}");
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    }
}
