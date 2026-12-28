use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_params_map;
use serde_json::json;

use super::not_found::NotFound;
use crate::components::post_list::PostList;
use crate::{date, markdown, meta, posts};

#[component]
pub fn BlogPost() -> impl IntoView {
    let params = use_params_map();
    // A memo, so following an in-page #anchor neither re-renders nor jumps to the top.
    let slug = Memo::new(move |_| params.read().get("slug").unwrap_or_default());

    // Update SEO meta whenever the slug changes.
    Effect::new(move |_| {
        let slug = slug.get();
        if let Some(post) = posts::by_slug(&slug) {
            let description = if !post.meta_description.is_empty() {
                post.meta_description.to_string()
            } else if !post.excerpt.is_empty() {
                post.excerpt.to_string()
            } else {
                format!("Read {}", post.title)
            };
            let keywords = if !post.meta_keywords.is_empty() {
                post.meta_keywords.join(", ")
            } else {
                post.tags.join(", ")
            };
            let og_image = if post.og_image.is_empty() {
                None
            } else if post.og_image.starts_with("http") {
                Some(post.og_image.to_string())
            } else {
                Some(format!("{}{}", meta::site_url(), post.og_image))
            };
            meta::apply(&meta::PageMeta {
                title: &format!("{} | x20", post.title),
                description: &description,
                keywords: &keywords,
                path: &format!("/blog/{}", slug),
                og_type: "article",
                og_image,
                published_time: Some(post.date),
                modified_time: Some(post.updated.unwrap_or(post.date)),
                robots: "index, follow",
            });
        }
        meta::scroll_to_top();
    });

    view! {
        {move || match posts::by_slug(&slug.get()) {
            None => view! { <NotFound /> }.into_any(),
            Some(post) => render_post(post).into_any(),
        }}
    }
}

fn render_post(post: &'static posts::Post) -> impl IntoView {
    let base_url = meta::site_url();
    let post_url = format!("{}/blog/{}", base_url, post.slug);

    let description = if !post.meta_description.is_empty() {
        post.meta_description
    } else if !post.excerpt.is_empty() {
        post.excerpt
    } else {
        post.title
    };
    let author = if post.author.is_empty() {
        "x20"
    } else {
        post.author
    };
    // No default image ships with the site, so only advertise one when the post sets it.
    let og_image = if post.og_image.is_empty() {
        None
    } else if post.og_image.starts_with("http") {
        Some(post.og_image.to_string())
    } else {
        Some(format!("{}{}", base_url, post.og_image))
    };
    let keywords = if !post.meta_keywords.is_empty() {
        post.meta_keywords
    } else {
        post.tags
    };

    let mut json_ld = json!({
        "@context": "https://schema.org",
        "@type": "BlogPosting",
        "headline": post.title,
        "description": description,
        "datePublished": post.date,
        "dateModified": post.updated.unwrap_or(post.date),
        "author": {
            "@type": "Person",
            "name": author,
        },
        "publisher": {
            "@type": "Organization",
            "name": "x20",
        },
        "mainEntityOfPage": {
            "@type": "WebPage",
            "@id": post_url,
        },
        "keywords": keywords.join(", "),
    });
    if let Some(image) = og_image {
        json_ld["image"] = json!(image);
    }

    let related_posts = posts::related(post.slug, 3);

    let (body, headings) = markdown::to_html(post.content);

    // Highlight code blocks once the rendered markdown element is mounted. Tying
    // this to the element (not to the route signal) avoids racing the render.
    let body_ref = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        if body_ref.get().is_some() {
            meta::highlight_code_blocks();
            meta::scroll_to_hash();
        }
    });

    view! {
        <script type="application/ld+json">{ json_ld.to_string() }</script>
        <div class="container-responsive py-8 sm:py-14">
            <div class="post-layout">
                <article class="min-w-0">
                    <A href="/blog" exact=true attr:class="link text-sm">"All posts"</A>

                    <header class="mt-6 mb-10 border-b border-line pb-8">
                        <h1 class="page-title">{ post.title }</h1>
                        <div class="mt-5 flex flex-wrap gap-x-5 gap-y-1 text-sm text-muted">
                            <time datetime=post.date>{ date::long(post.date) }</time>
                            <span>{ format!("{} min read", post.reading_minutes()) }</span>
                            {post.updated.map(|updated| view! {
                                <time datetime=updated>{ format!("Updated {}", date::long(updated)) }</time>
                            })}
                        </div>
                        {(!post.tags.is_empty()).then(|| view! {
                            <ul class="mt-4 flex flex-wrap gap-2">
                                {post.tags.iter().map(|tag| view! { <li class="tag">{ *tag }</li> }).collect::<Vec<_>>()}
                            </ul>
                        })}
                    </header>

                    <div node_ref=body_ref class="markdown-body" inner_html=body></div>
                </article>

                {(headings.len() > 1).then(|| view! {
                    <nav class="toc" aria-label="On this page">
                        <p class="mb-3 text-sm font-semibold text-white">"On this page"</p>
                        <ul>
                            {headings.into_iter().map(|h| view! {
                                <li class:toc-sub={h.level > 2}>
                                    <a href=format!("#{}", h.id)>{ h.text }</a>
                                </li>
                            }).collect::<Vec<_>>()}
                        </ul>
                    </nav>
                })}
            </div>

            {(!related_posts.is_empty()).then(|| view! {
                <section class="mt-20">
                    <h2 class="section-title mb-6">"More writing"</h2>
                    <PostList posts=related_posts />
                </section>
            })}
        </div>
    }
}
