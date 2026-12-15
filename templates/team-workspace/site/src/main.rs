mod components;
mod relay;
mod workspace;
use topcoat::{
    asset::{AssetBundle, RouterBuilderAssetExt},
    context::Cx,
    router::{RouterBuilderDiscoverExt, error::redirect_permanent, module_router, route},
};
#[route(GET "/")]
async fn index(cx: &Cx) -> topcoat::Result<topcoat::router::response::Response> {
    Err(redirect_permanent("/workspace").into())
}
#[tokio::main]
async fn main() {
    let app = module_router!()
        .assets(AssetBundle::load().unwrap())
        .discover()
        .build();
    topcoat::start(app).await.unwrap();
}
