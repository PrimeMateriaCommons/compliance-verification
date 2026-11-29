//! Repository gates.
//!
//! `cargo xtask <task>`; `just vv` runs the whole normative acceptance gate.
//! Each task below enforces one of the rules `AGENTS.md` sets out, and each
//! names the rule it enforces when it fails, so that a red gate says *which
//! promise* was broken rather than merely that something is wrong.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use repo_model::{codegen, Model};

mod app_factory;
mod audit;
mod bootstrap;
mod proof;
mod scaffold;
mod template;

fn main() -> ExitCode {
    let task = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "help".to_string());
    let write = std::env::args().nth(2).is_some_and(|a| a == "--write");
    let root = repo_model::repo_root();

    let result = match task.as_str() {
        "check-model" => check_model(&root, write),
        "audit-limits" => audit::audit_limits(&root),
        "audit-deferral" => audit::audit_deferral(&root),
        "audit-bootstrap" => bootstrap::audit(&root),
        "audit-dependency-updates" => bootstrap::audit_dependency_updates(&root),
        "generate-template" => {
            let out_dir = std::env::args().nth(2).map(PathBuf::from);
            template::generate(&root, out_dir.as_deref())
        }
        "verify-template" => {
            let target = std::env::args().nth(2).map(PathBuf::from);
            template::verify(&root, true, target.as_deref())
        }
        "pack-template" => template::pack(&root),
        "new-app" => {
            let app_name = match std::env::args().nth(2) {
                Some(name) => name,
                None => {
                    eprintln!("usage: cargo xtask new-app <name>");
                    return ExitCode::from(2);
                }
            };
            app_factory::new_app(&root, &app_name)
        }
        "sync-apps" => app_factory::sync_apps(&root),
        "audit-apps" => app_factory::audit_apps(&root),
        "build-app" => {
            let app_name = match std::env::args().nth(2) {
                Some(name) => name,
                None => {
                    eprintln!("usage: cargo xtask build-app <name>");
                    return ExitCode::from(2);
                }
            };
            app_factory::build_app(&root, &app_name).map(|_| ())
        }
        "release-apps" => app_factory::release_apps(&root),
        "validate" => validate(&root),
        "proof-reuse" => proof::reuse(&root),
        "proof-keep" => proof::keep(&root, &std::env::args().nth(2).unwrap_or_default()),
        "new-capability" => {
            let args: Vec<String> = std::env::args().skip(2).collect();
            scaffold::new_capability(&root, &args)
        }
        _ => {
            eprintln!(
                "cargo xtask <task>\n\
                 \n\
                 check-model       R1: model/*.toml is the single source; regenerate and diff\n\
                 audit-limits      R5:  no bound that cannot be traced to a parameter\n\
                 audit-deferral    R4: no deferral marker, no stub, no capability behind a flag\n\
                 audit-bootstrap   immutable SDK and least-privilege workflow trust root\n\
                 audit-dependency-updates   SDK ownership and ordinary dependency maintenance\n\
                 generate-template [OUT]   ADR-0010: compile template to dist/template\n\
                 verify-template [TARGET]  ADR-0010: verify compiled template against acceptance suites\n\
                 pack-template             ADR-0011: package template into .holo and npm archives\n\
                 new-app <NAME>            Phase 2: generate new app conforming to template cone\n\
                 sync-apps                 Phase 2: synchronize policy files & locks across apps/*\n\
                 audit-apps                Phase 3: audit all apps/* for cone and policy conformance\n\
                 build-app <NAME>          Phase 4: build hermetic .holo bundle for apps/<name>\n\
                 release-apps              Phase 4: build and release all apps into apps/*/dist/\n\
                 validate          run every gate above\n\
                 proof-reuse       succeed only if the kept proof binds these exact proof inputs\n\
                 proof-keep <ID>   keep the proof prismpm verify just published, with its inputs\n\
                 new-capability <ID> <level> <suite> <statement>\n\
                                   R3: write the register row, scenario and failing test\n\
                 \n\
                 --write           check-model only: rewrite the generated file"
            );
            return ExitCode::from(2);
        }
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("gate failed: {e}");
            ExitCode::FAILURE
        }
    }
}

/// A gate failure, reported with the rule it broke.
type Fail = Box<dyn std::error::Error>;

/// R1, `CM-01`: the generated Rust consts equal the model, numeral for
/// numeral.
fn check_model(root: &Path, write: bool) -> Result<(), Fail> {
    let model = Model::load(&root.join("model"))?;
    model.check()?;

    let conformance = codegen::render_conformance(&model);
    let conformance_path: PathBuf = root.join(codegen::CONFORMANCE_PATH);

    if write {
        std::fs::write(&conformance_path, &conformance)?;
        println!("wrote {}", conformance_path.display());
        return Ok(());
    }

    let committed = std::fs::read_to_string(&conformance_path).map_err(|e| {
        format!(
            "{}: {e}\nrun `cargo xtask check-model --write`",
            conformance_path.display()
        )
    })?;
    if committed != conformance {
        return Err(format!(
            "{} is stale: it disagrees with model/ids.toml.\n\
             R2: a claim cannot exist in the documentation without a ledger row. \
             Run `cargo xtask check-model --write`.",
            conformance_path.display()
        )
        .into());
    }
    println!(
        "check-model: CONFORMANCE.md equals the model, {} ids (CM-01)",
        model.ids.id.len()
    );
    Ok(())
}

/// The whole normative acceptance gate, in one place.
fn validate(root: &Path) -> Result<(), Fail> {
    check_model(root, false)?;
    audit::audit_limits(root)?;
    audit::audit_deferral(root)?;
    bootstrap::audit(root)?;
    template::verify(root, false, None)?;
    println!("validate: every gate passed");
    Ok(())
}
