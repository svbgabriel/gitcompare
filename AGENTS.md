# AGENTS.md

SPA em Rust + Leptos 0.8 (somente CSR), compilada com Trunk. Não há backend nem SSR.

## Comandos

- `trunk serve` — desenvolvimento (porta 3000)
- `trunk build --release` — produção em `dist/`
- Antes de concluir qualquer mudança: `cargo fmt --check`, `cargo test`,
  `cargo clippy --all-targets -- -D warnings`,
  `cargo clippy --target wasm32-unknown-unknown -- -D warnings` e `trunk build`

## Estrutura

- `src/app.rs` — estado (signals), ações e formulário
- `src/components/` — componentes de apresentação; recebem dados por props e emitem `Callback`
- `src/github.rs` — modelo `Repository` e chamadas à API
- `src/storage.rs` — `localStorage`
- `src/time.rs` — datas relativas
- `index.html`, `styles.css`, `assets/` — entrada do Trunk e estáticos

## Convenções

- A chave `@Gitcompare:repositories` e os nomes dos campos de `Repository` são um contrato com
  dados já salvos pelos usuários. Campos novos precisam de `Option` ou `#[serde(default)]`.
- Nunca sobrescreva o armazenamento quando a leitura falhar.
- A persistência acontece só no `Effect` de `app.rs`; ações apenas alteram o signal.
- A chave do `<For>` inclui todo dado exibido que pode mudar; ao exibir um campo novo, inclua-o.
- Valide a entrada com `parse_full_name` antes de montar URLs.
- Testes rodam no host: mantenha a lógica testável sem chamar APIs do navegador.
- Textos do formulário e mensagens em português; rótulos dos cartões em inglês.
