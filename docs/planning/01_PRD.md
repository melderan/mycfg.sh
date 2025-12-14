# Product Requirements Document (PRD): mycfg.sh

## 1. Executive Summary
**mycfg.sh** is a secure, ephemeral "dead drop" and "JIT Configuration" engine. It solves the problem of securely passing secrets and valid configurations to isolated environments. It operates on a "Burn-After-Reading" principle and enforces strict correctness where possible.

## 2. Core Philosophy
*   **Trust No One:** The server should hold data for the shortest time possible.
*   **Opaque by Default:** Unauthorized requests yield `404 Not Found`.
*   **Ephemeral:** Data has a hard TTL (24h) and a soft TTL (1 read).
*   **Validated Correctness:** "If it's not strictly typed, it's probably broken." We validate configs on upload (e.g., OTel, Dockerfile).
*   **Just-In-Time (JIT):** Configs are dynamic templates, rendered at download time.

## 3. User Personas
*   **The SRE (JMO):** Needs to bootstrap a generic OTel collector on a new VM but needs to inject the specific environment (prod/stage) and API keys at runtime without committing them to Git.
*   **The DevOps Engineer:** Needs to validate an OTel config before deploying it to 1000 nodes.

## 4. Functional Requirements

### 4.1 Storage (The Drop)
*   **Generic Drop:** `POST /upload` stores raw text.
*   **Validated Drop:** `POST /upload/:type` (e.g., `/upload/otel`) validates the content against a schema before storing. If invalid, reject with 400.
*   **Auth:** System generates a random ID and Password.

### 4.2 Retrieval (The Pickup)
*   **Standard Fetch:** `GET /:id` returns raw content.
*   **Dynamic Fetch:** `GET /:id?var=value` renders the stored template, injecting `var` into `{{ var }}` placeholders.
*   **Burn-After-Reading:** Optional flag to delete immediately after reading.

### 4.3 Security
*   **Authentication:** `X-CFG-Auth` header is mandatory for all operations.
*   **Opaque 404:** Invalid ID or Invalid Auth = "Spaceballs" 404.

## 5. Non-Functional Requirements
*   **Performance:** Low latency (Edge-hosted).
*   **Portability:** Core logic must be open-source and deployable to private clusters (enabling future "Secret Store" plugins).
*   **Interface:** CLI-first (`curl`), with a "Hacker Terminal" PWA.
