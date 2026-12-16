# Project Roadmap

## Vision
Build a cross-platform (**Windows, Linux, macOS**), tamper-resistant project development application featuring a **local desktop workstation** and a **strictly isolated LAN/VPN web portal** for shareholders. The system supports **all project management methodologies**—from **Waterfall** and **Agile** through **Matrix** structures—while enforcing cryptographic integrity and strict privilege boundaries.

---

## Tech Stack (Cross-Platform & Tamper-Resistant)
* **Desktop Client:** **Tauri v2 (Rust backend + HTML/CSS/JS frontend)** — Compiles to native binaries on Windows, Linux, and macOS with a tiny footprint, managed sidecar execution, and strong memory safety.
* **Shareholder LAN/VPN Web Portal:** **Rust (Axum)** running as an isolated, sandboxed local/sidecar process restricted to private LAN and CGNAT VPN subnets.
* **Storage & Tamper Protection:** **JSON / Encrypted Vault at Rest** paired with **HMAC-SHA256 cryptographic hash-chaining** and **Role-Based Reviewer Signatures** on all audit logs, tickets, tasks, and project state records.

---

## Phase 1: Cross-Platform Architecture & Tamper-Proof Core (v0.1.0 – v0.2.0)
**Goal:** Establish a unified Windows/Linux/macOS build pipeline, tamper-evident storage, and strict isolation between the desktop app and LAN/VPN web server.
- [x] Initialize cross-platform repository separating `desktop-app/` (Tauri/Rust), `shareholder-portal/` (isolated Rust web server), and `shared-core/`
- [x] Enforce strict privilege boundaries between components:
  - Desktop app holds full Read/Write authority over project configurations and roadmaps.
  - Shareholder web portal operates through an **append-only intake queue** (`intake_queue.json`) with zero write/modify privileges to internal project states.
- [x] Implement **Cryptographic Tamper-Detection (Hash Chaining + HMAC-SHA256 signatures)** on records and audit trails (`integrity.rs`) so external file modification invalidates the chain and triggers an alert
- [x] Bind and restrict the Shareholder Portal strictly to private LAN (`192.168.0.0/16`, `10.0.0.0/8`, `172.16.0.0/12`) and VPN (`100.64.0.0/10` WireGuard/Tailscale) subnet ranges
- [x] Set up cross-platform automated GitHub Actions CI/CD workflows (`auto-tag.yml` & `release.yml`) for Windows, Linux, and macOS

## Phase 2: Universal Methodology & Framework Engine (v0.2.0 – v0.4.0)
**Goal:** Build the comprehensive cascading **Main Framework -> Subtype** registry covering traditional, agile, hybrid, and matrix organizational frameworks.
- [x] Create a read-only default **Framework & Methodology Registry** (`frameworks.rs`) enforcing creator composition rules (`AtomicCombinable`, `PiecemealAddon`, `TailorableHybrid`, `SequentialLocked`, `OrthogonalMatrixWrapper`) across cascading categories:
  1. **Waterfall & Sequential** -> *Pure Waterfall, V-Model (Verification & Validation), Spiral Model, Stage-Gate / Phase-Gate, Critical Path Method (CPM)*
  2. **Agile & Iterative** -> *Scrum, Kanban, Scrumban, Extreme Programming (XP), Crystal, Feature-Driven Development (FDD), Dynamic Systems Development Method (DSDM)*
  3. **Scaled Agile & Enterprise** -> *SAFe (Scaled Agile Framework), LeSS (Large-Scale Scrum), Nexus, Disciplined Agile (DA), Spotify Squad Model*
  4. **Lean & Continuous Flow** -> *Lean Software Development, Six Sigma (DMAIC / DMADV), Theory of Constraints (TOC), DevOps / Continuous Delivery*
  5. **Hybrid & Governance Frameworks** -> *PRINCE2, PMBOK / Traditional PMI, Water-Scrum-Fall, Agile-Stage-Gate, Bimodal IT*
  6. **Matrix & Organizational Wrappers** -> *Functional Matrix, Weak Matrix, Balanced Matrix, Strong Matrix, Projectized Matrix, Cross-Functional Pod Matrix*
  7. **Product & Design Standards** -> *Shape Up (Basecamp), Design Thinking, Dual-Track Agile*
