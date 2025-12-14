# User Stories

## Epics
*   **E1:** Core "Dead Drop" Functionality (CLI)
*   **E2:** User Interface (Web/PWA)
*   **E3:** Dave Features (Validation & Templating)

## Stories

### Epic 1: Core "Dead Drop" (CLI)
*   **US-1.1:** As a DevOps engineer, I want to upload a `.env` file via `curl` so that I can pull it down onto a new server.
    *   *Acceptance:* `curl -X POST ...` returns 200 OK with an ID and Password.
*   **US-1.2:** As a server script, I want to fetch a config by ID so I can configure myself.
    *   *Acceptance:* `curl -H "X-CFG-Auth: <pass>" ...` returns raw content.
*   **US-1.3:** As a security-conscious user, I want the file to be deleted immediately after I fetch it so that no one else can read it later.
    *   *Acceptance:* Second `curl` request returns 404.

### Epic 3: Dave Features (Validation & Templating)
*   **US-3.1 (Validation):** As an SRE, I want to upload my OTel config to `/upload/otel` so that I know it's syntactically valid before I try to deploy it.
    *   *Acceptance:* Uploading bad YAML returns `400 Bad Request`. Uploading good YAML returns `200 OK`.
*   **US-3.2 (Templating):** As a user, I want to upload a template with placeholders (e.g., `{{ port }}`) and fill them at download time (e.g., `?port=8080`).
    *   *Acceptance:* Downloaded file contains `8080` instead of `{{ port }}`.

### Epic 2: User Interface (Web)
*   **US-2.1:** As a human user, I want a web form to paste text into.
    *   *Acceptance:* "Drop" tab allowing text entry.
*   **US-2.2:** As a human user, I want to see the generated `curl` command.
    *   *Acceptance:* "Success" screen shows `curl -H "X-CFG-Auth:..." ...`.
