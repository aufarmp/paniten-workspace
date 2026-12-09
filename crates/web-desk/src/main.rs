use askama::Template;
use askama_web::WebTemplate;
use axum::{Router, routing::get};
use std::net::SocketAddr;
use tower_http::{compression::CompressionLayer, services::ServeDir};

#[derive(Template, WebTemplate)]
#[template(path = "desk.html")]
struct DeskTemplate<'a> {
    active_game: &'a str,
}

async fn desk() -> DeskTemplate<'static> {
    DeskTemplate {
        active_game: "MLBB (V1)",
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let app = Router::new()
        .route("/", get(desk))
        .nest_service("/static", ServeDir::new("crates/web-desk/static"))
        .layer(CompressionLayer::new());

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("PANITEN running at http://{addr}");
    axum::serve(listener, app).await?;
    Ok(())
}
