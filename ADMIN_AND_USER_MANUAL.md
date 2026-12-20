# Project Forge — Administrator & User Manual

**Organization:** SecureCurtain  
**License:** GPLv3  
**Architecture:** Cross-Platform Rust & Tauri v2 Desktop Workstation + Isolated Axum LAN/VPN Shareholder Portal  

---

## Table of Contents
1. [System Overview & Security Architecture](#1-system-overview--security-architecture)
2. [Installation Guide (Windows, Linux, macOS)](#2-installation-guide-windows-linux-macos)
3. [Local Network (LAN) & Tailscale VPN Setup](#3-local-network-lan--tailscale-vpn-setup)
4. [Cryptographic Vault Key Backup, Recovery & Rotation](#4-cryptographic-vault-key-backup-recovery--rotation)
5. [Administrator & Project Manager Guide](#5-administrator--project-manager-guide)
6. [Shareholder Portal User Guide](#6-shareholder-portal-user-guide)
7. [Troubleshooting & Security Incident Response](#7-troubleshooting--security-incident-response)

---

## 1. System Overview & Security Architecture

Project Forge enforces a strict two-tier privilege boundary between internal project leadership and external or cross-departmental shareholders:

* **Desktop Workstation (`desktop-app`):** Native Tauri v2 + Rust desktop application with full read/write authority over project compositions, task boards, governance signatures, and encrypted local storage.
* **Shareholder Intake Portal (`shareholder-portal`):** Standalone Rust Axum web service bundled as a managed Tauri sidecar (`:8443`). It operates strictly as an **append-only intake boundary** (`intake_queue.json`) with zero read or write access to internal project configurations, task boards, or vault encryption keys.
* **Cryptographic Integrity & Encryption at Rest (`shared-core`):**
  * **At-Rest Encryption (`ChaCha20-Poly1305`):** Internal state files (`projects.json`, `project_tasks.json`, and `review_ledger.json`) are encrypted using a 256-bit local symmetric key (`vault.key`) and unique 96-bit nonces per save.
  * **Tamper-Evident Hash Chaining (`HMAC-SHA256`):** Every ticket, project configuration, task, and reviewer signature is cryptographically linked to its predecessor (`prev_hash` -> `record_hash`) so any unauthorized modification, deletion, or reordering on disk triggers an immediate tamper alert.

---

## 2. Installation Guide (Windows, Linux, macOS)

Download the latest release package for your operating system from the **GitHub Releases** page (`SecureCurtain/project-forge`).

### Windows (10 / 11 x64)
1. Download `Project Forge_<version>_x64-setup.exe` or `Project Forge_<version>_x64_en-US.msi`.
2. Run the installer and follow the setup wizard.
3. Launch **Project Forge** from the Start Menu. The `shareholder-portal` sidecar binary is bundled automatically inside the application directory.

### Linux (Debian/Ubuntu, Fedora/RHEL, Arch Linux, Universal AppImage)
* **Debian / Ubuntu (`.deb`):**
  ```bash
  sudo apt install ./"Project Forge_<version>_amd64.deb"
  ```
* **Fedora / RHEL (`.rpm`):**
  ```bash
  sudo dnf install ./"Project Forge-<version>-1.x86_64.rpm"
  ```
* **Arch Linux (`.pkg.tar.zst`):**
  ```bash
  sudo pacman -U "project-forge-<version>-1-x86_64.pkg.tar.zst"
  ```
* **Universal AppImage (`.AppImage`):**
  ```bash
  chmod +x "Project Forge_<version>_amd64.AppImage"
  ./"Project Forge_<version>_amd64.AppImage"
  ```

### macOS (Apple Silicon & Intel Universal)
1. Download `Project Forge_<version>_universal.dmg`.
2. Open the `.dmg` disk image and drag **Project Forge** into your **Applications** folder.
3. If macOS Gatekeeper prompts on first launch (for unsigned builds), right-click **Project Forge** in **Applications**, select **Open**, and confirm **Open**.
---

## 3. Local Network (LAN) & Tailscale VPN Setup

The Shareholder Portal (`:8443`) includes built-in network middleware that **rejects all public WAN traffic** and permits connections exclusively from:
* **Private LAN Subnets:** `10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`
* **CGNAT VPN Subnets (Tailscale / WireGuard):** `100.64.0.0/10` (`100.64.x.x` – `100.127.x.x`)
* **Local Loopback:** `127.0.0.1`

### Option A: Local Office / Home LAN Access
1. Open **Project Forge** on the host workstation.
2. Click **Start Portal** in the top bar (the indicator turns green: `Portal: Running on :8443`).
3. Click **Copy URL** to copy your machine's LAN address (e.g., `http://192.168.1.50:8443`) to your clipboard.
4. Ensure your OS firewall allows inbound TCP traffic on port **`8443`** from your local subnet:
   * **Windows PowerShell (Admin):**
     ```powershell
     New-NetFirewallRule -DisplayName "Project Forge Shareholder Portal" -Direction Inbound -LocalPort 8443 -Protocol TCP -Action Allow -Profile Private
     ```
   * **Linux (`ufw`):**
     ```bash
     sudo ufw allow from 192.168.0.0/16 to any port 8443 proto tcp
     ```

### Option B: Remote Access Over Tailscale VPN (Recommended)
1. Install and sign in to **Tailscale** on the host workstation running Project Forge and on each shareholder's device.
2. Start the portal inside Project Forge (**Start Portal**).
3. Click **Copy URL**. Project Forge automatically prioritizes your Tailscale CGNAT IP (`100.64.0.0/10`) and copies `http://100.x.y.z:8443`.
4. Share that URL with authorized shareholders on your Tailnet. No router port forwarding or public IP exposure is required.

### Headless Server Deployment (Optional)
If hosting the Shareholder Portal on a dedicated always-on Linux/Windows server node without the GUI:
1. Download the standalone `shareholder-portal-*` binary from GitHub Releases.
2. Place it in a dedicated directory alongside `intake_queue.json` (synced via Syncthing, SMB share, or Git to the PM workstation) and run it as a `systemd` service or Windows Service on port `8443`.

---

## 4. Cryptographic Vault Key Backup, Recovery & Rotation

### How `vault.key` Works
* On first launch, Project Forge generates a 256-bit random encryption key encoded in Base64 and stores it in **`vault.key`** inside the working directory.
* All writes to `projects.json`, `project_tasks.json`, and `review_ledger.json` are encrypted using `ChaCha20-Poly1305` with this key.
* **Critical Warning:** If `vault.key` is lost or deleted without a backup, encrypted vault files **cannot be decrypted**.

### Backing Up Your Vault Key
1. Locate `vault.key` in your Project Forge data directory.
2. Copy `vault.key` into an encrypted password manager (e.g., Bitwarden, KeePassXC, 1Password) or onto an offline encrypted USB drive stored in a secure safe.
3. Never commit `vault.key` to a public or shared Git repository (it is excluded by default in `.gitignore`).

### Restoring on a New Workstation
1. Install **Project Forge** on the new machine (do not create new projects yet).
2. Copy your backed-up `vault.key`, `projects.json`, `project_tasks.json`, `review_ledger.json`, and `intake_queue.json` into the new working directory.
3. Launch **Project Forge**. All existing projects, boards, and cryptographic audit histories will decrypt and verify automatically.

### Emergency Key Rotation
If you suspect `vault.key` was exposed:
1. While Project Forge is still unlocked with the old key, export all active project roadmaps (`Export ROADMAP.md`) and record current board states.
2. Close Project Forge, move the old `vault.key` and `.json` vault files to an archive folder, and relaunch Project Forge to generate a fresh `vault.key`.
---

## 5. Administrator & Project Manager Guide

### 1. Composing a New Project
1. Select a **Main Category** (*Waterfall & Sequential*, *Agile & Iterative*, *Scaled Agile & Enterprise*, *Lean & Continuous Flow*, *Hybrid Frameworks*, or *Product & Design Standards*).
2. Choose a specific **Framework Subtype** (e.g., *Scrum*, *PRINCE2*, *Pure Waterfall*, *SAFe*, *Kanban*).
   * Project Forge displays the framework's **Composition Rule** (`AtomicCombinable`, `SequentialLocked`, `TailorableHybrid`, `PiecemealAddon`) and locked core elements.
3. Optionally select an **Orthogonal Matrix Wrapper** (*Weak*, *Balanced*, *Strong*, or *Projectized Matrix*) and compatible **Piecemeal Add-ons** (e.g., *XP* practices or *Kanban* flow metrics).
4. Enter a **Project Name** and click **Create Project**.

### 2. Managing the Methodology Board
* Select your active project from the dropdown to load methodology-specific stages (e.g., *Initiating -> Planning -> Executing -> Monitoring & Controlling -> Closing* or *Backlog -> Sprint Ready -> In Progress -> Review -> Done*).
* Add tasks with priority levels (`Low`, `Medium`, `High`, `Critical`) and functional owners, move cards across stages, or click **Export ROADMAP.md** to generate a signed Markdown roadmap file.

### 3. Triaging & Promoting Shareholder Tickets (Role-Based Signatures)
1. Enter your **Reviewer Name** (minimum 2 characters) and select your **Governance Role** (*Lead Architect*, *Project Manager*, *Security Officer*, or *Product Owner*) in the top header bar.
2. Review incoming tickets in the **Shareholder Triage Queue**.
3. Update ticket status (`Under Evaluation`, `Approve`, `Decline`) and add a public note, then click **Save**—or click **Promote to Board** to convert the ticket into an active project task.
   * Every triage and promotion is blocked unless a valid reviewer identity and role are provided, and each action appends a signed block to `review_ledger.json`.

### 4. Inspecting the Tamper-Audit Ledger
* Scroll to the **Cryptographic Tamper-Audit Ledger (HMAC-SHA256)** panel at the bottom of the workstation and click **Re-Verify Chain** at any time.
* Every **Ticket**, **Project**, and **Reviewer Signature** block displays its shortened `prev_hash`, `record_hash`, and integrity badge (`VERIFIED` in green, or `TAMPERED` in red with the exact failure reason).

---

## 6. Shareholder Portal User Guide

1. Open the portal URL provided by your Project Manager (e.g., `http://100.x.y.z:8443` via Tailscale or `http://192.168.1.50:8443` on LAN).
2. **Submitting a New Idea or Ticket:**
   * Fill in your **Name**, **Role / Department**, **Title**, and **Description**.
   * Click **Submit Ticket**. Save the generated **Ticket ID** (`TCK-XXXXXX`) for future status checks.
3. **Checking Status & Asking Follow-Up Questions:**
   * Enter your `TCK-XXXXXX` ID in the **Ticket Lookup & Follow-Up** section to view the current review status and any signed developer notes.
   * Submit follow-up questions directly on that ticket without needing internal workstation access.

---

## 7. Troubleshooting & Security Incident Response

| **Symptom** | **Cause** | **Resolution** |
|---|---|---|
| **`SECURITY ALERT: Vault decryption failed`** | `vault.key` is missing, wrong key is present, or an encrypted `.json` file was edited outside the app. | Restore the matching `vault.key` backup from your password manager or restore the last uncorrupted `.json` backup. |
| **`SECURITY ALERT: Hash chain broken at ticket 'TCK-...'`** | `intake_queue.json` was manually edited, deleted, or reordered on disk. | Inspect `intake_queue.json` against your backups; do not promote altered tickets until verified. |
| **Shareholder cannot reach `:8443` over LAN/VPN** | Firewall is blocking port `8443`, portal is stopped, or client is connecting from a non-private WAN IP. | Verify the top bar shows `Portal: Running on :8443`, confirm Tailscale is connected on both devices, and verify port `8443` TCP is allowed on Private/Tailscale interfaces. |
| **`Promotion Blocked: Reviewer identity is required`** | Header **Reviewer Name** field is empty or shorter than 2 characters. | Enter your name and select your governance role in the top header bar before clicking **Save** or **Promote to Board**. |
