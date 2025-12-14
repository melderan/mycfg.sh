use worker::{event, Context, Env, Request, Response, Result, Headers, Method, Fetcher, console_log};
use serde::{Deserialize, Serialize};
use serde_json::json;
use rand::{Rng, SeedableRng, rngs::SmallRng};
use minijinja::Environment;
use std::collections::HashMap;

const AUTH_HEADER: &str = "X-CFG-Auth";
const KV_BINDING: &str = "CONFIG_STORE";

// --- Validation Structs ---
#[derive(Deserialize, Serialize)]
struct OtelConfig {
    receivers: HashMap<String, serde_yaml::Value>,
    exporters: HashMap<String, serde_yaml::Value>,
    service: OtelService,
}

#[derive(Deserialize, Serialize)]
struct OtelService {
    pipelines: HashMap<String, OtelPipeline>,
}

#[derive(Deserialize, Serialize)]
struct OtelPipeline {
    receivers: Vec<String>,
    exporters: Vec<String>,
}
// --------------------------

// Helper to generate random alphanumeric strings
fn generate_string(len: usize) -> String {
    let mut rng = SmallRng::from_entropy();
    const CHARSET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    (0..len)
        .map(|_| {
            let idx = rng.gen_range(0..CHARSET.len());
            CHARSET[idx] as char
        })
        .collect()
}

// "Spaceballs" 404 Response
fn opaque_404() -> Result<Response> {
    let art = r#"
   404 - NAH.
   ---------------------------
   ERROR: We ain't found s***.
   ---------------------------
       __________
      |          |
      |   ACE    |
       \        /
        |      |
        ||||||||
        ||||||||
        ||||||||
        ||||||||
    "#;
    Response::error(art, 404)
}

// GET /upload - The Menu (Smart Negotiation)
fn handle_upload_menu(req: Request) -> Result<Response> {
    let accept = req.headers().get("Accept")?.unwrap_or_default();
    
    // Browser Friendly
    if accept.contains("text/html") {
        let html = r#"
        <!DOCTYPE html>
        <html lang="en">
        <head><title>mycfg.sh - API Menu</title>
        <link rel="stylesheet" href="https://unpkg.com/terminal.css@0.7.2/dist/terminal.min.css" /></head>
        <body class="terminal" style="max-width:800px;margin:20px auto;">
        <h1>API Menu</h1>
        <p>Use the <a href="/">Web Interface</a> or curl:</p>
        <pre>
   POST /upload/otel      -> OpenTelemetry Config (Strict Validation)
   POST /upload/env       -> .env File
        </pre>
        </body></html>
        "#;
        let mut res = Response::ok(html)?;
        res.headers_mut().set("Content-Type", "text/html")?;
        return Ok(res);
    }

    // CLI Friendly
    let menu = r#"
   AVAILABLE CONFIG TYPES
   ----------------------
   POST /upload/otel      -> OpenTelemetry Config (Strict Validation)
   POST /upload/env       -> .env File (Key=Value)
   
   Example:
   curl -X POST -H "Content-Type: application/json" \
        -d '{"content": "...", "burn_read": true}' \
        https://mycfg.sh/upload/otel
    "#;
    Response::ok(menu)
}

// POST /upload/:type
async fn handle_validated_upload(mut req: Request, env: Env, config_type: &str) -> Result<Response> {
    // 1. Parse Body
    let body: serde_json::Value = match req.json().await {
        Ok(b) => b,
        Err(_) => return Response::error("Invalid JSON body", 400),
    };
    
    let content = match body["content"].as_str() {
        Some(s) => s,
        None => return Response::error("Missing 'content' field", 400),
    };

    let burn_read = body["burn_read"].as_bool().unwrap_or(false);

    // 2. VALIDATION LAYER (Strict Mode)
    match config_type {
        "otel" => {
            // Strict Struct Deserialization
            if let Err(e) = serde_yaml::from_str::<OtelConfig>(content) {
                return Response::error(format!("Invalid OTel Config: {}", e), 400);
            }
        },
        "env" => {
            // Basic .env Validation
            for line in content.lines() {
                let trimmed = line.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') { continue; }
                if !trimmed.contains('=') {
                     return Response::error(format!("Invalid .env format on line: '{}'", trimmed), 400);
                }
            }
        },
        _ => {
            console_log!("SUGGESTION: User requested support for type '{}'", config_type);
            return Response::error(format!("Unsupported type '{}'. We've logged this suggestion for future support!", config_type), 400);
        }
    }

    // 3. Generate Credentials
    let id = generate_string(3);
    let password = generate_string(12);

    // 4. Store in KV
    let kv = env.kv(KV_BINDING)?;
    kv.put(&id, content)?
        .metadata(json!({
            "password": password,
            "burn_read": burn_read,
            "type": config_type
        }))?
        .expiration_ttl(86400) // 24h
        .execute()
        .await?;

    // 5. Return Credentials
    Response::from_json(&json!({
        "id": id,
        "password": password,
        "type": config_type
    }))
}

