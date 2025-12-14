# System Architecture & Design

## 1. High-Level Architecture

```mermaid
graph LR
    User[User / CLI] -->|POST /upload/type| Worker[Rust Worker]
    Worker -->|Validate Schema| Validator{Valid?}
    Validator -- No --> Reject[400 Bad Request]
    Validator -- Yes --> KV[Workers KV]
    
    User2[User / CLI] -->|GET /id?args| Worker
    Worker -->|Fetch| KV
    Worker -->|Render Template| Engine[Template Engine]
    Engine -->|Stream| User2
```

## 2. Technology Stack
*   **Runtime:** Cloudflare Workers (Rust via `worker` crate).
*   **Storage:** Cloudflare Workers KV.
*   **Templating:** `minijinja` (Lightweight, ideal for WASM).
*   **Validation:** `serde_yaml` / `serde_json` for syntax checks. (Future: Specific schema validators).
*   **Frontend:** PWA (Cloudflare Assets).

## 3. Data Model (KV Schema)

| Concept | KV Key | KV Value | Metadata |
| :--- | :--- | :--- | :--- |
| **Config** | `User-Defined-ID` | `Template Content` | `password`, `burn_read`, `type` (e.g., otel) |

## 4. Workflows

### 4.1 Validated Upload (The "Dave" Flow)
1.  **Request:** `POST /upload/otel`
2.  **Worker:** Parses body.
3.  **Validator:** Attempts to parse as YAML. (Future: Check for `receivers`, `exporters` keys).
4.  **Action:**
    *   If Valid: Store in KV, return ID + Password.
    *   If Invalid: Return 400 "Invalid OTel Config".

### 4.2 JIT Retrieval
1.  **Request:** `GET /x9z?env=prod&port=4317`
2.  **Auth:** Check `X-CFG-Auth`.
3.  **Engine:** Load stored template: `endpoint: {{ env }}:{{ port }}`.
4.  **Render:** Inject `env="prod"`, `port="4317"`.
5.  **Response:** `endpoint: prod:4317`

## 5. Security Model (The Opaque Wall)
*   **Authentication:** `X-CFG-Auth` required.
*   **Opaque 404:** Invalid ID or Auth -> Spaceballs 404.
*   **Logging:** Query params (used for templating) ARE logged by Cloudflare.
    *   *Warning:* Users must not pass secrets via query args (e.g., `?pass=secret`).
    *   *Mitigation:* Secrets should be in the template itself (encrypted upload) or fetched via future Plugins.
