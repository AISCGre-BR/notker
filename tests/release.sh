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
  *) echo "git simulado: comando inesperado $*" >&2; exit 9 ;;
esac
MOCK
cat > "$tmp/bin/gh" <<'MOCK'
#!/usr/bin/env bash
printf 'gh %s\n' "$*" >> "$TEST_RELEASE_LOG"
case "$1 $2" in
  'api user') echo cantor ;;
  'api --paginate') if [[ "${TEST_EXISTING:-}" == 1 ]]; then printf 'github-actions[bot]\tfalse\thttps://example.invalid/release\n'; fi ;;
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
    done ;;
  'release create') ;;
  *) echo "gh simulado: comando inesperado $*" >&2; exit 9 ;;
esac
MOCK
chmod +x "$tmp/bin/"*
export PATH="$tmp/bin:$PATH"
bash -n tools/publicar-release.sh
# A confirmação final é pessoal; todos os pacotes devem chegar a release create.
printf 'PUBLICAR %s\n' "$TEST_TAG" | bash tools/publicar-release.sh publish > "$tmp/result"
grep -q "gh release create $TEST_TAG .*Notker-Linux.AppImage .*Notker-Windows.zip .*Notker-macOS-Apple-Silicon.dmg .*Notker-macOS-Intel.dmg .*--verify-tag" "$TEST_RELEASE_LOG"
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
echo 'Publicação pessoal, quatro artefatos, colisões de tag/release e verificação do commit: OK (simulado).'
