# Lessons Learned & Technical Context

*Captured: December 2025*

## 1. Cloudflare Workers & Rust
*   **API Versioning:** The `worker` crate changed significantly between 0.0.x and 0.7.x.
    *   **Routing:** `Router` struct hides `Context`, making `ctx.wait_until` inaccessible. We switched to manual `if/else` matching in `main` to retain control over the context.
    *   **Assets:** `env.binding("ASSETS")` was removed. Use `env.get_binding::<Fetcher>("ASSETS")` instead.
    *   **Fetch:** `Fetcher::fetch` now expects a URL string. To pass a full request (proxy style), use `Fetcher::fetch_request(req)`.

## 2. Infrastructure & Deployment
*   **Wrangler Assets:** The modern way to serve a PWA alongside a Worker is the `[assets]` block in `wrangler.toml`.
    *   **Crucial Setting:** `run_worker_first = true` allows the Rust logic to intercept requests (like routing /upload) before falling back to serving static files.
*   **Custom Domains:** In `wrangler.toml`, `routes` patterns for custom domains must **not** contain wildcards (`mycfg.sh` not `mycfg.sh/*`).
*   **IPv6:** Public WiFi (like bars) often uses IPv6. An IPv4-only allowlist will lock you out. Always check `ifconfig.co` or `cdn-cgi/trace` for the *actual* egress IP.

## 3. The "Spaceballs Protocol"
*   **Opaque 404:** To prevent enumeration, the error response for "Key Not Found" and "Wrong Password" must be identical.
*   **Burn-After-Reading:** Implemented using `ctx.wait_until` to perform the KV delete asynchronously *after* the response is sent, preventing latency for the user.

## 4. Validation Strategy
*   **Strict Structs:** Using `serde` structs (`OtelConfig`) is safer than generic `serde_yaml::Value` checking because it enforces schema (e.g., "Must have a `service` block").
*   **Validation vs. Storage:** We successfully implemented a model where validation happens *before* generating credentials.
