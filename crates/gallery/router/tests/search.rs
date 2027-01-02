// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! In-memory checks of synthetic gallery form submissions.

use std::io;
use std::process::{Command, Stdio};

use axum::Router;
use axum::body::{self, Body};
use axum::extract::rejection::FormRejection;
use axum::extract::{DefaultBodyLimit, Form, State};
use axum::http::{HeaderMap, Request, StatusCode, header};
use axum::middleware;
use axum::response::{Html, Response};
use axum::routing;

const FORM: &str = "application/x-www-form-urlencoded";
const QUERY_LIMIT: usize = 256;
const FORM_LIMIT: usize = 1024;
const PAGE_LIMIT: usize = 64 * 1024;

fn render(language: &'static str, fields: &[String]) -> io::Result<Html<String>> {
    use std::io::Write as _;

    let mut child = Command::new(env!("CARGO"))
        .args([
            "run",
            "--quiet",
            "--offline",
            "--locked",
            "--manifest-path",
            "../Cargo.toml",
            "--bin",
            "spwk-depot-gallery",
            "--",
            "--article-search",
            language,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let written = child
        .stdin
        .take()
        .ok_or_else(|| io::Error::other("missing input"))
        .and_then(|mut input| {
            for field in fields {
                input.write_all(field.as_bytes())?;
                input.write_all(&[0])?;
            }
            Ok(())
        });
    let output = child.wait_with_output()?;
    written?;
    if !output.status.success() {
        return Err(io::Error::other("gallery failed"));
    }
    String::from_utf8(output.stdout)
        .map(Html)
        .map_err(io::Error::other)
}

fn routes() -> Router {
    Router::new()
        .route(
            "/de-DE-articles.html",
            routing::post(search).with_state("de-DE"),
        )
        .route(
            "/en-GB-articles.html",
            routing::post(search).with_state("en-GB"),
        )
        .layer(DefaultBodyLimit::max(FORM_LIMIT))
        .layer(middleware::map_response(async |mut response: Response| {
            response.headers_mut().insert(
                header::CACHE_CONTROL,
                header::HeaderValue::from_static("no-store"),
            );
            response
        }))
}

type Fields = Vec<(String, String)>;

fn gallery_input(fields: Fields) -> Result<[String; 4], StatusCode> {
    let mut inventory = None;
    let mut query = None;
    let mut set = None;
    let mut h0 = None;
    let mut clear = false;
    for (name, value) in fields {
        match (name.as_str(), value.as_str()) {
            ("inventory", "private" | "club") if inventory.is_none() => inventory = Some(value),
            ("query", _) if query.is_none() => query = Some(value),
            ("tag", "set") if set.is_none() => set = Some(value),
            ("tag", "h0") if h0.is_none() => h0 = Some(value),
            ("clear", "all") if !clear => clear = true,
            _ => return Err(StatusCode::BAD_REQUEST),
        }
    }
    let inventory = inventory.ok_or(StatusCode::BAD_REQUEST)?;
    let query = query.ok_or(StatusCode::BAD_REQUEST)?;
    if query.len() > QUERY_LIMIT
        || query.contains(char::is_control)
        || query.contains(char::REPLACEMENT_CHARACTER)
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    if clear {
        return Ok([inventory, query, "clear".into(), String::new()]);
    }
    Ok([
        inventory,
        query,
        set.unwrap_or_default(),
        h0.unwrap_or_default(),
    ])
}

async fn search(
    State(language): State<&'static str>,
    headers: HeaderMap,
    form: Result<Form<Fields>, FormRejection>,
) -> Result<Html<String>, StatusCode> {
    let mut types = headers.get_all(header::CONTENT_TYPE).iter();
    if types.next().is_none_or(|value| value != FORM) || types.next().is_some() {
        return Err(StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }
    let Form(fields) = form.map_err(|rejection| rejection.status())?;
    let input = gallery_input(fields)?;
    tokio::task::spawn_blocking(move || render(language, &input))
        .await
        .map_err(|_join| StatusCode::INTERNAL_SERVER_ERROR)?
        .map_err(|_render| StatusCode::INTERNAL_SERVER_ERROR)
}

fn submit(path: &str, body: impl Into<Body>) -> (StatusCode, String) {
    let request = Request::post(path)
        .header(header::CONTENT_TYPE, FORM)
        .body(body.into())
        .unwrap();
    send(request)
}

fn send(request: Request<Body>) -> (StatusCode, String) {
    use tower::ServiceExt as _;

    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(async {
            let response = routes().oneshot(request).await.unwrap();
            let status = response.status();
            assert_eq!(
                response.headers().get(header::CACHE_CONTROL).unwrap(),
                "no-store"
            );
            if status == StatusCode::OK {
                assert_eq!(
                    response.headers().get(header::CONTENT_TYPE).unwrap(),
                    "text/html; charset=utf-8"
                );
            }
            let page = body::to_bytes(response.into_body(), PAGE_LIMIT)
                .await
                .unwrap();
            (status, String::from_utf8(page.into()).unwrap())
        })
}

#[test]
fn filters_intersect_and_clear_keeps_the_chosen_inventory() {
    let (status, page) = submit(
        "/en-GB-articles.html",
        "tag=h0&inventory=private&tag=set&query=000-A",
    );
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains(r#"lang="en-GB""#));
    assert!(page.contains(r#"id="result-private-1""#));
    assert!(!page.contains(r#"id="result-private-3""#));
    assert!(!page.contains(r#"id="result-club-"#));

    let (status, page) = submit(
        "/en-GB-articles.html",
        "inventory=club&query=Station&tag=set&clear=all",
    );
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains(r#"id="result-club-1""#));
    assert!(!page.contains("Rheingold"));
    assert!(!page.contains("Station"));
}

#[test]
fn ambiguous_fields_and_unusable_queries_produce_empty_errors() {
    for body in [
        "inventory=private&query=%00",
        "inventory=private&query=%0D",
        "inventory=private&query=%FF",
        "inventory=private&query=&query=",
        "inventory=private&inventory=club&query=",
        "inventory=private&query=&tag=set&tag=set",
        "inventory=private&query=&tag=unknown",
        "inventory=private&query=&clear=all&clear=all",
        "inventory=private&query=&article=1",
        "inventory=another&query=",
        "inventory=club",
        "query=Station",
    ] {
        let (status, page) = submit("/de-DE-articles.html", body);
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(page, "");
    }
}

#[test]
fn form_and_query_limits_apply_before_rendering() {
    for (length, expected) in [
        (256, StatusCode::OK),
        (257, StatusCode::BAD_REQUEST),
        (1024, StatusCode::PAYLOAD_TOO_LARGE),
    ] {
        let body = format!("inventory=private&query={}", "x".repeat(length));
        let (status, page) = submit("/de-DE-articles.html", body);
        assert_eq!(status, expected);
        assert_eq!(page.is_empty(), status != StatusCode::OK);
    }
}

#[test]
fn the_gallery_accepts_one_exact_form_media_type() {
    for values in [
        &["text/plain"][..],
        &["application/x-www-form-urlencoded-extra"],
        &[FORM, FORM],
        &[FORM, "text/plain"],
    ] {
        let mut builder = Request::post("/de-DE-articles.html");
        for value in values {
            builder = builder.header(header::CONTENT_TYPE, *value);
        }
        let request = builder
            .body(Body::from("inventory=private&query=00120340"))
            .unwrap();
        assert_eq!(
            send(request),
            (StatusCode::UNSUPPORTED_MEDIA_TYPE, String::new())
        );
    }
}

#[test]
fn missing_one_tag_keeps_both_filters_and_shows_no_results() {
    let (status, page) = submit(
        "/en-GB-articles.html",
        "inventory=club&query=000-A&tag=set&tag=h0",
    );
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains(r#"name="tag" value="set" checked"#));
    assert!(page.contains(r#"name="tag" value="h0" checked"#));
    assert!(!page.contains(r#"id="result-"#));
}

#[test]
fn only_form_posts_reach_the_gallery() {
    let path = "/de-DE-articles.html";
    for (request, expected) in [
        (Request::post(path), StatusCode::UNSUPPORTED_MEDIA_TYPE),
        (Request::get(path), StatusCode::METHOD_NOT_ALLOWED),
        (Request::post("/articles.html"), StatusCode::NOT_FOUND),
    ] {
        let response = send(request.body(Body::empty()).unwrap());
        assert_eq!(response.0, expected);
        assert_eq!(response.1, "");
    }
}

#[test]
fn form_text_survives_transport_but_cannot_become_markup() {
    let (status, page) = submit(
        "/en-GB-articles.html",
        "inventory=club&query=%3CStation%3E+%26+%C3%96",
    );
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains(r#"value="&lt;Station&gt; &amp; Ö""#));
    assert!(!page.contains("<Station>"));
}

#[test]
fn a_confirmed_number_lists_both_matches_in_the_selected_inventory() {
    let (status, page) = submit("/de-DE-articles.html", "inventory=private&query=00120340");
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains(r#"lang="de-DE""#));
    assert!(page.contains(r#"id="result-private-1""#));
    assert!(page.contains(r#"id="result-private-3""#));
    assert!(!page.contains("Westbahnhof"));
    assert!(!page.contains("Silberling"));
}
