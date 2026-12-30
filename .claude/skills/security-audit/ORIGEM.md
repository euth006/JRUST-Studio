# Origem

Cópia sem mudanças da pasta `skills/security-audit` de https://github.com/cloudflare/security-audit-skill, commit `ff8913ca900023b4b50b7d0db54fb9c321d7d29f`. Licença MIT da Cloudflare, no arquivo `LICENSE`.

Para atualizar, copie a pasta de novo a partir do repositório deles e troque o commit acima. Leia o que mudou nos scripts antes.

Só este arquivo e o `LICENSE` foram acrescentados. A skill serve para quem desenvolve o JRUST e não entra no instalador.

## Neste repositório

Nas auditorias, use `--exclude .claude`, para a skill não ler a si mesma. Enquanto o JRUST não tiver um modelo de ameaças próprio, use também `--no-threat-model` no `plan-units.cjs`: sem isso, ele pega o guia `THREAT-MODEL.md` da skill como se fosse o do app.

O repositório é público. Não publique detalhes de uma falha ainda aberta em issue, pull request ou commit.
