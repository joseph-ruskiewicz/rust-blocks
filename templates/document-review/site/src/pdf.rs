use topcoat::{
    Result,
    context::Cx,
    router::{Body, response::Response, route},
};
use crate::components::topcoat_pdf::*;
#[route(GET "./reader.mjs")]
async fn reader(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(PDFJS))?)
}
#[route(GET "./worker.mjs")]
async fn worker(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(WORKER))?)
}
#[route(GET "./writer.mjs")]
async fn writer(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/javascript")
        .body(Body::from(WRITER))?)
}

#[route(GET "./licenses.txt")]
async fn licenses(cx: &Cx) -> Result<Response> {
    Ok(Response::builder()
        .header("Content-Type", "text/plain; charset=utf-8")
        .body(Body::from(include_str!("../../THIRD-PARTY.txt")))?)
}
