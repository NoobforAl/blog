use leptos::prelude::*;
use serde_json::json;

use crate::components::post_list::PostList;
use crate::{meta, posts};

#[component]
pub fn BlogList() -> impl IntoView {
    Effect::new(move |_| {
        meta::apply(&meta::PageMeta {
            title: "Blog | x20",
            description: "Read the latest posts about programming, web development, and technology — tutorials, insights, and notes.",
            keywords: "blog, programming, web development, tutorials, technology, coding",
            path: "/blog",
            ..Default::default()
        });
        meta::scroll_to_top();
    });

    let posts = posts::all();
    let base_url = meta::site_url();

    let json_ld = json!({
        "@context": "https://schema.org",
        "@type": "Blog",
        "name": "x20",
        "description": "A blog about programming, web development, and technology.",
        "url": format!("{}/blog", base_url),
        "blogPost": posts.iter().map(|post| json!({
            "@type": "BlogPosting",
            "headline": post.title,
            "description": if post.excerpt.is_empty() { post.title } else { post.excerpt },
            "url": format!("{}/blog/{}", base_url, post.slug),
            "datePublished": post.date,
            "dateModified": post.updated.unwrap_or(post.date),
        })).collect::<Vec<_>>(),
    });

    let query = RwSignal::new(String::new());
    let matches = move || {
        let needle = query.get().trim().to_lowercase();
        posts
            .iter()
            .filter(|p| {
                needle.is_empty()
                    || p.title.to_lowercase().contains(&needle)
                    || p.excerpt.to_lowercase().contains(&needle)
                    || p.tags.iter().any(|t| t.to_lowercase().contains(&needle))
            })
            .collect::<Vec<_>>()
    };

    view! {
        <script type="application/ld+json">{ json_ld.to_string() }</script>
        <div class="container-responsive py-12 sm:py-16">
            <div class="mb-10 flex flex-col gap-6 sm:flex-row sm:items-end sm:justify-between">
                <div>
                    <h1 class="page-title">"Writing"</h1>
                    <p class="mt-3 text-muted">"Articles and notes on software and the web."</p>
                </div>
                <input
                    type="search"
                    class="search"
                    placeholder="Search titles and tags"
                    aria-label="Search posts"
                    prop:value=query
                    on:input=move |ev| query.set(event_target_value(&ev))
                />
            </div>
            {move || {
                let found = matches();
                if posts.is_empty() {
                    view! { <p class="text-muted">"No posts yet. Check back soon."</p> }.into_any()
                } else if found.is_empty() {
                    view! {
                        <p class="text-muted">
                            {format!("Nothing matches \u{201c}{}\u{201d}. ", query.get())}
                            <button type="button" class="link" on:click=move |_| query.set(String::new())>
                                "Clear search"
                            </button>
                        </p>
                    }.into_any()
                } else {
                    view! { <PostList posts=found /> }.into_any()
                }
            }}
        </div>
    }
}