- [x] Build cascading **Main Framework -> Subtype** dropdowns and Piecemeal Add-on selectors in the Tauri desktop GUI
- [x] Dynamically adapt project board stages, columns, and terminology based on the chosen methodology and Matrix wrapper
- [x] Implement live `ROADMAP.md` generation and workspace export

## Phase 3: Sandboxed LAN/VPN Shareholder Portal, Sidecar & Governance Ledger (v0.5.0 – v0.9.0)
**Goal:** Deploy the locked-down browser GUI for local network and VPN shareholders, bundle it as a managed sidecar, and enforce signed governance auditing.
- [x] Build a minimalist, static-asset **Shareholder Web GUI** (`shareholder-portal/static/index.html`) branded with the SecureCurtain emblem and zero access to internal routes or admin controls
- [x] Implement **New Idea / Backlog Submission** workflow generating a unique, signed public Ticket ID (`TCK-XXXXXX`)
- [x] Implement **Existing Ticket Query** workflow allowing shareholders to look up a Ticket ID, view sanitized public status, and append follow-up inquiries
- [x] Bundle `shareholder-portal` as a **Tauri v2 managed sidecar** with an in-app **Start / Stop Portal (:8443)** toggle and one-click **Copy LAN/VPN Portal URL** button
- [x] Build the **Developer Triage Queue** in the desktop app to inspect, reply to, archive, or promote incoming shareholder tickets into active framework tasks
- [x] Build the interactive **Cryptographic Tamper-Audit Ledger (HMAC-SHA256)** inspecting Tickets, Projects, and Reviewer Signatures block-by-block
- [x] Enforce **Role-Based Reviewer Signatures** (`Lead Architect`, `Project Manager`, `Security Officer`, `Product Owner`) recorded in an immutable `review_ledger.json` chain on every triage and board promotion

## Phase 4: Encrypted Vault, VPN Hardening & v1.0.0 Release (v1.0.0)
**Goal:** Finalize encryption at rest, remote VPN/TLS security, operator documentation, and signed native installers across all three major operating systems.
- [ ] Implement **Encrypted Vault Storage at Rest** (AES-256-GCM / ChaCha20-Poly1305 or SQLCipher) for `projects.json`, `project_tasks.json`, and `review_ledger.json`
- [ ] Add local TLS/HTTPS certificate generation for encrypted browser connections over LAN and VPN (WireGuard, Tailscale, OpenVPN)
- [ ] Provide built-in **LAN/VPN Network Inspector** verifying that the shareholder portal is never accidentally exposed to a public WAN IP
- [ ] Implement tamper-evident encrypted workspace backups (`.zip` with SHA-256 manifest)
- [ ] Write **`ADMIN_AND_USER_MANUAL.md`** covering installation, Tailscale/LAN setup, and governance workflows
- [x] Build native cross-platform packages for **Windows (`.msi`/`.exe`)**, **Linux (`.AppImage`/`.deb`/`.rpm`/Arch `.pkg.tar.zst`)**, and **macOS Universal (`.dmg`)** via GitHub Actions

---

## Phase 5: Authentication, Workspace Navigation & Access Control (v1.1.0)
**Goal:** Introduce workstation authentication, multi-page workspace navigation, and granular team member onboarding/revocation.
- [ ] **Workstation Login & Navigation Hub:**
  - Build a Login Page with default credentials (`User = Admin` / `Password = Admin`) and mandatory/guided password change on first login
  - Route authenticated users to a central **Main Navigation Hub** with link buttons to all workspace modules (Project Setup, Active Board, Governance & Audit, Team Directory, Org Chart, RAM, Whiteboard, Business Case)
  - Display an active project quick-switch bar on the Main Hub once a project is configured to jump directly into editing specific project modules
- [ ] **Team Member Directory & Onboarding System:**
  - Build a Team Member management module starting with **Name** and **Email Address** (used as username)
  - Capture full member profile metadata: **Position**, **Core/Extended status**, **Availability**, **Subteam or Grouping**, **Project Responsibilities**, **Preferred Contact Methods**, **Manager**, and **Organization**
  - Add a **Send Secure Onboarding Invite** button generating a secure setup link so team members can configure their `desktop-app` viewer, set their password, and enroll **2FA via an authenticator app (TOTP)**
