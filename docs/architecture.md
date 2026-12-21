# Arquitetura

OVSH é um monólito modular distribuído como um executável Rust.

O parser converte texto em comandos estruturados. O runtime resolve comandos internos, consulta a política de segurança e usa adaptadores para OVC e programas autorizados. O estado da sessão contém perfil, appliance, modo e variáveis. O Manager continua sendo a fonte de verdade para autorização e estado persistente.

Crates principais:

- `ovsh-parser`: lexer e AST inicial
- `ovsh-runtime`: execução de builtins e processos
- `ovsh-ovc`: adaptador direto para OVC
- `ovsh-security`: política de execução externa
- `ovsh-config`: perfis do appliance
- `ovsh-history`: filtragem de histórico
- `ovsh-terminal`: prompt e apresentação
- `ovsh-session`: estado da sessão
- `ovsh-audit`: representação de eventos

