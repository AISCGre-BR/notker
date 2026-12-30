#!/usr/bin/env bash
# Publicação local pela conta de quem mantém o Notker. O Actions só compila.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
repo='AISCGre-BR/notker'
export GH_HOST=github.com
version=$(node -p "require('./package.json').version")
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo 'Versão inválida.' >&2; exit 1; }
tag="v$version"
ref="refs/tags/$tag"
notes="docs/releases/$tag.md"
title="Notker $version"
if [[ "$version" == 0.3.1 ]]; then title+=" — Nova interface"; fi

die() { echo "Erro: $*" >&2; exit 1; }
confirm() {
  local expected=$1 reply
  printf 'Digite %s para confirmar: ' "$expected"
  read -r reply && [[ "$reply" == "$expected" ]] || die 'Operação cancelada.'
}
check() {
  python3 - "$version" <<'PY'
import json, re, sys
from pathlib import Path
version = sys.argv[1]
for file in ('Cargo.toml','omr/Cargo.toml','render/Cargo.toml','wasm/Cargo.toml','src-tauri/Cargo.toml'):
    section = re.search(r'^\[package\]\s*\n(.*?)(?=^\[|\Z)', Path(file).read_text(), re.M | re.S)
    assert section and re.search(r'^version\s*=\s*"' + re.escape(version) + r'"\s*$', section.group(1), re.M), file
for file in ('package.json','package-lock.json','src-tauri/tauri.conf.json'):
    assert json.loads(Path(file).read_text())['version'] == version, file
assert json.loads(Path('package-lock.json').read_text())['packages']['']['version'] == version
packages = dict(re.findall(r'^name = "([^"]+)"\nversion = "([^"]+)"', Path('Cargo.lock').read_text(), re.M))
for name in ('notker','notker-omr','notker-render','notker-wasm','notker-desktop'):
    assert packages[name] == version, name
print(f'Versões consistentes: {version}')
PY
  [[ -s "$notes" ]] || die "Notas ausentes em $notes"
  [[ ! -e .github/workflows/publicar.yml ]] || die 'Ainda existe o fluxo de publicação automática.'
  git diff --check
  git diff --cached --check
}
account() {
  [[ -z "${GITHUB_ACTIONS:-}${GH_TOKEN:-}${GITHUB_TOKEN:-}" ]] ||
    die 'Execute localmente, sem GH_TOKEN/GITHUB_TOKEN de automação. Use a conta pessoal do gh.'
  command -v gh >/dev/null || die 'Instale o GitHub CLI (gh).'
  login=$(gh api user --jq .login) || die "Autentique-se com bash tools/publicar-release.sh login"
  [[ -n "$login" && "$login" != *'[bot]' ]] || die 'A conta do gh não é uma conta pessoal.'
  echo "Conta autenticada: $login | Repositório: $repo"
  [[ "$(gh api "repos/$repo" --jq .default_branch)" == main ]] || die 'A branch padrão não é main.'
}
clean_main() {
  check
  [[ "$(git branch --show-current)" == main ]] || die 'Abra a branch main.'
  [[ -z "$(git status --porcelain)" ]] || die 'Há mudanças locais. Revise e execute o modo commit antes de continuar.'
  case "$(git remote get-url origin)" in
    https://github.com/"$repo"|https://github.com/"$repo".git|git@github.com:"$repo".git|ssh://git@github.com/"$repo".git) ;;
    *) die "origin não aponta para $repo." ;;
  esac
  head=$(git rev-parse HEAD)
}
no_release() {
  local existing
  existing=$(gh api --paginate "repos/$repo/releases?per_page=100" \
    --jq ".[] | select(.tag_name == \"$tag\") | [.author.login, .draft, .html_url] | @tsv") ||
    die 'Não foi possível verificar releases. Nada será substituído.'
  if [[ -n "$existing" ]]; then
    printf 'Já existe um release (autor, rascunho, URL):\n%s\n' "$existing" >&2
    die 'Não sobrescrevo releases. Se publicado, use outra versão; se rascunho, revise-o no GitHub antes de prosseguir.'
  fi
}
remote_tag() {
  local rows
  rows=$(git ls-remote origin "$ref" "$ref^{}") || die 'Não consegui consultar a tag remota.'
  remote_object=$(awk -v r="$ref" '$2==r {print $1}' <<< "$rows")
  remote_commit=$(awk -v r="$ref^{}" '$2==r {print $1}' <<< "$rows")
  remote_commit=${remote_commit:-$remote_object}
}
tag_matches() {
  remote_tag
  [[ "$remote_commit" == "$head" ]] || die "A tag remota não aponta para $head. Execute push primeiro."
}
usage() {
  cat <<HELP
Notker $version — publicação pessoal ($repo)
  bash tools/publicar-release.sh check                        verifica arquivos e mostra o estado local
  bash tools/publicar-release.sh login                        autentica sua conta pessoal (inclui permissão workflow)
  bash tools/publicar-release.sh commit                       revisa e confirma o commit de TODAS as mudanças locais
  bash tools/publicar-release.sh push                         envia main e a tag; NÃO publica release
  bash tools/publicar-release.sh push --retag-unpublished     permite corrigir a tag antiga, somente se NÃO houver release
  bash tools/publicar-release.sh build                        solicita nova compilação da tag (se necessário)
  bash tools/publicar-release.sh publish [RUN_ID]             aguarda/baixa os instaladores e publica pela sua conta
  bash tools/publicar-release.sh notes-0.3.0                  atualiza apenas as notas históricas da 0.3.0 (opcional)
HELP
}
mode=${1:-check}
case "$mode" in
  check)
    check
    git status --short
    if git show-ref --verify --quiet "$ref"; then
      echo "Tag local: $(git rev-parse "$tag^{commit}") | HEAD: $(git rev-parse HEAD)"
    fi
    usage
    ;;
  login)
    gh auth login --hostname github.com --web --scopes workflow
    gh auth setup-git --hostname github.com
    ;;
  commit)
    check
    [[ "$(git branch --show-current)" == main ]] || die 'Abra a branch main.'
    git status --short
    git diff --stat
    git diff --cached --stat
    [[ -n "$(git status --porcelain)" ]] || die 'Não há mudanças para commitar.'
    echo 'Serão incluídos TODOS os arquivos não ignorados exibidos acima, inclusive novos arquivos.'
    confirm "COMMIT $tag"
    git add -A
    git diff --cached --check
    git commit -m "$title"
    ;;
  push)
    clean_main
    account
    no_release
    remote_tag
    local_commit=$(git rev-parse --verify "$tag^{commit}" 2>/dev/null || true)
    if [[ -n "$local_commit" && "$local_commit" != "$head" ||
          -n "$remote_commit" && "$remote_commit" != "$head" ]]; then
      echo "Tag local: ${local_commit:-ausente}; remota: ${remote_commit:-ausente}; novo commit: $head"
      [[ "${2:-}" == --retag-unpublished ]] || die 'Tag anterior detectada; use --retag-unpublished apenas se ainda não houver release.'
      confirm "ATUALIZAR $tag"
    fi
    confirm "ENVIAR $tag"
    # A remoção do fluxo Publicar precisa chegar à branch padrão antes da tag.
    git push origin refs/heads/main:refs/heads/main
    no_release
    if [[ "$remote_commit" == "$head" ]]; then
      # Alinha a tag local ao objeto remoto apenas se ela ainda não apontar ao commit certo.
      if [[ "$local_commit" != "$head" ]]; then git fetch origin "+$ref:$ref"; fi
      echo 'A tag remota já aponta para o commit correto.'
    else
      if [[ "$local_commit" != "$head" ]]; then git tag -a -f "$tag" "$head" -m "Notker $version"; fi
      if [[ -n "$remote_object" ]]; then
        git push --force-with-lease="$ref:$remote_object" origin "$ref:$ref"
      else
        git push origin "$ref:$ref"
      fi
    fi
    tag_matches
    echo "Tag enviada. Acompanhe https://github.com/$repo/actions/workflows/instaladores.yml"
    echo "Quando a execução aparecer, rode: bash tools/publicar-release.sh publish"
    ;;
  build)
    clean_main
    account
    no_release
    tag_matches
    confirm "COMPILAR $tag"
    gh workflow run instaladores.yml --repo "$repo" --ref "$tag"
    ;;
  publish)
    clean_main
    account
    no_release
    tag_matches
    run=${2:-}
    if [[ -z "$run" ]]; then
      run=$(gh run list --repo "$repo" --workflow instaladores.yml --branch "$tag" --commit "$head" \
        --limit 20 --json databaseId --jq '.[0].databaseId // empty')
    fi
    [[ "$run" =~ ^[0-9]+$ ]] || die 'A execução para esta tag ainda não apareceu. Aguarde ou use o modo build.'
    # Só os pacotes gerados no commit correto, por execução da tag, podem ser distribuídos.
    metadata=$(gh run view "$run" --repo "$repo" --json headSha,headBranch,workflowName \
      --jq '[.headSha,.headBranch,.workflowName] | @tsv')
    [[ "$metadata" == "$head"$'\t'"$tag"$'\t'Instaladores ]] || die 'Execução de outro commit, ref ou fluxo.'
    gh run watch "$run" --repo "$repo" --exit-status
    [[ "$(gh run view "$run" --repo "$repo" --json conclusion --jq .conclusion)" == success ]] ||
      die 'O fluxo de instaladores não terminou com sucesso.'
    out=$(mktemp -d "${TMPDIR:-/tmp}/notker-release-$version.XXXXXX")
    echo "Pacotes temporários: $out"
    gh run download "$run" --repo "$repo" --dir "$out" \
      -n notker-Linux -n notker-Windows -n notker-macOS-arm64 -n notker-macOS-x64
    # Apoia o layout de artefatos do fluxo Instaladores, sem usar o resultado de outra execução.
    shopt -s nullglob
    linux=("$out"/notker-Linux/appimage/*.AppImage)
    mac_arm=("$out"/notker-macOS-arm64/*.dmg)
    mac_intel=("$out"/notker-macOS-x64/*.dmg)
    [[ ${#linux[@]} == 1 && ${#mac_arm[@]} == 1 && ${#mac_intel[@]} == 1 ]] || die 'Pacotes Linux ou macOS ausentes/ambíguos.'
    cp "${linux[0]}" "$out/Notker-Linux.AppImage"
    cp "${mac_arm[0]}" "$out/Notker-macOS-Apple-Silicon.dmg"
    cp "${mac_intel[0]}" "$out/Notker-macOS-Intel.dmg"
    for file in Notker-Windows.exe gregorio-lsp.exe gregorio-lsp-LICENSE.txt; do
      [[ -s "$out/notker-Windows/$file" ]] || die "Artefato Windows incompleto: $file"
    done
    zip -j "$out/Notker-Windows.zip" "$out"/notker-Windows/{Notker-Windows.exe,gregorio-lsp.exe,gregorio-lsp-LICENSE.txt}
    unzip -t "$out/Notker-Windows.zip"
    assets=("$out"/Notker-Linux.AppImage "$out"/Notker-Windows.zip "$out"/Notker-macOS-Apple-Silicon.dmg "$out"/Notker-macOS-Intel.dmg)
    for asset in "${assets[@]}"; do [[ -s "$asset" ]] || die "Arquivo vazio: $asset"; done
    ls -lh "${assets[@]}"
    echo "Notas: $notes. O release será criado pela conta $login."
    confirm "PUBLICAR $tag"
    no_release
    tag_matches
    [[ "$(gh api user --jq .login)" == "$login" ]] || die 'A conta autenticada mudou.'
    # O próprio usuário cria o release, com os quatro pacotes. Nenhum GITHUB_TOKEN é usado.
    gh release create "$tag" "${assets[@]}" --repo "$repo" --verify-tag --title "$title" --notes-file "$notes" --latest
    gh api "repos/$repo/releases/tags/$tag" --jq '{url:.html_url,autor:.author.login,rascunho:.draft,arquivos:[.assets[].name]}'
    ;;
  notes-0.3.0)
    account
    gh release view v0.3.0 --repo "$repo" --json tagName,name,body,url
    echo 'Atualiza o texto da versão anterior usando docs/releases/v0.3.0.md. Não altera os arquivos, a tag nem o autor original.'
    confirm 'NOTAS v0.3.0'
    gh release edit v0.3.0 --repo "$repo" --notes-file docs/releases/v0.3.0.md
    ;;
  -h|--help|help) usage ;;
  *) usage; exit 2 ;;
esac
