use leptos::prelude::*;

use crate::{github::Repository, time};

#[component]
pub fn CompareList(
    #[prop(into)] repositories: Signal<Vec<Repository>>,
    on_update: Callback<String>,
    on_remove: Callback<u64>,
) -> impl IntoView {
    view! {
        <section class="compare-list">
            <For
                each=move || repositories.get()
                // A chave inclui os dados exibidos para o cartão ser redesenhado ao atualizar.
                key=|r| {
                    (
                        r.id,
                        r.name.clone(),
                        r.owner.clone(),
                        r.stargazers_count,
                        r.forks_count,
                        r.open_issues_count,
                        r.pushed_at.clone(),
                    )
                }
                children=move |repository| {
                    view! { <RepositoryCard repository on_update on_remove /> }
                }
            />
        </section>
    }
}

#[component]
fn RepositoryCard(
    repository: Repository,
    on_update: Callback<String>,
    on_remove: Callback<u64>,
) -> impl IntoView {
    let Repository {
        id,
        name,
        full_name,
        owner,
        stargazers_count,
        forks_count,
        open_issues_count,
        pushed_at,
    } = repository;
    let last_commit = pushed_at.as_deref().map_or("never".into(), time::from_now);
    let update_label = format!("Atualizar {full_name}");
    let remove_label = format!("Remover {full_name}");

    view! {
        <article class="repository">
            <header>
                <img src=owner.avatar_url alt=owner.login.clone() />
                <strong>{name}</strong>
                <small>{owner.login}</small>
            </header>

            <ul>
                <li>{stargazers_count} <small>" stars"</small></li>
                <li>{forks_count} <small>" forks"</small></li>
                <li>{open_issues_count} <small>" issues"</small></li>
                <li>{last_commit} <small>" last commit"</small></li>
            </ul>

            <div class="actions">
                <button
                    type="button"
                    class="update"
                    aria-label=update_label
                    on:click=move |_| on_update.run(full_name.clone())
                >
                    "↻"
                </button>
                <button
                    type="button"
                    class="delete"
                    aria-label=remove_label
                    on:click=move |_| on_remove.run(id)
                >
                    "✕"
                </button>
            </div>
        </article>
    }
}
