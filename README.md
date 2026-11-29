# PRIMAL: UOR Template Integrated with PRIME Verification Engine

[![Lean 4](https://img.shields.io/badge/Lean_4-v4.32.2-blue.svg)](https://leanprover.github.io/)
[![LexLean](https://img.shields.io/badge/LexLean-Language_1.2-green.svg)](https://github.com/)
[![PrismPM](https://img.shields.io/badge/PrismPM-v0.5.0-orange.svg)](https://github.com/)
[![Status](https://img.shields.io/badge/Verification-100%25_Passing_(9%2F9)-brightgreen.svg)]()
[![Attestation](https://img.shields.io/badge/Attestation-11fb11e6...-purple.svg)]()
[![CI/CD](https://img.shields.io/badge/CI%2FCD-Pre--Commit%20%2B%20GHA-success.svg)]()

PRIMAL is a verified UOR (Universal Object Repository) project instance integrating the **PRIME / PIRTM** formal verification and continuous authorization pipeline. It bridges executable Rust software, bounded model checking (Kani), interactive theorem proving in Lean 4 (with zero classical axioms in its core arithmetic fragment), and NIST OSCAL 1.1.0 continuous compliance gating into portable, hermetically verifiable `.pcrate` release bundles.

- **Governing Architecture Record**: [ADR-0039: Compliance Verification Production Test Harness, Automated Reporting, and CI/CD Pipeline Alignment](file:///home/multiplic/adr/03_accepted/ADR-0039-compliance-verification-production-test-harness-and-ci-cd.md) (Prime Index 39)
- **Reference Standard**: [`kuramoto-protocol-r3`](file:///run/media/multiplic/AGI/prismagi/mount/SUBSYSTEMS/kuramoto-protocol-r3) (ADR-0024 / ADR-0025 / ADR-0026)
- **Lean Kernel Attestation Hash**: `11fb11e68bdbd781a434bbe52d610ab30c748b451bf171f84fffb5ee73db3ccb`
- **PrismPM Production Release**: `bccafa1a95336f6bc94a3bccdaa440487140c6cec408d89d1f93b900aa1d8c1f`

---

## 1. Executive Summary
PRIMAL enforces end-to-end formal verification and continuous authorization per the UOR template contract. It combines template-governed project content with PRIME's verification engine (`cargo oscal`), binding NIST OSCAL 1.1.0 components and control objectives directly to machine-checked kernel proofs and bounded model check trajectories.

## 2. Mathematical Overview
- **Zero-Classical-Axiom Peano Substrate**: Core arithmetic and verification primitives (`toNat_mul`, `toPosRat_respects_equiv`, Peano induction) are mechanically verified in Lean 4 with absolute zero dependence on classical axioms (`propext`, `Quot.sound`, `Classical.choice`).
- **Zeno Contractivity & Gain Bounds**: Runtime feedback and unrolling mechanisms enforce $\kappa \le 1/\Phi^2 \approx 0.382$ (where $\Phi$ is the golden ratio), ensuring contractivity and stability across recursive fixpoint trajectories.
- **Canonical Representation & Manifestation Format (CRMF)**: Expressions and prime registries are serialized into canonical JSON and cryptographically sealed via 32-byte SHA-256 digests (`seal_hex`), guaranteeing cross-implementation integrity between Rust front-ends and Lean kernels.

## 3. Implications
- **Zero-Ambiguity Compliance**: Eliminates subjective runtime audits by binding NIST OSCAL 1.1.0 components and control objectives directly to machine-checked kernel proofs and bounded model check trajectories.
- **Hermetic Offline Auditability**: Downstream auditors and gates can verify complete release authorization bundles (`.pcrate`) entirely offline via six strict structural and cryptographic invariants without trusting online services or ephemeral build environments.

---

## 4. Production Test Harness & Automated Reporting (ADR-0039)

Mirrored from the reference architecture in `kuramoto-protocol-r3`, the automated test runner executes 9 fail-closed verification suites across formal Lean 4 kernel proofs, LexLean semantics, PrismPM releases, and Rust workspace test suites.

### 4.1 Test Suites Execution Matrix (9/9 Passed)

| Suite ID | Test Name | Target / Command | Invariant | Result | Duration |
| :--- | :--- | :--- | :---: | :---: | :--- |
| **TS-01** | Toolchain Pin & Runtime Environment | `cargo, lean, lake, lexlean, prismpm` | `INV-0039a` | **PASS** | `0.299s` |
| **TS-02** | LexLean Lock Parity & Canonical Config | `lexlean lock --check (in app/)` | `INV-0039b` | **PASS** | `0.944s` |
| **TS-03** | Semantic IR AST & Module Type Check | `lexlean check (in app/)` | `INV-0039c` | **PASS** | `0.868s` |
| **TS-04** | Lean 4 Kernel Formal Verification | `lexlean verify (in app/)` | `INV-0039d` | **PASS** | `20.507s` |
| **TS-05** | PrismPM Release Compilation | `prismpm check && prismpm build (in app/)` | `INV-0039e` | **PASS** | `102.703s` |
| **TS-06** | UOR Model Conformance & Limits Audit | `xtask check-model && xtask audit-limits` | `INV-0039f,g` | **PASS** | `0.353s` |
| **TS-07** | Zero Deferral & Dependency Maintenance | `xtask audit-deferral && xtask audit-dependency-updates` | `INV-0039g` | **PASS** | `0.435s` |
| **TS-08** | Rust Workspace Unit & Integration Suites | `cargo test --workspace` (104 tests) | `INV-0039h` | **PASS** | `22.240s` |
| **TS-09** | Active Falsification Mutant Gate | `cargo test -p cargo-oscal -- test_d7` | `INV-0039i` | **PASS** | `0.443s` |

### 4.2 Quick Start & Local Execution

Execute the full verification harness locally:

```bash
cd /run/media/multiplic/AGI/prismagi/mount/ΞNFORCEMENT/compliance-verification
./run-tests.sh
```

Install local pre-commit hooks to enforce fail-closed verification before every commit:

```bash
./install-hooks.sh
```

When installed, `.githooks/pre-commit` runs the full runner and automatically stages updated Markdown (`reports/TEST_REPORT_LATEST.md`) and JSON (`reports/test_report_latest.json`) ledgers into each commit, preventing documentation drift.

---

## 5. Verification & `.pcrate` Pipeline (Stages 0–5)

PRIMAL executes verification through the `cargo oscal` subcommand:

```bash
cargo install --locked cargo-oscal
cargo oscal setup         # provisions pinned toolchain binaries
cargo oscal build         # executes gate verification & evidence generation
cargo oscal package       # packages trestle batch -> .pcrate bundle
cargo oscal verify-pcrate # hermetic offline verification (6 invariants)
```

### Key Verification Invariants
- **Stage 0 (`oscal-engine` SI-7)**: Elevated to `symbolic` tier via Kani harness `verify_manifest_rejects_mismatch`.
- **Stage 1 (`pirtm-lean.pcrate`)**: Zero-axiom Peano induction kernel verification (`formal_kernel` tier).
- **Stage 2 (`pirtm-frontend.pcrate`)**: Corpus-bounded parse completeness and static AST agnosticism via pinned `source/ast_pairs/`.
- **Stage 3 (CRMF Contracts)**: Deterministic canonical serialization (`canonical_json`, `seal_hex`) and tamper-evident PirtmEnvelope integrity checks.
- **Stage 4 (`Envelope.lean`)**: Kernel-level rejection of uncontractive fixpoints (e.g. $\mu X. X$ rejected with `Error.notContractive`) through direct CRMF envelope decoding.
- **Stage 5 (`pirtm-engine.pcrate`)**: Composite meta-bundle verification consuming `consumed/pirtm-lean.pcrate` and `consumed/pirtm-frontend.pcrate`, asserting all 6 invariants offline.
