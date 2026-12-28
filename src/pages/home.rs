use leptos::prelude::*;
use leptos_router::components::A;

use crate::components::{post_list::PostList, xor::XorStrip};
use crate::{config, meta, posts};

#[component]
pub fn Home() -> impl IntoView {
    Effect::new(move |_| {
        meta::apply(&meta::PageMeta {
            title: "x20",
            description: "A blog about programming, systems, and the layers beneath the web.",
            keywords: "blog, programming, software development, systems, web, technology",
            path: "/",
            ..Default::default()
        });
        meta::scroll_to_top();
    });

    let latest = posts::all();

    view! {
        <section class="border-b border-line">
            <div class="container-responsive py-14 sm:py-24">
                <div class="grid items-center gap-12 lg:grid-cols-[1.15fr_1fr]">
                    <h1 class="rise rise-1 hero-title">{config::SITE_TAGLINE}</h1>
                    <div class="rise rise-2 min-w-0">
                        <XorStrip />
                    </div>
                </div>
            </div>
        </section>

        <section class="container-responsive py-14 sm:py-20">
            <div class="mb-6 flex items-baseline justify-between gap-4">
                <h2 class="section-title">"Latest writing"</h2>
                {(!latest.is_empty()).then(|| view! {
                    <A href="/blog" attr:class="link text-sm">"All posts"</A>
                })}
            </div>
            {if latest.is_empty() {
                view! { <p class="text-muted">"No posts yet. Check back soon."</p> }.into_any()
            } else {
                view! { <PostList posts=latest.iter().take(5).collect() /> }.into_any()
            }}
        </section>
    }
}
