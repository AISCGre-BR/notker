-- Regenera as métricas com texlua tools/nabc-fonts.lua na raiz do projeto.
-- O editor em si só precisa dos TTF e do JSON distribuídos.
local out = assert(io.open("render/data/nabc-metrics.json", "w"))
out:write("{\n")
for i, family in ipairs({"gregall", "grelaon"}) do
  local font = assert(fontloader.open("ui/fonts/" .. family .. ".ttf"))
  assert(font.units_per_em == 1000)
  local notice = assert(io.open("public/fonts/" .. family .. "-OFL.txt", "w"))
  notice:write(font.copyright, "\n")
  notice:close()
  local rows = {}
  for j = 0, font.glyphmax do
    local g = font.glyphs[j]
    if g and g.unicode >= 0xe400 and g.unicode < 0xf000 then
      local name = g.name:gsub("B", ">"):gsub("N", "-"):gsub("E", "!"):gsub("T", "~")
      assert(not name:find('["\\]'))
      table.insert(rows, string.format('    "%s": [%d,%d,%s]',name,g.unicode,g.width,table.concat(g.boundingbox,",")))
    end
  end
  table.sort(rows)
  if i>1 then out:write(",\n") end
  out:write('  "',family,'": {\n',table.concat(rows,",\n"),'\n  }')
  fontloader.close(font)
end
out:write("\n}\n")
out:close()
