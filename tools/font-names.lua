-- Lista os códigos e os nomes dos glifos de uma fonte. Uso: texlua font-names.lua FONTE
local font = fontloader.to_table(fontloader.open(arg[1]))
for code, index in pairs(font.map.map) do
  local glyph = font.glyphs[index]
  if glyph then print(code, glyph.name) end
end
