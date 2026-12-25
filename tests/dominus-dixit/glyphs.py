"""Extraia os glifos NABC de uma página do Notker por família tipográfica."""
import json
import subprocess
import sys
import xml.etree.ElementTree as ET


def notker_glyphs(pdf, family='gregall'):
    xml = subprocess.check_output(['pdftohtml', '-xml', '-i', '-stdout', pdf])
    page, = ET.fromstring(xml).findall('page')
    fonts = {font.get('id') for font in page.findall('fontspec')
             if font.get('family').split('+')[-1] == family}
    return [ord(c) for text in page.findall('text') if text.get('font') in fonts
            for c in ''.join(text.itertext()) if not c.isspace()]


if __name__ == '__main__':
    print(json.dumps(notker_glyphs(sys.argv[1], sys.argv[2])))
