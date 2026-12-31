#!/usr/bin/env bash
# Testa o script de release sem rede, na árvore atual, com Git e gh simulados.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export TEST_RELEASE_LOG="$tmp/calls"
export TMPDIR="$tmp"
export TEST_SHA=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
export TEST_OLD=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb
export TEST_TAG="v$(node -p "require('./package.json').version")"
unset GH_TOKEN GITHUB_TOKEN GITHUB_ACTIONS
mkdir "$tmp/bin"
cat > "$tmp/bin/git" <<'MOCK'
#!/usr/bin/env bash
printf 'git %s\n' "$*" >> "$TEST_RELEASE_LOG"
case "$1 $2" in
  'diff --check'|'diff --cached'|'status --porcelain') ;;
  'branch --show-current') echo main ;;
  'remote get-url') echo https://github.com/AISCGre-BR/notker.git ;;
  'rev-parse HEAD') echo "$TEST_SHA" ;;
  'rev-parse --verify') if [[ "${TEST_STALE:-}" == 1 ]]; then echo "$TEST_OLD"; else echo "$TEST_SHA"; fi ;;
  'ls-remote origin') if [[ "${TEST_STALE:-}" == 1 && ! -f "$TMPDIR/retagged" ]]; then sha="$TEST_OLD"; else sha="$TEST_SHA"; fi
    printf '%s\trefs/tags/%s\n' "$sha" "$TEST_TAG" ;;
  'push --force-with-lease='*) touch "$TMPDIR/retagged" ;;
  'push origin'|'tag -a') ;;
  'show '*) echo 'Notas da release' ;;
  *) echo "git simulado: comando inesperado $*" >&2; exit 9 ;;
esac
MOCK
cat > "$tmp/bin/gh" <<'MOCK'
#!/usr/bin/env bash
printf 'gh %s\n' "$*" >> "$TEST_RELEASE_LOG"
case "$1 $2" in
  'api user') echo cantor ;;
  'api --paginate')
    if [[ "${TEST_EXISTING:-}" == 1 ]]; then printf 'github-actions[bot]\tfalse\thttps://example.invalid/release\n'
    elif [[ -f "$TMPDIR/draft" ]]; then printf '12\ttrue\tcantor\thttps://example.invalid/draft\n'; fi ;;
  'api repos/AISCGre-BR/notker/commits/'*) echo "$TEST_SHA" ;;
  'api repos/AISCGre-BR/notker/releases/12/assets?'*)
    if [[ "$*" == *'unique | length'* ]]; then
      if [[ "$*" == *'Notker-Windows-Setup.exe'* ]]; then echo 5; else echo 4; fi
    fi ;;
  'api repos/AISCGre-BR/notker/releases/12')
    if [[ "$*" == *'.html_url'* ]]; then echo https://example.invalid/draft
    else printf '%s\t%s\tcantor\n' "$TEST_TAG" "${TEST_DRAFT_STATE:-true}"; fi ;;
  'api repos/AISCGre-BR/notker') echo main ;;
  'api repos/AISCGre-BR/notker/releases/tags/'*) echo '{"autor":"cantor"}' ;;
  'run list') echo 42 ;;
  'run view')
    if [[ "$*" == *'--json conclusion'* ]]; then echo success
    elif [[ "${TEST_WRONG:-}" == 1 ]]; then printf '%s\t%s\tInstaladores\n' "$TEST_OLD" "$TEST_TAG"
    else printf '%s\t%s\tInstaladores\n' "$TEST_SHA" "$TEST_TAG"; fi ;;
  'run watch') ;;
  'run download')
    while [[ "$1" != --dir ]]; do shift; done
    out=$2
    mkdir -p "$out"/notker-Linux/appimage "$out"/notker-Windows "$out"/notker-macOS-arm64 "$out"/notker-macOS-x64
    for f in notker-Linux/appimage/test.AppImage notker-Windows/Notker-Windows.exe notker-Windows/gregorio-lsp.exe notker-Windows/gregorio-lsp-LICENSE.txt notker-macOS-arm64/test.dmg notker-macOS-x64/test.dmg; do
      printf 'amostra\n' > "$out/$f"
    done
    if [[ "${TEST_NO_SETUP:-}" != 1 ]]; then
      mkdir -p "$out/notker-Windows/target/release/bundle/nsis"
      printf 'amostra\n' > "$out/notker-Windows/target/release/bundle/nsis/Notker-setup.exe"
      if [[ "${TEST_AMBIGUOUS_SETUP:-}" == 1 ]]; then
        printf 'amostra\n' > "$out/notker-Windows/target/release/bundle/nsis/Outro-setup.exe"
      fi
    fi ;;
  'release create') if [[ "$*" == *--draft* ]]; then touch "$TMPDIR/draft"; fi ;;
  'release upload'|'workflow run') ;;
  *) echo "gh simulado: comando inesperado $*" >&2; exit 9 ;;
