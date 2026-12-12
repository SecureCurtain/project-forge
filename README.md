# Project Forge

A cross-platform (**Windows, Linux, macOS**), tamper-resistant project development workstation paired with an isolated **LAN/VPN Shareholder Intake Portal**.

## Architecture

- **`shared-core`**: Rust library containing core data schemas, the cascading **Waterfall → Agile → Scaled → Lean → Hybrid → Matrix** methodology registry, creator composition rule validation, and HMAC-SHA256 hash-chaining tamper protection.
- **`shareholder-portal`**: Standalone Rust Axum web service restricted to private LAN (`10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`) and CGNAT VPN (`100.64.0.0/10`) subnets. Allows shareholders to submit new ideas/backlog items (`TCK-XXXXXX`) and post follow-up queries on existing tickets without access to internal project configurations.
- **`desktop-app`**: Tauri v2 desktop application for developers and project managers to compose projects using valid methodology combinations, verify the cryptographic hash chain of incoming shareholder tickets, and triage items into the roadmap.

## Quick Start

### 1. Run Unit Tests (`shared-core`)
```powershell
cargo test -p shared-core
```

### 2. Start the Isolated Shareholder Portal (Port `8443`)
```powershell
cargo run -p shareholder-portal
```

### 3. Launch the Desktop Workstation
```powershell
cargo run -p desktop-app
```

## License
Licensed under the GPLv3 License. See [LICENSE](LICENSE) for details.
