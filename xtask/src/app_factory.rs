//! App factory tasks: `new-app` and `sync-apps`.
//!
//! Enforces:
//! - Hermetic app creation adhering to template cone specifications.
//! - Standardization and synchronization of universal policy files and locks across all apps in `apps/*`.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use blake3::Hasher;

use crate::Fail;

fn find_prime_root(root: &Path) -> PathBuf {
    if let Ok(env_root) = std::env::var("PRIME_ROOT") {
        return PathBuf::from(env_root);
    }
    for anc in root.ancestors() {
        if anc.join("apps").is_dir() && anc.join("template").is_dir() {
            return anc.to_path_buf();
        }
    }
    let std_path = PathBuf::from("/run/media/multiplic/AGI/prismagi/mount/PRIME");
    if std_path.join("apps").is_dir() {
        return std_path;
    }
    root.to_path_buf()
}

fn blake3_digest(data: &[u8]) -> String {
    let mut hasher = Hasher::new();
    hasher.update(data);
    format!("blake3:{}", hasher.finalize().to_hex())
}

/// Creates a new app under `apps/<name>` conforming to template cone policies.
pub fn new_app(root: &Path, name: &str) -> Result<(), Fail> {
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err(format!("invalid app name '{name}': must be non-empty alphanumeric with hyphens/underscores").into());
    }

    let prime_root = find_prime_root(root);
    let app_dir = prime_root.join("apps").join(name);

    if app_dir.exists() {
        return Err(format!("app directory already exists: {}", app_dir.display()).into());
    }

    println!("xtask: creating new app '{}' at {}", name, app_dir.display());

    // Create standard directory structure
    fs::create_dir_all(app_dir.join("model"))?;
    fs::create_dir_all(app_dir.join("features/suites"))?;
    fs::create_dir_all(app_dir.join("app/src"))?;

    // Copy policy files from template root
    let template_root = prime_root.join("template");
    let agents_path = template_root.join("AGENTS.md");
    let verif_path = template_root.join("VERIFICATION.md");
    let contract_path = template_root.join("template-contract.json");

    let agents_content = fs::read_to_string(&agents_path)
        .map_err(|e| format!("failed to read {}: {e}", agents_path.display()))?;
    let verif_content = fs::read_to_string(&verif_path)
        .map_err(|e| format!("failed to read {}: {e}", verif_path.display()))?;
    let contract_content = fs::read_to_string(&contract_path)
        .map_err(|e| format!("failed to read {}: {e}", contract_path.display()))?;

    fs::write(app_dir.join("AGENTS.md"), &agents_content)?;
    fs::write(app_dir.join("VERIFICATION.md"), &verif_content)?;
    fs::write(app_dir.join("template-contract.json"), &contract_content)?;

    // Compute template lock using BLAKE3
    let agents_hash = blake3_digest(agents_content.as_bytes());
    let verif_hash = blake3_digest(verif_content.as_bytes());
    let contract_hash = blake3_digest(contract_content.as_bytes());

    let lock_json = serde_json::json!({
        "contract": contract_hash,
        "policy_files": [
            { "blake3": agents_hash, "path": "AGENTS.md" },
            { "blake3": verif_hash, "path": "VERIFICATION.md" },
            { "blake3": contract_hash, "path": "template-contract.json" }
        ],
        "schema": "uor/template-lock/2",
        "template_repository": "UOR-Foundation/template"
    });
    fs::write(app_dir.join("template.lock"), serde_json::to_string(&lock_json)?)?;

    // Standard README.md with Minimal Activation managed section
    let readme_content = format!(
        "# {name}\n\n\
        Application within the PRIME monorepo.\n\n\
        ## Minimal Activation & Cone Boundary Specification\n\n\
        <!-- BEGIN TEMPLATE-CONE -->\n\
        ```toml\n\
        [cone]\n\
        spec = \"uor/template-cone/v1\"\n\
        admitted_root_hash = \"sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\"\n\
        composition_rule = \"set_union\"\n\n\
        [governance]\n\
        authority = \"autonomous-decentralized-steward\"\n\
        read_only_invariant = true\n\
        fail_closed = true\n\
        ```\n\
        <!-- END TEMPLATE-CONE -->\n\n\
        ## Verification\n\n\
        See [VERIFICATION.md](VERIFICATION.md) and [AGENTS.md](AGENTS.md).\n"
    );
    fs::write(app_dir.join("README.md"), readme_content)?;

    // prism.toml & prism.project
    let prism_toml = format!(
        "[application]\n\
        name = \"{name}\"\n\
        version = \"0.1.0\"\n\
        description = \"PRIME application {name}\"\n\n\
        [model]\n\
        source = \"app/src\"\n\
        watch = [\"app/src/**/*.lex.tex\", \"app/language/**/*.toml\", \"app/lexlean.toml\", \"app/view/**\", \"model/**/*.toml\", \"features/**/*.feature\"]\n\n\
        [capabilities]\n"
    );
    fs::write(app_dir.join("prism.toml"), prism_toml)?;

    let seed = format!("{}:{}", name, SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos());
    let mut hasher = Hasher::new();
    hasher.update(seed.as_bytes());
    let hex_id = hasher.finalize().to_hex().to_string();
    let prism_project = format!("id = \"{hex_id}\"\n");
    fs::write(app_dir.join("prism.project"), prism_project)?;

    // model/ registers
    fs::write(app_dir.join("model/ids.toml"), "spec = \"template/1\"\n\nid = []\n")?;
    fs::write(app_dir.join("model/authorities.toml"), "spec = \"template/2\"\n\nauthority = []\n")?;
    fs::write(app_dir.join("model/ledger.toml"), "spec = \"template/2\"\n\nclaim = []\n")?;

    println!("xtask: successfully created app '{}' conforming to template cone specification", name);
    Ok(())
}