esac
MOCK
chmod +x "$tmp/bin/"*
export PATH="$tmp/bin:$PATH"
bash -n tools/publicar-release.sh
# A confirmação final é pessoal; todos os pacotes devem chegar a release create.
printf 'PUBLICAR %s\n' "$TEST_TAG" | bash tools/publicar-release.sh publish > "$tmp/result"
grep -q "gh release create $TEST_TAG .*Notker-Linux.AppImage .*Notker-Windows.zip .*Notker-Windows-Setup.exe .*Notker-macOS-Apple-Silicon.dmg .*Notker-macOS-Intel.dmg .*--verify-tag" "$TEST_RELEASE_LOG"
# A 1.0 exige um instalador inequívoco. Versões 0.x antigas continuam aceitas.
package_test() (
  version=$1 repo=AISCGre-BR/notker run=42
  die() { echo "Erro: $*" >&2; exit 1; }
  source tools/pacotes-release.sh
  pacotes_release
  [[ ${#assets[@]} == "$2" ]]
)
package_test 1.0.0 5 > "$tmp/result"
TEST_NO_SETUP=1 package_test 0.3.1 4 > "$tmp/result"
if TEST_NO_SETUP=1 package_test 1.0.0 5 > "$tmp/refusal" 2>&1; then exit 1; fi
grep -q 'Instalador NSIS Windows ausente ou ambíguo' "$tmp/refusal"
if TEST_AMBIGUOUS_SETUP=1 package_test 1.0.0 5 > "$tmp/refusal" 2>&1; then exit 1; fi
grep -q 'Instalador NSIS Windows ausente ou ambíguo' "$tmp/refusal"
# Não alterar publicação existente nem usar execução de outro commit.
: > "$TEST_RELEASE_LOG"
if TEST_EXISTING=1 bash tools/publicar-release.sh publish > "$tmp/refusal" 2>&1; then exit 1; fi
grep -q 'Já existe um release' "$tmp/refusal"
! grep -q 'gh release create' "$TEST_RELEASE_LOG"
if TEST_WRONG=1 bash tools/publicar-release.sh publish > "$tmp/refusal" 2>&1; then exit 1; fi
grep -q 'Execução de outro commit' "$tmp/refusal"
# Tag antiga: não usar força sem opção e consentimento, nem se já houver release.
: > "$TEST_RELEASE_LOG"
if TEST_STALE=1 bash tools/publicar-release.sh push > "$tmp/refusal" 2>&1; then exit 1; fi
grep -q 'Tag anterior detectada' "$tmp/refusal"
! grep -q 'git push' "$TEST_RELEASE_LOG"
printf 'ATUALIZAR %s\nENVIAR %s\n' "$TEST_TAG" "$TEST_TAG" |
  TEST_STALE=1 bash tools/publicar-release.sh push --retag-unpublished > "$tmp/result"
grep -q "git push --force-with-lease=refs/tags/$TEST_TAG:$TEST_OLD origin" "$TEST_RELEASE_LOG"
echo 'Publicação pessoal, instalador Windows e ZIP portátil, colisões de tag/release e verificação do commit: OK (simulado).'

# Rascunho criado pessoalmente, sem mudar a tag e sem aguardar instaladores.
: > "$TEST_RELEASE_LOG"
printf 'RASCUNHO %s\n' "$TEST_TAG" | bash tools/publicar-release.sh draft > "$tmp/result"
grep -q "gh release create $TEST_TAG .*--draft" "$TEST_RELEASE_LOG"
grep -q "gh workflow run anexar-rascunho.yml .*draft=12" "$TEST_RELEASE_LOG"
! grep -q 'git push .*refs/tags/' "$TEST_RELEASE_LOG"
! grep -q 'gh run watch' "$TEST_RELEASE_LOG"
# Runner só anexa os cinco pacotes; não cria nem publica.
: > "$TEST_RELEASE_LOG"
export GH_REPO=AISCGre-BR/notker TAG="$TEST_TAG" EXPECTED_SHA="$TEST_SHA" DRAFT_ID=12 AUTHOR=cantor RUN=42
bash tools/anexar-rascunho.sh > "$tmp/result"
[[ "$(grep -c 'gh release upload' "$TEST_RELEASE_LOG")" == 5 ]]
grep -q 'gh release upload .*Notker-Windows-Setup.exe' "$TEST_RELEASE_LOG"
! grep -Eq 'gh release (create|edit)' "$TEST_RELEASE_LOG"
: > "$TEST_RELEASE_LOG"
if TEST_DRAFT_STATE=false bash tools/anexar-rascunho.sh > "$tmp/refusal" 2>&1; then exit 1; fi
grep -q 'não é o rascunho pessoal' "$tmp/refusal"
! grep -q 'gh release upload' "$TEST_RELEASE_LOG"
echo 'Rascunho pessoal, despacho assíncrono, cinco anexos e bloqueio de publicação existente: OK (simulado).'
