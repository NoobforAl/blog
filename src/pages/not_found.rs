use leptos::prelude::*;
use leptos_router::components::A;

use crate::meta;

#[component]
pub fn NotFound() -> impl IntoView {
    Effect::new(move |_| {
        meta::apply(&meta::PageMeta {
            title: "Page Not Found | x20",
            description: "The page you're looking for doesn't exist or has been moved.",
            path: "/404",
            robots: "noindex",
            ..Default::default()
        });
        meta::scroll_to_top();
    });

    view! {
        <div class="container-responsive py-20 sm:py-28">
            <h1 class="page-title">"Page not found"</h1>
            <p class="mt-4 max-w-md text-muted">
                "Error 404: nothing lives at this address. It may have moved, or the link has a typo."
            </p>
            <A href="/blog" attr:class="btn mt-8">"Browse all posts"</A>
        </div>
    }
}
