// Copyright 2026 variHQ OÜ
// SPDX-License-Identifier: BSD-3-Clause

use worker::*;

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let router = Router::new();

    router
        .get_async("/.well-known/webfinger", handle_webfinger)
        .or_else_any_method_async("/", handle_not_allowed)
        .or_else_any_method_async("/*_", handle_not_allowed)
        .run(req, env)
        .await
}

async fn handle_not_allowed(_req: Request, _ctx: RouteContext<()>) -> Result<Response> {
    Response::error("Method Not Allowed", 405)
}

async fn handle_webfinger(req: Request, ctx: RouteContext<()>) -> Result<Response> {
    let cognito_issuer_url = ctx
        .env
        .var("COGNITO_ISSUER_URL")
        .ok()
        .map(|v| v.to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| Error::RustError("COGNITO_ISSUER_URL is not configured".into()))?;

    let url = req.url()?;

    let resource = url
        .query_pairs()
        .find(|(key, _)| key == "resource")
        .map(|(_, value)| value.into_owned());

    let resource = match resource {
        Some(r) => r,
        None => return Response::error("Bad Request: Missing 'resource' query parameter", 400),
    };

    if !resource.starts_with("acct:") {
        return Response::error("Bad Request: Invalid resource format. Expected 'acct:' URI scheme", 400);
    }

    let account = resource.strip_prefix("acct:").unwrap();
    if !account.contains('@') || account.is_empty() {
        return Response::error("Bad Request: Invalid account format. Expected 'acct:user@domain'", 400);
    }

    let webfinger_response = serde_json::json!({
        "subject": resource,
        "links": [
            {
                "rel": "http://openid.net/specs/connect/1.0/issuer",
                "href": cognito_issuer_url
            }
        ]
    });

    let headers = Headers::new();
    headers.set("Content-Type", "application/jrd+json")?;
    headers.set("Access-Control-Allow-Origin", "*")?;

    Ok(Response::from_json(&webfinger_response)?.with_headers(headers))
}
