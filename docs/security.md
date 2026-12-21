# Modelo de segurança

O perfil identifica o appliance, mas não concede autorização. O OVSH bloqueia shells externas e não executa texto através de interpretadores. A autorização por recurso, tenant e operação deve ser verificada pelo serviço oficial.

As próximas fases devem adicionar auditoria persistente, política assinada, suporte SSH restrito, limites de memória e testes contra path traversal, symlink attacks, injeção de argumentos e escapes de terminal.

