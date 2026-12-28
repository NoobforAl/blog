use leptos::prelude::*;
use leptos_router::components::A;

use crate::{date, posts::Post};

/// Posts as full-width rows. The title link stretches over the whole row.
#[component]
pub fn PostList(posts: Vec<&'static Post>) -> impl IntoView {
    view! {
        <ul class="border-t border-line">
            {posts.into_iter().map(row).collect::<Vec<_>>()}
        </ul>
    }
}

fn row(post: &'static Post) -> impl IntoView {
    view! {
        <li class="post-row">
            <div class="text-sm text-muted tabular-nums">
                <time datetime=post.date class="block">{date::short(post.date)}</time>
                <span class="block">{format!("{} min read", post.reading_minutes())}</span>
                {post.updated.map(|u| view! {
                    <span class="block">{format!("Updated {}", date::short(u))}</span>
                })}
            </div>
            <div class="min-w-0">
                <h3 class="post-title">
                    <A href=format!("/blog/{}", post.slug) attr:class="stretched">
                        {post.title}
                    </A>
                </h3>
                {(!post.excerpt.is_empty()).then(|| view! {
                    <p class="mt-2 text-muted line-clamp-3 max-w-2xl">{post.excerpt}</p>
                })}
                {(!post.tags.is_empty()).then(|| view! {
                    <ul class="mt-3 flex flex-wrap gap-2">
                        {post.tags.iter().map(|t| view! { <li class="tag">{*t}</li> }).collect::<Vec<_>>()}
                    </ul>
                })}
            </div>
        </li>
    }
}
