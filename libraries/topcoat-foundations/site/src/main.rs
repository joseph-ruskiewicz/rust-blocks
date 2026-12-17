#[allow(dead_code)]
mod components;
mod foundations;
use topcoat::{
    asset::{AssetBundle, RouterBuilderAssetExt},
    router::{RouterBuilderDiscoverExt, module_router},
    runtime::RuntimeLayer,
};
#[tokio::main]
async fn main() {
    let app = module_router!()
        .assets(AssetBundle::load().unwrap())
        .discover()
        .layer(RuntimeLayer::new())
        .build();
    topcoat::start(app).await.unwrap();
}
