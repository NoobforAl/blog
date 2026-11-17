use leptos::prelude::*;

use super::footer::Footer;
use super::header::Header;

#[component]
pub fn Layout(children: Children) -> impl IntoView {
    view! {
        // overflow-x-clip (not -hidden): hidden would turn this wrapper into a scroll
        // container and break the sticky header.
        <div class="min-h-dvh flex flex-col overflow-x-clip">
            <a href="#main" class="skip-link">{ "Skip to content" }</a>
            <Header />
            <main id="main" class="flex-1 w-full">
                <div class="w-full">
                    {children()}
                </div>
            </main>
            <Footer />
        </div>
    }
}