/// Synchronizes universal policy files, lockfiles, and cone activation across all apps in `apps/*`.
pub fn sync_apps(root: &Path) -> Result<(), Fail> {
    let prime_root = find_prime_root(root);
    let apps_dir = prime_root.join("apps");
    let template_root = prime_root.join("template");

    if !apps_dir.is_dir() {
        return Err(format!("apps directory not found at {}", apps_dir.display()).into());
    }

    println!("xtask: synchronizing policy files and lockfiles for all apps in {}", apps_dir.display());

    let agents_path = template_root.join("AGENTS.md");
    let verif_path = template_root.join("VERIFICATION.md");
    let contract_path = template_root.join("template-contract.json");

    let agents_content = fs::read_to_string(&agents_path)
        .map_err(|e| format!("failed to read {}: {e}", agents_path.display()))?;
    let verif_content = fs::read_to_string(&verif_path)
        .map_err(|e| format!("failed to read {}: {e}", verif_path.display()))?;
    let contract_content = fs::read_to_string(&contract_path)
        .map_err(|e| format!("failed to read {}: {e}", contract_path.display()))?;

    let agents_hash = blake3_digest(agents_content.as_bytes());
    let verif_hash = blake3_digest(verif_content.as_bytes());
    let contract_hash = blake3_digest(contract_content.as_bytes());

    let lock_json = serde_json::json!({
        "contract": contract_hash,
        "policy_files": [
            { "blake3": agents_hash, "path": "AGENTS.md" },
            { "blake3": verif_hash, "path": "VERIFICATION.md" },
            { "blake3": contract_hash, "path": "template-contract.json" }
        ],
        "schema": "uor/template-lock/2",
        "template_repository": "UOR-Foundation/template"
    });
    let lock_str = serde_json::to_string(&lock_json)?;

    let mut count = 0;
    for entry in fs::read_dir(&apps_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() && !entry.file_name().to_string_lossy().starts_with('.') {
            let app_name = entry.file_name().to_string_lossy().to_string();

            // Synchronize policy files
            fs::write(path.join("AGENTS.md"), &agents_content)?;
            fs::write(path.join("VERIFICATION.md"), &verif_content)?;
            fs::write(path.join("template-contract.json"), &contract_content)?;

            // Synchronize template.lock
            fs::write(path.join("template.lock"), &lock_str)?;

            // Ensure README.md has cone managed section
            let readme_path = path.join("README.md");
            if readme_path.exists() {
                let existing_readme = fs::read_to_string(&readme_path)?;
                if !existing_readme.contains("BEGIN TEMPLATE-CONE") {
                    let cone_section = format!(
                        "\n\n## Minimal Activation & Cone Boundary Specification (Milestone T1 / P11)\n\n\
                        <!-- BEGIN TEMPLATE-CONE -->\n\
                        ```toml\n\
                        [cone]\n\
                        spec = \"uor/template-cone/v1\"\n\
                        admitted_root_hash = \"sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\"\n\
                        composition_rule = \"set_union\"\n\n\
                        [governance]\n\
                        authority = \"autonomous-decentralized-steward\"\n\
                        read_only_invariant = true\n\
                        fail_closed = true\n\
                        ```\n\
                        <!-- END TEMPLATE-CONE -->\n"
                    );
                    let mut updated_readme = existing_readme;
                    updated_readme.push_str(&cone_section);
                    fs::write(&readme_path, updated_readme)?;
                    println!("  [+] synchronized cone section in README.md for {}", app_name);
                }
            } else {
                let default_readme = format!(
                    "# {app_name}\n\n\
                    Application within the PRIME monorepo.\n\n\
                    <!-- BEGIN TEMPLATE-CONE -->\n\
                    ```toml\n\
                    [cone]\n\
                    spec = \"uor/template-cone/v1\"\n\
                    admitted_root_hash = \"sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\"\n\
                    composition_rule = \"set_union\"\n\n\
                    [governance]\n\
                    authority = \"autonomous-decentralized-steward\"\n\
                    read_only_invariant = true\n\
                    fail_closed = true\n\
                    ```\n\
                    <!-- END TEMPLATE-CONE -->\n"
                );
                fs::write(&readme_path, default_readme)?;
                println!("  [+] created README.md with cone section for {}", app_name);
            }

            println!("  [✓] synchronized {}", app_name);
            count += 1;
        }
    }

    println!("xtask: sync-apps completed across {} applications", count);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_app_invalid_name() {
        let temp = std::env::temp_dir().join("prime_test_invalid_name");
        assert!(new_app(&temp, "invalid name with spaces").is_err());
        assert!(new_app(&temp, "").is_err());
        assert!(new_app(&temp, "invalid/slash").is_err());
    }

    #[test]
    fn test_new_app_and_sync_lifecycle() {
        let temp = std::env::temp_dir().join(format!("prime_test_app_{}", std::time::SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        let apps_dir = temp.join("apps");
        let template_dir = temp.join("template");

        fs::create_dir_all(&apps_dir).unwrap();
        fs::create_dir_all(&template_dir).unwrap();

        fs::write(template_dir.join("AGENTS.md"), "test agents").unwrap();
        fs::write(template_dir.join("VERIFICATION.md"), "test verif").unwrap();
        fs::write(template_dir.join("template-contract.json"), "test contract").unwrap();

        // Create new app
        new_app(&temp, "test-service").unwrap();
        let target_app = apps_dir.join("test-service");
        assert!(target_app.exists());
        assert!(target_app.join("template.lock").is_file());
        assert!(target_app.join("README.md").is_file());
        assert!(target_app.join("prism.toml").is_file());
        assert!(target_app.join("prism.project").is_file());
        assert!(target_app.join("model/ids.toml").is_file());

        let lock_str = fs::read_to_string(target_app.join("template.lock")).unwrap();
        assert!(lock_str.contains("uor/template-lock/2"));

        // Sync apps
        sync_apps(&temp).unwrap();

        let readme_str = fs::read_to_string(target_app.join("README.md")).unwrap();
        assert!(readme_str.contains("BEGIN TEMPLATE-CONE"));

        fs::remove_dir_all(&temp).unwrap();
    }
}

/// Audits all applications in `apps/*` for strict compliance with template policies and cone declarations.
pub fn audit_apps(root: &Path) -> Result<(), Fail> {
    let prime_root = find_prime_root(root);
    let apps_dir = prime_root.join("apps");
    let template_root = prime_root.join("template");

    if !apps_dir.is_dir() {
        return Err(format!("apps directory not found at {}", apps_dir.display()).into());
    }

    println!("xtask: auditing application fleet in {}", apps_dir.display());

    let policy_files = ["AGENTS.md", "VERIFICATION.md", "template-contract.json"];
    let mut template_policies = Vec::new();
    for pf in &policy_files {
        let p = template_root.join(pf);
        let bytes = fs::read(&p).map_err(|e| format!("master policy file missing {}: {e}", p.display()))?;
        template_policies.push((*pf, bytes));
    }

    let mut audited = 0;
    let mut failures = Vec::new();

    for entry in fs::read_dir(&apps_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() && !entry.file_name().to_string_lossy().starts_with('.') {
            audited += 1;
            let name = entry.file_name().to_string_lossy().to_string();
            let mut app_errors = Vec::new();

            for (pf, master_bytes) in &template_policies {
                let target_path = path.join(pf);
                if !target_path.exists() {
                    app_errors.push(format!("missing {pf}"));
                } else {
                    let target_bytes = fs::read(&target_path)?;
                    if target_bytes != *master_bytes {
                        app_errors.push(format!("{pf} drifted from template"));
                    }
                }
            }

            let lock_path = path.join("template.lock");
            if !lock_path.exists() {
                app_errors.push("missing template.lock".to_string());
            } else {
                let lock_str = fs::read_to_string(&lock_path)?;
                if !lock_str.contains("\"schema\":\"uor/template-lock/2\"") && !lock_str.contains("\"schema\": \"uor/template-lock/2\"") {
                    app_errors.push("template.lock schema is not uor/template-lock/2".to_string());
                }
                if !lock_str.contains("blake3:") {
                    app_errors.push("template.lock missing blake3 hash".to_string());
                }
            }

            let readme_path = path.join("README.md");
            if !readme_path.exists() {
                app_errors.push("missing README.md".to_string());
            } else {
                let readme_str = fs::read_to_string(&readme_path)?;
                if !readme_str.contains("BEGIN TEMPLATE-CONE") || !readme_str.contains("END TEMPLATE-CONE") {
                    app_errors.push("README.md missing TEMPLATE-CONE managed section".to_string());
                }
                if !readme_str.contains("uor/template-cone/v1") {
                    app_errors.push("README.md missing uor/template-cone/v1 spec".to_string());
                }
            }

            if app_errors.is_empty() {
                println!("  [✓] {name}: CONFORMANT");
            } else {
                println!("  [✗] {name}: FAILED ({})", app_errors.join(", "));
                failures.push(format!("{name}: {}", app_errors.join("; ")));
            }
        }
    }

    if !failures.is_empty() {
        return Err(format!("fleet audit failed on {} applications: {}", failures.len(), failures.join(" | ")).into());
    }

    println!("xtask: fleet audit passed cleanly across all {audited} applications");
    Ok(())
}

/// Builds an application into a hermetic `.holo` bundle under `apps/<name>/dist/`.
pub fn build_app(root: &Path, name: &str) -> Result<PathBuf, Fail> {
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err(format!("invalid app name '{name}': must be non-empty alphanumeric with hyphens/underscores").into());
    }

    let prime_root = find_prime_root(root);
    let app_dir = prime_root.join("apps").join(name);

    if !app_dir.is_dir() {
        return Err(format!("app directory not found: {}", app_dir.display()).into());
    }

    println!("xtask: building application '{name}' at {}", app_dir.display());

    // 1. Audit app conformance before build
    let policy_files = ["AGENTS.md", "VERIFICATION.md", "template-contract.json"];
    for pf in &policy_files {
        let p = app_dir.join(pf);
        if !p.exists() {
            return Err(format!("app '{name}' missing required policy file: {pf}").into());
        }
    }

    let lock_path = app_dir.join("template.lock");
    if !lock_path.exists() {
        return Err(format!("app '{name}' missing template.lock").into());
    }

    let readme_path = app_dir.join("README.md");
    if !readme_path.exists() {
        return Err(format!("app '{name}' missing README.md").into());
    }
    let readme_content = fs::read_to_string(&readme_path)?;
    if !readme_content.contains("BEGIN TEMPLATE-CONE") || !readme_content.contains("END TEMPLATE-CONE") {
        return Err(format!("app '{name}' README.md missing TEMPLATE-CONE managed section").into());
    }

    // 2. Prepare dist/ directory
    let dist_dir = app_dir.join("dist");
    fs::create_dir_all(&dist_dir)?;

    let holo_path = dist_dir.join(format!("{name}.holo"));

    // Exclude target/, dist/, .git/, node_modules/, __pycache__/
    let status = std::process::Command::new("tar")
        .args([
            "--sort=name",
            "--mtime=@0",
            "--owner=0",
            "--group=0",
            "--numeric-owner",
            "--exclude=dist",
            "--exclude=target",
            "--exclude=.git",
            "--exclude=node_modules",
            "--exclude=__pycache__",
            "-czf",
            holo_path.to_str().unwrap(),
            "-C",
            app_dir.to_str().unwrap(),
            ".",
        ])
        .status()
        .map_err(|e| format!("failed to execute tar for {name}: {e}"))?;

    if !status.success() {
        return Err(format!("tar command exited with status {status} for {name}").into());
    }

    let holo_bytes = fs::read(&holo_path)?;
    let mut hasher = Hasher::new();
    hasher.update(&holo_bytes);
    let digest = format!("blake3:{}", hasher.finalize().to_hex());

    // Emit build receipt / manifest
    let manifest = serde_json::json!({
        "spec": "uor/app-bundle-receipt/v1",
        "app_name": name,
        "artifact": {
            "file": format!("{name}.holo"),
            "path": holo_path.to_string_lossy(),
            "size_bytes": holo_bytes.len(),
            "digest": digest
        },
        "cone_specification": "uor/template-cone/v1",
        "lock_schema": "uor/template-lock/2",
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "status": "QUALIFIED"
    });

    let receipt_path = dist_dir.join("bundle-receipt.json");
    fs::write(&receipt_path, serde_json::to_string_pretty(&manifest)?)?;

    println!("xtask: successfully built '{}':", name);
    println!("  bundle:  {} ({})", holo_path.display(), digest);
    println!("  receipt: {}", receipt_path.display());

    Ok(holo_path)
}

/// Hermetically builds and packages all applications in `apps/*`.
pub fn release_apps(root: &Path) -> Result<(), Fail> {
    let prime_root = find_prime_root(root);
    let apps_dir = prime_root.join("apps");

    if !apps_dir.is_dir() {
        return Err(format!("apps directory not found at {}", apps_dir.display()).into());
    }

    println!("xtask: executing fleet release across {}", apps_dir.display());

    // Audit first
    audit_apps(root)?;

    let mut bundles = Vec::new();

    for entry in fs::read_dir(&apps_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() && !entry.file_name().to_string_lossy().starts_with('.') {
            let app_name = entry.file_name().to_string_lossy().to_string();
            let holo_path = build_app(root, &app_name)?;
            let holo_bytes = fs::read(&holo_path)?;
            let mut hasher = Hasher::new();
            hasher.update(&holo_bytes);
            let digest = format!("blake3:{}", hasher.finalize().to_hex());

            bundles.push(serde_json::json!({
                "app": app_name,
                "holo_path": holo_path.to_string_lossy(),
                "size_bytes": holo_bytes.len(),
                "digest": digest
            }));
        }
    }

    // Emit consolidated fleet release ledger
    let reports_dir = prime_root.join("reports");
    fs::create_dir_all(&reports_dir)?;
    let fleet_manifest = serde_json::json!({
        "spec": "uor/fleet-release-manifest/v1",
        "governing_adr": "ADR-0010/ADR-0011",
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "app_count": bundles.len(),
        "bundles": bundles,
        "status": "RELEASE_QUALIFIED"
    });

    let manifest_path = reports_dir.join("FLEET-RELEASE-MANIFEST.json");
    fs::write(&manifest_path, serde_json::to_string_pretty(&fleet_manifest)?)?;

    println!("xtask: release-apps succeeded across {} applications", fleet_manifest["app_count"]);
    println!("  fleet release manifest: {}", manifest_path.display());

    Ok(())
}

    #[test]
    fn test_build_app_lifecycle() {
        let temp = std::env::temp_dir().join(format!("prime_test_build_{}", std::time::SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
        let apps_dir = temp.join("apps");
        let template_dir = temp.join("template");

        fs::create_dir_all(&apps_dir).unwrap();
        fs::create_dir_all(&template_dir).unwrap();

        fs::write(template_dir.join("AGENTS.md"), "test agents").unwrap();
        fs::write(template_dir.join("VERIFICATION.md"), "test verif").unwrap();
        fs::write(template_dir.join("template-contract.json"), "test contract").unwrap();

        new_app(&temp, "build-test-app").unwrap();

        let holo_path = build_app(&temp, "build-test-app").unwrap();
        assert!(holo_path.is_file());
        assert!(holo_path.to_string_lossy().ends_with("build-test-app.holo"));

        let receipt_path = holo_path.parent().unwrap().join("bundle-receipt.json");
        assert!(receipt_path.is_file());

        let receipt_str = fs::read_to_string(&receipt_path).unwrap();
        assert!(receipt_str.contains("uor/app-bundle-receipt/v1"));
        assert!(receipt_str.contains("blake3:"));

        fs::remove_dir_all(&temp).unwrap();
    }
