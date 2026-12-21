# Contribuição

Execute `cargo fmt --all`, `cargo test --workspace --locked` e `cargo clippy --workspace --all-targets -- -D warnings` antes de abrir uma alteração.

Não use `sh -c` para implementar funcionalidades. Novos comandos devem possuir parser, autorização, testes e documentação. Não inclua credenciais, tokens ou dados reais nos testes.

