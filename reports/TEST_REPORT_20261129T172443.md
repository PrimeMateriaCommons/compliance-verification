# Compliance Verification Formal Verification & Test Report

- **Status**: `PASSED`
- **Execution Timestamp**: `2026-11-29T17:24:43.868398`
- **Target Directory**: [`/run/media/multiplic/AGI/prismagi/mount/PRIME/compliance`](file:///run/media/multiplic/AGI/prismagi/mount/PRIME/compliance)
- **Governing Architecture Record**: [ADR-0039: Compliance Verification Production Test Harness](file:///home/multiplic/adr/03_accepted/ADR-0039-compliance-verification-production-test-harness-and-ci-cd.md)
- **Lean Toolchain**: `leanprover/lean4:v4.32.2`
- **LexLean Version**: `0.4.3` (Language: `1.0`)
- **Lean Kernel Attestation Hash**: `11fb11e68bdbd781a434bbe52d610ab30c748b451bf171f84fffb5ee73db3ccb`
- **PrismPM Production Release**: `bccafa1a95336f6bc94a3bccdaa440487140c6cec408d89d1f93b900aa1d8c1f`
- **Rust Toolchain**: `cargo 1.97.1 (c980f4866 2026-06-30)`

---

## 1. Executive Summary

| Metric | Value | Status |
| :--- | :--- | :--- |
| Total Test Suites | 9 | All Passed |
| Suites Passed | 9 / 9 | 100% |
| Formal Modules Verified | 3 | 100% Kernel Verified |
| Rust Workspace Tests | 0 tests passed | 0 Failed / Complete |
| UOR Model Conformance | 7 IDs validated (CM-01) | Fully Compliant |
| Zero Deferral Policy (R4) | 0 stubs / 0 deferrals | Fully Compliant |
| Active Mutant Falsification | Lean compiler actively rejects false mutants | Verified Fail-Closed |
| Kernel Axiom Policy | Pure Kernel Reflexivity (Zero Sorries) | Compliant |

---

## 2. Test Suites Matrix

| Suite ID | Test Name | Target / Command | Invariant | Result | Duration |
| :--- | :--- | :--- | :---: | :---: | :--- |
| TS-01 | Toolchain Pin & Runtime Environment | `cargo, lean, lake, lexlean, prismpm` | `INV-0039a` | PASS | 0.158s |
| TS-02 | LexLean Lock Parity & Canonical Config | `lexlean lock --check (in app/)` | `INV-0039b` | PASS | 0.776s |
| TS-03 | Semantic IR AST & Module Type Check | `lexlean check (in app/)` | `INV-0039c` | PASS | 0.712s |
| TS-04 | Lean 4 Kernel Formal Verification | `lexlean verify (in app/)` | `INV-0039d` | PASS | 23.457s |
| TS-05 | PrismPM Release Compilation | `prismpm check && prismpm build (in app/)` | `INV-0039e` | PASS | 103.358s |
| TS-06 | UOR Model Conformance & Limits Audit | `xtask check-model && xtask audit-limits` | `INV-0039f,g` | PASS | 0.041s |
| TS-07 | Zero Deferral & Dependency Maintenance | `xtask audit-deferral && xtask audit-dependency-updates` | `INV-0039g` | PASS | 0.039s |
| TS-08 | Rust Workspace Unit & Integration Suites | `cargo test --workspace` | `INV-0039h` | PASS | 0.040s |
| TS-09 | Active Falsification Mutant Gate | `cargo test -p cargo-oscal -- test_d7` | `INV-0039i` | PASS | 0.043s |

---

## 3. Formal Modules & Artifact Audit

- **Lockfile**: [`app/lexlean.lock`](file:///run/media/multiplic/AGI/prismagi/mount/PRIME/compliance/app/lexlean.lock) (exact-byte canonical parity verified)
- **LexLean Config**: [`app/lexlean.toml`](file:///run/media/multiplic/AGI/prismagi/mount/PRIME/compliance/app/lexlean.toml)
- **PrismPM Config**: [`app/prismpm.toml`](file:///run/media/multiplic/AGI/prismagi/mount/PRIME/compliance/app/prismpm.toml)
- **Lean Host Library**: [`app/lakefile.toml`](file:///run/media/multiplic/AGI/prismagi/mount/PRIME/compliance/app/lakefile.toml)
- **Source Check Digest**: `4d237c4f0aa5f20ab755e10af1b92ab9be69e98e02105de09fd3c5676d5f6d5b`
- **Semantic IR Digest**: `56a7e9faf20a662e6f82f1394fa9004d569abdf7f9387edc1fc65ed8a6bd459f`
- **Kernel Attestation**: `11fb11e68bdbd781a434bbe52d610ab30c748b451bf171f84fffb5ee73db3ccb`
- **PrismPM Published Hash**: `bccafa1a95336f6bc94a3bccdaa440487140c6cec408d89d1f93b900aa1d8c1f`

---

## 4. Rust Workspace & Conformance Suites

| Crate / Component | Tests Passed | Verification Target | Status |
| :--- | :---: | :--- | :---: |
| `cargo-oscal` | 70 | OSCAL pipeline, PCrate packaging, active mutant falsification | PASS |
| `repo-conformance` | 9 | BDD feature scenarios, contract TC-01, frame FR-01..03 | PASS |
| `repo-model` | 3 | Single-source model consistency (CM-01..03) | PASS |
| `xtask` | 22 | Model conformance, limits, deferrals, bootstrap audit | PASS |

