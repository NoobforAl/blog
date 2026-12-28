use leptos::prelude::*;
use leptos_router::components::A;

use crate::config;

#[component]
pub fn Header() -> impl IntoView {
    view! {
        <header class="sticky top-0 z-50 border-b border-line bg-[#0f0f0f]/85 backdrop-blur-md pt-[env(safe-area-inset-top)]">
            <div class="container-responsive">
                <div class="flex h-16 items-center justify-between">
                    <A href="/" exact=true attr:class="brand">
                        {config::SITE_NAME}
                    </A>
                    // <A> sets aria-current="page" on the active link; CSS styles it.
                    <nav class="flex items-center gap-1" aria-label="Main">
                        <A href="/blog" attr:class="nav-link">"Writing"</A>
                        // Plain anchor with rel=external so the router leaves the feed alone.
                        <a href="/feed.xml" rel="external" class="nav-link">"RSS"</a>
                    </nav>
                </div>
            </div>
        </header>
    }
}