// GET /:id (Retrieval)
async fn handle_get(req: Request, env: Env, ctx: Context, id: &str) -> Result<Response> {
    let kv = env.kv(KV_BINDING)?;

    // 1. Fetch
    let entry = kv.get(id).text_with_metadata::<serde_json::Value>().await?;
    let (content, metadata) = match (entry.0, entry.1) {
        (Some(c), Some(m)) => (c, m),
        _ => return opaque_404(),
    };

    // 2. Auth
    let provided_pass = req.headers().get(AUTH_HEADER)?.unwrap_or_default();
    let actual_pass = metadata["password"].as_str().unwrap_or("");
    
    if provided_pass != actual_pass {
        return opaque_404();
    }

    // 3. Burn
    if metadata["burn_read"].as_bool().unwrap_or(false) {
        let kv_clone = kv.clone();
        let id_string = id.to_string();
        ctx.wait_until(async move {
            let _ = kv_clone.delete(&id_string).await;
            console_log!("Item {} burned.", id_string);
        });
    }

    // 4. Templating
    let mut env_jinja = Environment::new();
    if let Err(e) = env_jinja.add_template("config", &content) {
         return Response::error(format!("Template Error: {}", e), 500);
    }
    let tmpl = env_jinja.get_template("config").unwrap();

    let url = req.url()?;
    let mut context = serde_json::Map::new();
    for (k, v) in url.query_pairs() {
        context.insert(k.into(), json!(v));
    }

    match tmpl.render(json!(context)) {
        Ok(rendered) => Response::ok(rendered),
        Err(e) => Response::error(format!("Render Error: {}", e), 500),
    }
}

#[event(fetch)]
pub async fn main(req: Request, env: Env, ctx: Context) -> Result<Response> {
    // --- IP Allowlist Gate ---
    if let Ok(allowed_var) = env.var("ALLOWED_IPS") {
        let allowed_str = allowed_var.to_string();
        if !allowed_str.is_empty() {
            let client_ip = req.headers().get("CF-Connecting-IP")?.unwrap_or_default();
            let allowed_list: Vec<&str> = allowed_str.split(',').map(|s| s.trim()).collect();
            
            if !allowed_list.contains(&client_ip.as_str()) {
                return Response::error("403 Forbidden: Access Restricted", 403);
            }
        }
    }
    // -------------------------

    let url = req.url()?;
    let path = url.path();
    let method = req.method();

    // 1. PWA Assets
    if path == "/" || path == "/index.html" || path.starts_with("/assets/") || path.starts_with("/icons/") || path == "/manifest.json" || path == "/sw.js" {
         let assets: Fetcher = env.get_binding("ASSETS")?;
         return assets.fetch_request(req).await;
    }

    // 2. Upload Menu (GET /upload)
    if path == "/upload" && method == Method::Get {
        return handle_upload_menu(req);
    }
    
    // 3. Block Raw Uploads (POST /upload)
    if path == "/upload" && method == Method::Post {
        return Response::error("Method Not Allowed. Please specify type (e.g., /upload/otel).", 405);
    }

    // 4. Validated Upload (POST /upload/:type)
    if path.starts_with("/upload/") && method == Method::Post {
        let config_type = &path[8..]; // Strip "/upload/"
        return handle_validated_upload(req, env, config_type).await;
    }

    // 5. Get Config (GET /:id)
    if path.len() > 1 && method == Method::Get {
        let id = &path[1..];
        return handle_get(req, env, ctx, id).await;
    }

    // 6. Default 404
    opaque_404()
}