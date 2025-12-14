# ROADMAP: mycfg.sh - Future Enhancements

This document outlines potential future features and strategic directions for `mycfg.sh`, prioritizing security, usability, and the "Spaceballs Protocol" philosophy.

---

## 1. Deep Semantic Validation (OTel Configuration)

**Current Status:** Structural validation (checks for `receivers`, `exporters`, `service` sections) is implemented using Rust structs. This ensures the basic shape of an OTel config.

**Challenge:** Full semantic validation (e.g., ensuring an `otlp` receiver correctly specifies `grpc` or `http` protocols with valid ports) is currently not performed. The OpenTelemetry Collector's configuration is highly dynamic and depends on loaded components.

**Goal:** Achieve closer to 100% validation to prevent common configuration errors.

**Potential Strategies:**
*   **Compile a Subset:** Define more detailed Rust structs for commonly used OTel components (e.g., `otlp` receiver, `logging` exporter) and validate against those. This is a manual, high-maintenance effort.
*   **External Service (Self-Hosted):** For self-hosted deployments, potentially integrate with a sidecar service running the actual `otelcol validate` command, proxying the content. (Complex for Cloudflare Workers).
*   **WebAssembly Components:** If a Rust library emerges that parses/validates OTel configs (perhaps based on a generated schema from the Go source), integrate that.

---

## 2. Client-Side Encryption (Plausible Deniability Upgrade)

**Goal:** Ensure the `mycfg.sh` worker never sees unencrypted config data, even in transit or at rest.

**Mechanism:**
*   **Frontend (PWA):** Generate a random encryption key (AES-GCM) in the browser.
*   **Frontend (PWA):** Encrypt the config content locally before sending.
*   **Upload:** `POST` the encrypted blob to `/upload/:type`. The encryption key becomes the `X-CFG-Auth` header.
*   **Download:** The `X-CFG-Auth` header is used as the decryption key by the frontend.
*   **Worker Role:** Becomes a pure "secure encrypted blob storage" service.

**Impact:** Achieves true "zero-knowledge" for the hosting platform, providing maximum plausible deniability.

---

## 3. "Validate Only" Endpoint (DevOps Utility)

**Goal:** Allow users to use the validation logic without storing data.

**Mechanism:**
*   **Endpoint:** `POST /validate/:type`
*   **Behavior:** Runs the exact same validation logic as `/upload/:type`.
*   **Result:** Returns `200 OK { valid: true }` or `400 Bad Request { error: "..." }`.
*   **Storage:** NONE. No KV writes. Zero persistence.

**Use Case:** CI/CD pipelines can run `curl --fail mycfg.sh/validate/otel -d @config.yaml` to break the build on bad configs.

---

## 4. Pluggable Secret Fetching (Self-Hosted Plugin System)

**Goal:** Enable `mycfg.sh` to dynamically inject secrets from external secret managers (e.g., Vault, AWS Secrets Manager) directly into templates at download time.

**Architecture:**
*   **Core Worker:** Handles routing, authentication, templating.
*   **Plugin Workers (Cloudflare Service Bindings):** Separate, isolated Workers deployed alongside the core.
    *   Example: `vault-plugin`, `aws-secrets-manager-plugin`.
    *   These plugins have network access to *your* private Vault/AWS instance.
*   **Templating Integration:** New template syntax (e.g., `{{ secrets.vault("path/to/secret").value }}`).
*   **Security:** Only available for self-hosted deployments where the user explicitly deploys and trusts the plugin Workers. The public `mycfg.sh` would not expose this functionality.

---

## 5. Enhanced PWA Frontend (UX Improvements)

**Goal:** Create an even more intuitive and "Hollywood Hacker" style user experience.

*   **Offline Support:** Full PWA capabilities (service worker for offline caching).
*   **Dynamic Type Selection:** Real-time feedback on validation as user types.
*   **Code Mirror/Editor:** Syntax highlighting for config types.
*   **Responsive Terminal UI:** Better adaptability for mobile/desktop.

---

## 6. Domain Hacks & Branding

**Goal:** Explore and secure additional subdomains for branding and specific use cases.

*   `nah.mycfg.sh`: A dedicated endpoint for the "Spaceballs" 404 response.
*   `wit.mycfg.sh`: For "Gettin' Configy Wit It" templating fun.

---

## 7. Type Expansion (The "Tricky Configs" List)

**Goal:** Support a wider range of validated configuration types, focusing on files that are notoriously difficult to get right.

*   **Kubernetes Manifests:** Check structure, indentation, and API versions.
*   **Prometheus Rules:** Validate alerting rule syntax (PromQL).
*   **Envoy Proxy:** Validate complex JSON/YAML structures.
*   **Fluent Bit / Fluentd:** Parse custom DSLs.
*   `dockerfile`
*   `json` (basic schema validation)
*   `toml`

---
