//! Modelo e acesso à API pública do GitHub.

use gloo_net::http::Request;
use serde::{Deserialize, Serialize};

/// Os nomes dos campos seguem a API e o formato já salvo no `localStorage`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Repository {
    pub id: u64,
    pub name: String,
    pub full_name: String,
    pub owner: Owner,
    pub stargazers_count: u64,
    pub forks_count: u64,
    pub open_issues_count: u64,
    /// Ausente em repositórios sem nenhum push.
    pub pushed_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Owner {
    pub login: String,
    pub avatar_url: String,
}

/// Aceita apenas `usuário/repositório`, impedindo que a entrada altere a rota da API.
pub fn parse_full_name(input: &str) -> Option<&str> {
    let input = input.trim();
    let valid = |part: &str| {
        !matches!(part, "" | "." | "..")
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    };
    let (owner, repo) = input.split_once('/')?;
    (valid(owner) && valid(repo)).then_some(input)
}

pub async fn fetch_repository(full_name: &str) -> Result<Repository, String> {
    let response = Request::get(&format!("https://api.github.com/repos/{full_name}"))
        .send()
        .await
        .map_err(|_| "Falha de rede ao consultar o GitHub.")?;

    match response.status() {
        200 => response
            .json()
            .await
            .map_err(|_| "Resposta inesperada do GitHub.".into()),
        404 => Err("Repositório não encontrado.".into()),
        403 | 429 => Err("Limite de requisições do GitHub atingido. Tente mais tarde.".into()),
        status => Err(format!("O GitHub respondeu com o erro {status}.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_full_name() {
        assert_eq!(
            parse_full_name(" leptos-rs/leptos "),
            Some("leptos-rs/leptos")
        );
        assert_eq!(parse_full_name("a/.github"), Some("a/.github"));
        for invalid in [
            "", "leptos", "a/", "/b", "a/b/c", "a/..", "a/b?x=1", "a b/c",
        ] {
            assert_eq!(parse_full_name(invalid), None, "{invalid}");
        }
    }

    #[test]
    fn reads_data_saved_by_the_react_version() {
        let saved = r#"[{"id":1,"name":"b","full_name":"a/b","private":false,
            "owner":{"login":"a","avatar_url":"u","id":2},"stargazers_count":3,
            "forks_count":4,"open_issues_count":5,"pushed_at":null,"lastCommit":"a day ago"}]"#;
        let repositories: Vec<Repository> = serde_json::from_str(saved).unwrap();
        assert_eq!(repositories[0].full_name, "a/b");
    }
}
