#!/usr/bin/env bash
# Executado no runner. Nunca cria release e nunca altera draft=false.
set -euo pipefail
repo=${GH_REPO:?}
tag=${TAG:?}
head=${EXPECTED_SHA:?}
draft=${DRAFT_ID:?}
author=${AUTHOR:?}
run=${RUN:-}
version=${tag#v}
die() { echo "Erro: $*" >&2; exit 1; }
[[ "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ && "$head" =~ ^[a-f0-9]{40}$ && "$draft" =~ ^[0-9]+$ ]] || die 'Entradas inválidas.'
[[ -z "$run" || "$run" =~ ^[0-9]+$ ]] || die 'ID de execução inválido.'
validate() {
  [[ "$(gh api "repos/$repo/commits/$tag" --jq .sha)" == "$head" ]] || die 'A tag mudou.'
  local info
  info=$(gh api "repos/$repo/releases/$draft" --jq '[.tag_name,.draft,.author.login] | @tsv')
  [[ "$info" == "$tag"$'\t'true$'\t'"$author" ]] || die 'O release não é o rascunho pessoal esperado.'
}
validate
if [[ -z "$run" ]]; then
  for attempt in {1..36}; do
    run=$(gh run list --repo "$repo" --workflow instaladores.yml --branch "$tag" --commit "$head" \
      --limit 20 --json databaseId --jq '.[0].databaseId // empty')
    [[ -n "$run" ]] && break
    sleep 10
  done
fi
[[ "$run" =~ ^[0-9]+$ ]] || die 'Execução de Instaladores não encontrada; inicie-a e rode este fluxo novamente.'
metadata=$(gh run view "$run" --repo "$repo" --json headSha,headBranch,workflowName \
  --jq '[.headSha,.headBranch,.workflowName] | @tsv')
[[ "$metadata" == "$head"$'\t'"$tag"$'\t'Instaladores ]] || die 'Execução de outro commit, tag ou fluxo.'
gh run watch "$run" --repo "$repo" --exit-status
[[ "$(gh run view "$run" --repo "$repo" --json conclusion --jq .conclusion)" == success ]] || die 'Compilação falhou.'
source tools/pacotes-release.sh
pacotes_release
# Não sobrescreve anexos. Em caso de execução parcial, aceita os que
# já têm o mesmo digest; os demais exigem revisão pelo mantenedor.
for asset in "${assets[@]}"; do
  validate
  name=${asset##*/}
  digest="sha256:$(sha256sum "$asset" | cut -d' ' -f1)"
  existing=$(gh api "repos/$repo/releases/$draft/assets?per_page=100" --jq ".[] | select(.name == \"$name\") | [.state, (.digest // \"\")] | @tsv")
  if [[ -n "$existing" ]]; then
    [[ "$existing" == uploaded$'\t'"$digest" ]] || die "O anexo $name já existe e não foi possível confirmar sua integridade."
  else
    gh release upload "$tag" "$asset" --repo "$repo"
  fi
done
validate
# Os nomes são os nomes fixos definidos em pacotes-release.sh. Conferir o
# conjunto esperado, incluindo o instalador Windows quando aplicável.
expected=$(printf '"%s",' "${assets[@]##*/}")
count=$(gh api "repos/$repo/releases/$draft/assets?per_page=100" --jq "[.[] | select(.state == \"uploaded\") | .name | select(. as \$name | [${expected%,}] | index(\$name))] | unique | length")
[[ "$count" == "${#assets[@]}" ]] || die 'Não foi possível confirmar todos os anexos.'
echo "Os ${#assets[@]} pacotes foram anexados. O release continua como rascunho; publique manualmente."
gh api "repos/$repo/releases/$draft" --jq .html_url
