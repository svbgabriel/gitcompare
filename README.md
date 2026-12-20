# Github Compare

Compare repositórios do GitHub lado a lado: estrelas, forks, issues abertas e último push.
Aplicação client-side (CSR) escrita em Rust com [Leptos](https://leptos.dev) e compilada para
WebAssembly com [Trunk](https://trunk-rs.github.io/trunk/).

## Requisitos

- [Rust](https://rustup.rs) via `rustup` (o `rust-toolchain.toml` instala o alvo `wasm32-unknown-unknown`)
- Trunk: `cargo install trunk --locked`

## Uso

```sh
trunk serve --open        # desenvolvimento, em http://localhost:3000
trunk build --release     # produção, saída em dist/
```

Digite `usuário/repositório` (ex.: `leptos-rs/leptos`) e clique em **OK**. Cada cartão pode ser
atualizado (↻) ou removido (✕). A lista fica salva no `localStorage` do navegador.

A API do GitHub é usada sem autenticação, com limite de 60 requisições por hora por IP.

## Testes e qualidade

```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo clippy --target wasm32-unknown-unknown -- -D warnings
```

## Docker

```sh
docker build -t gitcompare .
docker run --rm -p 8080:8080 gitcompare   # http://localhost:8080
```

A imagem compila com Trunk e serve o `dist/` com nginx (sem root).
