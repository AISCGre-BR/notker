# Teste opcional de ida e volta com os leitores de referência locais.
# Execute na raiz após "cargo build -p notker", com Gregorio 6.2.0 no PATH ou em GREGORIO.
require 'open3'
require 'tmpdir'
$LOAD_PATH.unshift File.expand_path('../reference/gregorio/gly-master/lib', __dir__)
require 'gly'

def gregorio(gabc, format)
  output, error, status = Open3.capture3(
    ENV.fetch('GREGORIO', 'gregorio'), '-s', '-S', '-F', format, stdin_data: gabc
  )
  raise error unless status.success?

  # O hash identifica os bytes de origem, que mudam com a reformatação.
  output.sub(/(\\GreBeginScore\{)[a-f0-9]{40}\}/, '\1HASH}')
end

# O leitor Ruby descarta os comentários. Para comparar a música, retire
# apenas as anotações que vieram do GLY. A quebra após % é suprimida no GABC.
def matches_reference?(path, gly, expected)
  comments = File.readlines(gly).filter_map { |line| line.split('%', 2)[1]&.strip }
  actual = File.read(path)
  return actual == expected if comments.empty?

  text = actual.gsub(/% ([^\n]*)\n/) do |raw|
    comments.include?(Regexp.last_match(1)) ? '' : raw
  end
  text << "\n" unless text.end_with?("\n")
  # Antes de um comentário o Gregorio exige um espaço para separar palavras.
  # O Ruby pode usar uma quebra de linha no mesmo limite entre grupos.
  text.gsub(/\)\n(?=.)/, ') ') == expected.gsub(/\)\n(?=.)/, ') ')
end

def roundtrip(source, dir, with_comments: false)
  saved = File.join(dir, File.basename(source))
  system('target/debug/notker', source, saved, exception: true, out: File::NULL)
  raise "GABC alterado ao regravar #{source}" unless File.binread(source) == File.binread(saved)

  target = File.join(dir, File.basename(source, '.gabc') + '.gly')
  system('target/debug/notker', saved, target, exception: true, out: File::NULL)
  scores = Gly::Parser.new.parse(target).scores
  raise "Esperada uma peça em #{target}" unless scores.size == 1

  reference = Gly::GabcConvertor.new(comment_headers: false).convert(scores.first).string
  native = File.join(dir, 'native.gabc')
  system('target/debug/notker', target, native, exception: true, out: File::NULL)
  raise "Conversão GLY divergente em #{source}" unless matches_reference?(native, target, reference)

  with_comments ? File.read(native) : reference
end

def verify_gly(dir)
  base = 'reference/gregorio/gly-master/tests/examples'
  files = Dir["#{base}/**/*.gly"]
  raise 'Exemplos GLY ausentes' if files.empty?
  files.each do |input|
    copy = File.join(dir, 'copy.gly')
    system('target/debug/notker', input, copy, exception: true, out: File::NULL)
    raise "GLY alterado em #{input}" unless File.binread(input) == File.binread(copy)
  end

  examples = Dir["#{base}/gly/given/*.gly"]
  examples.each do |input|
    expected = input.sub('/given/', '/expected/').sub(/\.gly$/, '.gabc')
    target = File.join(dir, 'converted.gabc')
    system('target/debug/notker', input, target, exception: true, out: File::NULL)
    raise "GABC divergente em #{input}" unless matches_reference?(target, input, File.read(expected))
  end
  puts "#{files.size} documentos GLY e #{examples.size} saídas GABC com a mesma música das referências."

  input = "#{base}/preview/given/all.gly"
  system('target/debug/notker', input, File.join(dir, 'all.gabc'), exception: true, out: File::NULL)
  %w[0 1 la commentary].each.with_index(1) do |id, index|
    expected = "#{base}/preview/expected/all/all_#{id}.gabc"
    saved = File.join(dir, "all_#{index}.gabc")
    raise "Peça #{index} divergente" unless matches_reference?(saved, input, File.read(expected))
  end
  puts 'As quatro peças do documento GLY coincidem com os arquivos de referência.'
end

Dir.mktmpdir do |dir|
  verify_gly(dir)
  examples = Dir['reference/gregorio/gly-master/tests/examples/{gly/expected,glyfy/given}/*.gabc']
  raise 'Exemplos do GLY ausentes' if examples.empty?
  examples.each do |source|
    # Algumas entradas são apenas testes de sintaxe do GLY, sem música válida.
    original = File.read(source).gsub(/^% .*/, '')
    raise "Diferença em #{source}" unless original.split == roundtrip(source, dir).split
  end
  puts "#{examples.size} exemplos do GLY com os mesmos tokens GABC."

  files = Dir['reference/gregorio/gregorio-6.2.0/{doc,examples}/*.gabc']
  raise 'Exemplos do Gregorio ausentes' if files.empty?
  files.each do |source|
    original = File.read(source)
    saved = roundtrip(source, dir, with_comments: true)
    %w[dump gtex].each do |format|
      expected = gregorio(original, format)
      actual = gregorio(saved, format)
      raise "Diferença em #{format} para #{source}" unless actual == expected
      puts "#{source}: #{actual.scan(/\\GreNABCNeumes\{/).size} comandos NABC" if format == 'gtex'
    end
  end
  puts "#{files.size} peças com estrutura e GregorioTeX equivalentes."
  puts "#{examples.size + files.size} arquivos GABC regravados idênticos byte a byte."
end
