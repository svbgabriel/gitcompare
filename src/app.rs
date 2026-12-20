use leptos::{prelude::*, task::spawn_local};

use crate::{components::CompareList, github, storage};

#[component]
pub fn App() -> impl IntoView {
    let (saved, load_error) = match storage::load() {
        Ok(saved) => (saved, None),
        Err(_) => (
            Vec::new(),
            Some("Não foi possível ler os dados salvos; nada será sobrescrito.".to_string()),
        ),
    };
    let can_save = load_error.is_none();

    let repositories = RwSignal::new(saved);
    let input = RwSignal::new(String::new());
    let loading = RwSignal::new(false);
    let error = RwSignal::new(load_error);

    Effect::new(move |_| {
        repositories.with(|list| {
            if can_save && storage::save(list).is_err() {
                error.set(Some("Não foi possível salvar no navegador.".into()));
            }
        });
    });

    let add = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        if loading.get_untracked() {
            return;
        }
        let typed = input.get_untracked();
        let Some(full_name) = github::parse_full_name(&typed).map(str::to_owned) else {
            error.set(Some("Informe no formato usuário/repositório.".into()));
            return;
        };

        loading.set(true);
        spawn_local(async move {
            match github::fetch_repository(&full_name).await {
                Ok(repository) => {
                    repositories.update(|list| {
                        match list.iter_mut().find(|r| r.id == repository.id) {
                            Some(existing) => *existing = repository,
                            None => list.push(repository),
                        }
                    });
                    input.set(String::new());
                    error.set(None);
                }
                Err(message) => error.set(Some(message)),
            }
            loading.set(false);
        });
    };

    let update = Callback::new(move |full_name: String| {
        spawn_local(async move {
            match github::fetch_repository(&full_name).await {
                // Se o cartão foi removido durante a requisição, ele não volta.
                Ok(repository) => {
                    repositories.update(|list| {
                        if let Some(existing) = list.iter_mut().find(|r| r.id == repository.id) {
                            *existing = repository;
                        }
                    });
                    error.set(None);
                }
                Err(message) => error.set(Some(message)),
            }
        });
    });

    let remove = Callback::new(move |id| repositories.update(|list| list.retain(|r| r.id != id)));

    view! {
        <main>
            <img src="logo.png" alt="Github Compare" />

            <form class="form" on:submit=add>
                <input
                    type="text"
                    placeholder="usuário/repositório"
                    aria-label="Repositório no formato usuário/repositório"
                    aria-invalid=move || error.with(Option::is_some).to_string()
                    bind:value=input
                />
                <button type="submit" disabled=move || loading.get() aria-label="Adicionar">
                    {move || {
                        if loading.get() {
                            view! { <span class="spinner"></span> }.into_any()
                        } else {
                            "OK".into_any()
                        }
                    }}
                </button>
            </form>

            <p class="error" role="alert">{move || error.get()}</p>

            <CompareList repositories on_update=update on_remove=remove />
        </main>
    }
}
