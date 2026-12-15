// From topcoat-checkout 0.1.0. Enable cargo feature checkout.
use topcoat::{
    Result,
    context::Cx,
    view::{View, component, view},
};
use rust_blocks::checkout::*;
#[component]
pub async fn checkout_review(cx: &Cx, data: Order) -> Result<impl View> {
    Ok(
        view! {
            <section class="rbcheckout">
                <div class="tools">
                    <strong>"Sample order"</strong>
                    <output data-total=(data.subtotal.to_string())></output>
                </div>
                <div class="review">
                    <label>
                        "Delivery "
                        <select>
                            for (name, cost) in data.shipping.iter() {
                                <option value=(cost.to_string())>(name)</option>
                            }
                        </select>
                    </label>
                    <p aria-live="polite"></p>
                    <button type="button" class="primary">"Review"</button>
                    <button type="button" class="back" hidden=(true)>"Edit"</button>
                </div>
            </section>
        },
    )
}
