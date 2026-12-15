// From topcoat-cart 0.1.0. Enable cargo feature cart.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::cart::*;
#[component]
pub async fn shopping_cart(cx: &Cx, data: Cart) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbcart">
                <div class="tools">
                    <strong>"Your cart"</strong>
                    <output aria-live="polite"></output>
                </div>
                for (name, cents, qty) in data.items.iter() {
                    <div class="item" data-price=(cents.to_string())>
                        <strong>(name)</strong>
                        <label>
                            "Qty "
                            <input
                                type="number"
                                min="0"
                                max="99"
                                value=(qty.to_string())
                            >
                        </label>
                        <span></span>
                        <button type="button">"Remove"</button>
                    </div>
                }
            </section>
        },
    )
}
