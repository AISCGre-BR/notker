local family = notker_nabc_family or "gregall"
local function collect(list, signs)
  for n in node.traverse(list) do
    if n.id == node.id("glyph") then
      local f=font.getfont(n.font)
      if string.find(string.lower(f.name), family) then
        table.insert(signs, n.char)
      end
    elseif n.id == node.id("hlist") or n.id == node.id("vlist") then
      collect(n.list, signs)
    elseif n.id == node.id("disc") and n.replace then
      collect(n.replace, signs)
    end
  end
end
luatexbase.add_to_callback("pre_shipout_filter",function(box)
  local signs={}
  collect(box.list, signs)
  local out=assert(io.open(family..".json","w"))
  out:write("[",table.concat(signs,","),"]")
  out:close()
  return true
end,"notker."..family)
