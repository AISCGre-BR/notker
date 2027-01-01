#!/usr/bin/env python3
"""Ensaio L24b: imprimir somente os HTMLs sintéticos de tests/folio.mjs.

Linux: WebKitGTK (o mesmo motor da WebView do Tauri), sem diálogo ou
impressora física. Não é o caminho de produção para HTML de terceiros.
--inspect-only permite analisar os mesmos PDFs obtidos em outros sistemas.
"""
import argparse
import json
import locale
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time


ROOT = Path(__file__).resolve().parents[1] / "target" / "folio"
CASES = [
    ("A4-insercoes", 210, 297, 1),
    ("A5-insercoes", 148, 210, 1),
    ("A5-longo", 148, 210, 6),
]
MARGIN = 12  # mm, a mesma de tests/folio.mjs
# Recursos embutidos das fixtures. A avaliação JS feita pelo harness serve
# somente para aguardar fontes e imagens, não para executar código da fonte.
CSP = (
    '<meta http-equiv="Content-Security-Policy" content="default-src \'none\'; '
    'style-src \'unsafe-inline\'; font-src data:; img-src data:; base-uri \'none\'; '
    'form-action \'none\'">'
)


def poppler(program, *args):
    return subprocess.run(
        [program, *map(str, args)],
        check=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        encoding="utf-8",
        env={**os.environ, "LC_ALL": "C"},
        timeout=60,
    ).stdout


def layout_errors(path):
    """Confere o desenho: o texto extraído não revela pautas cortadas."""
    from PIL import Image

    errors = []
    with tempfile.TemporaryDirectory() as temp:
        poppler("pdftoppm", "-r", 150, "-gray", "-png", path, Path(temp) / "p")
        for number, file in enumerate(sorted(Path(temp).glob("p-*.png")), 1):
            if number == 1:  # capa
                continue
            ink = Image.open(file).point(lambda v: 255 if v < 160 else 0)
            mm = 150 / 25.4
            left, top = round(MARGIN * mm), round(MARGIN * mm)
            right, bottom = ink.width - left, ink.height - top
            edge = 3  # cerca de 0,5 mm
            # Uma pauta fatiada encosta no limite da área útil.
            for name, y in (("topo", top - 1), ("pé", bottom - edge + 1)):
                if ink.crop((left, y, right, y + edge)).getbbox():
                    errors.append(f"conteúdo cortado no {name} da página {number}")
    return errors


def inspect(path, width, height, copies):
    info = poppler("pdfinfo", path)
    pages = int(re.search(r"^Pages:\s+(\d+)", info, re.M)[1])
    geometry = poppler("pdfinfo", "-f", 1, "-l", pages, "-box", path)
    sizes = re.findall(r"^Page\s+\d+\s+size:\s+([\d.]+) x ([\d.]+)", geometry, re.M)
    expected = (width * 72 / 25.4, height * 72 / 25.4)
    errors = []
    if len(sizes) != pages or any(
        abs(float(w) - expected[0]) > 2 or abs(float(h) - expected[1]) > 2
        for w, h in sizes
    ):
        errors.append("dimensões de página incorretas")
    extracted = poppler("pdftotext", path, "-")
    text = re.sub(r"\s+", " ", extracted)
    markers = {}
    for phrase, count in (
        ("Folheto de ensaio", 1),
        ("Exercício editorial", 2 * copies),
        ("Rubrica antiga entre pautas.", 2 * copies),
        ("Todos fazem uma breve pausa.", copies),
        ("Rubrica de abertura.", copies),
        ("Oração em largura reduzida.", copies),
    ):
        if text.count(phrase) != count:
            errors.append(f"{phrase!r}: esperado {count}, obtido {text.count(phrase)}")
        markers[phrase] = [
            i for i, page in enumerate(extracted.split("\f"), 1)
            if phrase in re.sub(r"\s+", " ", page)
        ]
    if copies > 1:
        for i in range(1, copies + 1):
            if text.count(f"Ensaio longo {i}") != 1:
                errors.append(f"seção longa {i} ausente ou duplicada")
    fonts = poppler("pdffonts", path)
    embedded = re.findall(r"\s+(yes|no)\s+(?:yes|no)\s+(?:yes|no)\s+\d+\s+\d+\s*$", fonts, re.M)
    if not embedded or "no" in embedded:
        errors.append("fontes PDF ausentes ou não incorporadas")
    images = poppler("pdfimages", "-list", path)
    image_rows = [line for line in images.splitlines() if re.match(r"^\s*\d+\s+\d+", line)]
    # A única origem raster do ensaio é o ornamento da capa. Imagens em
    # páginas musicais sinalizam rasterização a investigar visualmente.
    if not image_rows:
        errors.append("ornamento raster da capa ausente")
    if any(line.split()[0] != "1" for line in image_rows):
        errors.append("imagem raster detectada fora da capa")
    errors += layout_errors(path)
    return {
        "arquivo": path.name, "paginas": pages, "bytes": path.stat().st_size,
        "dimensoes_pt": sizes, "marcadores_por_pagina": markers,
        "fontes": fonts, "imagens": images, "erros": errors,
    }