- [ ] **Instant Access Revocation Slider:**
  - Add an active/disabled **Access Slider Toggle** next to each team member to immediately revoke workspace and portal access when their role on the project ends

## Phase 6: Visual Authority Mapping — Org Charts & Responsibility Assignment Matrix (v1.2.0)
**Goal:** Clarify reporting lines, dual-matrix authority, and task-level accountability across all project roles.
- [ ] **Interactive Project Organizational Chart:**
  - Render a visual, color-coded organizational chart displaying project interfaces and authority distribution across:
    - **Sponsor(s)**
    - **Steering Committee / Advisory Group**
    - **Project Manager** (top of the main execution chart)
    - **Logical Groupings** (by phase/subgroup for large projects or functional expertise for smaller teams, color-coded for Internal vs. External and Core vs. Extended members)
  - Support **Solid Lines** (direct reporting) and **Dotted Lines** (indirect/matrix management) across **Projectized**, **Non-Projectized**, **Weak Matrix**, and **Strong Matrix** structures
- [ ] **Responsibility Assignment Matrix (RAM / RACI Grid):**
  - Build an interactive matrix mapping **Activities / WBS Elements / PBIs** (with reference numbers and descriptions) as rows against **Team Members & Stakeholders** (with name and title/function) as columns
  - Support **R** (*Responsible*), **A** (*Accountable* — enforcing a single accountable owner rule per activity for clear sign-off authority), **C** (*Consulted* SME/QA), and **I** (*Informed*) badges with optional color-coding and grouping
- [ ] **Stakeholder Engagement & Register Module:**
  - **Stakeholder Identification & Mind Map:** Capture individual stakeholders and stakeholder groups (with designated point-of-contact representatives) categorized by relationship (contributing resources, contributing work, impacted workflow, or enthusiastic supporter)
  - **Interactive Power/Impact Grid:** Plot stakeholders across four priority quadrants—**High Power / High Impact** (*Manage Closely*), **High Power / Low Impact** (*Keep Satisfied*), **Low Power / High Impact** (*Keep Informed*), and **Low Power / Low Impact** (*Monitor*)—with dynamic reclassification as project phases evolve
  - **Stakeholder Register & Engagement Plan:** Maintain a structured table tracking **Stakeholder**, **Point of Contact**, **Power & Influence levels**, **Project Phase**, **Engagement Needs**, **Engagement Approach**, **Communication Methods**, and **Engagement Frequency** (*Very Frequent*, *Frequent*, *Less Frequent*, *Rarely*)

## Phase 7: Collaborative Whiteboard, Non-Repudiation Docs & Team Chat (v1.3.0)
**Goal:** Enable real-time team planning, communications, and tamper-evident documentation tied to verified member IDs.
- [ ] **Project Planning Whiteboard & Non-Repudiation Documentation System:** 
- [ ] Shared planning canvas and structured documentation workspace accessible to all active team members
- [ ] Automatically log and timestamp every addition or edit tagged with the contributing Team Member ID and cryptographic signature for full non-repudiation
- [ ] Integrated Team Member Chat: Built-in LAN/VPN-scoped team messaging channel linked to active projects and ticket IDs

## Phase 8: Business Case Builder, Office Interop & Advanced Security (v1.4.0+)
**Goal:** Add executive financial/business case reporting, office suite interoperability, hardware keys, and local AI assistance.
- [ ] Business Case Builder & Office Interoperability:
	- Build a Business Case module with full graphing and charting capabilities
	- Import structured data from Microsoft Office (.xlsx, .docx) and LibreOffice (.ods, .odt) files and export formatted business cases directly to Email and Word / LibreOffice Writer
- [ ] Custom User-Defined Methodology Builder: Allow organizations to create custom methodology templates with signed template sharing
- [ ] Hardware Security Key Support: Add YubiKey / WebAuthn hardware verification for critical desktop admin and sign-off actions
- [ ] Local AI Triage Assistant: Cluster duplicate shareholder ideas and suggest framework stage mappings locally without cloud data exposure
