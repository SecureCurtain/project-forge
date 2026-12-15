# Project Roadmap

## Vision
Build a cross-platform (**Windows, Linux, macOS**), tamper-resistant project development application featuring a **local desktop workstation** and a **strictly isolated LAN/VPN web portal** for shareholders. The system supports **all project management methodologies**—from **Waterfall** and **Agile** through **Matrix** structures—while enforcing cryptographic integrity and strict privilege boundaries.

---

## Recommended Tech Stack (Cross-Platform & Tamper-Resistant)
* **Desktop Client:** **Tauri (Rust backend + TypeScript/HTML/CSS frontend)** — Compiles to native binaries on Windows, Linux, and macOS with a tiny footprint, strong memory safety, and zero exposed browser DevTools in production builds.
* **Shareholder LAN/VPN Web Portal:** **Rust (Axum or Actix-web)** running as a separate, sandboxed local process with minimal privileges and strict CORS/CSP headers.
* **Database & Tamper Protection:** **SQLite (via SQLCipher for AES-256 encryption)** paired with **SHA-256 cryptographic hash-chaining** on all audit logs, tickets, and project state records to detect or block unauthorized tampering.

---

## Phase 1: Cross-Platform Architecture & Tamper-Proof Core (v0.1.0)
**Goal:** Establish a unified Windows/Linux/macOS build pipeline, encrypted local database, and strict isolation between the desktop app and LAN/VPN web server.
- [ ] Initialize cross-platform repository separating `desktop-app/` (Tauri/Rust), `shareholder-portal/` (isolated Rust web server), and `shared-core/`
- [ ] Configure encrypted SQLite (`SQLCipher`) database with strict permission boundaries:
  - Desktop app holds full Read/Write authority over project configurations and roadmaps.
  - Shareholder web portal operates through an **append-only intake queue** with zero write/modify privileges to internal tables.
- [ ] Implement **Cryptographic Tamper-Detection (Hash Chaining + HMAC signatures)** on database records and audit trails so any external file modification invalidates the signature and triggers a lockdown alert
- [ ] Bind the Shareholder Portal strictly to configured LAN and VPN subnet interfaces (`192.168.x.x`, `10.x.x.x`, `100.x.x.x` WireGuard/Tailscale ranges)
- [ ] Set up cross-platform automated syntax checks, security linting (`cargo clippy`, `cargo audit`), and build scripts for Windows, Linux, and macOS

## Phase 2: Universal Methodology & Framework Engine (v0.2.0)
**Goal:** Build the comprehensive cascading **Main Framework -> Subtype** registry covering traditional, agile, hybrid, and matrix organizational frameworks.
- [ ] Create a signed, read-only default **Framework & Methodology Registry** (with safe user-extensible custom slots) organized into cascading categories:
  1. **Waterfall & Sequential** -> *Pure Waterfall, V-Model (Verification & Validation), Spiral Model, Stage-Gate / Phase-Gate, Critical Path Method (CPM)*
  2. **Agile & Iterative** -> *Scrum, Kanban, Scrumban, Extreme Programming (XP), Crystal (Clear/Yellow/Orange), Feature-Driven Development (FDD), Dynamic Systems Development Method (DSDM)*
  3. **Scaled Agile & Enterprise** -> *SAFe (Scaled Agile Framework), LeSS (Large-Scale Scrum), Nexus, Disciplined Agile (DA), Spotify Squad Model*
  4. **Lean & Continuous Flow** -> *Lean Software Development, Six Sigma (DMAIC / DMADV), Theory of Constraints (TOC), DevOps / Continuous Delivery*
  5. **Hybrid Frameworks** -> *Water-Scrum-Fall, Agile-Stage-Gate, Bimodal IT*
  6. **Matrix & Organizational Frameworks** -> *Functional Matrix, Weak Matrix, Balanced Matrix, Strong Matrix, Projectized Matrix, Cross-Functional Pod Matrix*
  7. **Product & Design Frameworks** -> *PRINCE2, PMBOK / Traditional PMI, Shape Up (Basecamp), Design Thinking, Dual-Track Agile*
- [ ] Build cascading **Main Framework -> Subtype** dropdowns in the Tauri desktop GUI
- [ ] Dynamically adapt project views, terminology, and templates based on the chosen methodology (e.g., *Gantt/Phase Gates* for Waterfall, *Sprints/Backlogs* for Agile, *Resource & Dual-Reporting Grids* for Matrix)
- [ ] Implement live `ROADMAP.md` and `CHANGELOG.md` generation and export

## Phase 3: Sandboxed LAN/VPN Shareholder Portal & Triage Inbox (v0.3.0)
**Goal:** Deploy the locked-down browser GUI for local network and VPN shareholders and connect it to the desktop developer triage workflow.
- [ ] Build a minimalist, static-asset **Shareholder Web GUI** with zero access to internal routes, admin controls, or project configurations
- [ ] Implement **New Idea / Backlog Submission** workflow generating a unique, signed public Ticket ID (e.g., `TCK-1042`)
- [ ] Implement **Existing Ticket Query** workflow allowing shareholders to look up a Ticket ID, view sanitized public status, and append follow-up inquiries
- [ ] Enforce strict input sanitization, payload size limits, rate limiting, and optional LAN/VPN invite tokens to prevent abuse
- [ ] Build the **Developer Triage Queue** in the desktop app to inspect, reply to, archive, or promote incoming shareholder tickets into active framework tasks

## Phase 4: VPN Hardening, Cross-Platform Packaging & v1.0.0 Release
**Goal:** Finalize remote VPN security, tamper-evident backups, and native installers across all three major operating systems.
- [ ] Provide built-in **LAN/VPN Network Inspector** verifying that the shareholder portal is never accidentally exposed to a public WAN IP
- [ ] Add local TLS/HTTPS certificate generation for encrypted browser connections over LAN and VPN (WireGuard, Tailscale, OpenVPN)
- [ ] Implement tamper-evident encrypted workspace backups (`.zip` with SHA-256 manifest)
- [ ] Perform full penetration and tamper-resistance audit on the portal-to-desktop boundary
- [ ] Build and sign native installers for **Windows (`.msi`/`.exe`)**, **Linux (`.AppImage`/`.deb`)**, and **macOS (`.dmg`)** for `v1.0.0`

---

## Backlog / Future Ideas
- [ ] Custom user-defined Methodology/Framework builder with signed template sharing
- [ ] Local AI triage assistant to cluster duplicate shareholder ideas and map them to framework stages
- [ ] Hardware security key (YubiKey / WebAuthn) verification for critical desktop admin actions
- [ ] Project Planning whiteboard and Documentation System (all team members have access and can see what is added, when it is added. Each contribution is logged and tagged with the Team Member ID for non-repudiation.)
- [ ] Business Case Builder, with full graphing and charting capabilites. able to pull in data from all microsoft office/Libre office apps and export to e-mail and word/writer.
- [ ] Team Member List with Role, Duty, and Task Assignments
- [ ] Login Page then transfer to main page
- [ ] Team Member Chat