def native_engine():
    # Somente o backend de arquivo, mesmo em computadores com CUPS ativo.
    os.environ["GTK_PRINT_BACKENDS"] = "file"
    # O nome do destino virtual pode ser traduzido pelo GTK.
    os.environ["LC_ALL"] = "C"
    os.environ["LANGUAGE"] = "C"
    locale.setlocale(locale.LC_ALL, "C")
    import gi

    gi.require_version("Gtk", "3.0")
    gi.require_version("WebKit2", "4.1")
    from gi.repository import GLib, Gtk, WebKit2

    version = ".".join(str(part()) for part in (
        WebKit2.get_major_version, WebKit2.get_minor_version, WebKit2.get_micro_version
    ))
    print("WebKitGTK", version, flush=True)
    if not Gtk.init_check([])[0]:
        raise RuntimeError("GTK sem sessão gráfica acessível; execute no desktop Linux.")
    return GLib, Gtk, WebKit2, version


def print_native(engine, html, output, width, height):
    GLib, Gtk, WebKit2, _ = engine
    started = time.monotonic()
    loop = GLib.MainLoop()
    context = WebKit2.WebContext.new_ephemeral()
    view = WebKit2.WebView.new_with_context(context)
    view.get_settings().set_print_backgrounds(True)
    window = Gtk.Window(title="Notker — ensaio de impressão")
    window.set_default_size(round(width * 96 / 25.4), 720)
    window.add(view)
    failure = []
    operations = []
    timers = set()
    measurements = {}

    def fail(message):
        failure.append(str(message))
        loop.quit()
        return False

    def later(ms, callback):
        def once():
            timers.discard(timer)
            callback()
            return False
        timer = GLib.timeout_add(ms, once)
        timers.add(timer)

    def print_page():
        # Diretório temporário evita considerar um PDF de execução anterior
        # como sucesso e não sobrescreve a saída antes de terminar.
        settings = Gtk.PrintSettings()
        paper = Gtk.PaperSize.new("iso_a4" if width == 210 else "iso_a5")
        settings.set_printer("Print to File")
        settings.set_paper_size(paper)
        settings.set_orientation(Gtk.PageOrientation.PORTRAIT)
        settings.set_scale(100.0)
        settings.set(Gtk.PRINT_SETTINGS_OUTPUT_URI, output.as_uri())
        settings.set(Gtk.PRINT_SETTINGS_OUTPUT_FILE_FORMAT, "pdf")
        setup = Gtk.PageSetup()
        setup.set_paper_size(paper)
        for side in ("top", "bottom", "left", "right"):
            getattr(setup, f"set_{side}_margin")(MARGIN, Gtk.Unit.MM)
        operation = WebKit2.PrintOperation.new(view)
        operations.append(operation)
        operation.set_page_setup(setup)
        operation.set_print_settings(settings)
        operation.connect("failed", lambda _, error: fail(error))
        operation.connect("finished", lambda _: loop.quit())
        measurements["carregamento_s"] = round(time.monotonic() - started, 3)
        operation.print_()

    def check_ready():
        view.evaluate_javascript(
            "document.fonts.status === 'loaded' && "
            "Array.from(document.images).every(i => i.complete && i.naturalWidth > 0)",
            -1, None, None, None, ready, None,
        )

    def ready(webview, result, _):
        try:
            if webview.evaluate_javascript_finish(result).to_boolean():
                print_page()
            else:
                later(100, check_ready)
        except Exception as exc:
            fail(exc)

    def loaded(_, event):
        if event == WebKit2.LoadEvent.FINISHED:
            check_ready()

    view.connect("load-changed", loaded)
    view.connect("load-failed", lambda _, event, uri, error: fail(error))
    window.connect("delete-event", lambda *_: (fail("janela fechada"), True)[1])
    later(120_000, lambda: fail("tempo limite de 120 s"))
    try:
        window.show_all()
        # Documentos produzidos pelo teste, nunca abertos do projeto do usuário.
        view.load_html(html.replace("<head>", "<head>" + CSP, 1), None)
        loop.run()
    finally:
        for timer in timers:
            GLib.source_remove(timer)
        window.destroy()
    if failure:
        raise RuntimeError(failure[0])
    if not output.is_file() or output.stat().st_size == 0:
        raise RuntimeError("WebKitGTK não produziu PDF")
    measurements["total_s"] = round(time.monotonic() - started, 3)
    return measurements


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--inspect-only", action="store_true",
                        help="somente analisar PDFs já produzidos pelo motor")
    parser.add_argument("--pdf-dir", type=Path, default=ROOT / "native")
    args = parser.parse_args()
    engine = None if args.inspect_only else native_engine()
    directory = args.pdf_dir.resolve()
    directory.mkdir(parents=True, exist_ok=True)
    report = {"motor": engine[3] if engine else "externo", "casos": []}
    for case, width, height, copies in CASES:
        output = directory / (case + ".pdf")
        measurements = {}
        if engine:
            source = (ROOT / (case + ".html")).read_text(encoding="utf-8")
            with tempfile.TemporaryDirectory(dir=directory) as temp:
                pending = Path(temp) / output.name
                measurements = print_native(engine, source, pending, width, height)
                pending.replace(output)
        result = inspect(output, width, height, copies)
        # Coordenadas de palavras para comparação de geometria entre motores
        # e sistemas, separada da rasterização de uma página para inspeção.
        output.with_suffix(".bbox.html").write_text(
            poppler("pdftotext", "-bbox-layout", output, "-"), encoding="utf-8",
        )
        report["casos"].append({**result, **measurements})
        print(f"{case}: {result['paginas']} páginas; {result['bytes']} bytes; "
              f"{result['erros'] or 'verificação estrutural OK'}", flush=True)
    (directory / "relatorio.json").write_text(
        json.dumps(report, ensure_ascii=False, indent=2), encoding="utf-8",
    )
    return int(any(case["erros"] for case in report["casos"]))


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, RuntimeError, ValueError, subprocess.SubprocessError, ImportError) as exc:
        sys.exit(str(exc))
