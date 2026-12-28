use leptos::prelude::*;

#[component]
pub fn Footer() -> impl IntoView {
    view! {
        <footer class="mt-auto border-t border-line">
            <div class="container-responsive py-8 pb-[max(2rem,env(safe-area-inset-bottom))]">
                <div class="flex flex-col gap-2 text-sm text-muted sm:flex-row sm:justify-between">
                    <p>"An XOR can scare the devil — even 0x20 can."</p>
                    <p>"Built with Rust and Leptos"</p>
                </div>
            </div>
        </footer>
    }
}
