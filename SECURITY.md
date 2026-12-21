# Segurança do OVSH

## Princípios

OVSH aplica negação por padrão, menor privilégio, validação de argumentos e separação entre shell e serviços administrativos. A autorização efetiva continua no Manager de cada appliance.

## Regras da primeira entrega

- O parser rejeita operadores de shell que ainda não possuem implementação própria.
- O runtime não usa `sh -c`.
- Bash, Ash, Sh, Zsh e Fish são bloqueados como programas externos.
- A OVC é executada com `Command` e argumentos separados.
- Comandos de histórico que contêm senhas, tokens, segredos ou login de autenticação não são armazenados.
- O perfil desconhecido não habilita capacidades administrativas automaticamente.

OVSH não é uma fronteira de segurança completa. Isolamento, namespaces, seccomp, permissões Unix, SSH e autorização do backend continuam obrigatórios.

Relate vulnerabilidades de forma privada aos mantenedores antes de divulgar detalhes publicamente.

