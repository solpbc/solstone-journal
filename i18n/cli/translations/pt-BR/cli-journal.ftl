journal.cli.about.os.release.unavailable = sobre: { $release_file } indisponível: { $error }

journal.cli.about.resource.unavailable = não foi possível ler as informações sobre o diário. verifique se o diário está em execução e tente novamente.

journal.cli.about.usage.journal = usage: { $syntax }

journal.cli.about.usage.remote = usage: { $syntax }

journal.cli.client.date.short = { $weekday } { $day } de { $month }

journal.cli.client.date.short.year = { $weekday } { $day } de { $month } de '{ $year }

journal.cli.client.erase.backups.conflict = Erro: escolha { $from_backups } ou { $skip_backups }, não os dois.

journal.cli.client.erase.backups.missing = Erro: o backup não está configurado, então não há backups dos quais remover isto.

journal.cli.client.erase.backups.next = Em seguida, isso será removido dos seus backups.

journal.cli.client.erase.backups.resume = Isso será removido dos seus backups quando você retomar o backup.

journal.cli.client.erase.backups.unchecked = Erro: seu diário não conseguiu verificar seus backups agora. Tente novamente ou passe { $skip_backups } para apagar sem remover isto dos seus backups.

journal.cli.client.error.detail = Erro: { $detail }

journal.cli.client.error.malformed = não foi possível ler a resposta do diário.

journal.cli.client.error.not.set.up = seu diário ainda não está configurado. conclua a configuração e tente novamente.

journal.cli.client.error.port.closed = o acesso local por esta porta está fechado. use a conta que executa seu diário, verifique se o diário certo está selecionado e tente novamente sem { $variable }.

journal.cli.client.error.target.unavailable = não foi possível conectar ao diário selecionado. verifique se ele está em execução e se o socket ou a porta pertencem a ele. para selecionar uma porta TCP, defina { $variable }.

journal.cli.client.error.target.unavailable.v2 = não foi possível conectar ao diário selecionado. verifique se seu diário está em execução (execute { $up_cmd }, abra o app do diário ou consulte { $doctor_cmd }) ou defina { $variable } para selecionar uma porta TCP. para conectar um agente de programação, execute { $mcp_cmd }.

journal.cli.client.error.timeout = O diário não respondeu a tempo.

journal.cli.client.error.unreachable = não foi possível conectar ao seu diário por { $http }.

journal.cli.client.error.unreachable.v2 = não foi possível conectar ao seu diário por { $http }. verifique se seu diário está em execução (execute { $up_cmd }, abra o app do diário ou consulte { $doctor_cmd }). para conectar um agente de programação, execute { $mcp_cmd }.

journal.cli.client.error.unreadable = O diário retornou um erro ilegível.

journal.cli.client.lock.acquire = não foi possível obter a trava do arquivo acompanhante: { $error }

journal.cli.client.lock.open = não foi possível abrir o arquivo de trava: { $error }

journal.cli.client.missing.argument = Erro: falta o argumento { $argument }

journal.cli.client.network.cli.pair.join.hint = vincule este dispositivo com:

journal.cli.client.network.cli.pair.local.network.closed = não foi possível iniciar o pareamento. seu diário está fechado para dispositivos na sua rede. execute `{ $call_open }` para parear outro dispositivo pela sua rede ou ative sua rede privada para parear pelo retransmissor.

journal.cli.client.network.cli.pair.no.lan.address = não foi possível iniciar o pareamento. seu diário ainda não está acessível em um endereço de rede. ative sua rede privada para parear de qualquer lugar ou conecte este dispositivo à sua rede doméstica.

journal.cli.client.network.clients.empty = Nenhum cliente autorizado.

journal.cli.client.network.clients.seen = { $fingerprint }  { $label }  visto pela última vez { $when }

journal.cli.client.network.device.fingerprint.absent = Nenhum dispositivo pareado com a impressão digital { $fingerprint }

journal.cli.client.network.device.label.absent = Nenhum dispositivo pareado com o rótulo { $label }

journal.cli.client.network.device.label.cleared = Rótulo do dispositivo definido como: (limpo)

journal.cli.client.network.device.label.set = Rótulo do dispositivo definido como: { $label }

journal.cli.client.network.devices.empty = Nenhum dispositivo vinculado ainda.

journal.cli.client.network.devices.seen = - { $label } · adicionado { $added } · visto pela última vez { $seen } [{ $fingerprint }]

journal.cli.client.network.devices.total = Dispositivos pareados: { $total }

journal.cli.client.network.journal.id = ID do diário:         { $id }

journal.cli.client.network.label.options = Erro: especifique { $label } ou { $clear }

journal.cli.client.network.linked.systems.heading = Sistemas vinculados:

journal.cli.client.network.listen.state = estado de { $protocol }: (consulte { $convey } { $path } para ver o estado ao vivo)

journal.cli.client.network.local.network.open = seu diário está aberto para dispositivos na sua rede. dispositivos na mesma rede podem parear diretamente com ele.

journal.cli.client.network.local.network.this.pc = seu diário está fechado para dispositivos na sua rede. o app { $brand } neste computador ainda pareia, assim como dispositivos pelo retransmissor, depois que sua rede privada estiver ativada.

journal.cli.client.network.local.network.windows.asks = o windows pode perguntar se o journal pode usar sua rede. em uma conta padrão, um administrador precisa permitir. se o windows não perguntou e um dispositivo ainda não consegue se conectar ao seu diário, uma escolha anterior no windows pode estar bloqueando o journal. um administrador pode permitir em { $security }, em { $firewall }.

journal.cli.client.network.mark.none = a identidade do seu diário é criada quando a marca dele é definida durante a configuração inicial.

journal.cli.client.network.mark.unavailable = marca do seu diário: indisponível agora

journal.cli.client.network.observer.pause = { $verb } ainda não está disponível.

journal.cli.client.network.operation = operação: { $phase }

journal.cli.client.network.option.float = Erro: a opção exige um valor de ponto flutuante.

journal.cli.client.network.pair.complete = Solicitação de pareamento concluída; o dispositivo deve aparecer em `{ $command }`.

journal.cli.client.network.pair.device = Dispositivo: { $device }

journal.cli.client.network.pair.expired = Tempo esgotado. O código de pareamento expirou.

journal.cli.client.network.pair.fingerprint = impressão digital da { $ca }: { $algorithm }{ $fingerprint }

journal.cli.client.network.pair.link = { $token }: { $link }

journal.cli.client.network.pair.mark = Marca: { $mark }

journal.cli.client.network.pair.paired = Pareado: { $label }

journal.cli.client.network.pair.result.date = { $indent }paired_at:{ $indent } { $date }

journal.cli.client.network.pair.result.fingerprint = { $indent }fingerprint: { $fingerprint }

journal.cli.client.network.pair.wait = Aguardando o sistema vinculado…

journal.cli.client.network.portal.approve = continue para aprovar → { $url }

journal.cli.client.network.posture.direct = modo de conexão: direto

journal.cli.client.network.posture.private = modo de conexão: rede privada

journal.cli.client.network.private.enrolled = inscrição: sim

journal.cli.client.network.private.link.needs.subscription = sua rede privada ainda não está ativada. seu consentimento foi salvo. conclua a ativação no portal de serviços e depois ative aqui novamente:

journal.cli.client.network.private.link.setting.up = configurando sua rede privada...

journal.cli.client.network.private.link.subscribing = sua rede privada ainda não está ativada. seu consentimento foi salvo. conclua a ativação no portal de serviços dentro de uma hora, e seu diário a reconhece sozinho:

journal.cli.client.network.private.state.enabled = estado: ativado

journal.cli.client.network.private.state.inconsistent = estado: precisa de reparo

journal.cli.client.network.private.state.not.enabled = estado: não ativado

journal.cli.client.network.private.state.other = estado: { $state }

journal.cli.client.network.private.state.unknown = estado: desconhecido

journal.cli.client.network.private.unenrolled = inscrição: não

journal.cli.client.network.reach.direct = Modo de conexão: direto

journal.cli.client.network.reach.private = Modo de conexão: rede privada

journal.cli.client.network.relay.url = URL do retransmissor: { $url }

journal.cli.client.network.role.invalid = papel inválido; esperado um destes: { $phone }, { $observer }

journal.cli.client.network.status.enrolled = Inscrição:            sim

journal.cli.client.network.status.network.enabled = Rede privada: ativada

journal.cli.client.network.status.network.inconsistent = Rede privada: precisa de reparo

journal.cli.client.network.status.network.not.enabled = Rede privada: não ativada

journal.cli.client.network.status.network.other = Rede privada: { $state }

journal.cli.client.network.status.network.unknown = Rede privada: desconhecida

journal.cli.client.network.status.relay = URL do retransmissor: { $url }

journal.cli.client.network.status.relay.absent = URL do retransmissor: Nenhuma

journal.cli.client.network.status.unenrolled = Inscrição:            não

journal.cli.client.network.time.day = { $quantity ->
    [one] há { $quantity } dia
    [many] há { $quantity } de dias
   *[other] há { $quantity } dias
}

journal.cli.client.network.time.hour = { $quantity ->
    [one] há { $quantity } hora
    [many] há { $quantity } de horas
   *[other] há { $quantity } horas
}

journal.cli.client.network.time.minute = { $quantity ->
    [one] há { $quantity } minuto
    [many] há { $quantity } de minutos
   *[other] há { $quantity } minutos
}

journal.cli.client.network.time.month = { $quantity ->
    [one] há { $quantity } mês
    [many] há { $quantity } de meses
   *[other] há { $quantity } meses
}

journal.cli.client.network.time.second = { $quantity ->
    [one] há { $quantity } segundo
    [many] há { $quantity } de segundos
   *[other] há { $quantity } segundos
}

journal.cli.client.network.time.week = { $quantity ->
    [one] há { $quantity } semana
    [many] há { $quantity } de semanas
   *[other] há { $quantity } semanas
}

journal.cli.client.network.timeout.integer = Erro: a opção { $flag } exige um número inteiro.

journal.cli.client.network.unpaired = Pareamento removido.

journal.cli.client.option.required = Erro: a opção { $option } é obrigatória.

journal.cli.client.option.unknown = Erro: opção desconhecida { $option }.

journal.cli.client.option.value = Erro: a opção { $option } exige um argumento.

journal.cli.client.port.invalid = { $variable } precisa ser um número inteiro de 1 a 65535.

journal.cli.client.qr.too.large = o link é longo demais para ser mostrado como um código { $qr } no terminal; copie o link acima.

journal.cli.client.stdin.read = falha na leitura de { $input } nativo de { $brand }: { $error }

journal.cli.client.transport.timeout = { $method } { $path } excedeu o tempo limite local de { $service } (connect={ $connect }s, read={ $read }s, total={ $total }s)

journal.cli.client.transport.timeout.open = { $method } { $path } excedeu o tempo limite local de { $service } (connect={ $connect }s, read=none, total=none)

journal.cli.client.trash.moved = '{ $name }' foi movido para a lixeira.

journal.cli.client.trash.moved.day = '{ $name }' foi movido para a lixeira. Será apagado { $day }, a menos que seja recuperado.

journal.cli.client.trash.moved.failed = '{ $name }' foi movido para a lixeira. Não foi possível apagar agora.

journal.cli.client.trash.moved.failed.day = '{ $name }' foi movido para a lixeira. Não foi possível apagar agora. Será apagado { $day }, a menos que seja recuperado.

journal.cli.grab.alternatives.days = Dias disponíveis (os 5 mais próximos):

journal.cli.grab.alternatives.screens = Telas disponíveis em { $day }/{ $stream }/{ $segment }:

journal.cli.grab.alternatives.segments = Segmentos disponíveis em { $day }/{ $stream }:

journal.cli.grab.alternatives.streams = Fluxos disponíveis em { $day }:

journal.cli.grab.error.captured.not.analyzed = a tela { $screen } em { $segment } tem vídeo, mas não tem análise

journal.cli.grab.error.day.not.found = dia { $day } não encontrado

journal.cli.grab.error.decode.failed.ids = não foi possível decodificar os ids de quadro: { $ids }

journal.cli.grab.error.decode.invalid.rgb = não foi possível decodificar o vídeo: quadro RGB inválido

journal.cli.grab.error.decode.no.video = não foi possível decodificar o vídeo: não há fluxo de vídeo

journal.cli.grab.error.decode.video = não foi possível decodificar o vídeo: { $error }

journal.cli.grab.error.decoder.init = não foi possível inicializar o decodificador de vídeo: { $error }

journal.cli.grab.error.force.requires.out = { $force_flag } exige { $out_flag }

journal.cli.grab.error.frame.id.positive = os ids de quadro precisam ser inteiros positivos: recebido '{ $token }'

journal.cli.grab.error.frame.id.unique = os ids de quadro não podem se repetir: { $frame_id }

journal.cli.grab.error.frame.not.found = id de quadro { $frame_id } não encontrado em { $screen } no segmento { $segment }

journal.cli.grab.error.invalid.frame.id = id de quadro inválido

journal.cli.grab.error.invalid.level4 = carga de nível 4 inválida

journal.cli.grab.error.invalid.level5a = carga de nível 5a inválida

journal.cli.grab.error.invalid.render.payload = carga de renderização inválida

journal.cli.grab.error.invalid.segment.key = o segmento { $segment } não é uma chave { $format } válida

journal.cli.grab.error.io = não foi possível acessar { $path }: { $error }

journal.cli.grab.error.legacy.schema = o arquivo da tela usa o esquema anterior ao frame_id; a seleção de quadros está indisponível

journal.cli.grab.error.multiple.ids.require.out = vários ids de quadro exigem { $out_flag }

journal.cli.grab.error.out.exists = o caminho de saída já existe (use { $force_flag }): { $paths }

journal.cli.grab.error.out.extension = { $out_flag } precisa terminar em { $extensions }

journal.cli.grab.error.out.filename = o caminho de saída não tem um nome de arquivo válido

journal.cli.grab.error.out.requires.five.tokens = { $out_flag } exige day stream segment screen e frame-id

journal.cli.grab.error.save.image = não foi possível salvar a imagem: { $error }

journal.cli.grab.error.screen.not.found = a tela { $screen } não foi encontrada em { $day }/{ $stream }/{ $segment }

journal.cli.grab.error.segment.not.found = o segmento { $segment } não foi encontrado em { $day }/{ $stream }
journal.cli.grab.error.segment.two.folders = o segmento { $segment } tem duas pastas em { $day }, e as duas têm telas. grab não consegue saber qual você quer, então abra uma diretamente:

journal.cli.grab.error.stream.not.found = o fluxo { $stream } não foi encontrado em { $day }

journal.cli.grab.error.timestamp.finite = a data e hora precisa ser um valor finito

journal.cli.grab.error.timestamp.invalid = data e hora inválidas

journal.cli.grab.error.timestamp.range = data e hora fora do intervalo

journal.cli.grab.error.too.many.tokens = grab aceita no máximo 5 argumentos posicionais: day stream segment screen frame-id

journal.cli.grab.error.unsupported.level = nível de saída não aceito

journal.cli.grab.error.unsupported.level.named = nível de saída não aceito: { $level }

journal.cli.grab.error.video.missing = vídeo original não encontrado para a tela { $screen } em { $segment }

journal.cli.grab.error.video.missing.with.reason = { $reason }; o acesso somente aos metadados continua disponível por: { $command }

journal.cli.grab.frame.note.error = erro: { $text }

journal.cli.grab.header.abs.time = abs_time

journal.cli.grab.header.connector = conector

journal.cli.grab.header.day = dia

journal.cli.grab.header.end = fim

journal.cli.grab.header.frame.id = frame_id

journal.cli.grab.header.frames.analyzed = frames_analyzed

journal.cli.grab.header.notes = notas

journal.cli.grab.header.position = posição

journal.cli.grab.header.primary = principal

journal.cli.grab.header.screen = tela

journal.cli.grab.header.screens = telas

journal.cli.grab.header.segment = segmento

journal.cli.grab.header.segments = segmentos

journal.cli.grab.header.start = início

journal.cli.grab.header.status = estado

journal.cli.grab.header.stream = fluxo

journal.cli.grab.header.streams = fluxos

journal.cli.grab.header.timestamp = data e hora

journal.cli.grab.level4.empty = Não há quadros qualificados na análise desta tela.

journal.cli.grab.level4.footer = examinar:      { $inspect_command }{ $line_break }salvar um:     { $save_one_command }{ $line_break }salvar vários: { $save_many_command }{ $line_break }{ $line_break }como a extração funciona:{ $line_break }  para salvar quadros, grab decodifica o vídeo do início até o maior{ $line_break }  frame_id pedido. salvar 7,12,23 de uma vez decodifica tantos quadros{ $line_break }  quanto salvar só o 23. peça juntos os quadros da mesma tela.{ $line_break }  use um nome de arquivo de imagem para PATH, mesmo ao salvar vários quadros.

journal.cli.grab.level4.legacy = 0 quadros analisados: o arquivo usa o esquema anterior ao frame_id

journal.cli.grab.level4.missing.video = Modo de salvamento indisponível: { $reason }.{ $line_break }Os metadados dos quadros acima ainda podem ser lidos.{ $line_break }{ $line_break }Examinar: { $command }

journal.cli.grab.level5a.footer = Salvar: { $save_command }{ $line_break }Lote: { $batch_command }

journal.cli.grab.level5a.frame = Quadro: { $value }

journal.cli.grab.level5a.jsonl = JSONL: { $value }

journal.cli.grab.level5a.notes = Notas: { $value }

journal.cli.grab.level5a.screen = Tela: { $value }

journal.cli.grab.level5a.time = Hora: { $value }

journal.cli.grab.level5a.video = Vídeo: { $value }

journal.cli.grab.missing.reason.offload = você excluiu o vídeo original depois que seu backup o copiou

journal.cli.grab.missing.reason.owner = você excluiu o vídeo original

journal.cli.grab.missing.reason.policy = você excluiu o vídeo original depois que suas configurações de retenção o marcaram

journal.cli.grab.missing.reason.trash = o vídeo original está na lixeira, onde você pode recuperá-lo em configurações

journal.cli.grab.missing.reason.unknown = o vídeo original não está mais no seu diário

journal.cli.grab.next = Próximo passo: { $command }

journal.cli.grab.saved = salvo em { $path }

journal.cli.grab.status.analyzed = analisada

journal.cli.grab.status.captured = vídeo salvo, sem análise disponível

journal.cli.grab.status.missing.offload = analisada; você excluiu o vídeo original depois que seu backup o copiou

journal.cli.grab.status.missing.owner = analisada; você excluiu o vídeo original

journal.cli.grab.status.missing.policy = analisada; você excluiu o vídeo original depois que suas configurações de retenção o marcaram

journal.cli.grab.status.missing.trash = analisada; o vídeo original está na lixeira

journal.cli.grab.status.missing.unknown = analisada; o vídeo original não está mais no seu diário

journal.cli.install.archive.binary = { $binary_name } ausente do arquivo compactado

journal.cli.install.archive.digest = divergência de { $algorithm }: esperado { $expected }, recebido { $actual }

journal.cli.install.archive.download = falha no download: { $message }

journal.cli.install.archive.host = host de download recusado: { $host }

journal.cli.install.archive.origin = origem do download indisponível em { $host }: { $message }

journal.cli.install.archive.path = membro do arquivo compactado sai do destino: { $path }

journal.cli.install.archive.redirect = limite de redirecionamentos do download excedido: { $limit }

journal.cli.install.archive.scheme = esquema de download recusado para { $host }: { $scheme }

journal.cli.install.archive.size = { $quantity ->
    [one] tamanho do download não confere: esperado { $expected } byte, recebido { $actual }
    [many] tamanho do download não confere: esperados { $expected } de bytes, recebido { $actual }
   *[other] tamanho do download não confere: esperados { $expected } bytes, recebido { $actual }
}

journal.cli.install.archive.userinfo = a autoridade da URL de download não pode incluir userinfo: { $authority }

journal.cli.install.backend.metal = o mecanismo precisa ser "metal" quando informado

journal.cli.install.backend.unavailable = o mecanismo local solicitado está indisponível nesta plataforma

journal.cli.install.component.packaged = defeito do build: este componente vem dentro do pacote, e tentar novamente não vai ajudar

journal.cli.install.component.unfetched = defeito do build: este build não baixa este componente, e tentar novamente não vai ajudar

journal.cli.install.coreml.asset.digest = o digest do recurso parakeet { $coreml } não confere para { $file }: esperado { $expected }, encontrado { $found }

journal.cli.install.coreml.asset.incomplete = o recurso do modelo de fala está incompleto

journal.cli.install.coreml.asset.missing = recurso parakeet { $coreml } ausente: { $file }; instale com: { $install_command }

journal.cli.install.coreml.asset.read = não foi possível ler { $file }: { $error }

journal.cli.install.coreml.asset.size = o tamanho do recurso parakeet { $coreml } não confere para { $file }: esperado { $expected }, encontrado { $found }

journal.cli.install.coreml.attempt.changed = a tentativa de instalação de fala mudou.

journal.cli.install.coreml.cache.directory = o diretório de cache da sentinela parakeet { $coreml } ({ $installed }) não corresponde ao configurado ({ $configured })

journal.cli.install.coreml.catalog.conflict = as linhas do catálogo { $artifact } têm versões conflitantes

journal.cli.install.coreml.catalog.empty = nenhuma linha do catálogo { $artifact } encontrada

journal.cli.install.coreml.catalog.mismatch = a versão do catálogo parakeet { $coreml } não confere: encontrada { $found }, esperada { $expected }

journal.cli.install.coreml.platform = parakeet { $coreml } só é aceito em { $host }, não em { $os_name }/{ $arch }

journal.cli.install.coreml.publication.lock = não foi possível obter a trava de publicação: { $error }

journal.cli.install.coreml.publish.restore = { $error }; falha na restauração: { $restore }

journal.cli.install.coreml.sentinel.not.ready = sentinela parakeet { $coreml } não está pronta: { $path }; instale com: { $install_command }

journal.cli.install.coreml.sentinel.removed = a sentinela anterior foi removida antes da publicação

journal.cli.install.cuda.integrity = falha de integridade do ambiente de execução cuda

journal.cli.install.disk.insufficient = não há espaço suficiente para concluir o download do modelo

journal.cli.install.fingerprint.artifact = { $field } ausente

journal.cli.install.fingerprint.backend = mecanismo ausente

journal.cli.install.fingerprint.missing = impressão digital da tentativa ausente

journal.cli.install.fingerprint.runtime = chave do artefato do ambiente de execução ausente

journal.cli.install.fit.artifact.local = artefatos do provedor local

journal.cli.install.fit.artifact.parakeet = modelo de fala parakeet.cpp

journal.cli.install.fit.artifact.rfdetr = artefatos do rf-detr.cpp

journal.cli.install.fit.check.disk = disco

journal.cli.install.fit.check.gpu = gpu

journal.cli.install.fit.check.platform = plataforma

journal.cli.install.fit.check.ram = ram

journal.cli.install.fit.disk.insufficient = espaço em disco insuficiente para { $requirement } (são necessários { $required } GB, há { $available } GB livres)

journal.cli.install.fit.disk.insufficient.named = espaço em disco insuficiente para { $requirement } (são necessários { $required } GB, há { $available } GB livres): { $known }

journal.cli.install.fit.disk.insufficient.named.unknown = espaço em disco insuficiente para { $requirement } (são necessários { $required } GB, há { $available } GB livres): { $known }; tamanho do download desconhecido para { $unknown }

journal.cli.install.fit.disk.insufficient.unknown = espaço em disco insuficiente para { $requirement } (são necessários { $required } GB, há { $available } GB livres); tamanho do download desconhecido para { $unknown }

journal.cli.install.fit.disk.item.cuda.tarball = tarball do llama-server para CUDA

journal.cli.install.fit.disk.item.gguf.model = modelo GGUF

journal.cli.install.fit.disk.item.llama.tarball = tarball do llama-server

journal.cli.install.fit.disk.item.mlx.model = modelo MLX

journal.cli.install.fit.disk.item.mmproj = mmproj

journal.cli.install.fit.disk.item.parakeet.model = modelo GGUF do parakeet

journal.cli.install.fit.disk.item.rfdetr.cli = binário CLI do rf-detr

journal.cli.install.fit.disk.item.rfdetr.model = modelo GGUF do rf-detr

journal.cli.install.fit.disk.ok = { $available } GB livres para { $required } GB de { $requirement }

journal.cli.install.fit.disk.ok.unknown = { $available } GB livres; { $requirement } precisam de { $required } GB; tamanho do download desconhecido para { $unknown }

journal.cli.install.fit.disk.overflow = estouro do cálculo do espaço em disco disponível

journal.cli.install.fit.disk.requirement.bundled = instalação de recursos incluídos no pacote

journal.cli.install.fit.disk.requirement.downloads = downloads conhecidos

journal.cli.install.fit.disk.unavailable = não foi possível verificar o espaço em disco disponível em { $path }: { $error }

journal.cli.install.fit.disk.unavailable.unknown = não foi possível verificar o espaço em disco disponível em { $path }: { $error }; tamanho do download desconhecido para { $unknown }

journal.cli.install.fit.disk.unsupported = esta plataforma não aceita o exame do espaço em disco

journal.cli.install.fit.gpu.cuda.memory.unknown = o mecanismo escolhido é { $backend }: { $reason }; a memória de GPU é desconhecida

journal.cli.install.fit.gpu.cuda.ok = mecanismo CUDA selecionado: { $reason }

journal.cli.install.fit.gpu.cuda.ok.cpu = mecanismo CUDA selecionado: { $reason }; um modelo roda na sua GPU; a transcrição roda na sua CPU neste computador

journal.cli.install.fit.gpu.cuda.ok.unified = mecanismo CUDA selecionado: { $reason }; a classificação por memória de GPU usa o MemAvailable do sistema

journal.cli.install.fit.gpu.cuda.ok.unified.cpu = mecanismo CUDA selecionado: { $reason }; a classificação por memória de GPU usa o MemAvailable do sistema; um modelo roda na sua GPU; a transcrição roda na sua CPU neste computador

journal.cli.install.fit.gpu.cuda.probe.unavailable = sondagem de GPU NVIDIA indisponível; o mecanismo escolhido é { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar = a GPU { $name } tem { $available } GB; os modelos locais incluídos precisam de pelo menos 6 GB; o mecanismo escolhido é { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar.cpu = a GPU { $name } tem { $available } GB; os modelos locais incluídos precisam de pelo menos 6 GB; o mecanismo escolhido é { $backend }: { $reason }; um modelo roda na sua GPU; a transcrição roda na sua CPU neste computador

journal.cli.install.fit.gpu.vulkan.eligible = GPU Vulkan selecionada: { $name }; o mecanismo escolhido é { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.eligible.cpu = GPU Vulkan selecionada: { $name }; o mecanismo escolhido é { $backend }: { $reason }; um modelo roda na sua GPU; a transcrição roda na sua CPU neste computador

journal.cli.install.fit.gpu.vulkan.memory.unknown = não foi possível ler a memória de GPU; o mecanismo escolhido é { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.no.hardware = nenhuma GPU Vulkan de hardware selecionada; o mecanismo escolhido é { $backend }: { $reason }

journal.cli.install.fit.gpu.vulkan.probe.incomplete = a sondagem de GPU Vulkan não terminou; o mecanismo escolhido é { $backend }: { $reason }

journal.cli.install.fit.header = verificação de requisitos de { $artifact }: { $overall }

journal.cli.install.fit.platform.embedded.blocked = o app do diário não oferece este ambiente de execução local

journal.cli.install.fit.platform.embedded.ok = o ambiente de execução local está incluído no app do diário

journal.cli.install.fit.platform.llama.blocked = Nenhum artefato fixado do llama-server para a plataforma { $key }

journal.cli.install.fit.platform.llama.ok = artefato fixado do llama-server disponível para { $key }

journal.cli.install.fit.platform.mlx.blocked = MLX exige macos em Apple silicon; recebido { $os }/{ $arch }

journal.cli.install.fit.platform.mlx.ok = o ambiente de execução MLX vem com o diário

journal.cli.install.fit.platform.parakeet.ok = modelo de fala parakeet.cpp fixado disponível para { $key }

journal.cli.install.fit.platform.rfdetr.blocked = rf-detr.cpp exige darwin/arm64, linux/x86_64 ou linux/arm64; recebido { $os }/{ $arch }

journal.cli.install.fit.platform.rfdetr.ok = artefatos fixados do rf-detr.cpp disponíveis para { $key }

journal.cli.install.fit.platform.rfdetr.windows.ok = a carga assinada do pacote rf-detr.cpp é aceita em { $os }/{ $arch }

journal.cli.install.fit.platform.windows.llama.blocked = llama-server exige uma arquitetura windows compatível; recebido { $os }/{ $arch }

journal.cli.install.fit.platform.windows.llama.ok = a carga assinada do pacote llama-server é aceita em windows/{ $arch }

journal.cli.install.fit.ram.insufficient = RAM insuficiente para { $model } (são necessários { $required } GB disponíveis, há { $available } GB disponíveis)

journal.cli.install.fit.ram.ok = { $available } GB de memória disponível atendem ao requisito de { $required } GB de { $model }

journal.cli.install.fit.ram.unknown = não foi possível verificar a memória disponível para { $model }

journal.cli.install.fit.row = [{ $severity }] { $name }: { $detail }

journal.cli.install.fit.severity.blocked = bloqueado

journal.cli.install.fit.severity.ok = ok

journal.cli.install.fit.severity.unknown = desconhecido

journal.cli.install.fit.severity.warning = aviso

journal.cli.install.hardware.apple.memory = o pensamento local precisa de pelo menos { $minimum } de memória

journal.cli.install.hardware.memory.minimum = { $available_bytes ->
    [one] { $vram } local do dispositivo abaixo do mínimo de { $minimum }: { $available_bytes } byte
    [many] { $vram } local do dispositivo abaixo do mínimo de { $minimum }: { $available_bytes } de bytes
   *[other] { $vram } local do dispositivo abaixo do mínimo de { $minimum }: { $available_bytes } bytes
}

journal.cli.install.hardware.memory.unknown = a sondagem { $vulkan } não informou a memória

journal.cli.install.hardware.no.hardware = nenhuma GPU { $vulkan } de hardware encontrada

journal.cli.install.hardware.probe.required = é necessário observar a GPU { $vulkan } no Windows

journal.cli.install.lease.held = a trava de instalação de { $provider } está em uso

journal.cli.install.lease.regular = a trava de instalação não é um arquivo comum

journal.cli.install.member.cuda.arch = arquitetura cuda não aceita { $arch }

journal.cli.install.member.cuda.arch.key = chave de arquitetura cuda não aceita { $artifact_key }

journal.cli.install.member.cuda.missing = membro cuda obrigatório ausente: { $name }

journal.cli.install.member.cuda.regular = o membro cuda obrigatório não é um arquivo comum: { $name }

journal.cli.install.member.link.broken = link quebrado na cadeia de { $name }

journal.cli.install.member.link.cycle = ciclo de links detectado para { $name }

journal.cli.install.member.link.missing = membro de link obrigatório ausente: { $name }

journal.cli.install.member.link.read = não foi possível ler o link { $name }: { $error }

journal.cli.install.member.link.regular = o link { $name } não leva a um arquivo comum

journal.cli.install.member.link.target = o alvo do link { $name } não confere: esperado { $target }, recebido { $found }

journal.cli.install.member.link.type = o membro de link obrigatório não é um link simbólico: { $name }

journal.cli.install.member.link.unreadable = não foi possível ler um link na cadeia de { $name }

journal.cli.install.member.regular.missing = membro comum obrigatório ausente: { $name }

journal.cli.install.member.regular.type = o membro comum obrigatório não é um arquivo comum: { $name }

journal.cli.install.metal.platform = a inferência local com { $metal } não é aceita em { $key }

journal.cli.install.mlx.digest.read = { $function } falhou para { $file }: { $error }

journal.cli.install.mlx.directory.explicit = o diretório de modelo { $mlx } explícito não existe: { $path }

journal.cli.install.mlx.directory.invalid = o diretório do modelo não é um diretório: { $path }

journal.cli.install.mlx.directory.override = { $env } não existe: { $path }

journal.cli.install.mlx.directory.read = não foi possível ler o diretório do modelo: { $error }

journal.cli.install.mlx.directory.unset = { $env } não está definida ou não é um diretório

journal.cli.install.mlx.entry.read = falha ao ler a entrada: { $error }

journal.cli.install.mlx.file.digest = o sha256 não confere para { $file }: esperado { $expected }, recebido { $actual }

journal.cli.install.mlx.file.missing = arquivo obrigatório ausente: { $file }

journal.cli.install.mlx.file.regular = não é um arquivo comum: { $file }

journal.cli.install.mlx.file.size = o tamanho não confere para { $file }: esperado { $expected }, recebido { $actual }

journal.cli.install.mlx.helper.explicit = o auxiliar { $mlx } explícito não é válido ou não tem { $library }: { $path }

journal.cli.install.mlx.helper.invalid = o binário do auxiliar é inválido: { $path }

journal.cli.install.mlx.helper.missing = executável { $helper } com o pacote de recursos { $library } não encontrado

journal.cli.install.mlx.helper.override = { $env } não é válida ou não tem { $library }: { $path }

journal.cli.install.mlx.input.extra = entrada de modelo extra não verificada: { $file }

journal.cli.install.mlx.metadata.read = não foi possível ler os metadados de { $file }: { $error }

journal.cli.install.mlx.override.failed = falha na verificação da substituição de { $mlx }

journal.cli.install.mlx.pins.empty = lista de fixações vazia

journal.cli.install.mlx.pins.missing = nenhuma fixação fornecida

journal.cli.install.mlx.platform = { $mlx } exige { $os }

journal.cli.install.mlx.type.read = falha ao obter o tipo do arquivo: { $error }

journal.cli.install.pdfium.windows.executable.location = o executável do diário em execução não está no diretório bin do pacote: { $path }

journal.cli.install.pdfium.windows.executable.parent = o executável do diário em execução não tem um diretório que o contenha: { $path }

journal.cli.install.pdfium.windows.executable.read = não foi possível determinar o executável do diário em execução: { $error }

journal.cli.install.pdfium.windows.package.root = o diretório bin do pacote não tem raiz de pacote: { $path }

journal.cli.install.pdfium.windows.payload.refuses = a carga assinada do app de PDF recusa { $member }: { $error }

journal.cli.install.pdfium.windows.payload.verify = não foi possível verificar a carga assinada do app de PDF: { $error }

journal.cli.install.pdfium.windows.runtime = a verificação do pacote de PDF para Windows exige um ambiente de execução Windows

journal.cli.install.pin.missing = nenhuma fixação para { $key }

journal.cli.install.registry.artifact.ambiguous = o catálogo tem vários artefatos { $unit } correspondentes

journal.cli.install.registry.artifact.missing = o catálogo não tem nenhum artefato { $unit } correspondente

journal.cli.install.registry.platform = nenhum mapeamento de plataforma no catálogo para { $key }

journal.cli.install.rfdetr.asset.missing = recurso do rf-detr ausente: { $label }

journal.cli.install.rfdetr.binary.missing = O arquivo compactado extraído não continha { $binary }

journal.cli.install.rfdetr.bundled.missing = recurso do rf-detr incluído no pacote está ausente: { $filename }; reinstale o pacote do diário

journal.cli.install.rfdetr.contract.missing = contrato de entrega compilado do rf-detr ausente

journal.cli.install.rfdetr.contract.slot = o slot { $actual } do contrato de entrega compilado do rf-detr não corresponde a { $expected }

journal.cli.install.rfdetr.member.mismatch = o membro binário { $actual } do rf-detr não corresponde a { $expected }

journal.cli.install.rfdetr.member.outside = o binário do rf-detr estava fora da raiz de extração: { $error }

journal.cli.install.rfdetr.probe.failed = a sondagem do mecanismo rf-detr falhou: { $result }

journal.cli.install.rfdetr.sha256.mismatch = o sha256 não confere para { $label }

journal.cli.install.rfdetr.sidecar.invalid = arquivo acompanhante do rf-detr inválido: { $path }: { $error }

journal.cli.install.rfdetr.sidecar.mismatch = o arquivo acompanhante do rf-detr não corresponde aos artefatos fixados

journal.cli.install.rfdetr.sidecar.missing = arquivo acompanhante do rf-detr ausente: { $path }

journal.cli.install.rfdetr.size.mismatch = o tamanho não confere para { $label }: esperado { $expected }, recebido { $actual }

journal.cli.install.rfdetr.windows.detect.failed = falha no rfdetr-cli detect

journal.cli.install.rfdetr.windows.executable.location = o executável do diário em execução não está no diretório bin do pacote: { $path }

journal.cli.install.rfdetr.windows.executable.parent = o executável do diário em execução não tem um diretório que o contenha

journal.cli.install.rfdetr.windows.executable.read = não foi possível determinar o executável do diário em execução: { $error }

journal.cli.install.rfdetr.windows.package.root = o diretório bin do pacote não tem raiz de pacote

journal.cli.install.rfdetr.windows.result.limit = o resultado do RF-DETR excedeu o limite em bytes

journal.cli.install.rfdetr.windows.runtime = a verificação do pacote RF-DETR para Windows exige um ambiente de execução Windows

journal.cli.install.rfdetr.windows.verify.failed = falha na verificação do pacote RF-DETR para Windows: { $error }

journal.cli.install.runtime.unavailable = o app do diário não oferece este ambiente de execução local

journal.cli.install.speech.platform = { $program } não é aceito em { $os_name }/{ $arch }

journal.cli.install.staging.binary.parent = o binário não tem diretório pai

journal.cli.install.staging.bundle.occupied = o destino do pacote já existe: { $path }

journal.cli.install.staging.target.name = o alvo não tem nome de arquivo

journal.cli.install.staging.target.parent = o alvo não tem diretório pai

journal.cli.install.status.conflict.different.attempt.while.install.in.flight = conflito no estado da instalação: tentativa diferente durante uma instalação em andamento

journal.cli.install.status.conflict.illegal.install.status.transition = conflito no estado da instalação: transição de estado de instalação não permitida

journal.cli.install.status.conflict.install.attempt.id.changed = conflito no estado da instalação: o id da tentativa de instalação mudou

journal.cli.install.status.conflict.install.attempt.is.no.longer.in.flight = conflito no estado da instalação: a tentativa de instalação não está mais em andamento

journal.cli.install.status.conflict.install.progress.can.only.be.bumped.for = conflito no estado da instalação: o progresso da instalação só pode ser atualizado em estados em andamento

journal.cli.install.status.conflict.install.target.fingerprint.changed = conflito no estado da instalação: a impressão digital do alvo da instalação mudou

journal.cli.install.status.conflict.interrupted.attempt.id.does.not.match = conflito no estado da instalação: o id da tentativa interrompida não corresponde

journal.cli.install.status.conflict.interrupted.target.fingerprint.does.not.match = conflito no estado da instalação: a impressão digital do alvo interrompido não corresponde

journal.cli.install.status.conflict.new.in.flight.attempt.reused.attempt.id = conflito no estado da instalação: uma nova tentativa em andamento reutilizou o id de tentativa

journal.cli.install.status.conflict.non.idle.install.status.requires.attempt.id = conflito no estado da instalação: um estado de instalação que não está inativo exige um id de tentativa

journal.cli.install.status.conflict.only.in.flight.installs.can.be.interrupted = conflito no estado da instalação: só instalações em andamento podem ser interrompidas

journal.cli.install.status.conflict.stale.install.status.revision = conflito no estado da instalação: revisão do estado da instalação desatualizada

journal.cli.install.status.interrupted = o download foi interrompido

journal.cli.install.status.lock = erro na trava do estado: { $error }

journal.cli.install.status.malformed.file = estado de instalação malformado: { $path }

journal.cli.install.status.malformed.initial.install.attempt.state.must.be.in = estado de instalação malformado: o estado inicial da tentativa de instalação precisa ser em andamento

journal.cli.install.status.malformed.invalid.provider = estado de instalação malformado: estado inválido para { $provider }

journal.cli.install.status.malformed.owner.must.be.an.object.or.null = estado de instalação malformado: owner precisa ser um objeto ou null

journal.cli.install.status.malformed.providers = estado de instalação malformado: o estado de instalação do provedor precisa ser um destes: [{ $listed }]

journal.cli.install.status.malformed.state = estado de instalação malformado: estado de instalação desconhecido: { $state }

journal.cli.install.terminal.write = a instalação nativa falhou e não foi possível gravar o estado

journal.cli.install.windows.digest.absent = o manifesto da carga assinada não declara o digest de { $path }

journal.cli.install.windows.executable.location = o executável do diário em execução não está no diretório bin do pacote: { $path }

journal.cli.install.windows.executable.parent = o executável do diário em execução não tem um diretório que o contenha

journal.cli.install.windows.executable.read = não foi possível determinar o executável do diário em execução: { $error }

journal.cli.install.windows.package.root = o diretório bin do pacote não tem raiz de pacote

journal.cli.install.windows.package.runtime = a verificação do pacote de pensamento local para Windows exige um ambiente de execução Windows

journal.cli.install.windows.payload.bytes = bytes{ $line_break }  { $detail }

journal.cli.install.windows.payload.case.collision = case-collision{ $line_break }  { $detail }

journal.cli.install.windows.payload.digest = digest{ $line_break }  { $detail }

journal.cli.install.windows.payload.empty = empty{ $line_break }  { $detail }

journal.cli.install.windows.payload.lock.digest = cargo-lock-sha256{ $line_break }  { $detail }

journal.cli.install.windows.payload.manifest = manifest{ $line_break }  { $detail }

journal.cli.install.windows.payload.missing = missing{ $line_break }  { $detail }

journal.cli.install.windows.payload.missing.member = missing-member{ $line_break }  { $detail }

journal.cli.install.windows.payload.not.regular = not-regular{ $line_break }  { $detail }

journal.cli.install.windows.payload.reparse.or.symlink = reparse-or-symlink{ $line_break }  { $detail }

journal.cli.install.windows.payload.schema = schema{ $line_break }  { $detail }

journal.cli.install.windows.payload.signature = signature{ $line_break }  { $detail }

journal.cli.install.windows.payload.source.commit = source-commit{ $line_break }  { $detail }

journal.cli.install.windows.payload.target = target{ $line_break }  { $detail }

journal.cli.install.windows.payload.unexpected.member = unexpected-member{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsafe.path = unsafe-path{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsorted.or.duplicate = unsorted-or-duplicate{ $line_break }  { $detail }

journal.cli.install.windows.platform = plataforma Windows não aceita: { $key }

journal.cli.install.windows.target.different = o alvo da carga assinada difere de { $key }

journal.cli.install.windows.target.unsupported = o alvo da carga assinada não é aceito

journal.cli.journal.archive.argument = argumento inesperado

journal.cli.journal.archive.day.exclusive = não é possível combinar { $day_flag } com { $from_flag } ou { $to_flag }

journal.cli.journal.archive.day.invalid = { $token_day } precisa ser uma data { $token_yyyymmdd } real

journal.cli.journal.archive.day.required = { $day_flag } exige { $token_yyyymmdd }

journal.cli.journal.archive.encode.finish.body = finalização do corpo do arquivo compactado: { $detail }

journal.cli.journal.archive.encode.finish.finalize = conclusão do arquivo compactado: { $detail }

journal.cli.journal.archive.encode.member = gravação de { $member } no arquivo compactado: { $detail }

journal.cli.journal.archive.encode.metadata = metadado inválido do arquivo compactado { $field } { $value }: { $reason }

journal.cli.journal.archive.encode.source = origem do arquivo compactado: { $detail }

journal.cli.journal.archive.encode.write = gravação do arquivo compactado: { $detail }

journal.cli.journal.archive.encode.writer = processo de escrita do arquivo compactado inválido: { $reason }

journal.cli.journal.archive.export.help = Uso: { $syntax }{ $line_break }{ $line_break }criar um { $token_zip } do seu diário, incluindo configurações e credenciais.{ $line_break }os registros de processamento, índices e caches reconstruíveis, travas e arquivos temporários ficam de fora.{ $line_break }com um filtro de data, somente os dias selecionados são incluídos.

journal.cli.journal.archive.export.help.v2 = Uso: { $syntax }{ $line_break }{ $line_break }criar um { $token_zip } portátil do seu diário, incluindo configurações e credenciais.{ $line_break }os registros de processamento, índices de busca reconstruíveis, caches, arquivos de trava e arquivos temporários ficam de fora.{ $line_break }com { $flag_without_processed_media }, o áudio e o vídeo processados (inclusive áudio importado) ficam de fora, enquanto transcrições, resumos, fotos, importações que não são de mídia, originais de importação mantidos e mídia não processada ou com falha continuam incluídos.{ $line_break }com um filtro de data, somente os dias selecionados são incluídos (não as configurações, credenciais, entidades, facetas nem importações).

journal.cli.journal.archive.exports.unsafe = diretório de exportações não seguro: { $path }

journal.cli.journal.archive.fact.archive.output.contains.a.null.byte = a saída do arquivo compactado contém um byte nulo

journal.cli.journal.archive.fact.archive.output.ends.with.a.separator = a saída do arquivo compactado termina com um separador

journal.cli.journal.archive.fact.archive.output.has.no.file.name = a saída do arquivo compactado não tem nome de arquivo

journal.cli.journal.archive.fact.archive.output.has.no.parent = a saída do arquivo compactado não tem diretório pai

journal.cli.journal.archive.fact.archive.output.must.be.one.file.name = a saída do arquivo compactado precisa ser um único nome de arquivo

journal.cli.journal.archive.fact.archive.output.parent.is.missing.or.unsafe = diretório pai da saída do arquivo compactado ausente ou não seguro

journal.cli.journal.archive.fact.archive.output.path.is.not.valid.utf8 = o caminho da saída do arquivo compactado não é { $token_utf_8 } válido

journal.cli.journal.archive.fact.archive.output.uses.an.unsupported.prefix = a saída do arquivo compactado usa um prefixo não aceito

journal.cli.journal.archive.fact.archive.parent.component.is.invalid = um componente do caminho pai do arquivo compactado é inválido

journal.cli.journal.archive.fact.block.device = dispositivo de blocos

journal.cli.journal.archive.fact.character.device = dispositivo de caracteres

journal.cli.journal.archive.fact.could.not.determine.writer.position = não foi possível determinar a posição do processo de escrita

journal.cli.journal.archive.fact.could.not.read.writer.flags = não foi possível ler os indicadores do processo de escrita

journal.cli.journal.archive.fact.could.not.stat.writer = não foi possível obter informações do processo de escrita

journal.cli.journal.archive.fact.directory = diretório

journal.cli.journal.archive.fact.fifo = fifo

journal.cli.journal.archive.fact.filesystem.root.is.not.a.directory = a raiz do sistema de arquivos não é um diretório

journal.cli.journal.archive.fact.has.no.parent.directory = não tem diretório pai

journal.cli.journal.archive.fact.must.be.a.regular.file = precisa ser um arquivo comum

journal.cli.journal.archive.fact.must.be.empty = precisa estar vazio

journal.cli.journal.archive.fact.must.be.opened.for.writing = precisa ser aberto para gravação

journal.cli.journal.archive.fact.must.be.positioned.at.the.start = precisa estar posicionado no início

journal.cli.journal.archive.fact.must.be.valid.utf8 = precisa ser { $token_utf_8 } válido

journal.cli.journal.archive.fact.must.name.one.normal.file.leaf = precisa indicar um único nome de arquivo comum

journal.cli.journal.archive.fact.must.not.be.opened.in.append.mode = não pode ser aberto em modo de acréscimo

journal.cli.journal.archive.fact.must.resolve.to.an.absolute.path = precisa resultar em um caminho absoluto

journal.cli.journal.archive.fact.other = outro

journal.cli.journal.archive.fact.regular.file = arquivo comum

journal.cli.journal.archive.fact.relative.archive.output.requires.an.absolute.cwd = uma saída relativa do arquivo compactado exige um cwd absoluto

journal.cli.journal.archive.fact.socket = socket

journal.cli.journal.archive.fact.symlink = link simbólico

journal.cli.journal.archive.fact.utf8.member.path.exceeds.zip.u16.byte.limit = o caminho do membro em { $token_utf_8 } excede o limite em bytes { $token_u16 } do { $token_zip }

journal.cli.journal.archive.from.invalid = { $token_from } precisa ser uma data { $token_yyyymmdd } real

journal.cli.journal.archive.from.required = { $from_flag } exige { $token_yyyymmdd }

journal.cli.journal.archive.import.ambiguities = tipo divergente em { $token_entities_ambiguities_jsonl }

journal.cli.journal.archive.import.appeared = { $relative } apareceu enquanto a importação estava em execução

journal.cli.journal.archive.import.busy = a trava de mesclagem do arquivo compactado está ocupada em { $path }: { $detail }

journal.cli.journal.archive.import.cleanup = falha ao limpar a extração { $path }: { $detail }

journal.cli.journal.archive.import.compressed = { $count ->
    [one] o arquivo compactado { $path } tem { $bytes } byte; o máximo é { $maximum }
    [many] o arquivo compactado { $path } tem { $bytes } de bytes; o máximo é { $maximum }
   *[other] o arquivo compactado { $path } tem { $bytes } bytes; o máximo é { $maximum }
}

journal.cli.journal.archive.import.coordinate = coordenada de segmento planejada inválida

journal.cli.journal.archive.import.directory.remains = o diretório permanece

journal.cli.journal.archive.import.encrypted.extraction = item criptografado no arquivo compactado durante a extração: { $entry }

journal.cli.journal.archive.import.encrypted.validation = item criptografado no arquivo compactado durante a validação: { $entry }

journal.cli.journal.archive.import.entity = falha ao mesclar a entidade { $entity_id }: { $detail }

journal.cli.journal.archive.import.expanded = { $count ->
    [one] o arquivo compactado se expande para { $bytes } byte; o máximo é { $maximum }
    [many] o arquivo compactado se expande para { $bytes } de bytes; o máximo é { $maximum }
   *[other] o arquivo compactado se expande para { $bytes } bytes; o máximo é { $maximum }
}

journal.cli.journal.archive.import.extract = falha ao extrair { $archive } para { $dir }: { $detail }

journal.cli.journal.archive.import.facet = falha ao mesclar a faceta { $facet }: { $detail }

journal.cli.journal.archive.import.handling = ao processar { $path }: { $detail }

journal.cli.journal.archive.import.hidden.archive = não é possível ler os dias ocultos de dados do corpo neste arquivo compactado, por isso ele não pode ser importado

journal.cli.journal.archive.import.hidden.details = { $detail }; { $warning }

journal.cli.journal.archive.import.hidden.target = este diário não consegue ler quais dias de dados do corpo você ocultou, então não pode importar este arquivo compactado

journal.cli.journal.archive.import.hidden.warning = { $days ->
    [one] { $days } dia de dados do corpo estava oculto no arquivo compactado, por isso também fica oculto neste diário; você pode mostrá-lo de novo na página do corpo.
    [many] { $days } de dias de dados do corpo estavam ocultos no arquivo compactado, por isso também ficam ocultos neste diário; você pode mostrá-los de novo na página do corpo.
   *[other] { $days } dias de dados do corpo estavam ocultos no arquivo compactado, por isso também ficam ocultos neste diário; você pode mostrá-los de novo na página do corpo.
}

journal.cli.journal.archive.import.invalid = arquivo compactado inválido { $path }: { $detail }

journal.cli.journal.archive.import.kind = tipo divergente em { $relative }

journal.cli.journal.archive.import.legacy = um arquivo compactado { $token_tgz } ou { $token_tar_gz } não é aceito. se for um arquivo de transferência antigo, exporte aquele dia novamente como { $token_zip } a partir do diário de onde ele veio e mescle-o, ou mescle este arquivo em um diário novo e vazio em uma versão { $token_2_x } anterior, exporte esse diário como { $token_zip } e mescle esse { $token_zip } no seu diário

journal.cli.journal.archive.import.lock = falha na trava de mesclagem do arquivo compactado em { $path }: { $detail }

journal.cli.journal.archive.import.log = falha ao gravar o registro de decisões em { $path }: { $detail }

journal.cli.journal.archive.import.magic = número mágico de arquivo compactado não reconhecido

journal.cli.journal.archive.import.marker = o conteúdo do arquivo compactado está no diário, mas a atualização posterior dos registros do diário falhou: { $detail }

journal.cli.journal.archive.import.marker.day = { $day }: { $detail }

journal.cli.journal.archive.import.merge = falha ao mesclar a importação em { $path }: { $detail }

journal.cli.journal.archive.import.missing = arquivo compactado não encontrado: { $path }

journal.cli.journal.archive.import.name = nome do caminho ausente ou não { $token_utf_8 }

journal.cli.journal.archive.import.owner = aguarde quem detém a trava, ou examine/remova apenas os metadados de detentor comprovadamente desatualizados em { $path }

journal.cli.journal.archive.import.path.encoding = { $path } não é { $token_utf_8 }

journal.cli.journal.archive.import.path.outside = { $path } está fora do diário

journal.cli.journal.archive.import.publish = a mesclagem do arquivo compactado não terminou: { $detail }

journal.cli.journal.archive.import.redirect.entity = este diário mesclou '{ $source_id }' em '{ $survivor }', e mesclagens não podem ser desfeitas, por isso este arquivo compactado não pode ser importado

journal.cli.journal.archive.import.redirect.facet = este diário tinha uma faceta chamada '{ $facet }' que foi mesclada a outra ou renomeada para outra, e esse nome agora leva até ela, por isso este arquivo compactado não pode ser importado

journal.cli.journal.archive.import.segment = falha ao mesclar o segmento em { $path }: { $detail }

journal.cli.journal.archive.import.segment.appeared = um segmento apareceu no diário enquanto a importação estava em execução

journal.cli.journal.archive.import.segment.changed = um segmento mudou enquanto a importação estava em execução

journal.cli.journal.archive.import.segment.symlink = há um link simbólico no segmento

journal.cli.journal.archive.import.space = espaço livre insuficiente em { $path }: { $available } disponível, { $required } necessário

journal.cli.journal.archive.import.stage = falha na gravação de preparação em { $path }: { $detail }

journal.cli.journal.archive.import.stage.changed = o diretório pai da preparação do arquivo compactado mudou

journal.cli.journal.archive.import.stopped = importação interrompida

journal.cli.journal.archive.import.symlink = link simbólico

journal.cli.journal.archive.import.traversal = caminho absoluto ou com travessia

journal.cli.journal.archive.import.unambiguous = o arquivo compactado não tem uma raiz de diário sem ambiguidade

journal.cli.journal.archive.import.undo = { $detail }; reversão incompleta: { $failures }

journal.cli.journal.archive.import.undo.coordinate = coordenada { $relative }: { $detail }

journal.cli.journal.archive.import.undo.restore = restaurar { $relative }: { $detail }

journal.cli.journal.archive.import.undo.rewrite = reescrever o mapa de identidades: { $detail }

journal.cli.journal.archive.import.undo.unlink = remover { $relative }: { $detail }

journal.cli.journal.archive.import.unimplemented = import-sources: não implementado: { $module }

journal.cli.journal.archive.import.unsafe.extraction = item não seguro no arquivo compactado durante a extração: { $entry }: { $detail }

journal.cli.journal.archive.import.unsafe.validation = item não seguro no arquivo compactado durante a validação: { $entry }: { $detail }

journal.cli.journal.archive.incomplete = { $committed } confirmados, { $skipped } ignorados, { $failed } com falha

journal.cli.journal.archive.ios = indisponível no { $token_ios }

journal.cli.journal.archive.merge.help = Uso: { $syntax }

journal.cli.journal.archive.metadata.reason.invalid.calendar.date.or.time = data ou hora de calendário inválida

journal.cli.journal.archive.metadata.reason.invalid.day = dia inválido

journal.cli.journal.archive.metadata.reason.invalid.hour = hora inválida

journal.cli.journal.archive.metadata.reason.invalid.minute = minuto inválido

journal.cli.journal.archive.metadata.reason.invalid.month = mês inválido

journal.cli.journal.archive.metadata.reason.invalid.second = segundo inválido

journal.cli.journal.archive.metadata.reason.must.contain.digits.in.numeric.positions = precisa conter dígitos nas posições numéricas

journal.cli.journal.archive.metadata.reason.must.not.be.empty = não pode estar vazio

journal.cli.journal.archive.metadata.reason.must.not.contain.ascii.control.characters = não pode conter caracteres de controle ASCII

journal.cli.journal.archive.metadata.reason.must.use.yyyy.mm.ddthh.mm.ssz = precisa usar o formato YYYY-MM-DDTHH:MM:SSZ

journal.cli.journal.archive.metadata.reason.second.must.be.in.seconds = o segundo precisa estar em 0..=59

journal.cli.journal.archive.metadata.reason.year.must.be.in.years = o ano precisa estar em 1980..=2107

journal.cli.journal.archive.negative.identity = a identidade da origem é negativa

journal.cli.journal.archive.negative.size = o tamanho do arquivo comum é negativo

journal.cli.journal.archive.offload.degraded = aviso: não foi possível ler todo o registro do que a liberação de espaço de mídia moveu. algumas gravações mais antigas podem estar só no seu backup e não estar neste { $token_zip }. mantenha seu backup e procure ajuda antes de aposentar este diário.

journal.cli.journal.archive.offload.note = { $days ->
        [one] nota: { $days } dia ({ $size }) de gravações mais antigas foi movido para seu backup e não está neste { $token_zip }. abra a página de backup no seu diário para verificar ou restaurar.
        [many] nota: { $days } de dias ({ $size }) de gravações mais antigas foram movidos para seu backup e não estão neste { $token_zip }. abra a página de backup no seu diário para verificar ou restaurar.
       *[other] nota: { $days } dias ({ $size }) de gravações mais antigas foram movidos para seu backup e não estão neste { $token_zip }. abra a página de backup no seu diário para verificar ou restaurar.
    }

journal.cli.journal.archive.omitted.media = { $files ->
    [one] { $size } de áudio e vídeo processados ficaram de fora ({ $files } arquivo)
    [many] { $size } de áudio e vídeo processados ficaram de fora ({ $files } de arquivos)
   *[other] { $size } de áudio e vídeo processados ficaram de fora ({ $files } arquivos)
}

journal.cli.journal.archive.out.required = { $out_flag } exige { $token_path }

journal.cli.journal.archive.output.parent = a saída do arquivo compactado não tem diretório pai

journal.cli.journal.archive.output.tree = a saída está dentro da árvore { $family } exportada

journal.cli.journal.archive.preview = Mesclagem do arquivo compactado (dias: { $days }): 0 confirmados, { $skipped } ignorados, 0 com falha.

journal.cli.journal.archive.publish.cleanup = limpar arquivo temporário do arquivo compactado: { $detail }

journal.cli.journal.archive.publish.createtemp = criar arquivo temporário do arquivo compactado: { $detail }

journal.cli.journal.archive.publish.publish = salvar o arquivo compactado no destino: { $detail }

journal.cli.journal.archive.publish.syncdirectory = sincronizar diretório do arquivo compactado: { $detail }

journal.cli.journal.archive.publish.synctemp = sincronizar arquivo temporário do arquivo compactado: { $detail }

journal.cli.journal.archive.range = { $from_flag } não pode ser posterior a { $to_flag }

journal.cli.journal.archive.root.name = a raiz do diário não tem nome de arquivo

journal.cli.journal.archive.root.parent = a raiz do diário não tem diretório pai

journal.cli.journal.archive.scratch.name = não foi possível reservar um arquivo temporário exclusivo para o arquivo compactado

journal.cli.journal.archive.skipped = { $token_solstone_journal_archive_export }: entradas de primeiro nível ignoradas: { $skipped }

journal.cli.journal.archive.skipped.symlinks = { $count ->
    [one] nota: { $count } link simbólico ignorado ({ $paths }); as exportações não seguem links simbólicos.
    [many] nota: { $count } de links simbólicos ignorados ({ $paths }); as exportações não seguem links simbólicos.
   *[other] nota: { $count } links simbólicos ignorados ({ $paths }); as exportações não seguem links simbólicos.
}

journal.cli.journal.archive.skipped.symlinks.more = { $more ->
    [one] nota: { $count } links simbólicos ignorados ({ $paths } e mais { $more }); as exportações não seguem links simbólicos.
    [many] nota: { $count } links simbólicos ignorados ({ $paths } e mais { $more }); as exportações não seguem links simbólicos.
   *[other] nota: { $count } links simbólicos ignorados ({ $paths } e mais { $more }); as exportações não seguem links simbólicos.
}

journal.cli.journal.archive.source.budget = raiz do diário não aceita { $path }: a origem do arquivo compactado excede o limite de contagem aceito

journal.cli.journal.archive.source.changed = a origem do diário mudou em { $member }

journal.cli.journal.archive.source.io.list.journal.directory = listar o diretório do diário: { $detail }

journal.cli.journal.archive.source.io.list.journal.directory.member = listar o diretório do diário { $member }: { $detail }

journal.cli.journal.archive.source.io.member = { $operation } { $member }: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing = abrir o diretório do diário para listagem: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing.member = abrir o diretório do diário para listagem { $member }: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.member = abrir o diretório do diário { $member }: { $detail }

journal.cli.journal.archive.source.io.open.journal.file = abrir arquivo do diário: { $detail }

journal.cli.journal.archive.source.io.open.journal.file.member = abrir arquivo do diário { $member }: { $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root = abrir a raiz retida do diário: { $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root.member = abrir a raiz retida do diário { $member }: { $detail }

journal.cli.journal.archive.source.io.read.inventoried.file = ler arquivo inventariado: { $detail }

journal.cli.journal.archive.source.io.read.inventoried.file.member = ler arquivo inventariado { $member }: { $detail }

journal.cli.journal.archive.source.io.read.regular.file.size = ler o tamanho do arquivo comum: { $detail }

journal.cli.journal.archive.source.io.read.regular.file.size.member = ler o tamanho do arquivo comum { $member }: { $detail }

journal.cli.journal.archive.source.io.read.source.file.identity.member = ler a identidade do arquivo de origem { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory = obter informações do diretório inventariado: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory.member = obter informações do diretório inventariado { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file = obter informações do arquivo inventariado: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file.member = obter informações do arquivo inventariado { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.journal.entry = obter informações da entrada do diário: { $detail }

journal.cli.journal.archive.source.io.stat.journal.entry.member = obter informações da entrada do diário { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory = obter informações do diretório inventariado aberto: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory.member = obter informações do diretório inventariado aberto { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file = obter informações do arquivo inventariado aberto: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file.member = obter informações do arquivo inventariado aberto { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory = obter informações do diretório do diário aberto: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory.member = obter informações do diretório do diário aberto { $member }: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file = obter informações do arquivo do diário aberto: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file.member = obter informações do arquivo do diário aberto { $member }: { $detail }

journal.cli.journal.archive.source.missing = { $token_source } não existe: { $path }

journal.cli.journal.archive.source.regular = { $token_source } precisa ser um arquivo comum

journal.cli.journal.archive.source.required = { $token_source } é obrigatório

journal.cli.journal.archive.source.unsafe = entrada não segura do diário { $member }: { $kind }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness = ativar o acompanhamento recursivo de nomes: { $detail }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness.member = ativar o acompanhamento recursivo de nomes { $member }: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root = tomar emprestada a raiz do diário admitida: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.member = tomar emprestada a raiz do diário admitida { $member }: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch = tomar emprestado o acompanhamento de nomes da raiz do diário admitida: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch.member = tomar emprestado o acompanhamento de nomes da raiz do diário admitida { $member }: { $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness = cancelar o acompanhamento recursivo de nomes: { $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness.member = cancelar o acompanhamento recursivo de nomes { $member }: { $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness = verificar o acompanhamento recursivo de nomes: { $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness.member = verificar o acompanhamento recursivo de nomes { $member }: { $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event = criar o evento do acompanhamento recursivo de nomes: { $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event.member = criar o evento do acompanhamento recursivo de nomes { $member }: { $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness = esvaziar a fila do acompanhamento recursivo de nomes: { $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness.member = esvaziar a fila do acompanhamento recursivo de nomes { $member }: { $detail }

journal.cli.journal.archive.source.windows.list.retained.directory = listar o diretório retido: { $detail }

journal.cli.journal.archive.source.windows.list.retained.directory.member = listar o diretório retido { $member }: { $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry = abrir a entrada relativa retida: { $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry.member = abrir a entrada relativa retida { $member }: { $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing = interpretar a listagem do diretório retido: { $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing.member = interpretar a listagem do diretório retido { $member }: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes = consultar os atributos da entrada retida: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes.member = consultar os atributos da entrada retida { $member }: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity = consultar a identidade da entrada retida: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity.member = consultar a identidade da entrada retida { $member }: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata = consultar os metadados da entrada retida: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata.member = consultar os metadados da entrada retida { $member }: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type = consultar o tipo da entrada retida: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type.member = consultar o tipo da entrada retida { $member }: { $detail }

journal.cli.journal.archive.source.windows.read.observed.file = ler o arquivo observado: { $detail }

journal.cli.journal.archive.source.windows.read.observed.file.member = ler o arquivo observado { $member }: { $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity = verificar de novo a identidade do diretório relativo retido: { $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity.member = verificar de novo a identidade do diretório relativo retido { $member }: { $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer = dimensionar o buffer de leitura verificada: { $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer.member = dimensionar o buffer de leitura verificada { $member }: { $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open = rastrear a abertura da listagem do diretório relativo retido: { $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open.member = rastrear a abertura da listagem do diretório relativo retido { $member }: { $detail }

journal.cli.journal.archive.source.windows.unsupported.arm.recursive.namespace.witness = raiz do diário não aceita { $path }: ativar o acompanhamento recursivo de nomes

journal.cli.journal.archive.source.windows.unsupported.cancel.recursive.namespace.witness = raiz do diário não aceita { $path }: cancelar o acompanhamento recursivo de nomes

journal.cli.journal.archive.source.windows.unsupported.check.recursive.namespace.witness = raiz do diário não aceita { $path }: verificar o acompanhamento recursivo de nomes

journal.cli.journal.archive.source.windows.unsupported.drain.recursive.namespace.witness = raiz do diário não aceita { $path }: esvaziar a fila do acompanhamento recursivo de nomes

journal.cli.journal.archive.source.windows.unsupported.wait.for.recursive.namespace.witness = raiz do diário não aceita { $path }: esperar o acompanhamento recursivo de nomes

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness = esperar o acompanhamento recursivo de nomes: { $detail }

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness.member = esperar o acompanhamento recursivo de nomes { $member }: { $detail }

journal.cli.journal.archive.space.overflow = estouro do cálculo do espaço em disco disponível

journal.cli.journal.archive.space.platform = esta plataforma não aceita o exame do espaço em disco

journal.cli.journal.archive.summary = Mesclagem do arquivo compactado: { $committed } confirmados, { $skipped } ignorados, { $failed } com falha.

journal.cli.journal.archive.target.changed = a rota de saída do arquivo compactado mudou durante a exportação: { $path }

journal.cli.journal.archive.target.collision = a saída do arquivo compactado já existe: { $path }

journal.cli.journal.archive.target.invalid = saída inválida do arquivo compactado { $path }: { $reason }

journal.cli.journal.archive.target.io = { $operation } falhou em { $path }: { $detail }

journal.cli.journal.archive.target.io.open.archive.output.filesystem.root = falha ao abrir a raiz do sistema de arquivos da saída do arquivo compactado em { $path }: { $detail }

journal.cli.journal.archive.target.io.open.archive.output.parent = falha ao abrir o diretório pai da saída do arquivo compactado em { $path }: { $detail }

journal.cli.journal.archive.target.io.retain.admitted.archive.output.parent = falha ao reter o diretório pai admitido da saída do arquivo compactado em { $path }: { $detail }

journal.cli.journal.archive.target.io.revalidate.admitted.archive.output.parent = falha ao revalidar o diretório pai admitido da saída do arquivo compactado em { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.admitted.archive.output.parent = falha ao obter informações do diretório pai admitido da saída do arquivo compactado em { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.filesystem.root = falha ao obter informações da raiz do sistema de arquivos da saída do arquivo compactado em { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.final.name = falha ao obter informações do nome final da saída do arquivo compactado em { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.parent = falha ao obter informações do diretório pai da saída do arquivo compactado em { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.opened.archive.output.parent = falha ao obter informações do diretório pai aberto da saída do arquivo compactado em { $path }: { $detail }

journal.cli.journal.archive.target.io.stat.retained.archive.output.parent = falha ao obter informações do diretório pai retido da saída do arquivo compactado em { $path }: { $detail }

journal.cli.journal.archive.target.unsafe = a saída do arquivo compactado é um { $kind } não seguro: { $path }

journal.cli.journal.archive.target.windows.changed = a saída do arquivo compactado mudou: { $path }

journal.cli.journal.archive.target.windows.io = saída do arquivo compactado { $path }: { $detail }

journal.cli.journal.archive.target.windows.unsafe = saída não segura do arquivo compactado { $path }: { $reason }

journal.cli.journal.archive.temp.name = não foi possível reservar um nome temporário único para o arquivo compactado

journal.cli.journal.archive.to.invalid = { $token_to } precisa ser uma data { $token_yyyymmdd } real

journal.cli.journal.archive.to.required = { $to_flag } exige { $token_yyyymmdd }

journal.cli.journal.archive.zero.write = o processo de escrita do arquivo compactado retornou zero bytes em uma gravação não vazia

journal.cli.journal.facet.argument.ios = indisponível no { $platform }

journal.cli.journal.facet.argument.unexpected = argumento inesperado

journal.cli.journal.facet.content.unsafe = conteúdo de faceta não seguro: { $path }

journal.cli.journal.facet.doctor.adopted.heading = Facetas órfãs adotadas

journal.cli.journal.facet.doctor.adoption.failed = { $destination } (falha na adoção: { $error })

journal.cli.journal.facet.doctor.adoption.unmerged = { $folders_remaining ->
    [one] { $destination } (falha na adoção: { $error }; a pasta { $unmerged } não foi mesclada)
    [many] { $destination } (falha na adoção: { $error }; as pastas { $unmerged } não foram mescladas)
   *[other] { $destination } (falha na adoção: { $error }; as pastas { $unmerged } não foram mescladas)
}

journal.cli.journal.facet.doctor.argument.merge = { $merge_flag } exige { $adopt_flag }

journal.cli.journal.facet.doctor.collision.heading = Colisões de arquivos comuns

journal.cli.journal.facet.doctor.empty = Nada a relatar.

journal.cli.journal.facet.doctor.failed.heading = Facetas órfãs com falha

journal.cli.journal.facet.doctor.fix.ios = { $fix_flag } está indisponível no { $platform }

journal.cli.journal.facet.doctor.folders.hidden = Pastas cujos nomes começam com ponto nunca são facetas, por isso estas declarações de faceta são ignoradas: { $folders }

journal.cli.journal.facet.doctor.group.ambiguous = { $members }: nome parecido com { $facets }; renomeie a pasta para coincidir com um deles e execute com { $adopt_flag } { $merge_flag }

journal.cli.journal.facet.doctor.group.damaged = { $members }: nome parecido com { $facets }, cujo { $declaration } precisa de reparo primeiro

journal.cli.journal.facet.doctor.help = Uso: { $syntax }{ $line_break }{ $retire_syntax }

journal.cli.journal.facet.doctor.history.failed = falha na análise do registro de ações: { $error }

journal.cli.journal.facet.doctor.history.merged = { $name } foi mesclada a { $destination }

journal.cli.journal.facet.doctor.history.recorded = Nomes de facetas aposentadas anotados a partir dos registros de ações:

journal.cli.journal.facet.doctor.history.renamed = { $name } foi renomeada para { $destination }

journal.cli.journal.facet.doctor.history.reused = Estas facetas foram renomeadas ou mescladas antes, e os nomes delas foram depois dados a uma faceta nova, por isso não é possível distinguir o material antigo que os cita. Nada foi alterado: { $names }

journal.cli.journal.facet.doctor.history.unknown = Os registros de ações mencionam estes nomes, mas não para onde foram: { $names }. Se algum material ainda cita um deles, registre-o com { $retire_arguments } ou { $deleted_flag }.

journal.cli.journal.facet.doctor.history.unrecorded = Nomes de facetas que os registros de ações mostram como aposentados, mas que não estão registrados (execute com { $fix_flag } para registrá-los):

journal.cli.journal.facet.doctor.leftovers.failed = não foi possível ler as sobras da mesclagem: { $error }

journal.cli.journal.facet.doctor.leftovers.kept = Pastas que sobraram de uma mesclagem de facetas e podem guardar a única cópia de alguns arquivos. Não as exclua; execute com { $fix_flag } para movê-las para a lixeira: { $folders }

journal.cli.journal.facet.doctor.leftovers.moved = As pastas que sobraram de uma mesclagem de facetas foram movidas para a lixeira, do jeito que estavam: { $folders }

journal.cli.journal.facet.doctor.leftovers.safe = Pastas que sobraram de uma mesclagem de facetas interrompida, seguras para excluir quando nenhuma mesclagem estiver em execução: { $folders }

journal.cli.journal.facet.doctor.link.duplicate.open = { $facet }: a entidade '{ $id }' está associada em mais de uma pasta ({ $folders })

journal.cli.journal.facet.doctor.link.duplicate.repaired = { $facet }: a entidade '{ $id }' estava associada em mais de uma pasta ({ $folders })

journal.cli.journal.facet.doctor.link.merged.open = { $folder_count ->
    [one] { $facet }: a entidade '{ $id }' foi mesclada a '{ $successor }', e a pasta { $folders } ainda a associa
    [many] { $facet }: a entidade '{ $id }' foi mesclada a '{ $successor }', e as pastas { $folders } ainda a associam
   *[other] { $facet }: a entidade '{ $id }' foi mesclada a '{ $successor }', e as pastas { $folders } ainda a associam
}

journal.cli.journal.facet.doctor.link.merged.repaired = { $folder_count ->
    [one] { $facet }: a entidade '{ $id }' foi mesclada a '{ $successor }', e a pasta { $folders } a associava
    [many] { $facet }: a entidade '{ $id }' foi mesclada a '{ $successor }', e as pastas { $folders } a associavam
   *[other] { $facet }: a entidade '{ $id }' foi mesclada a '{ $successor }', e as pastas { $folders } a associavam
}

journal.cli.journal.facet.doctor.link.misnamed.open = { $facet }: a entidade '{ $id }' está associada pela pasta { $folders }, e não por uma pasta chamada '{ $id }'

journal.cli.journal.facet.doctor.link.misnamed.repaired = { $facet }: a entidade '{ $id }' estava associada pela pasta { $folders }, e não por uma pasta chamada '{ $id }'

journal.cli.journal.facet.doctor.link.unreadable = { $facet }: a pasta { $folders } tem uma associação que não pode ser lida nem usada

journal.cli.journal.facet.doctor.link.unreadable.check = { $facet }: a pasta { $folders } tem uma associação que não pode ser lida nem usada; { $fix_flag } a deixa como está

journal.cli.journal.facet.doctor.link.unreadable.undecided = { $facet }: a pasta { $folders } tem uma associação que não pode ser lida nem usada ({ $fix_flag } não consegue saber qual entidade ela associa, por isso a deixa)

journal.cli.journal.facet.doctor.links.check = Associações de entidades a reparar (execute com { $fix_flag } para reparar as que puderem ser reparadas):

journal.cli.journal.facet.doctor.links.check.failed = falha na verificação das associações de entidades: { $error }

journal.cli.journal.facet.doctor.links.left = Associações de entidades deixadas como estão:

journal.cli.journal.facet.doctor.links.repair.failed = falha no reparo das associações de entidades: { $error }

journal.cli.journal.facet.doctor.links.repaired = Associações de entidades reparadas:

journal.cli.journal.facet.doctor.links.rescan = Execute '{ $rescan_command }' para atualizar o índice.

journal.cli.journal.facet.doctor.lock.failed = não foi possível obter a trava da faceta: { $error }

journal.cli.journal.facet.doctor.maintenance.heading = Falhas de manutenção de mesclagens confirmadas

journal.cli.journal.facet.doctor.merge.collision = { $source } -> { $destination }: { $path } (mantido: { $retained })

journal.cli.journal.facet.doctor.merge.failed = { $source } -> { $destination } (a mesclagem falhou antes da confirmação: { $error })

journal.cli.journal.facet.doctor.merge.ios = mesclagem de facetas indisponível no { $platform }

journal.cli.journal.facet.doctor.merged.heading = Facetas órfãs mescladas

journal.cli.journal.facet.doctor.merged.none = Nenhuma faceta órfã foi registrada nem mesclada.

journal.cli.journal.facet.doctor.merges.incomplete = uma ou mais mesclagens de facetas órfãs foram confirmadas com falhas de manutenção

journal.cli.journal.facet.doctor.orphans.count = { $count ->
    [one] { $count } faceta órfã encontrada. Execute com { $adopt_flag } para registrá-la.
    [many] { $count } de facetas órfãs encontradas. Execute com { $adopt_flag } para registrá-las.
   *[other] { $count } facetas órfãs encontradas. Execute com { $adopt_flag } para registrá-las.
}

journal.cli.journal.facet.doctor.orphans.heading = Facetas órfãs:

journal.cli.journal.facet.doctor.orphans.held = Os registros de ações mostram que estes nomes de facetas foram aposentados, por isso as pastas deles não são registradas; execute com { $fix_flag } para anotá-los: { $folders }

journal.cli.journal.facet.doctor.orphans.none = Nenhuma faceta órfã encontrada.

journal.cli.journal.facet.doctor.orphans.retired = Estas pastas têm conteúdo sob nomes de facetas que foram mescladas a outra ou renomeadas para outra, por isso não são registradas como facetas; os arquivos delas ficam onde estão: { $folders }

journal.cli.journal.facet.doctor.queue.failed = o reparo terminou, mas não foi possível colocar a atualização da busca na fila: { $error }

journal.cli.journal.facet.doctor.reference = - { $name }: { $count } ({ $first } a { $last })

journal.cli.journal.facet.doctor.references.command = Para tornar uma delas acessível de novo, execute: { $retire_command }

journal.cli.journal.facet.doctor.references.failed = falha na análise de referências: { $error }

journal.cli.journal.facet.doctor.references.missing = Há segmentos que citam estas facetas, que não existem nem estão registradas como aposentadas. Agentes limitados a facetas escolhidas não conseguem ver esse material; os demais conseguem:

journal.cli.journal.facet.doctor.registered.none = Nenhuma faceta órfã foi registrada.

journal.cli.journal.facet.doctor.registration.failed = { $slug } foi registrada, mas não foi possível gravar o registro dela: { $error }

journal.cli.journal.facet.doctor.repair.failed = não foi possível reparar os nomes de facetas aposentadas: { $error }

journal.cli.journal.facet.doctor.repaired.count = { $repaired ->
    [one] { $repaired } faceta órfã reparada. a busca está se atualizando.
    [many] { $repaired } de facetas órfãs reparadas. a busca está se atualizando.
   *[other] { $repaired } facetas órfãs reparadas. a busca está se atualizando.
}

journal.cli.journal.facet.doctor.repaired.heading = Facetas órfãs reparadas:

journal.cli.journal.facet.doctor.repairs.failed = um ou mais reparos de facetas órfãs falharam

journal.cli.journal.facet.doctor.repairs.failed.count = { $repaired ->
    [one] { $failed_orphans ->
        [one] { $repaired } faceta órfã reparada; { $failed_orphans } faceta órfã com falha. Execute '{ $rescan_command }' para atualizar o índice.
        [many] { $repaired } faceta órfã reparada; { $failed_orphans } de facetas órfãs com falha. Execute '{ $rescan_command }' para atualizar o índice.
       *[other] { $repaired } faceta órfã reparada; { $failed_orphans } facetas órfãs com falha. Execute '{ $rescan_command }' para atualizar o índice.
        }
    [many] { $failed_orphans ->
        [one] { $repaired } de facetas órfãs reparadas; { $failed_orphans } faceta órfã com falha. Execute '{ $rescan_command }' para atualizar o índice.
        [many] { $repaired } de facetas órfãs reparadas; { $failed_orphans } de facetas órfãs com falha. Execute '{ $rescan_command }' para atualizar o índice.
       *[other] { $repaired } de facetas órfãs reparadas; { $failed_orphans } facetas órfãs com falha. Execute '{ $rescan_command }' para atualizar o índice.
        }
   *[other] { $failed_orphans ->
        [one] { $repaired } facetas órfãs reparadas; { $failed_orphans } faceta órfã com falha. Execute '{ $rescan_command }' para atualizar o índice.
        [many] { $repaired } facetas órfãs reparadas; { $failed_orphans } de facetas órfãs com falha. Execute '{ $rescan_command }' para atualizar o índice.
       *[other] { $repaired } facetas órfãs reparadas; { $failed_orphans } facetas órfãs com falha. Execute '{ $rescan_command }' para atualizar o índice.
        }
}

journal.cli.journal.facet.doctor.repairs.maintenance.count = { $repaired ->
    [one] { $merges ->
        [one] { $repaired } faceta órfã reparada; { $merges } mesclagem confirmada, mas com uma falha de manutenção relatada depois da confirmação. Veja 'Falhas de manutenção de mesclagens confirmadas' acima. Execute '{ $rescan_command }' para atualizar o índice.
        [many] { $repaired } faceta órfã reparada; { $merges } de mesclagens confirmadas, mas com uma falha de manutenção relatada depois da confirmação. Veja 'Falhas de manutenção de mesclagens confirmadas' acima. Execute '{ $rescan_command }' para atualizar o índice.
       *[other] { $repaired } faceta órfã reparada; { $merges } mesclagens confirmadas, mas com uma falha de manutenção relatada depois da confirmação. Veja 'Falhas de manutenção de mesclagens confirmadas' acima. Execute '{ $rescan_command }' para atualizar o índice.
        }
    [many] { $merges ->
        [one] { $repaired } de facetas órfãs reparadas; { $merges } mesclagem confirmada, mas com uma falha de manutenção relatada depois da confirmação. Veja 'Falhas de manutenção de mesclagens confirmadas' acima. Execute '{ $rescan_command }' para atualizar o índice.
        [many] { $repaired } de facetas órfãs reparadas; { $merges } de mesclagens confirmadas, mas com uma falha de manutenção relatada depois da confirmação. Veja 'Falhas de manutenção de mesclagens confirmadas' acima. Execute '{ $rescan_command }' para atualizar o índice.
       *[other] { $repaired } de facetas órfãs reparadas; { $merges } mesclagens confirmadas, mas com uma falha de manutenção relatada depois da confirmação. Veja 'Falhas de manutenção de mesclagens confirmadas' acima. Execute '{ $rescan_command }' para atualizar o índice.
        }
   *[other] { $merges ->
        [one] { $repaired } facetas órfãs reparadas; { $merges } mesclagem confirmada, mas com uma falha de manutenção relatada depois da confirmação. Veja 'Falhas de manutenção de mesclagens confirmadas' acima. Execute '{ $rescan_command }' para atualizar o índice.
        [many] { $repaired } facetas órfãs reparadas; { $merges } de mesclagens confirmadas, mas com uma falha de manutenção relatada depois da confirmação. Veja 'Falhas de manutenção de mesclagens confirmadas' acima. Execute '{ $rescan_command }' para atualizar o índice.
       *[other] { $repaired } facetas órfãs reparadas; { $merges } mesclagens confirmadas, mas com uma falha de manutenção relatada depois da confirmação. Veja 'Falhas de manutenção de mesclagens confirmadas' acima. Execute '{ $rescan_command }' para atualizar o índice.
        }
}

journal.cli.journal.facet.doctor.retired.malformed = não foi possível interpretar { $retired_path } ({ $detail }). Execute com { $fix_flag } para reconstruir o arquivo; nenhum nome reservado nele é liberado.

journal.cli.journal.facet.doctor.retired.rebuilt = não foi possível interpretar { $retired_path } ({ $detail }); o arquivo foi movido para { $path } e reconstruído.

journal.cli.journal.facet.doctor.retired.reserved = Não foi possível rastrear estes nomes, que foram registrados como excluídos: { $names }.

journal.cli.journal.facet.doctor.retired.unreadable = não foi possível ler { $retired_path } ({ $detail }). Verifique as permissões; o arquivo foi deixado como está.

journal.cli.journal.facet.doctor.search.failed = não foi possível colocar a atualização da busca na fila: { $error }

journal.cli.journal.facet.doctor.search.queued = a busca está se atualizando com as mudanças nas facetas.

journal.cli.journal.facet.doctor.search.skipped = A busca não foi atualizada, porque { $retired_path } ainda não pode ser usado.

journal.cli.journal.facet.doctor.twins.heading = Pastas com nome parecido com o de uma faceta que você tem:

journal.cli.journal.facet.doctor.twins.merge = Elas nunca são registradas ao lado dela. Execute com { $adopt_flag } { $merge_flag } para incorporá-las a ela; uma mesclagem é permanente, e, quando um arquivo existe nas duas, vale a cópia da faceta.

journal.cli.journal.facet.doctor.twins.preview = Para ver antes o que uma delas traria: { $merge_command } { $source } { $into_flag } { $destination } { $dry_run_flag }

journal.cli.journal.facet.doctor.unclear.heading = Pastas deixadas como estão

journal.cli.journal.facet.doctor.variants.heading = Grupos de variantes de nome:

journal.cli.journal.facet.doctor.variants.merge = Elas não foram registradas. Execute com { $adopt_flag } { $merge_flag } para juntá-las em uma só.

journal.cli.journal.facet.doctor.variants.register = Execute com { $adopt_flag } { $merge_flag } para juntar as variantes de nome antes de registrá-las.

journal.cli.journal.facet.entry.unsafe = entrada de faceta não segura: { $path }

journal.cli.journal.facet.hidden.damaged = não é possível ler os nomes ocultos em { $path }, por isso nada foi alterado: { $detail }

journal.cli.journal.facet.hidden.empty = nenhum nome foi informado

journal.cli.journal.facet.hidden.field.text = { $key } não é texto

journal.cli.journal.facet.hidden.field.unknown = campo desconhecido { $key }

journal.cli.journal.facet.hidden.names.list = { $names_field } não é uma lista

journal.cli.journal.facet.hidden.row.empty = o nome está vazio

journal.cli.journal.facet.hidden.row.error = nome { $index }: { $detail }

journal.cli.journal.facet.hidden.row.object = não é um objeto

journal.cli.journal.facet.json.object = { $path } não é um objeto { $json_format }

journal.cli.journal.facet.link.conflict = { $path } tem conteúdos diferentes nas pastas que estão sendo combinadas, por isso nada foi combinado

journal.cli.journal.facet.link.file.encoding = { $path } não é um texto { $encoding }

journal.cli.journal.facet.link.ids.exhausted = acabaram os números de id das notas

journal.cli.journal.facet.link.invalid.name = '{ $name }' não pode ser usado como id de entidade

journal.cli.journal.facet.link.not.file = { $path } é uma pasta ou um link, não um arquivo, por isso nada foi combinado

journal.cli.journal.facet.link.observation.corrupt = observação corrompida em { $source }: { $detail }

journal.cli.journal.facet.link.observation.malformed = observação malformada em { $source } na linha { $line }: { $reason }

journal.cli.journal.facet.link.occupied = a pasta '{ $id }' guarda outra entidade ou não pode ser lida

journal.cli.journal.facet.link.repair.destination = a pasta de '{ $id }' na faceta que está recebendo a mesclagem guarda outra entidade ou não pode ser lida, por isso nada foi alterado; execute '{ $doctor_command }' para ver o que precisa de reparo

journal.cli.journal.facet.link.repair.named = a pasta de '{ $id }' na faceta '{ $facet }' guarda outra entidade ou não pode ser lida, por isso nada foi alterado; execute '{ $doctor_command }' para ver o que precisa de reparo

journal.cli.journal.facet.link.successor.missing = não é possível encontrar a entidade à qual ela foi incorporada

journal.cli.journal.facet.log.action.queue = não foi possível colocar na fila a atualização da busca do registro de ações: { $error }

journal.cli.journal.facet.log.detections.queue = detecções da faceta não colocadas na fila da busca facet={ $facet } cause={ $error }

journal.cli.journal.facet.log.trash.unfinished = item da lixeira { $id }: movido, conclusão mais tarde: { $error }

journal.cli.journal.facet.merge.argument.confirm = uma mesclagem é permanente e não pode ser desfeita; revise-a com { $dry_run_flag } e depois execute novamente com { $yes_flag }

journal.cli.journal.facet.merge.argument.dest = { $into_flag } exige { $destination_argument }

journal.cli.journal.facet.merge.argument.into = { $into_dest } é obrigatório

journal.cli.journal.facet.merge.argument.invalid = { $source_argument } ou { $destination_argument } inválido

journal.cli.journal.facet.merge.argument.source = { $source_argument } é obrigatório

journal.cli.journal.facet.merge.cleanup.failed = a mesclagem terminou, mas não foi possível remover as pastas que sobraram: { $error }; execute '{ $repair_command }' para arrumá-las

journal.cli.journal.facet.merge.collisions.kept = As duas facetas tinham estes arquivos. '{ $destination }' manteve a própria cópia; a cópia em '{ $source }' foi mantida, e '{ $repair_command }' a move para a lixeira:

journal.cli.journal.facet.merge.collisions.trashed = As duas facetas tinham estes arquivos. '{ $destination }' manteve a própria cópia; a cópia em '{ $source }' está na lixeira:

journal.cli.journal.facet.merge.complete = '{ $source }' foi mesclada a '{ $destination }'. A reconstrução do índice foi concluída.

journal.cli.journal.facet.merge.destination.absent = '{ $destination }' não é uma faceta

journal.cli.journal.facet.merge.destination.id = '{ $destination }' ainda não tem um id estável; execute primeiro '{ $backfill_command }'

journal.cli.journal.facet.merge.destination.retired = '{ $destination }' está registrado como um nome de faceta aposentado; execute '{ $doctor_command }' para ver detalhes

journal.cli.journal.facet.merge.detections.failed = as detecções dela não foram colocadas na fila

journal.cli.journal.facet.merge.failed = falha ao mesclar facetas

journal.cli.journal.facet.merge.help = Uso: { $syntax }

journal.cli.journal.facet.merge.preview.empty = Nada.

journal.cli.journal.facet.merge.preview.entities = { $count ->
    [one] { $count } entidade está associada nas duas facetas; ficaria com uma única associação, mantendo todas as notas.
    [many] { $count } de entidades estão associadas nas duas facetas; cada uma ficaria com uma única associação, mantendo todas as notas.
   *[other] { $count } entidades estão associadas nas duas facetas; cada uma ficaria com uma única associação, mantendo todas as notas.
}

journal.cli.journal.facet.merge.preview.fields = Campos de entidade em que '{ $destination }' manteria o próprio valor, que é diferente:

journal.cli.journal.facet.merge.preview.files = Arquivos que as duas facetas têm e que não podem ser combinados. '{ $destination }' manteria a própria cópia, e a cópia em '{ $source }' iria para a lixeira:

journal.cli.journal.facet.merge.preview.heading = Simulação, nada foi alterado. Mesclar '{ $source }' em '{ $destination }' perderia:

journal.cli.journal.facet.merge.preview.notes = { $count ->
    [one] { $count } nota receberia um novo número, depois das notas que já estão lá.
    [many] { $count } de notas receberiam um novo número, depois das notas que já estão lá.
   *[other] { $count } notas receberiam um novo número, depois das notas que já estão lá.
}

journal.cli.journal.facet.merge.preview.records = Itens que seriam descartados porque um item diferente com o mesmo id é mantido (o primeiro item de cada id é mantido, lendo '{ $destination }' primeiro):

journal.cli.journal.facet.merge.preview.settings = As configurações no { $declaration } de '{ $source }', que não seriam levadas adiante.

journal.cli.journal.facet.merge.queue.failed = o reparo terminou, mas não foi possível colocar a atualização da busca na fila: { $error }

journal.cli.journal.facet.merge.scratch.failed = a simulação não conseguiu remover a cópia temporária { $path }: { $error }; nada mais foi alterado, e essa pasta pode ser excluída

journal.cli.journal.facet.merge.source.absent = '{ $source }' não é uma faceta

journal.cli.journal.facet.merge.source.declared = '{ $source }' é uma faceta declarada, não uma pasta órfã

journal.cli.journal.facet.merge.source.only = '{ $source }' é a única faceta que não está em pausa, e um diário mantém pelo menos uma; reative '{ $destination }' primeiro

journal.cli.journal.facet.merge.source.retired = '{ $source }' é um nome de faceta aposentado

journal.cli.journal.facet.merge.trash.failed = a mesclagem terminou, mas não foi possível mover para a lixeira os arquivos que ela substituiu: { $error }; eles foram mantidos, e '{ $repair_command }' os move para lá

journal.cli.journal.facet.name.encoding = o nome da faceta não é { $encoding }

journal.cli.journal.facet.name.unsafe = declaração de faceta não segura para { $slug }

journal.cli.journal.facet.notify.queue = não foi possível colocar a atualização da busca na fila: { $error }

journal.cli.journal.facet.notify.search = a busca não foi atualizada: { $reason }

journal.cli.journal.facet.path.encoding = { $path } não é { $encoding }

journal.cli.journal.facet.path.plain = { $path } não é um caminho simples

journal.cli.journal.facet.record.declaration.damaged = a declaração da faceta está danificada: { $detail }

journal.cli.journal.facet.record.declaration.exists = a declaração da faceta já existe: { $path }

journal.cli.journal.facet.record.declaration.invalid = a declaração da faceta não é um objeto: { $path }

journal.cli.journal.facet.record.declaration.missing = a declaração da faceta está ausente: { $path }

journal.cli.journal.facet.record.declaration.unreadable = não foi possível ler a declaração da faceta: { $detail }

journal.cli.journal.facet.record.id.duplicate = identificador de faceta bem formado e duplicado já no disco: { $id }

journal.cli.journal.facet.record.id.entropy = não foi possível obter bytes aleatórios para o identificador: { $error }

journal.cli.journal.facet.record.id.exhausted = as novas tentativas de gerar um identificador único de faceta se esgotaram

journal.cli.journal.facet.record.link.invalid = a associação de entidade da faceta não é um objeto: { $path }

journal.cli.journal.facet.record.malformed.activity = não é possível ler as definições de atividade em { $path }, linha { $line }: { $reason }

journal.cli.journal.facet.record.malformed.observation = observação malformada { $source }, linha { $line }: { $reason }

journal.cli.journal.facet.record.marker.invalid = o marcador de conclusão do reparo de associações de entidades da faceta está vazio ou malformado: { $path }

journal.cli.journal.facet.record.minimum = '{ $facet }' é a única faceta ativada; um diário mantém pelo menos uma

journal.cli.journal.facet.record.missing.names = falta o objeto { $names_field }

journal.cli.journal.facet.record.name.retired = o nome de faceta '{ $name }' pertencia a uma faceta que foi mesclada ou renomeada, e agora leva até ela

journal.cli.journal.facet.record.not.object = não é um objeto { $json_format }

journal.cli.journal.facet.record.reason.content = esperado um objeto com uma string não vazia em content

journal.cli.journal.facet.record.reason.history = campo { $history_field } inválido

journal.cli.journal.facet.record.reason.id = { $id_field } precisa ser um inteiro sem sinal

journal.cli.journal.facet.record.reason.json = { $json_format } inválido

journal.cli.journal.facet.record.reason.object = esperado um objeto

journal.cli.journal.facet.record.reason.relation = esperado um objeto com uma string não vazia em content ou relation

journal.cli.journal.facet.record.reason.retired = campo { $retired_field } inválido

journal.cli.journal.facet.record.retired.conflict = o nome de faceta '{ $name }' já está registrado como aposentado com outro resultado

journal.cli.journal.facet.record.retired.damaged = não foi possível ler { $retired_path } ({ $detail }); execute '{ $repair_command }'

journal.cli.journal.facet.record.source.snapshot = instantâneo

journal.cli.journal.facet.retire.argument = { $retire_flag } exige { $name_argument } e depois { $into_facet } ou { $deleted_flag }

journal.cli.journal.facet.retire.deleted = O nome '{ $name }' foi registrado como excluído. a busca está se atualizando.

journal.cli.journal.facet.retire.encoding = os nomes precisam ser { $encoding }

journal.cli.journal.facet.retire.folder = '{ $name }' é uma pasta neste diário; só é possível aposentar um nome que não existe mais

journal.cli.journal.facet.retire.merged = O nome '{ $name }' foi registrado como mesclado a '{ $target }'. a busca está se atualizando.

journal.cli.journal.facet.retire.name = '{ $name }' não é um nome de faceta

journal.cli.journal.facet.retire.target = '{ $target }' não é uma faceta com um id estável; execute primeiro '{ $backfill_command }'

journal.cli.journal.facet.transaction.exists = o caminho da transação já existe: { $path }

journal.cli.journal.facet.transaction.rollback = a transação falhou e foi revertida: { $primary }

journal.cli.journal.facet.transaction.rollback.failed = a transação falhou ({ $primary }); a reversão também falhou ({ $rollback_error })

journal.cli.journal.facet.trash.absent = isso não está mais na lixeira

journal.cli.journal.facet.trash.busy = isso já está sendo recuperado ou apagado

journal.cli.journal.facet.trash.io = não foi possível alterar a sua lixeira: { $error }

journal.cli.journal.facet.trash.missing = não existe esse item no seu diário: { $item }

journal.cli.journal.facet.trash.unfinished = está na lixeira, que vai terminar de guardar o item

journal.cli.journal.facet.trash.unknown = este build não consegue recuperar isso

journal.cli.journal.help.desc.doctor = verificar o estado do diário e os pré-requisitos locais

journal.cli.journal.help.desc.down = parar o seu diário

journal.cli.journal.help.desc.mcp = conectar agentes de programação e examinar rotas { $term } locais ou remotas

journal.cli.journal.help.desc.open = abrir seu diário no navegador (por exemplo: { $example_cmd })

journal.cli.journal.help.desc.setup = configurar seu diário neste computador

journal.cli.journal.help.desc.status = mostrar se o seu diário existe e quantos dias ele guarda

journal.cli.journal.help.desc.up = iniciar seu diário e esperar até que esteja pronto

journal.cli.journal.help.overview = { $invocation } - o diário neste computador{ $line_break }{ $line_break }Uso: { $syntax }{ $line_break }{ $line_break }{ $old_command } agora é '{ $invocation }'; use esse comando para as operações locais do diário.{ $line_break }{ $line_break }Comandos locais:{ $line_break }{ $commands }{ $line_break }{ $line_break }Comandos de processo:{ $line_break }{ $processes }{ $line_break }{ $line_break }Comandos locais do diário:{ $line_break }{ $local }{ $line_break }{ $line_break }Opções:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }Exibir esta ajuda{ $line_break }{ $syntax_continuation_17 }{ $line_break }{ $syntax_continuation_18 }


journal.cli.journal.help.path = usage: { $syntax }{ $line_break }{ $line_break }Exibir o caminho resolvido do diário.

journal.cli.journal.help.root = usage: { $syntax }{ $line_break }{ $line_break }Exibir a raiz do projeto.

journal.cli.journal.help.setup.copy = usage: { $syntax }

journal.cli.journal.help.status = usage: { $syntax }{ $line_break }{ $line_break }Exibir se o diário existe e quantos dias ele tem.

journal.cli.journal.help.usage = Uso: { $syntax }

journal.cli.journal.helper.inspect = { $code }: não foi possível examinar o executável nativo do diário: { $error }

journal.cli.journal.helper.missing.mac = { $code }: { $path }. Reinstale o app do diário.

journal.cli.journal.helper.missing.other = { $code }: { $path }. Reinstale { $package }.

journal.cli.journal.helper.mode.mac = { $code }: { $path }. Reinstale o app do diário.

journal.cli.journal.helper.mode.other = { $code }: { $path }. Reinstale { $package }.

journal.cli.journal.host.path.utf8 = falha na resolução nativa do caminho do diário: o caminho do diário resolvido não é UTF-8 válido

journal.cli.journal.host.status.absent = Diário: { $path }{ $line_break }Origem: { $source }{ $line_break }Existe: não{ $line_break }Dias: { $days }

journal.cli.journal.host.status.directory = falha na verificação nativa do estado do diário: a raiz do diário não é um diretório: { $path }

journal.cli.journal.host.status.exists = Diário: { $path }{ $line_break }Origem: { $source }{ $line_break }Existe: sim{ $line_break }Dias: { $days }

journal.cli.journal.host.status.inspect = falha na verificação nativa do estado do diário: não foi possível examinar { $path }: { $error }

journal.cli.journal.host.status.mark = Marca: { $mark }

journal.cli.journal.host.status.mark.unavailable = indisponível no momento

journal.cli.journal.host.status.utf8 = falha na verificação nativa do estado do diário: o caminho do diário resolvido não é UTF-8 válido

journal.cli.journal.indexer.argument.argument = argumento inesperado

journal.cli.journal.indexer.argument.budget = { $budget_seconds_flag } exige um número positivo

journal.cli.journal.indexer.argument.drain = { $drain_flag } exige { $apply_flag }

journal.cli.journal.indexer.argument.duplicate = argumento inesperado ou duplicado

journal.cli.journal.indexer.argument.file = { $rescan_file_flag } exige { $path }

journal.cli.journal.indexer.argument.ios = indisponível no { $ios }

journal.cli.journal.indexer.argument.missing.agent = { $agent_flag } exige { $agent }

journal.cli.journal.indexer.argument.missing.day = { $day_flag } exige { $day }

journal.cli.journal.indexer.argument.missing.day.from = { $day_from_flag } exige { $day }

journal.cli.journal.indexer.argument.missing.day.to = { $day_to_flag } exige { $day }

journal.cli.journal.indexer.argument.missing.facet = { $facet_flag } exige { $facet }

journal.cli.journal.indexer.argument.missing.limit = { $limit_flag } exige um inteiro não negativo

journal.cli.journal.indexer.argument.missing.offset = { $offset_flag } exige um inteiro não negativo

journal.cli.journal.indexer.argument.missing.stream = { $stream_flag } exige { $stream }

journal.cli.journal.indexer.argument.missing.top = { $top_flag } exige um inteiro não negativo

journal.cli.journal.indexer.argument.rescan.conflict = não é possível combinar { $rescan_file_flag } com { $rescan_flag } ou { $rescan_full_flag }

journal.cli.journal.indexer.argument.unsupported = arquivo não aceito

journal.cli.journal.indexer.build.building = construção: em andamento

journal.cli.journal.indexer.build.complete = construção: concluída

journal.cli.journal.indexer.build.unknown = construção: desconhecida

journal.cli.journal.indexer.calendar.at = linha { $line }: { $reason }

journal.cli.journal.indexer.calendar.import = notas de calendário em { $rel } ignoradas: { $error }

journal.cli.journal.indexer.calendar.line.repeat = a linha { $line } da nota de calendário repete um evento

journal.cli.journal.indexer.calendar.line.skip = linha { $line } da nota de calendário ignorada: { $reason }

journal.cli.journal.indexer.calendar.segment = notas de calendário ignoradas: { $rel } não está em um segmento

journal.cli.journal.indexer.calendar.settings = o evento de calendário em { $path } será listado quando o arquivo de configurações puder ser lido: { $error }

journal.cli.journal.indexer.calendar.source = as notas de calendário são lidas somente de fluxos de calendário e de importações de calendário: { $rel }

journal.cli.journal.indexer.calendar.unlisted = nota de calendário em { $path } não listada: { $reason }

journal.cli.journal.indexer.calendar.validation.account.must.be.a.string.or.null = { $account_field } precisa ser uma string ou { $null_key }

journal.cli.journal.indexer.calendar.validation.all.day.must.be.true.or.false = { $all_day_field } precisa ser { $true_key } ou { $false_key }

journal.cli.journal.indexer.calendar.validation.attendee.status.must.be.a.string.or.null = o { $status_field } do participante precisa ser uma string ou { $null_key }

journal.cli.journal.indexer.calendar.validation.attendee.you.must.be.true.or.false = o { $you_field } do participante precisa ser { $true_key } ou { $false_key }

journal.cli.journal.indexer.calendar.validation.attendees.must.be.an.array = { $attendees_field } precisa ser um array

journal.cli.journal.indexer.calendar.validation.change.must.be.added.changed.or.removed = { $change_field } precisa ser { $added_changed_or_removed_key }

journal.cli.journal.indexer.calendar.validation.changed.at.falls.outside.the.segment.window = { $changed_at_field } está fora da janela do segmento

journal.cli.journal.indexer.calendar.validation.changed.at.must.be.a.time.with.an.offset = { $changed_at_field } precisa ser um horário com deslocamento

journal.cli.journal.indexer.calendar.validation.each.attendee.must.be.an.object = cada participante precisa ser um objeto

journal.cli.journal.indexer.calendar.validation.end.cannot.be.read.as.a.date.or.time = não é possível ler { $end_field } como data ou horário

journal.cli.journal.indexer.calendar.validation.end.is.before.start = { $end_field } vem antes do início

journal.cli.journal.indexer.calendar.validation.end.must.be.a.string.or.null = { $end_field } precisa ser uma string ou { $null_key }

journal.cli.journal.indexer.calendar.validation.event.and.occurrence.repeat.an.earlier.line = { $event_field } e occurrence repetem uma linha anterior

journal.cli.journal.indexer.calendar.validation.event.must.be.a.non.empty.string = { $event_field } precisa ser uma string não vazia

journal.cli.journal.indexer.calendar.validation.expanded.must.be.true.when.present = quando presente, { $expanded_field } precisa ser { $true_key }

journal.cli.journal.indexer.calendar.validation.field.missing = falta { $key }

journal.cli.journal.indexer.calendar.validation.field.type = { $key } precisa ser uma string ou { $null_input }

journal.cli.journal.indexer.calendar.validation.file.encoding = o arquivo não é { $encoding }

journal.cli.journal.indexer.calendar.validation.file.holds.no.notes = o arquivo não tem notas

journal.cli.journal.indexer.calendar.validation.file.lines = o arquivo tem mais de 5.000 notas

journal.cli.journal.indexer.calendar.validation.file.size = o arquivo tem mais de 8 { $unit }

journal.cli.journal.indexer.calendar.validation.filename = o nome do arquivo precisa ser { $prefix } seguido de 64 dígitos hexadecimais minúsculos e { $suffix }

journal.cli.journal.indexer.calendar.validation.import.must.be.a.non.empty.string = { $import_field } precisa ser uma string não vazia

journal.cli.journal.indexer.calendar.validation.imported.at.must.be.a.time.with.an.offset = { $imported_at_key } precisa ser um horário com deslocamento

journal.cli.journal.indexer.calendar.validation.line.is.empty = a linha está vazia

journal.cli.journal.indexer.calendar.validation.line.is.not.a.json.object = a linha não é um objeto { $json_key }

journal.cli.journal.indexer.calendar.validation.occurrence.cannot.be.read.as.a.date.or.time = não é possível ler { $occurrence_field } como data ou horário

journal.cli.journal.indexer.calendar.validation.occurrence.must.be.a.string.or.null = { $occurrence_field } precisa ser uma string ou { $null_key }

journal.cli.journal.indexer.calendar.validation.organizer.must.be.an.object.or.null = { $organizer_field } precisa ser um objeto ou { $null_key }

journal.cli.journal.indexer.calendar.validation.person.field = { $what } { $key } precisa ser uma string ou { $null_input }

journal.cli.journal.indexer.calendar.validation.segment.grid = o segmento precisa indicar uma única janela de 300 segundos na grade do diário

journal.cli.journal.indexer.calendar.validation.segment.must.name.a.span.on.its.day = o segmento precisa indicar um intervalo no dia dele

journal.cli.journal.indexer.calendar.validation.start.and.end.must.be.dates.exactly.when.all.day.is.true = { $start_field } e { $end_field } precisam ser datas exatamente quando { $all_day_field } for { $true_key }

journal.cli.journal.indexer.calendar.validation.start.and.end.must.both.carry.an.offset.or.both.have.none = { $start_field } e { $end_field } precisam ter ambos um deslocamento ou nenhum dos dois

journal.cli.journal.indexer.calendar.validation.start.cannot.be.read.as.a.date.or.time = não é possível ler { $start_field } como data ou horário

journal.cli.journal.indexer.calendar.validation.start.is.missing = falta { $start_field }

journal.cli.journal.indexer.calendar.validation.version = { $v_field } precisa ser 1

journal.cli.journal.indexer.chunker.activity = versão de atividade do desktop não aceita

journal.cli.journal.indexer.chunker.calendar = nota de calendário ignorada: { $reason }

journal.cli.journal.indexer.chunker.lines = { $collapsed ->
    [one] Espaços recolhidos em { $collapsed } linha Markdown longa demais durante a indexação
    [many] Espaços recolhidos em { $collapsed } de linhas Markdown longas demais durante a indexação
   *[other] Espaços recolhidos em { $collapsed } linhas Markdown longas demais durante a indexação
}

journal.cli.journal.indexer.classification.absent = classificações: banco de dados ausente

journal.cli.journal.indexer.classification.complete = classificações: concluídas (processados { $processed }, sem classificação { $unclassified })

journal.cli.journal.indexer.classification.incomplete = classificações: arquivo acompanhante incompleto no cursor '{ $cursor }' (execute '{ $repair }')

journal.cli.journal.indexer.classification.mismatch = classificações: cobertura divergente no cursor '{ $cursor }' (processados { $processed }, restantes { $remaining }, ausentes { $missing }, sem classificação { $unclassified })

journal.cli.journal.indexer.classification.missing = { $missing ->
    [one] cobertura de classificação de blocos divergente: { $missing } linha ausente
    [many] cobertura de classificação de blocos divergente: { $missing } de linhas ausentes
   *[other] cobertura de classificação de blocos divergente: { $missing } linhas ausentes
}

journal.cli.journal.indexer.classification.progress = classificações: em andamento no cursor '{ $cursor }' (processados { $processed }, restantes { $remaining }, ausentes { $missing }, sem classificação { $unclassified })

journal.cli.journal.indexer.classification.stall = o processamento do que ficou para trás na classificação de blocos parou sem avançar: { $err }

journal.cli.journal.indexer.classification.stalled = classificações: paradas sem avançar em '{ $path }' (processados { $processed }, restantes { $remaining }, ausentes { $missing }, sem classificação { $unclassified })

journal.cli.journal.indexer.classification.unready = classificações: não prontas no cursor '{ $cursor }' (execute '{ $repair_command }')

journal.cli.journal.indexer.database.absent = índice: ausente

journal.cli.journal.indexer.database.files = arquivos: { $discovered } no disco, { $indexed } indexados, { $current } atualizados, { $stale } desatualizados, { $missing } ausentes, { $failed } com falha, { $orphaned } órfãos, { $retained } mantidos até uma nova análise completa, { $ineligible_rows } não mais indexáveis, mas ainda na busca, { $unreadable } ilegíveis, { $ineligible } não indexáveis

journal.cli.journal.indexer.database.present = índice: presente

journal.cli.journal.indexer.database.sqlite = não é um banco de dados { $sqlite }

journal.cli.journal.indexer.database.unreadable = índice: ilegível ({ $reason })

journal.cli.journal.indexer.discovery.listing = falha na travessia do padrão glob: a tentativa de ler `{ $path }` resultou em um erro: { $error }

journal.cli.journal.indexer.discovery.pattern = padrão glob inválido: { $error }

journal.cli.journal.indexer.discovery.prefix = o caminho encontrado { $path } não está sob a raiz { $root }

journal.cli.journal.indexer.discovery.relative = o caminho encontrado não é { $encoding } válido: { $path }

journal.cli.journal.indexer.discovery.root = a raiz do padrão glob não é { $encoding } válido: { $path }

journal.cli.journal.indexer.drain.result = { $processed ->
    [one] { $processed } atualização de busca aplicada; { $failed } com falha; { $remaining } { $remaining ->
        [one] continua
        [many] de atualizações continuam
       *[other] continuam
    } na fila.
    [many] { $processed } de atualizações de busca aplicadas; { $failed } com falha; { $remaining } { $remaining ->
        [one] continua
        [many] de atualizações continuam
       *[other] continuam
    } na fila.
   *[other] { $processed } atualizações de busca aplicadas; { $failed } com falha; { $remaining } { $remaining ->
        [one] continua
        [many] de atualizações continuam
       *[other] continuam
    } na fila.
}

journal.cli.journal.indexer.edge.blob = a linha de aresta contém um valor blob não aceito

journal.cli.journal.indexer.edge.day = Dia de aresta inválido: { $day }

journal.cli.journal.indexer.edge.dst = a linha de aresta exige uma string { $dst_field } não vazia

journal.cli.journal.indexer.edge.event = a data e hora do evento está fora do intervalo de { $integer }

journal.cli.journal.indexer.edge.integer = o campo inteiro de aresta { $field } está fora do intervalo de { $integer }

journal.cli.journal.indexer.edge.json = falha ao interpretar o { $json } da fonte de arestas em { $path }: { $error }

journal.cli.journal.indexer.edge.kind = Tipo de aresta desconhecido: { $kind }

journal.cli.journal.indexer.edge.path = caminho de observações inválido: { $path }

journal.cli.journal.indexer.edge.payload = a carga de { $source } precisa ser um objeto { $json }; recebido: { $value_type }

journal.cli.journal.indexer.edge.refresh = Ignorando a atualização de arestas de { $rel }: { $error }

journal.cli.journal.indexer.edge.relation = falta { $kind_field } na relação de observação

journal.cli.journal.indexer.edge.segment.day = Dia de segmento inválido: { $day }

journal.cli.journal.indexer.edge.segment.key = Chave de segmento inválida: { $segment }

journal.cli.journal.indexer.edge.segment.time = a data e hora do segmento está fora do intervalo de { $integer }

journal.cli.journal.indexer.edge.src = a linha de aresta exige uma string { $src_field } não vazia

journal.cli.journal.indexer.edge.string = não é possível reproduzir { $python } para o valor de { $field } do tipo { $value_type }

journal.cli.journal.indexer.edge.target = { $target_field } da relação de observação precisa ser uma string não vazia

journal.cli.journal.indexer.edge.type = o tipo de aresta de { $source } precisa ser uma string; recebido: { $value_type }

journal.cli.journal.indexer.edge.unsupported = o campo de aresta { $field } não aceita { $value_type }

journal.cli.journal.indexer.error.file = falha em rescan-file: { $detail }

journal.cli.journal.indexer.error.rebuild = falha na reconstrução das arestas: { $detail }

journal.cli.journal.indexer.error.reset = falha ao redefinir: { $detail }

journal.cli.journal.indexer.error.scan = falha na análise: { $detail }

journal.cli.journal.indexer.files.activity.membership.insert = falha ao inserir a participação em atividade de { $rel }: { $error }

journal.cli.journal.indexer.files.activity.provenance.insert = falha ao inserir a proveniência de atividade de { $rel }: { $error }

journal.cli.journal.indexer.files.calendar.listing = falha ao listar o calendário de { $rel }: { $error }

journal.cli.journal.indexer.files.calendar.note.insert = falha ao inserir a nota de calendário de { $rel }: { $error }

journal.cli.journal.indexer.files.chunk.group.offset.insert = falha ao inserir o deslocamento do grupo de blocos de { $rel }: { $error }

journal.cli.journal.indexer.files.chunk.insert = falha ao inserir bloco de { $rel }: { $error }

journal.cli.journal.indexer.files.chunk.source.mapping = falha no mapeamento da fonte dos blocos de { $rel }: { $error }

journal.cli.journal.indexer.files.classification.insert = falha ao inserir a classificação de { $rel }: { $error }

journal.cli.journal.indexer.files.content.read = falha ao ler o conteúdo de { $rel }: { $error }

journal.cli.journal.indexer.files.facet = falha ao analisar a declaração de faceta de { $rel }: { $error }

journal.cli.journal.indexer.files.hidden = { $rel } fica de fora da busca por enquanto: { $cause }

journal.cli.journal.indexer.files.memory.chain.serialization = falha ao serializar a cadeia de lembranças de { $rel }: { $error }

journal.cli.journal.indexer.files.memory.missing = falta o arquivo original validado da lembrança de { $rel }

journal.cli.journal.indexer.files.memory.origin.serialization = falha ao serializar a origem da lembrança de { $rel }: { $error }

journal.cli.journal.indexer.files.memory.original.insert = falha ao inserir o arquivo original da lembrança de { $rel }: { $error }

journal.cli.journal.indexer.files.memory.utf = o arquivo original da lembrança não é { $utf } em { $rel }: { $error }

journal.cli.journal.indexer.files.partial = parte de { $rel } fica de fora da busca por enquanto: { $cause }

journal.cli.journal.indexer.files.screen.text.source.insert = falha ao inserir a fonte do texto de tela de { $rel }: { $error }

journal.cli.journal.indexer.generation.locked = geração: { $generation } (esta versão lê até { $known }; gravável: não)

journal.cli.journal.indexer.generation.writable = geração: { $generation } (esta versão lê até { $known }; gravável: sim)

journal.cli.journal.indexer.help.drain = Uso: { $syntax }{ $line_break }aplicar as atualizações de busca na fila. { $force_flag } inclui as novas tentativas adiadas.{ $line_break }{ $budget_seconds_flag } interrompe o esvaziamento da fila depois de N segundos. uma atualização do diário inteiro não começa com menos de 300 segundos restantes e continua na fila.

journal.cli.journal.indexer.help.main = Uso: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $syntax_continuation_4 }

journal.cli.journal.indexer.help.path = Uso: { $syntax }

journal.cli.journal.indexer.help.status = Uso: { $syntax }

journal.cli.journal.indexer.hidden.activity = não é possível saber se esta atividade está oculta: não é possível ler { $rel }: { $error }

journal.cli.journal.indexer.hidden.damaged = não é possível saber se esta atividade está oculta: { $path } tem uma linha que não é um item

journal.cli.journal.indexer.hidden.days = não é possível saber quais dias de dados do corpo estão ocultos: não é possível ler { $path }

journal.cli.journal.indexer.hidden.trash = não é possível saber o que o diário está gerando de novo: { $error }

journal.cli.journal.indexer.hidden.week = não é possível saber o que fica de fora desta página semanal: não é possível ler { $path }

journal.cli.journal.indexer.hidden.weeks = não é possível saber o que fica de fora das páginas semanais: não é possível ler { $path }

journal.cli.journal.indexer.merge.commit = o índice está correto, apenas ainda não mesclado: não foi possível confirmar a mesclagem { $fts }: { $error }

journal.cli.journal.indexer.merge.failed = o índice está correto, apenas ainda não mesclado: a mesclagem { $fts } falhou: { $error }

journal.cli.journal.indexer.merge.start = o índice está correto, apenas ainda não mesclado: não foi possível iniciar a transação de mesclagem { $fts }: { $error }

journal.cli.journal.indexer.migration.child = a migração de agregados de segmento manteve { $rel_segment }: o arquivo filho não está atualizado: { $rel }

journal.cli.journal.indexer.migration.discovery = a migração de agregados de segmento manteve { $rel_segment }: falha na descoberta de tarefas de processamento: { $error }

journal.cli.journal.indexer.migration.files = arquivos do índice permanecem depois da migração: { $paths }

journal.cli.journal.indexer.migration.mtime = a migração de agregados de segmento manteve { $rel_segment }: falha na leitura do mtime de { $rel }: { $error }

journal.cli.journal.indexer.migration.retained = a migração de agregados de segmento manteve { $rel }: { $error }

journal.cli.journal.indexer.migration.unclassified = a migração de agregados de segmento manteve { $rel_segment }: Markdown de tarefa de processamento sem classificação { $rel }

journal.cli.journal.indexer.original.incomplete = o arquivo original da lembrança de { $rel } está incompleto: { $state }

journal.cli.journal.indexer.original.retained = não foi possível verificar o arquivo original da lembrança de { $rel }; o índice em cache foi mantido: { $state }

journal.cli.journal.indexer.original.state.absent = ausente

journal.cli.journal.indexer.original.state.corrupt = corrompido

journal.cli.journal.indexer.original.state.deleted = excluído

journal.cli.journal.indexer.original.state.ready = pronto

journal.cli.journal.indexer.original.state.staged = preparado

journal.cli.journal.indexer.original.state.unavailable = indisponível ({ $detail })

journal.cli.journal.indexer.original.state.unready = não pronto

journal.cli.journal.indexer.path.ready = consulta de caminhos: pronta

journal.cli.journal.indexer.path.unready = consulta de caminhos: não pronta

journal.cli.journal.indexer.progress.absent = classificação: ausente

journal.cli.journal.indexer.progress.complete = classificação: concluída

journal.cli.journal.indexer.progress.incomplete = classificação: incompleta

journal.cli.journal.indexer.progress.stalled = classificação: parada sem avançar em { $path }

journal.cli.journal.indexer.progress.unknown = classificação: parada sem avançar em um caminho desconhecido

journal.cli.journal.indexer.query.absent = o índice do diário está ausente: { $path }

journal.cli.journal.indexer.query.column.agent = Agente

journal.cli.journal.indexer.query.column.day = Dia

journal.cli.journal.indexer.query.column.facet = Faceta

journal.cli.journal.indexer.query.empty = o índice do diário está vazio: { $path }

journal.cli.journal.indexer.query.error = { $command }: { $detail }

journal.cli.journal.indexer.query.input = falha na leitura de stdin: { $error }

journal.cli.journal.indexer.query.locked = o índice do diário está bloqueado ({ $path }): { $detail }

journal.cli.journal.indexer.query.more = ... +{ $remaining } a mais

journal.cli.journal.indexer.query.none = Nenhum resultado encontrado

journal.cli.journal.indexer.query.output = falha na gravação em stdout: { $error }

journal.cli.journal.indexer.query.owner = a consulta de conexões precisa do titular

journal.cli.journal.indexer.query.prompt = buscar>

journal.cli.journal.indexer.query.showing = { $total ->
    [one] Mostrando { $first }-{ $last } de { $total } resultado
    [many] Mostrando { $first }-{ $last } de { $total } de resultados
   *[other] Mostrando { $first }-{ $last } de { $total } resultados
}

journal.cli.journal.indexer.query.total = { $total ->
    [one] Total: { $total } bloco
    [many] Total: { $total } de blocos
   *[other] Total: { $total } blocos
}

journal.cli.journal.indexer.query.unreadable = o índice do diário está ilegível ({ $path }): { $detail }

journal.cli.journal.indexer.receipt.absent = última análise: não registrada

journal.cli.journal.indexer.receipt.full.finished = última análise: completa em { $time }, indexados: { $indexed }, removidos: { $removed }, com falha: { $failed }

journal.cli.journal.indexer.receipt.full.stopped = última análise: completa em { $time } parou: { $error }

journal.cli.journal.indexer.receipt.light.finished = última análise: verificação leve em { $time }, indexados: { $indexed }, removidos: { $removed }, com falha: { $failed }

journal.cli.journal.indexer.receipt.light.stopped = última análise: verificação leve em { $time } parou: { $error }

journal.cli.journal.indexer.rel.absolute = { $rel } precisa ser { $rel }ativo ao diário

journal.cli.journal.indexer.rel.backslash = { $rel } precisa usar separadores { $posix }

journal.cli.journal.indexer.rel.empty = { $rel } não pode estar vazio

journal.cli.journal.indexer.rel.invalidcomponent = { $rel } não pode conter componentes vazios, { $current_component } ou { $parent_component }

journal.cli.journal.indexer.rel.trash = { $rel } não pode apontar para a lixeira

journal.cli.journal.indexer.scan.calendar.invites = convites de calendário ainda não associados: { $error }

journal.cli.journal.indexer.scan.connections = Nenhum vínculo novo foi adicionado nesta nova análise. Execute { $rebuild_command } para pôr em dia agora os que ainda estiverem esperando.

journal.cli.journal.indexer.scan.connections.failed = os vínculos não foram verificados em relação às mudanças nas entidades: { $error }

journal.cli.journal.indexer.scan.deferred = uma passagem completa da busca já está processando essas mudanças, por isso esta verificação as deixou com ela. execute { $status_command } para ver detalhes.

journal.cli.journal.indexer.scan.edge.skip = Ignorando a extração de arestas de { $rel }: { $error }

journal.cli.journal.indexer.scan.failed = { $indexed ->
    [one] { $indexed } arquivo indexado, removidos: { $removed }, ignorados: { $skipped }, com falha: { $failed }
    [many] { $indexed } de arquivos indexados, removidos: { $removed }, ignorados: { $skipped }, com falha: { $failed }
   *[other] { $indexed } arquivos indexados, removidos: { $removed }, ignorados: { $skipped }, com falha: { $failed }
}

journal.cli.journal.indexer.scan.failure = { $failed ->
    [one] { $command }: não foi possível indexar { $failed } atualização; veja os avisos acima
    [many] { $command }: não foi possível indexar { $failed } de atualizações; veja os avisos acima
   *[other] { $command }: não foi possível indexar { $failed } atualizações; veja os avisos acima
}

journal.cli.journal.indexer.scan.invalid.segment = Ignorando a extração de arestas de { $rel }: chave de segmento inválida { $segment }

journal.cli.journal.indexer.scan.mtime = falha na leitura do mtime de { $rel }: { $error }

journal.cli.journal.indexer.scan.retained = { $count ->
    [one] a verificação leve manteve { $count } linha desatualizada do dia { $day }: a descoberta não encontrou arquivos desse dia; execute de novo com { $full_flag } para removê-la
    [many] a verificação leve manteve { $count } de linhas desatualizadas do dia { $day }: a descoberta não encontrou arquivos desse dia; execute de novo com { $full_flag } para removê-las
   *[other] a verificação leve manteve { $count } linhas desatualizadas do dia { $day }: a descoberta não encontrou arquivos desse dia; execute de novo com { $full_flag } para removê-las
}

journal.cli.journal.indexer.scan.summary = { $indexed ->
    [one] { $indexed } arquivo indexado, removidos: { $removed }, ignorados: { $skipped }
    [many] { $indexed } de arquivos indexados, removidos: { $removed }, ignorados: { $skipped }
   *[other] { $indexed } arquivos indexados, removidos: { $removed }, ignorados: { $skipped }
}

journal.cli.journal.indexer.speaker.duplicate = transcrição para arestas de quem falou: { $field } { $sentence } duplicado em { $composite_id }

journal.cli.journal.indexer.speaker.missing = falta a transcrição para as arestas de quem falou em { $composite_id }

journal.cli.journal.indexer.speaker.unresolved = transcrição para as arestas de quem falou sem resolução em { $composite_id }

journal.cli.journal.indexer.status.check = última verificação da busca: em { $time }, indexados: { $indexed }, removidos: { $removed }

journal.cli.journal.indexer.status.check.absent = última verificação da busca: não registrada

journal.cli.journal.indexer.status.check.overdue = última verificação da busca: atrasada, ela foi executada desde então sem terminar

journal.cli.journal.indexer.status.failure = falha: { $reason }

journal.cli.journal.indexer.status.health = estado: { $state } ({ $description })

journal.cli.journal.indexer.status.queued = na fila: { $queued }

journal.cli.journal.indexer.status.removals = remoções ainda aguardando: { $removals }

journal.cli.journal.indexer.status.wait.days = mais antigo na fila: aguardando há { $days } d { $hours } h

journal.cli.journal.indexer.status.wait.hours = mais antigo na fila: aguardando há { $hours } h { $minutes } min

journal.cli.journal.indexer.status.wait.minutes = mais antigo na fila: aguardando há { $minutes } min

journal.cli.journal.indexer.status.wait.seconds = mais antigo na fila: aguardando há { $seconds } s

journal.cli.journal.indexer.store.admission = falha ao admitir o processo de escrita do índice para { $operation }: { $cause }

journal.cli.journal.indexer.store.busy = o processo de escrita do índice está ocupado para { $operation }: { $cause }

journal.cli.journal.indexer.store.encoding = o caminho não é { $encoding } válido: { $path }

journal.cli.journal.indexer.store.generation = o índice de busca foi gravado por uma versão mais nova do { $brand } (geração do índice { $found }; esta versão lê até { $known }), por isso esta versão o deixa inalterado

journal.cli.journal.indexer.store.lookup.cause = { $lookup_command }: { $cause }

journal.cli.journal.indexer.store.missing = arquivo não encontrado: { $path }

journal.cli.journal.indexer.store.original = não foi possível verificar o arquivo original da lembrança em { $path }; o índice em cache foi mantido; tente novamente quando a origem puder ser lida: { $detail }

journal.cli.journal.indexer.store.outside = o arquivo está fora do diretório do diário: { $path }

journal.cli.journal.indexer.stream.json = falha no { $syntax } do marcador de fluxo em { $path }: { $error }

journal.cli.journal.indexer.stream.path = falha no caminho do marcador de fluxo de { $rel_segment }: { $error }

journal.cli.journal.indexer.stream.read = falha na leitura do marcador de fluxo em { $path }: { $error }

journal.cli.journal.indexer.warning = aviso: { $warning }

journal.cli.journal.init.already.done = o seu diário já está configurado. execute { $cmd } para verificá-lo.

journal.cli.journal.init.cancelled = configuração inicial cancelada.

journal.cli.journal.init.error.request = falha na solicitação de configuração inicial: { $message }

journal.cli.journal.init.error.utf8 = os argumentos de { $cmd } precisam ser UTF-8 válidos.

journal.cli.journal.init.finalized = a configuração inicial foi concluída.

journal.cli.journal.init.help = usage: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }configurar um diário novo pelo terminal, sem abrir um navegador.{ $line_break }{ $line_break }subcomandos:{ $line_break }  { $sub_status }    mostrar o progresso atual da configuração inicial e a marca{ $line_break }  { $sub_mark }      mostrar ou gerar de novo uma proposta de marca{ $line_break }  { $sub_lock }      bloquear permanentemente a marca proposta{ $line_break }  { $sub_thinking }  salvar uma escolha de pensamento ({ $choices }){ $line_break }  { $sub_finalize }  concluir a configuração inicial (opcional: { $flag_tz }){ $line_break }{ $line_break }opções de pensamento:{ $line_break }  { $tok_local }         executar um modelo neste computador{ $line_break }  { $tok_byo }           usar seu próprio modelo{ $line_break }  { $tok_conf }  usar processamento confidencial{ $line_break }  { $tok_later }         escolher depois{ $line_break }{ $line_break }opções:{ $line_break }  { $flag_accept }      bloquear a proposta de marca atual ou a recém-gerada{ $line_break }  { $flag_prop }  bloquear o ID de uma proposta específica{ $line_break }  { $flag_think }     escolher o pensamento ({ $choices }){ $line_break }  { $flag_tz }     definir um nome de fuso horário IANA{ $line_break }  { $flag_json }             imprimir saída legível por máquina

journal.cli.journal.init.help.v2 = usage: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }configurar um diário novo pelo terminal, sem abrir um navegador.{ $line_break }{ $line_break }subcomandos:{ $line_break }  { $sub_status }    mostrar o progresso atual da configuração inicial, o nome e a marca{ $line_break }  { $sub_name }      salvar o nome que o seu diário usa para você{ $line_break }  { $sub_mark }      mostrar ou gerar de novo uma proposta de marca{ $line_break }  { $sub_lock }      bloquear permanentemente a marca proposta{ $line_break }  { $sub_thinking }  salvar uma escolha de pensamento ({ $choices }){ $line_break }  { $sub_finalize }  concluir a configuração inicial (opcionais: { $flag_name }, { $flag_tz }){ $line_break }{ $line_break }opções de pensamento:{ $line_break }  { $tok_local }         executar um modelo neste computador{ $line_break }  { $tok_byo }           usar seu próprio modelo{ $line_break }  { $tok_conf }  usar processamento confidencial{ $line_break }  { $tok_later }         escolher depois{ $line_break }{ $line_break }opções:{ $line_break }  { $flag_name }          definir o nome que o seu diário usa para você{ $line_break }  { $flag_accept }      bloquear a proposta de marca atual ou a recém-gerada{ $line_break }  { $flag_prop }  bloquear o ID de uma proposta específica{ $line_break }  { $flag_think }     escolher o pensamento ({ $choices }){ $line_break }  { $flag_tz }     definir um nome de fuso horário IANA{ $line_break }  { $flag_json }             imprimir saída legível por máquina

journal.cli.journal.init.mark.already.locked = a marca do seu diário já está bloqueada e não pode ser gerada de novo.

journal.cli.journal.init.mark.conflict = essa proposta de marca não é mais a atual. execute { $cmd } para ver o ID da proposta atual.

journal.cli.journal.init.mark.locked = Marca bloqueada: { $mark }

journal.cli.journal.init.mark.locked.mismatch = a marca do seu diário já está bloqueada em outro ID ({ $current }).

journal.cli.journal.init.name.error.invalid = digite seu nome como texto simples.

journal.cli.journal.init.name.error.path = digite um nome, não um caminho de arquivo.

journal.cli.journal.init.name.error.placeholder = digite um nome que você usa, não um rótulo genérico. seu diário usa esse nome para distinguir você das outras pessoas.

journal.cli.journal.init.name.error.required = digite o nome que você quer que seu diário use.

journal.cli.journal.init.name.saved = nome salvo: { $name }

journal.cli.journal.init.noninteractive.mark = a marca do seu diário ainda não está bloqueada. informe { $flag_a } ou { $flag_b }, ou execute primeiro { $cmd }.

journal.cli.journal.init.noninteractive.name = nenhum nome foi confirmado ainda. informe { $flag } ou execute primeiro { $cmd }.

journal.cli.journal.init.noninteractive.thinking = nenhuma opção de pensamento foi salva ainda. informe { $flag }.

journal.cli.journal.init.partial.mark.locked = nota: a marca do seu diário já está bloqueada permanentemente ({ $mark }).

journal.cli.journal.init.prompt.mark = bloquear esta marca, gerar uma nova ou sair? { $keys }:

journal.cli.journal.init.prompt.mark.invalid = digite { $lock } para bloquear, { $regen } para gerar de novo ou { $quit } para sair.

journal.cli.journal.init.prompt.name.default = seu nome [{ $default }] (pressione Enter para manter):

journal.cli.journal.init.prompt.name.required = seu nome (o primeiro nome, ou como chamam você):

journal.cli.journal.init.prompt.thinking = escolha o pensamento ({ $tok_local }, { $tok_byo }, { $tok_conf }, { $tok_later }):

journal.cli.journal.init.prompt.timezone = fuso horário (nome IANA, pressione Enter para manter o atual):

journal.cli.journal.init.recovery.paused = o seu diário está em pausa para recuperação. execute { $cmd } para verificá-lo.

journal.cli.journal.init.status.done = Configuração inicial: concluída

journal.cli.journal.init.status.mark.locked = Marca (bloqueada): { $mark }

journal.cli.journal.init.status.mark.proposed = Marca (proposta): { $mark }

journal.cli.journal.init.status.mark.unavailable = Marca: indisponível no momento

journal.cli.journal.init.status.mark.uncommitted = Marca: ainda não configurada

journal.cli.journal.init.status.name.confirmed = Nome: { $name }

journal.cli.journal.init.status.name.suggested = Nome: ainda não confirmado (sugestão: { $name })

journal.cli.journal.init.status.name.unset = Nome: ainda não definido

journal.cli.journal.init.status.pending = Configuração inicial: incompleta

journal.cli.journal.init.status.proposal = ID da proposta: { $id }

journal.cli.journal.init.status.recovery = Configuração inicial: em pausa para recuperação ({ $state })

journal.cli.journal.init.status.thinking.saved = Pensamento: { $choice }

journal.cli.journal.init.status.thinking.unset = Pensamento: ainda não escolhido

journal.cli.journal.init.thinking.download.failed = a escolha de pensamento { $local } foi salva, mas o download do modelo não começou: { $detail }

journal.cli.journal.init.thinking.label.byo = seu próprio modelo

journal.cli.journal.init.thinking.label.confidential = processamento confidencial

journal.cli.journal.init.thinking.local.unavailable = o pensamento local não está disponível neste computador. escolha uma destas opções: { $tok_byo } (seu próprio modelo), { $tok_conf } (processamento confidencial) ou { $tok_later }.

journal.cli.journal.init.thinking.saved = escolha de pensamento salva: { $choice }

journal.cli.journal.init.usage.flags.conflict = escolha { $flag_a } ou { $flag_b }, não os dois.

journal.cli.journal.init.usage.invalid.thinking = opção de pensamento desconhecida '{ $choice }'. opções válidas: { $tok_local }, { $tok_byo } (seu próprio modelo), { $tok_conf } (processamento confidencial) ou { $tok_later }.

journal.cli.journal.init.usage.missing.name = informe um nome depois de { $cmd } (por exemplo: { $example }).

journal.cli.journal.init.usage.missing.proposal = informe o ID da proposta obtido com { $cmd }.

journal.cli.journal.init.usage.missing.thinking = escolha uma opção de pensamento: { $tok_local }, { $tok_byo } (seu próprio modelo), { $tok_conf } (processamento confidencial) ou { $tok_later }.

journal.cli.journal.init.usage.missing.value = falta o valor de { $flag }.

journal.cli.journal.init.usage.unknown = opção ou argumento desconhecido para { $cmd }: { $arg }

journal.cli.journal.local.directory = não é um diretório de verdade: { $path }

journal.cli.journal.local.failure = { $invocation } { $token }: { $message }

journal.cli.journal.local.resolution.config = falha na resolução do diário: falha ao decodificar a configuração

journal.cli.journal.local.resolution.home = falha na resolução do diário: diretório pessoal indisponível

journal.cli.journal.local.unknown = operação local desconhecida

journal.cli.journal.lock.argument = argumento inesperado

journal.cli.journal.lock.failed = não foi possível remover o PIN do painel. tente novamente.

journal.cli.journal.lock.help = Uso: { $syntax }{ $line_break }{ $line_break }Remover o PIN do painel deste diário.

journal.cli.journal.lock.off = o PIN do painel está desativado.

journal.cli.journal.notify.error.facet = { $invocation }: erro: { $option } não é mais aceito. Coloque a seleção de faceta em { $action_flag }; por exemplo, { $action_flag } { $example }.

journal.cli.journal.notify.error.integer = { $invocation }: erro: argumento { $auto_dismiss_flag }: valor inteiro inválido: '{ $value }'

journal.cli.journal.notify.error.message = { $invocation }: erro: os seguintes argumentos são obrigatórios: { $positional }

journal.cli.journal.notify.error.unknown = { $invocation }: erro: argumentos não reconhecidos: { $token }

journal.cli.journal.notify.error.value = { $invocation }: erro: argumento { $option }: esperado um argumento

journal.cli.journal.notify.failed = Não foi possível enviar a notificação ({ $channel } está em execução?)

journal.cli.journal.notify.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                  { $message_options }{ $line_break }{ $line_break }Enviar uma notificação via { $channel }{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $positional }texto da mensagem da notificação{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $indent_2 }{ $title_option }{ $gap_9 }título da notificação{ $line_break }{ $indent_2 }{ $icon_option }{ $gap_11 }nome do ícone { $icon_set } (padrão: { $mailbox }){ $line_break }{ $indent_2 }{ $event_option }{ $gap_9 }nome do evento (padrão: { $default_show }{ $line_break }{ $indent_2 }{ $action_option }{ $gap_7 }caminho de URL a abrir ao clicar{ $line_break }{ $indent_2 }{ $app_option }{ $gap_13 }nome do app de origem{ $line_break }{ $indent_2 }{ $badge_option }{ $gap_9 }texto ou número do selo{ $line_break }{ $syntax_continuation_18 }{ $line_break }                        fechar automaticamente depois de N milissegundos{ $line_break }{ $indent_2 }{ $no_dismiss_option }{ $gap_10 }impedir que a notificação seja dispensada{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }Ativar a saída detalhada{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }Ativar o registro de depuração

journal.cli.journal.notify.sent = Notificação enviada

journal.cli.journal.notify.utf8 = falha no notify nativo do diário: os argumentos do titular não são UTF-8 válidos

journal.cli.journal.process.admission = falha na admissão do processo do diário: { $detail }

journal.cli.journal.process.body = falha ao iniciar o processo nativo do diário: não há implementação nativa para { $token }

journal.cli.journal.process.launch = falha ao iniciar o processo nativo do diário: { $error }

journal.cli.journal.recovery.error.creds.field = o campo '{ $field }' no arquivo de credenciais de armazenamento está ausente ou é inválido.

journal.cli.journal.recovery.error.creds.json = não foi possível ler o arquivo de credenciais de armazenamento como um objeto { $json }.

journal.cli.journal.recovery.error.creds.read = não foi possível ler o arquivo de credenciais de armazenamento ({ $reason }).

journal.cli.journal.recovery.error.key.cancelled = digitação da chave de recuperação cancelada.

journal.cli.journal.recovery.error.key.empty = a chave de recuperação não pode estar vazia.

journal.cli.journal.recovery.error.key.large = a chave de recuperação informada é grande demais.

journal.cli.journal.recovery.error.key.read = não foi possível ler a chave de recuperação ({ $reason }).

journal.cli.journal.recovery.error.key.tty = não há terminal interativo disponível para pedir a chave de recuperação sem exibi-la. informe { $flag_a } ou { $flag_b }.

journal.cli.journal.recovery.error.request = falha na solicitação de recuperação: { $message }

journal.cli.journal.recovery.error.utf8 = os argumentos de { $cmd } precisam ser UTF-8 válidos.

journal.cli.journal.recovery.help = usage: { $cmd }{ $line_break }{ $line_break }examinar, tentar novamente ou parar a recuperação em pausa do diário neste computador, sem um dispositivo pareado.{ $line_break }{ $line_break }subcomandos:{ $line_break }  { $sub_status }  mostrar se o seu diário está em pausa para recuperação{ $line_break }  { $sub_retry }   tentar novamente uma restauração de recuperação pendente{ $line_break }  { $sub_stop }    parar uma restauração de recuperação em andamento{ $line_break }{ $line_break }opções de nova tentativa:{ $line_break }  { $flag_file }     ler a chave de recuperação de um arquivo{ $line_break }  { $flag_stdin }           ler a chave de recuperação da entrada padrão{ $line_break }  { $flag_snap }              verificar o ID de instantâneo esperado{ $line_break }  { $flag_sub }          verificar a subárvore esperada{ $line_break }  { $flag_byo }  ler de um arquivo as credenciais do próprio armazenamento{ $line_break }  { $flag_broker }       confirmar a URL do portal de serviços para atualizar as credenciais de backup salvas{ $line_break }  { $flag_json }                         imprimir saída legível por máquina

journal.cli.journal.recovery.not.paused = o seu diário não está em pausa para recuperação.

journal.cli.journal.recovery.retry.accepted = a restauração de recuperação foi concluída.

journal.cli.journal.recovery.retry.prompt = chave de recuperação:

journal.cli.journal.recovery.status.active.no = Em andamento: não

journal.cli.journal.recovery.status.active.unknown = Em andamento: desconhecido

journal.cli.journal.recovery.status.active.yes = Em andamento: sim

journal.cli.journal.recovery.status.snapshot = Instantâneo: { $snapshot }

journal.cli.journal.recovery.status.source.byo = Fonte: seu próprio armazenamento ({ $backend }, { $repository })

journal.cli.journal.recovery.status.source.hosted = Fonte: backup criptografado (operado por { $company })

journal.cli.journal.recovery.status.state = Recuperação: { $state }

journal.cli.journal.recovery.status.subtree = Subárvore: { $subtree }

journal.cli.journal.recovery.stop.done = recuperação interrompida.

journal.cli.journal.recovery.usage.key.argv = informe a chave de recuperação com { $flag_a }, { $flag_b } ou no pedido que não a exibe, e não na linha de comando.

journal.cli.journal.recovery.usage.key.conflict = escolha { $flag_a } ou { $flag_b }, não os dois.

journal.cli.journal.recovery.usage.missing.value = falta o valor de { $flag }.

journal.cli.journal.recovery.usage.unknown = opção ou argumento desconhecido para { $cmd }: { $arg }

journal.cli.journal.resolution.config = falha na resolução nativa do diário: falha ao decodificar a configuração

journal.cli.journal.resolution.home = falha na resolução nativa do diário: diretório pessoal indisponível

journal.cli.journal.root.inspect = falha na resolução nativa da raiz do projeto do diário: não foi possível examinar o executável atual: { $error }

journal.cli.journal.root.package = falha na resolução nativa da raiz do projeto do diário: não foi possível localizar a árvore de trabalho nem o pacote { $product } instalado a partir de { $path }

journal.cli.oauth.callback.failure = o acesso não foi concluído. volte ao seu diário e tente novamente

journal.cli.oauth.callback.success = você entrou. pode fechar esta aba e voltar ao seu diário

journal.cli.oauth.oura.callback.allowed = você autorizou no Oura. pode fechar esta aba; o terminal avisa quando a conexão for concluída.

journal.cli.oauth.oura.callback.declined = o Oura não foi conectado. você pode fechar esta aba.

journal.cli.oauth.oura.callback.rejected = autorização do Oura recusada.

journal.cli.path.create = não foi possível criar o diretório do diário ({ $source }): { $path }: { $error }

journal.cli.path.home = journal-path falhou: não foi possível determinar o diretório pessoal

journal.cli.path.utf8 = journal-path falhou: a configuração não é { $encoding } válido

journal.cli.social.failed = não foi possível concluir: { $detail }

journal.cli.social.follow.done = agora você segue o espaço que { $sharer } compartilhou com você.

journal.cli.social.receive.added = { $activity_quantity ->
    [one] { $sharer } compartilhou { $activities } atividade nova com você.
    [many] { $sharer } compartilhou { $activities } de atividades novas com você.
   *[other] { $sharer } compartilhou { $activities } atividades novas com você.
}

journal.cli.social.receive.failed = não foi possível ler o espaço que { $sharer } compartilhou com você: { $detail }

journal.cli.social.receive.none = nada novo de { $sharer }.

journal.cli.social.receive.nothing = você ainda não segue nenhum espaço.

journal.cli.social.receive.removed = { $activity_quantity ->
    [one] { $sharer } parou de compartilhar { $activities } atividade, por isso ela saiu do seu diário.
    [many] { $sharer } parou de compartilhar { $activities } de atividades, por isso elas saíram do seu diário.
   *[other] { $sharer } parou de compartilhar { $activities } atividades, por isso elas saíram do seu diário.
}

journal.cli.social.receive.updated = { $activity_quantity ->
    [one] { $sharer } atualizou { $activities } atividade que compartilhou com você.
    [many] { $sharer } atualizou { $activities } de atividades que compartilhou com você.
   *[other] { $sharer } atualizou { $activities } atividades que compartilhou com você.
}

journal.cli.social.resolve.done = { $account } é { $did }, com hospedagem em { $host }.

journal.cli.social.share.done = você compartilhou "{ $title }". envie este endereço do espaço às pessoas com quem compartilhou, para que os diários delas possam segui-lo:{ $line_break }{ $space }

journal.cli.social.signed.out = você ainda não entrou. comece com { $sign_in }

journal.cli.social.signin.declined = o acesso foi recusado, por isso nada mudou.

journal.cli.social.signin.done = acesso feito como { $account }.

journal.cli.social.signin.expired = o acesso não foi concluído a tempo. execute novamente para começar de novo.

journal.cli.social.signin.open = para entrar, abra este endereço no navegador:{ $line_break }{ $address }

journal.cli.social.status.account = acesso feito como { $account } em { $host }.

journal.cli.social.status.memories = { $memory_quantity ->
    [one] guardando { $memories } atividade compartilhada com você.
    [many] guardando { $memories } de atividades compartilhadas com você.
   *[other] guardando { $memories } atividades compartilhadas com você.
}

journal.cli.social.status.shares = { $share_quantity ->
    [one] compartilhando { $shares } atividade.
    [many] compartilhando { $shares } de atividades.
   *[other] compartilhando { $shares } atividades.
}

journal.cli.social.status.spaces = { $space_quantity ->
    [one] seguindo { $spaces } espaço.
    [many] seguindo { $spaces } de espaços.
   *[other] seguindo { $spaces } espaços.
}

journal.cli.social.sync.current = todas as atividades compartilhadas estão em dia.

journal.cli.social.sync.removed = { $activity_quantity ->
    [one] { $activities } atividade compartilhada que não está mais no seu diário foi removida.
    [many] { $activities } de atividades compartilhadas que não estão mais no seu diário foram removidas.
   *[other] { $activities } atividades compartilhadas que não estão mais no seu diário foram removidas.
}

journal.cli.social.sync.updated = { $activity_quantity ->
    [one] { $activities } atividade compartilhada atualizada.
    [many] { $activities } de atividades compartilhadas atualizadas.
   *[other] { $activities } atividades compartilhadas atualizadas.
}

journal.cli.social.unshare.done = você parou de compartilhar essa atividade, e ela saiu de todos os espaços em que você a compartilhou.

journal.cli.social.unshare.unknown = essa atividade não está compartilhada.

journal.cli.social.usage = usage: { $syntax }{ $line_break }{ $line_break }compartilhar uma atividade do seu diário com pessoas que você escolher, por meio de um espaço na sua própria conta Atmosphere, e seguir espaços que outras pessoas compartilham com você. o seu diário guarda o que elas compartilham separado das suas próprias lembranças.

journal.cli.stats.arguments = usage: { $syntax }{ $line_break }{ $command }: erro: argumentos não reconhecidos: { $argument }

journal.cli.stats.cause.facet = erro no armazenamento de facetas: { $detail }

journal.cli.stats.cause.invalid.day = dia inválido { $day }; esperada uma data de calendário { $date_format }

journal.cli.stats.cause.io = não é possível acessar { $path }: { $detail }

journal.cli.stats.cause.path = erro no caminho do diário: { $detail }

journal.cli.stats.cause.read = erro na leitura do diário: { $detail }

journal.cli.stats.cause.schema = falha na validação das estatísticas: { $schema } é { $actual }; esperado { $expected }

journal.cli.stats.cause.timestamp = falha na validação das estatísticas: { $timestamp } não pode estar vazio

journal.cli.stats.cause.validation = falha na validação das estatísticas: { $detail }

journal.cli.stats.cause.write = erro na gravação atômica do diário: { $detail }

journal.cli.stats.configuration = Erro ao carregar a configuração diária do diário: { $error }

journal.cli.stats.day.cache = Falha ao salvar o cache do dia { $day }: { $error }

journal.cli.stats.enumerate = Erro ao enumerar os dias do diário: { $error }

journal.cli.stats.help = usage: { $syntax }{ $line_break }{ $line_break }Analisar um diário { $brand } e gerar estatísticas{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }exibir esta mensagem de ajuda e sair{ $line_break }{ $indent_2 }{ $no_cache_option }{ $gap_5 }Desativar o cache por dia (forçar uma nova análise de todos os dias){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }Ativar a saída detalhada{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }Ativar o registro de depuração

journal.cli.stats.overrides = falha ao validar as estatísticas: não foi possível ler substituições de tarefas de processamento em { $path }

journal.cli.stats.publication.durable = publicado; durabilidade incerta: { $source }

journal.cli.stats.publication.observed = publicado; observação incerta: { $source }

journal.cli.stats.roots = journal-stats falhou: { $error }

journal.cli.stats.saved = Estatísticas salvas em { $path }

journal.cli.stats.tokens.directory = Falha na leitura do diretório de tokens: { $path }

journal.cli.stats.tokens.json = { $json_format } de token inválido em { $path }: { $error }

journal.cli.stats.tokens.load = Falha ao carregar o cache de tokens de { $path }: { $error }

journal.cli.stats.tokens.read = Falha na leitura de tokens em { $path }: { $error }

journal.cli.stats.tokens.save = Falha ao salvar o cache de tokens de { $path }: { $error }

journal.cli.stats.validate = Erro ao validar { $filename }: { $error }

journal.cli.stats.write = Erro ao gravar { $filename }: { $error }

journal.cli.stats.written = { $days ->
    [one] Estatísticas de { $days } dia gravadas em { $path }
    [many] Estatísticas de { $days } de dias gravadas em { $path }
   *[other] Estatísticas de { $days } dias gravadas em { $path }
}

journal.cli.transcribe.audio.directory = O arquivo de áudio precisa estar em um diretório de segmento ({ $pattern }), mas o diretório pai é: { $parent }

journal.cli.transcribe.audio.format = Formato de áudio não aceito: { $extension }. Formatos aceitos: { $formats }

journal.cli.transcribe.audio.missing = Arquivo de áudio não encontrado.{ $line_break }  Tentado como absoluto:      { $absolute }{ $line_break }  Tentado relativo ao diário: { $relative }

journal.cli.transcribe.backend.choice = argumento { $backend_flag }: escolha inválida: '{ $backend }' (escolha entre { $choices })

journal.cli.transcribe.backend.duplicate = argumento { $backend_flag }: só pode ser informado uma vez

journal.cli.transcribe.batch.day = { $count ->
    [one] { $verb }: não foi possível ler { $count } dia
    [many] { $verb }: não foi possível ler { $count } de dias
   *[other] { $verb }: não foi possível ler { $count } dias
}

journal.cli.transcribe.batch.day.record = { $verb }: não foi possível ler { $count } dia(s)

journal.cli.transcribe.batch.failed = transcrição: { $failed } com falha

journal.cli.transcribe.claim.input.cancelled = verificação da entrada de processamento cancelada

journal.cli.transcribe.claim.input.changed.commit = a entrada de processamento mudou antes da publicação

journal.cli.transcribe.claim.input.changed.open = a entrada de processamento mudou durante a abertura

journal.cli.transcribe.claim.input.changed.read = a entrada de processamento mudou durante a leitura

journal.cli.transcribe.claim.input.no.attempt = a entrada não tem tentativa de saída

journal.cli.transcribe.claim.input.not.file = a entrada de processamento não é um arquivo simples

journal.cli.transcribe.claim.lock.invalid = entrada de trava persistente inválida: { $name }

journal.cli.transcribe.claim.lock.missing = o diretório pai da trava persistente está ausente: { $path }

journal.cli.transcribe.claim.lock.mode = a entrada de trava persistente tem o modo { $mode }; esperado 600: { $path }

journal.cli.transcribe.claim.lock.namespace = a entrada de trava persistente mudou durante a obtenção: { $path }

journal.cli.transcribe.claim.lock.parent.changed = o diretório pai da trava persistente mudou durante a obtenção: { $path }

journal.cli.transcribe.claim.parent.missing = falta o diretório pai

journal.cli.transcribe.claim.root.absent = a raiz do diário não existe

journal.cli.transcribe.claim.root.absolute = a raiz do diário precisa ser um caminho absoluto

journal.cli.transcribe.claim.root.ancestor = a raiz canônica do diário tem um diretório acima que não é UTF-8

journal.cli.transcribe.claim.root.canonical.absolute = a raiz canônica do diário não é absoluta

journal.cli.transcribe.claim.root.changed = a origem do diário mudou durante a obtenção

journal.cli.transcribe.claim.root.component = a raiz canônica do diário não tem componente final

journal.cli.transcribe.claim.root.directory = a raiz do diário não é um diretório

journal.cli.transcribe.claim.root.invalid = raiz do diário inválida { $path }: { $detail }

journal.cli.transcribe.claim.root.io = { $operation }: { $reason }

journal.cli.transcribe.claim.root.unsupported = a raiz do diário { $path } não é aceita: { $detail }

journal.cli.transcribe.claim.segment.not.covered = o segmento não está coberto por estas tentativas de saída

journal.cli.transcribe.claim.target.name = falta o nome do alvo da trava

journal.cli.transcribe.config.backend = { $key } inválido na configuração do diário; escolha um destes: { $backends }

journal.cli.transcribe.error.asset.absent = não foi possível encontrar um recurso de modelo não vazio { $asset }; procurado em { $paths }

journal.cli.transcribe.error.asset.digest = o recurso de modelo { $asset } em { $path } tem { $code_sha256 } { $actual }; esperado { $expected }

journal.cli.transcribe.error.asset.executable = não foi possível determinar o executável atual: { $error }

journal.cli.transcribe.error.asset.override = { $code_solstone_transcribe_model_assets_dir }={ $directory } não fornece um recurso de modelo não vazio { $asset }

journal.cli.transcribe.error.audio.budget = limite de { $limit } amostras decodificadas excedido em { $path }

journal.cli.transcribe.error.audio.corrupt = entrada de áudio corrompida { $path }: { $detail }

journal.cli.transcribe.error.audio.empty = a entrada de áudio está vazia: { $path }

journal.cli.transcribe.error.audio.ffmpeg = erro do { $code_ffmpeg } em { $path }: { $detail }

journal.cli.transcribe.error.audio.flush = { $iterations ->
    [one] { $flushed ->
        [one] a gravação das amostras pendentes do reamostrador não convergiu em { $path } depois de { $iterations } iteração ({ $flushed } amostra gravada; { $remaining } ainda em atraso)
        [many] a gravação das amostras pendentes do reamostrador não convergiu em { $path } depois de { $iterations } iteração ({ $flushed } de amostras gravadas; { $remaining } ainda em atraso)
       *[other] a gravação das amostras pendentes do reamostrador não convergiu em { $path } depois de { $iterations } iteração ({ $flushed } amostras gravadas; { $remaining } ainda em atraso)
    }
    [many] { $flushed ->
        [one] a gravação das amostras pendentes do reamostrador não convergiu em { $path } depois de { $iterations } de iterações ({ $flushed } amostra gravada; { $remaining } ainda em atraso)
        [many] a gravação das amostras pendentes do reamostrador não convergiu em { $path } depois de { $iterations } de iterações ({ $flushed } de amostras gravadas; { $remaining } ainda em atraso)
       *[other] a gravação das amostras pendentes do reamostrador não convergiu em { $path } depois de { $iterations } de iterações ({ $flushed } amostras gravadas; { $remaining } ainda em atraso)
    }
   *[other] { $flushed ->
        [one] a gravação das amostras pendentes do reamostrador não convergiu em { $path } depois de { $iterations } iterações ({ $flushed } amostra gravada; { $remaining } ainda em atraso)
        [many] a gravação das amostras pendentes do reamostrador não convergiu em { $path } depois de { $iterations } iterações ({ $flushed } de amostras gravadas; { $remaining } ainda em atraso)
       *[other] a gravação das amostras pendentes do reamostrador não convergiu em { $path } depois de { $iterations } iterações ({ $flushed } amostras gravadas; { $remaining } ainda em atraso)
    }
}

journal.cli.transcribe.error.audio.io = erro de { $code_i_o } em { $path }: { $error }

journal.cli.transcribe.error.audio.sample.rate = taxa de amostragem { $code_wav } inválida: { $rate }

journal.cli.transcribe.error.audio.samples = nenhuma amostra de áudio decodificada de { $path }

journal.cli.transcribe.error.audio.sidecar.create = não é possível criar o arquivo acompanhante { $code_f32le } { $path }: { $error }

journal.cli.transcribe.error.audio.sidecar.sync = não é possível sincronizar o arquivo acompanhante { $code_f32le } { $path }: { $error }

journal.cli.transcribe.error.audio.sidecar.write = não é possível gravar o arquivo acompanhante { $code_f32le } { $path }: { $error }

journal.cli.transcribe.error.audio.stream = não há fluxo de áudio em { $path }

journal.cli.transcribe.error.audio.wav.size = { $samples ->
    [one] os dados WAV são grandes demais para um campo { $riff_u32 }: { $samples } amostra
    [many] os dados WAV são grandes demais para um campo { $riff_u32 }: { $samples } de amostras
   *[other] os dados WAV são grandes demais para um campo { $riff_u32 }: { $samples } amostras
}

journal.cli.transcribe.error.backend.memory = nenhum mecanismo { $code_stt } viável (memória disponível: { $available }, piso local: { $floor })

journal.cli.transcribe.error.backend.platform = o mecanismo { $code_stt } está indisponível nesta plataforma: { $backend }

journal.cli.transcribe.error.cancelled = transcrição incorporada cancelada antes da publicação

journal.cli.transcribe.error.claim = não foi possível obter a posse da transcrição de { $path }: { $detail }

journal.cli.transcribe.error.confidential.confidential.audio.handling.is.disabled = o tratamento confidencial de áudio está desativado

journal.cli.transcribe.error.confidential.confidential.lane.blocks.stt.backend.backend.raw.audio = a faixa confidencial bloqueia o mecanismo { $code_stt } { $backend }; o áudio bruto precisa continuar local

journal.cli.transcribe.error.confidential.failure = transcrição confidencial { $reason }: { $detail }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.status = o { $code_stt } hospedado retornou { $code_http } { $status }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.unauthorized = o { $code_stt } hospedado retornou { $code_http } 401

journal.cli.transcribe.error.confidential.the.confidential.admission.probe.failed = a sondagem de admissão confidencial falhou

journal.cli.transcribe.error.confidential.the.confidential.attestation.channel.is.not.ready = o canal de atestação confidencial não está pronto

journal.cli.transcribe.error.confidential.the.confidential.endpoint.has.no.credential = o endpoint confidencial não tem credencial

journal.cli.transcribe.error.confidential.the.confidential.lane.has.no.confidential.byo.endpoint = a faixa confidencial não tem um endpoint { $code_byo } confidencial

journal.cli.transcribe.error.confidential.the.confidential.lane.is.no.longer.active = a faixa confidencial não está mais ativa

journal.cli.transcribe.error.confidential.word.a.word.entry.was.blank = uma entrada de palavra estava em branco

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.a.required.key = faltava uma chave obrigatória em uma entrada de palavra

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.end = faltava `end` em uma entrada de palavra

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.start = faltava `start` em uma entrada de palavra

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.word = faltava `word` em uma entrada de palavra

journal.cli.transcribe.error.confidential.word.a.word.entry.was.not.an.object = uma entrada de palavra não era um objeto

journal.cli.transcribe.error.confidential.word.contract = a resposta do { $code_stt } hospedado violou o contrato { $code_json } detalhado: { $detail }

journal.cli.transcribe.error.confidential.word.response.had.no.words.array = a resposta não tinha um array words

journal.cli.transcribe.error.confidential.word.response.had.text.but.no.word.timings = a resposta tinha texto, mas nenhuma marcação de tempo por palavra

journal.cli.transcribe.error.confidential.word.response.was.not.an.object = a resposta não era um objeto

journal.cli.transcribe.error.confidential.word.response.was.not.json = a resposta não era { $code_json }

journal.cli.transcribe.error.confidential.word.word.key.was.not.a.finite.number.found = `{ $key }` da palavra não era um número finito (encontrado: { $found })

journal.cli.transcribe.error.coreml.failure = { $code_parakeet } { $code_coreml } { $reason }: { $detail }

journal.cli.transcribe.error.coreml.helper.json.was.not.an.object = o { $code_json } do auxiliar não era um objeto

journal.cli.transcribe.error.coreml.helper.response.has.invalid.key = a resposta do auxiliar tem um { $key } inválido

journal.cli.transcribe.error.coreml.helper.response.missing.key = falta { $key } na resposta do auxiliar

journal.cli.transcribe.error.coreml.helper.response.missing.token.timings = falta { $code_token_timings } na resposta do auxiliar

journal.cli.transcribe.error.coreml.helper.returned.transcript.text.without.token.timings = o auxiliar retornou texto de transcrição sem marcações de tempo dos tokens

journal.cli.transcribe.error.coreml.helper.token.timings.collapsed.to.no.words = as marcações de tempo dos tokens do auxiliar não geraram nenhuma palavra

journal.cli.transcribe.error.coreml.helper.version.json.was.not.an.object = o { $code_json } da versão do auxiliar não era um objeto

journal.cli.transcribe.error.coreml.helper.version.response.missing.field = falta { $field } na resposta de versão do auxiliar

journal.cli.transcribe.error.coreml.missing.stderr.pipe = falta o pipe de { $code_stderr }

journal.cli.transcribe.error.coreml.missing.stdout.pipe = falta o pipe de { $code_stdout }

journal.cli.transcribe.error.coreml.name.reader.panicked = o leitor de { $name } teve um panic

journal.cli.transcribe.error.coreml.parakeet.coreml.model.is.not.installed.yet.path = o modelo { $code_parakeet } { $code_coreml } ainda não está instalado: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.exited.with.status = o auxiliar do { $code_parakeet } terminou com { $status }

journal.cli.transcribe.error.coreml.parakeet.helper.is.missing.path = falta o auxiliar do { $code_parakeet }: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.a.file.path = o auxiliar do { $code_parakeet } não é um arquivo: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.executable.path = o auxiliar do { $code_parakeet } não é executável: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out = o auxiliar do { $code_parakeet } excedeu o tempo limite

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out.after.seconds.s = o auxiliar do { $code_parakeet } excedeu o tempo limite depois de { $seconds } s

journal.cli.transcribe.error.coreml.publication.busy = a trava de publicação do { $code_parakeet } { $code_coreml } está ocupada

journal.cli.transcribe.error.coreml.token.timing.must.be.an.object = a marcação de tempo de um token precisa ser um objeto

journal.cli.transcribe.error.cpp.device.must.be.one.of.auto.cpu = o dispositivo precisa ser um destes: { $code_auto_cpu }

journal.cli.transcribe.error.cpp.failure = { $code_parakeet_cpp } { $reason }: { $detail }

journal.cli.transcribe.error.cpp.parakeet.cpp.is.only.supported.on.linux.and = { $code_parakeet_cpp } só é aceito no linux e no windows

journal.cli.transcribe.error.cpp.parakeet.server.is.not.ready.yet = o auxiliar do { $code_parakeet } ainda não está pronto.

journal.cli.transcribe.error.cpp.response.has.text.but.no.word.timings = a resposta tem texto, mas nenhuma marcação de tempo por palavra

journal.cli.transcribe.error.cpp.word.timing.contains.invalid.numeric.value = a marcação de tempo de uma palavra contém um valor numérico inválido

journal.cli.transcribe.error.cpp.word.timing.text.was.blank = o texto de uma marcação de tempo de palavra estava em branco

journal.cli.transcribe.error.input.inspect = não foi possível examinar a entrada { $path }: { $detail }

journal.cli.transcribe.error.orphan = não foi possível remover o { $code_npz } órfão { $path }: { $detail }

journal.cli.transcribe.error.payload.parent = o destino da transcrição não tem diretório pai

journal.cli.transcribe.error.process.admission = falha na admissão da inicialização hospedada: { $reason }

journal.cli.transcribe.error.process.capability = capacidade do host indisponível: { $needed }

journal.cli.transcribe.error.process.command = não é possível iniciar um comando vazio

journal.cli.transcribe.error.process.confirm = falha na confirmação pós-inicialização do pid { $pid }: { $error }

journal.cli.transcribe.error.process.explicit = esta autoridade não está explicitamente sem proprietário

journal.cli.transcribe.error.process.identity = não foi possível obter a identidade vinculada ao nascimento do pid iniciado { $pid }

journal.cli.transcribe.error.process.log = não foi possível preparar o log operacional: { $error }

journal.cli.transcribe.error.process.output = a saída do processo filho está indisponível

journal.cli.transcribe.error.process.spawn = não foi possível iniciar o processo filho: { $error }

journal.cli.transcribe.error.process.terminate = não foi possível encerrar o processo filho: { $error }

journal.cli.transcribe.error.process.unowned.reason = o motivo de { $code_explicitlyunowned } não pode estar vazio

journal.cli.transcribe.error.speaker.analysis = falha na análise de quem falou: { $stage }/{ $reason }

journal.cli.transcribe.error.statement.field = uma frase da transcrição completa não tem um { $field } válido

journal.cli.transcribe.error.terminal.payload = não foi possível preparar a carga final: { $detail }

journal.cli.transcribe.error.terminal.payload.path = não foi possível preparar ou remover a carga final { $path }: { $detail }

journal.cli.transcribe.error.terminal.request = não foi possível serializar a solicitação do processo de escrita final: { $detail }

journal.cli.transcribe.error.transcript.payload = não foi possível preparar a carga da transcrição: { $detail }

journal.cli.transcribe.error.transcript.payload.path = não foi possível preparar ou remover a carga da transcrição { $path }: { $detail }

journal.cli.transcribe.error.transcript.request = não foi possível serializar a solicitação do processo de escrita da transcrição: { $detail }

journal.cli.transcribe.error.vad.contract.exit = erro de contrato do auxiliar { $code_vad } (código de saída { $code }): { $detail }

journal.cli.transcribe.error.vad.contract.exit.stderr = erro de contrato do auxiliar { $code_vad } (código de saída { $code }): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.contract.signal = erro de contrato do auxiliar { $code_vad } (sem código de saída): { $detail }

journal.cli.transcribe.error.vad.contract.signal.stderr = erro de contrato do auxiliar { $code_vad } (sem código de saída): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.could.not.create.vad.input.directory.error = não foi possível criar o diretório de entrada do { $code_vad }: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.error = não foi possível remover o diretório de entrada do { $code_vad }: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.input.remains.in = não foi possível remover o diretório de entrada do { $code_vad }: a entrada continua em uso

journal.cli.transcribe.error.vad.could.not.send.vad.request.error = não foi possível enviar a solicitação do { $code_vad }: { $error }

journal.cli.transcribe.error.vad.could.not.serialize.vad.request.error = não foi possível serializar a solicitação do { $code_vad }: { $error }

journal.cli.transcribe.error.vad.error.empty = a resposta de erro do { $code_vad } estava vazia

journal.cli.transcribe.error.vad.error.many = a resposta de erro do { $code_vad } tinha mais de uma linha

journal.cli.transcribe.error.vad.error.utf8 = a resposta de erro do { $code_vad } não era { $code_utf_8 }: { $error }

journal.cli.transcribe.error.vad.helper = auxiliar { $code_vad } { $reason } (código de saída { $code }): { $detail }

journal.cli.transcribe.error.vad.launch.failed = não foi possível iniciar o auxiliar { $code_vad } { $path }: { $detail }

journal.cli.transcribe.error.vad.response.empty = a resposta do { $code_vad } estava vazia

journal.cli.transcribe.error.vad.response.many = a resposta do { $code_vad } tinha mais de uma linha

journal.cli.transcribe.error.vad.response.utf8 = a resposta do { $code_vad } não era { $code_utf_8 }: { $error }

journal.cli.transcribe.error.vad.vad.error.response.lacks.schema.reason.or.detail = falta schema, reason ou detail na resposta de erro do { $code_vad }

journal.cli.transcribe.error.vad.vad.error.response.must.be.an.object = a resposta de erro do { $code_vad } precisa ser um objeto

journal.cli.transcribe.error.vad.vad.error.response.violates.its.schema = a resposta de erro do { $code_vad } viola o próprio esquema

journal.cli.transcribe.error.vad.vad.error.response.was.not.json.error = a resposta de erro do { $code_vad } não era { $code_json }: { $error }

journal.cli.transcribe.error.vad.vad.helper.stdin.was.unavailable = o { $code_stdin } do auxiliar { $code_vad } estava indisponível

journal.cli.transcribe.error.vad.vad.helper.terminated.without.an.exit.code = o auxiliar { $code_vad } terminou sem código de saída

journal.cli.transcribe.error.vad.vad.response.has.an.unknown.schema = a resposta do { $code_vad } tem um esquema desconhecido

journal.cli.transcribe.error.vad.vad.response.has.no.boolean.has.speech = a resposta do { $code_vad } não tem o booleano { $code_has_speech }

journal.cli.transcribe.error.vad.vad.response.has.no.non.empty.field = a resposta do { $code_vad } não tem { $field } não vazio

journal.cli.transcribe.error.vad.vad.response.has.no.non.negative.finite.field = a resposta do { $code_vad } não tem { $field } finito e não negativo

journal.cli.transcribe.error.vad.vad.response.has.no.speech.array = a resposta do { $code_vad } não tem o array speech

journal.cli.transcribe.error.vad.vad.response.must.be.an.object = a resposta do { $code_vad } precisa ser um objeto

journal.cli.transcribe.error.vad.vad.response.was.not.json.error = a resposta do { $code_vad } não era { $code_json }: { $error }

journal.cli.transcribe.error.vad.vad.speech.entry.ends.before.it.starts = uma entrada de fala do { $code_vad } termina antes de começar

journal.cli.transcribe.error.vad.vad.speech.entry.has.no.valid.field.sample.index = uma entrada de fala do { $code_vad } não tem um índice de amostra { $field } válido

journal.cli.transcribe.error.vad.vad.speech.entry.must.be.an.object = uma entrada de fala do { $code_vad } precisa ser um objeto

journal.cli.transcribe.error.vad.wait.failed = não foi possível esperar o auxiliar { $code_vad }: { $detail }

journal.cli.transcribe.error.vad.write = não foi possível gravar a entrada do { $code_vad }: { $detail }

journal.cli.transcribe.error.voice.wait = a transcrição somente de voz está aguardando: { $detail }

journal.cli.transcribe.error.windows.admission.deadline.exceeded = a admissão do auxiliar com limite não terminou dentro do prazo

journal.cli.transcribe.error.windows.blocked = { $detail }; a limpeza de um auxiliar anterior bloqueia a admissão: { $blockers }

journal.cli.transcribe.error.windows.cancelled = o auxiliar com limite foi cancelado

journal.cli.transcribe.error.windows.cleanup = { $detail }; a limpeza estava incompleta no retorno: { $cleanup }

journal.cli.transcribe.error.windows.cleanup.blocked = { $detail }; a limpeza estava incompleta no retorno: { $cleanup }; a limpeza de um auxiliar anterior bloqueia a admissão: { $blockers }

journal.cli.transcribe.error.windows.cleanup.contended = a admissão da limpeza do auxiliar com limite está em disputa

journal.cli.transcribe.error.windows.cleanup.pending = a limpeza anterior de um auxiliar com limite bloqueia a admissão

journal.cli.transcribe.error.windows.current.directory.not.directory = o diretório atual do auxiliar com limite não é um diretório

journal.cli.transcribe.error.windows.current.directory.outside.package = o diretório atual do auxiliar com limite está fora da raiz do pacote dele

journal.cli.transcribe.error.windows.current.directory.unavailable = não foi possível obter o caminho canônico do diretório atual do auxiliar com limite

journal.cli.transcribe.error.windows.deadline.exceeded = o auxiliar com limite não terminou dentro do prazo

journal.cli.transcribe.error.windows.executable.not.file = o executável do auxiliar com limite não é um arquivo comum

journal.cli.transcribe.error.windows.executable.outside.package = o executável do auxiliar com limite está fora da raiz do pacote dele

journal.cli.transcribe.error.windows.executable.unavailable = não foi possível obter o caminho canônico do executável do auxiliar com limite

journal.cli.transcribe.error.windows.input.limit.exceeded = a entrada do auxiliar com limite excede o limite em bytes declarado

journal.cli.transcribe.error.windows.input.write.failed = o processo de escrita da entrada do auxiliar com limite falhou

journal.cli.transcribe.error.windows.io.worker.start.failed = não foi possível iniciar a thread de { $code_i_o } de { $stream } do auxiliar com limite

journal.cli.transcribe.error.windows.job.not.quiescent = a conclusão do auxiliar com limite não deixou o Job em repouso

journal.cli.transcribe.error.windows.launch.failed = o auxiliar com limite falhou antes de haver uma identidade própria do processo filho

journal.cli.transcribe.error.windows.launch.finalization.failed = falha na finalização da inicialização nativa: { $detail }

journal.cli.transcribe.error.windows.missing.system.root = o ambiente do auxiliar com limite precisa conter um { $code_systemroot } não vazio

journal.cli.transcribe.error.windows.output.limit.exceeded = a saída { $stream } do auxiliar com limite excedeu o limite em bytes declarado

journal.cli.transcribe.error.windows.output.read.failed = o leitor da saída { $stream } do auxiliar com limite falhou

journal.cli.transcribe.error.windows.package.root.unavailable = não foi possível obter o caminho canônico da raiz do pacote do auxiliar com limite

journal.cli.transcribe.error.windows.path.environment.refused = o ambiente do auxiliar com limite não pode conter { $code_path }

journal.cli.transcribe.error.windows.path.not.representable = o caminho do auxiliar com limite não pode ser representado pela interface gerenciada de comandos do Windows

journal.cli.transcribe.error.windows.process.observation.failed = falha ao acompanhar o processo do auxiliar com limite

journal.cli.transcribe.error.windows.zero.limit = o limite em bytes de { $stream } do auxiliar com limite não pode ser zero

journal.cli.transcribe.error.windows.zero.timeout = o tempo limite do auxiliar com limite não pode ser zero

journal.cli.transcribe.error.writer.base.time.us.of.day.is.outside.a.day = { $code_base_time_us_of_day } está fora de um dia

journal.cli.transcribe.error.writer.byte.count.does.not.match.shape = { $code_byte_count } não corresponde à forma

journal.cli.transcribe.error.writer.byte.count.is.too.large = { $code_byte_count } é grande demais

journal.cli.transcribe.error.writer.cancelled = a publicação da transcrição foi cancelada antes da admissão

journal.cli.transcribe.error.writer.destination = o destino já existe: { $path }

journal.cli.transcribe.error.writer.dtype.must.be.float32.le = { $code_dtype } precisa ser { $code_float32_le }

journal.cli.transcribe.error.writer.duration.and.noisy.must.be.provided.together = duration e noisy precisam ser informados juntos

journal.cli.transcribe.error.writer.durations.s.count.does.not.match.shape = o número de { $code_durations_s } não corresponde à forma

journal.cli.transcribe.error.writer.durations.s.must.be.finite.f32.values = { $code_durations_s } precisa ter valores { $code_f32 } finitos

journal.cli.transcribe.error.writer.encoder.must.be.nonempty = encoder não pode estar vazio

journal.cli.transcribe.error.writer.field.must.be.a.boolean = { $field } precisa ser um booleano

journal.cli.transcribe.error.writer.field.must.be.a.finite.number = { $field } precisa ser um número finito

journal.cli.transcribe.error.writer.field.must.be.a.string = { $field } precisa ser uma string

journal.cli.transcribe.error.writer.field.must.be.an.array = { $field } precisa ser um array

journal.cli.transcribe.error.writer.field.must.be.an.integer = { $field } precisa ser um inteiro

journal.cli.transcribe.error.writer.field.must.be.an.unsigned.integer = { $field } precisa ser um inteiro sem sinal

journal.cli.transcribe.error.writer.header.numbers.must.be.finite = os números do cabeçalho precisam ser finitos

journal.cli.transcribe.error.writer.id.range = id precisa estar em { $code_1_i32_max }

journal.cli.transcribe.error.writer.invalid.f32.payload.chunk = bloco de carga { $code_f32 } inválido

journal.cli.transcribe.error.writer.jsonl.path.and.npz.path.must.be.sibling.files = { $code_jsonl_path } e { $code_npz_path } precisam ser arquivos irmãos com o mesmo nome-base

journal.cli.transcribe.error.writer.missing.required.field.key = falta o campo obrigatório { $key }

journal.cli.transcribe.error.writer.noisy.s.is.required.when.noisy.rms.is.present = { $code_noisy_s } é obrigatório quando { $code_noisy_rms } está presente

journal.cli.transcribe.error.writer.npz.cancelled = cancelado

journal.cli.transcribe.error.writer.npz.count = o { $code_npz } tem um número de membros inesperado

journal.cli.transcribe.error.writer.npz.members = os membros do { $code_npz } não correspondem ao contrato do arquivo acompanhante da transcrição

journal.cli.transcribe.error.writer.npz.missing = falta o membro { $name } no { $code_npz }

journal.cli.transcribe.error.writer.npz.parent = o destino npz não tem diretório pai

journal.cli.transcribe.error.writer.npz.readback = o membro { $name } do { $code_npz } não foi lido de volta igual

journal.cli.transcribe.error.writer.output.path.has.no.parent = o caminho de saída não tem diretório pai

journal.cli.transcribe.error.writer.output.paths.must.be.nonempty = os caminhos de saída não podem estar vazios

journal.cli.transcribe.error.writer.payload.finite = a carga de representações vetoriais não é finita na linha { $row }, coluna { $column }

journal.cli.transcribe.error.writer.payload.format.must.be.raw.f32le.row.major.v1 = { $code_payload_format } precisa ser { $code_raw_f32le_row_major_v1 }

journal.cli.transcribe.error.writer.payload.size.does.not.match.byte.count = o tamanho da carga não corresponde a { $code_byte_count }

journal.cli.transcribe.error.writer.prior.jsonl.snapshot.is.missing = falta o instantâneo jsonl anterior

journal.cli.transcribe.error.writer.prior.npz.snapshot.is.missing = falta o instantâneo npz anterior

journal.cli.transcribe.error.writer.prior.restore.refused = a restauração do estado anterior foi recusada

journal.cli.transcribe.error.writer.private.stage.is.missing = falta a área de preparação privada

journal.cli.transcribe.error.writer.private.transcript.copy.did.not.match.the.staged.file = a cópia privada da transcrição não correspondeu ao arquivo preparado

journal.cli.transcribe.error.writer.private.transcript.jsonl.is.missing = falta o jsonl privado da transcrição

journal.cli.transcribe.error.writer.rounded.header.number.is.not.json.representable = o número arredondado do cabeçalho não pode ser representado em { $code_json }

journal.cli.transcribe.error.writer.schema = esquema desconhecido: { $schema }

journal.cli.transcribe.error.writer.segment.meta.must.be.an.object = { $code_segment_meta } precisa ser um objeto

journal.cli.transcribe.error.writer.shape.byte.count.overflows = o número de bytes da forma estoura o limite

journal.cli.transcribe.error.writer.shape.must.be.row.count.width = a forma precisa ser { $code_row_count_256 }

journal.cli.transcribe.error.writer.shape.row.count.is.too.large = o número de linhas da forma é grande demais

journal.cli.transcribe.error.writer.speaker.evidence.multi.fraction.is.required.with.speaker.evidence = { $code_speaker_evidence_multi_fraction } é obrigatório com { $code_speaker_evidence }

journal.cli.transcribe.error.writer.speaker.evidence.version.is.required.with.speaker.evidence = { $code_speaker_evidence_version } é obrigatório com { $code_speaker_evidence }

journal.cli.transcribe.error.writer.speaker.must.be.a.string.integer.null.or.absent = speaker precisa ser uma string, um inteiro, null ou estar ausente

journal.cli.transcribe.error.writer.speech.loud.windows.is.required.when.loud.windows.is = { $code_speech_loud_windows } é obrigatório quando { $code_loud_windows } é positivo

journal.cli.transcribe.error.writer.stage.path.already.exists = o caminho de preparação já existe

journal.cli.transcribe.error.writer.stage.path.is.a.symlink = o caminho de preparação é um link simbólico

journal.cli.transcribe.error.writer.stage.path.is.not.a.private.directory = o caminho de preparação não é um diretório privado

journal.cli.transcribe.error.writer.stale.npz.unlink.refused = a remoção do npz desatualizado foi recusada

journal.cli.transcribe.error.writer.statement = frase da transcrição { $index }: { $detail }

journal.cli.transcribe.error.writer.statement.duplicate = a frase da transcrição { $index } repete o id { $id }

journal.cli.transcribe.error.writer.statement.id.is.not.a.transcript.statement.id = o ID da frase não é um ID de frase da transcrição

journal.cli.transcribe.error.writer.statement.id.is.outside.i32 = o ID da frase está fora de { $code_i32 }

journal.cli.transcribe.error.writer.statement.id.missing = falta o id na frase da transcrição { $index }

journal.cli.transcribe.error.writer.statement.ids.count.does.not.match.shape = o número de { $code_statement_ids } não corresponde à forma

journal.cli.transcribe.error.writer.statement.ids.must.be.unique = os IDs das frases precisam ser únicos

journal.cli.transcribe.error.writer.statement.text.ended.before.its.trimmed.length = o texto da frase terminou antes do comprimento sem os espaços das pontas

journal.cli.transcribe.error.writer.statement.text.is.not.valid.utf8 = o texto da frase não é { $code_utf_8 } válido

journal.cli.transcribe.error.writer.text.must.be.a.nonempty.string = text precisa ser uma string não vazia

journal.cli.transcribe.error.writer.turn.audio.duration.s.must.be.non.negative = { $code_audio_duration_s } não pode ser negativo

journal.cli.transcribe.error.writer.turn.boundary.suspect.must.be.true.if.present = { $code_turn_boundary_suspect } precisa ser true quando presente

journal.cli.transcribe.error.writer.turn.expected.version.expected.got.version = esperada a versão { $expected }; recebida: { $version }

journal.cli.transcribe.error.writer.turn.field.is.missing = falta { $field }

journal.cli.transcribe.error.writer.turn.field.must.be.finite = { $field } precisa ser finito

journal.cli.transcribe.error.writer.turn.invalid = { $code_speaker_turn_evidence } inválido: { $detail }

journal.cli.transcribe.error.writer.turn.range.index.end.s.end.s.exceeds.audio = intervalo { $index }: { $code_end_s } { $end_s } excede { $code_audio_duration_s } { $audio_duration_s }

journal.cli.transcribe.error.writer.turn.range.index.has.unexpected.keys = o intervalo { $index } tem chaves inesperadas

journal.cli.transcribe.error.writer.turn.range.index.is.an.exact.duplicate = o intervalo { $index } é uma duplicata exata

journal.cli.transcribe.error.writer.turn.range.index.is.inverted.start.s.start.s = o intervalo { $index } está invertido: { $code_start_s } { $start_s } > { $code_end_s } { $end_s }

journal.cli.transcribe.error.writer.turn.range.index.must.be.an.object = o intervalo { $index } precisa ser um objeto

journal.cli.transcribe.error.writer.turn.range.index.start.s.must.be.non.negative = intervalo { $index }: { $code_start_s } não pode ser negativo

journal.cli.transcribe.error.writer.turn.ranges.must.be.an.array = ranges precisa ser um array

journal.cli.transcribe.error.writer.turn.ranges.must.be.sorted.range.index.is.out = ranges precisa estar ordenado: o intervalo { $index } está fora de ordem

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.has.unexpected.keys = o indício de turnos de fala tem chaves inesperadas

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.must.be.an.object = o indício de turnos de fala precisa ser um objeto

journal.cli.transcribe.error.writer.turn.version.must.be.a.string = version precisa ser uma string

journal.cli.transcribe.error.writer.zip.central.extra.at.extra.at.error = campo extra central em { $extra_at }: { $error }

journal.cli.transcribe.error.writer.zip.central.header.at.central.header.start.error = cabeçalho central em { $central_header_start }: { $error }

journal.cli.transcribe.error.writer.zip.central.name.at.name.at.error = nome central em { $name_at }: { $error }

journal.cli.transcribe.error.writer.zip.central.record.extends.beyond.archive = o registro central ultrapassa o fim do arquivo compactado

journal.cli.transcribe.error.writer.zip.central.signature.at.central.header.start = assinatura central em { $central_header_start }

journal.cli.transcribe.error.writer.zip.cp437.scalar = escalar { $code_cp437 }

journal.cli.transcribe.error.writer.zip.flagged.name.is.not.utf8 = o nome sinalizado não é { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.local.header.at.header.start.error = cabeçalho local em { $header_start }: { $error }

journal.cli.transcribe.error.writer.zip.local.signature.at.header.start = assinatura local em { $header_start }

journal.cli.transcribe.error.writer.zip.raw.and.exposed.central.populations.disagree = as listas centrais bruta e exposta divergem

journal.cli.transcribe.error.writer.zip.raw.central.member.was.lost.from.the.zip = um membro central bruto se perdeu do índice do ZIP

journal.cli.transcribe.error.writer.zip.repeated.exposed.central.coordinate = coordenada central exposta repetida

journal.cli.transcribe.error.writer.zip.unicode.path.extra.crc.mismatch = o crc do campo extra de caminho unicode não confere

journal.cli.transcribe.error.writer.zip.unicode.path.extra.is.not.utf8 = o campo extra de caminho unicode não é { $code_utf_8 }

journal.cli.transcribe.error.writer.zip.unicode.path.extra.too.small = o campo extra de caminho unicode é pequeno demais

journal.cli.transcribe.error.writer.zip.unproved = nome do membro { $index } do zip não comprovado: { $detail }

journal.cli.transcribe.error.writer.zip.unreadable = arquivo zip ilegível: { $detail }

journal.cli.transcribe.error.writer.zip.zip.member.name.collision.name = colisão de nomes de membros no zip: { $name }

journal.cli.transcribe.feed.failure = falha ao alimentar o grupo de possíveis falantes com { $path }: { $detail }

journal.cli.transcribe.feed.parse = não foi possível interpretar a transcrição: { $detail }

journal.cli.transcribe.feed.pool.lock = falha na trava do grupo de possíveis falantes: { $detail }

journal.cli.transcribe.feed.pool.read = falha na leitura do grupo de possíveis falantes: { $detail }

journal.cli.transcribe.feed.pool.width = a largura dos centroides do grupo de possíveis falantes não confere

journal.cli.transcribe.feed.pool.write = falha na gravação do grupo de possíveis falantes: { $detail }

journal.cli.transcribe.feed.read = não foi possível ler a transcrição: { $detail }

journal.cli.transcribe.feed.unreadable = não foi possível ler a transcrição concluída nem as representações vetoriais

journal.cli.transcribe.file.failed = { $file }: a transcrição falhou ({ $reason }); detalhes: { $output }

journal.cli.transcribe.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $line_break }Transcrever arquivos de áudio usando { $stt } substituível e análise nativa de quem falou{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }  { $input }            Caminho do arquivo de áudio em um diretório de segmento do diário, por exemplo{ $line_break }                        { $sample }{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $indent_2 }{ $all_option }{ $gap_17 }Transcrever em lote todos os segmentos de áudio não processados do{ $line_break }                        diário{ $line_break }{ $indent_2 }{ $redo_option }{ $gap_16 }Reprocessar o arquivo, sobrescrevendo as saídas existentes{ $line_break }{ $syntax_continuation_16 }{ $line_break }                        mecanismo de { $stt } a usar (substitui a configuração e o padrão{ $line_break }                        automático baseado nos recursos){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }Ativar a saída detalhada{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }Ativar o registro de depuração

journal.cli.transcribe.installation.capability.mismatch = a capacidade de geração não corresponde à instalação atual

journal.cli.transcribe.installation.coded = { $code }: { $detail }

journal.cli.transcribe.installation.fd.platform = { $fd }: plataforma não aceita

journal.cli.transcribe.installation.grant.kind = tipo de permissão de geração inesperado

journal.cli.transcribe.installation.grant.required = a permissão de geração autenticada está ausente ou duplicada

journal.cli.transcribe.installation.helper.parent = { $helper }: o executável atual não tem diretório pai

journal.cli.transcribe.installation.id.encoding = ID de geração que não é { $unicode }

journal.cli.transcribe.installation.lock.kind = a trava de geração não é um arquivo comum

journal.cli.transcribe.installation.metadata.malformed = metadados de geração malformados

journal.cli.transcribe.installation.metadata.partial = metadados de geração parciais

journal.cli.transcribe.installation.metadata.required = faltam os metadados de geração

journal.cli.transcribe.installation.metadata.unverified = os metadados de geração não têm uma capacidade de inicialização autenticada

journal.cli.transcribe.installation.obsolete = marcador de descritor de geração obsoleto do { $windows }

journal.cli.transcribe.installation.platform = { $code }: { $platform }/{ $architecture }

journal.cli.transcribe.installation.provenance = a proveniência da inicialização de geração não corresponde a esta raiz

journal.cli.transcribe.installation.stamp = { $code }: { $path }: { $error }

journal.cli.transcribe.installation.token.encoding = token de geração que não é { $unicode }

journal.cli.transcribe.owner.running = o seu diário está em execução e transcreve as gravações por conta própria. em vez disso, traga a gravação com '{ $import }'.

journal.cli.transcribe.owner.stopped = o seu diário não está em execução. inicie-o com '{ $up }' e depois traga a gravação com '{ $import }'; o seu diário a transcreve.

journal.cli.transcribe.selection.conflict = não é possível usar { $all_flag } e { $input } juntos

journal.cli.transcribe.selection.missing = informe { $input } ou { $all_flag }

journal.cli.transcribe.sound.all.windows.failed = a etiquetagem de sons falhou em todas as janelas: { $detail }

journal.cli.transcribe.sound.engine.absent = o mecanismo ced não está instalado

journal.cli.transcribe.sound.failed = a etiquetagem de sons falhou: { $error }

journal.cli.transcribe.sound.helper.executable = o binário auxiliar do ced não é executável: { $path }

journal.cli.transcribe.sound.helper.io = falha de E/S no auxiliar do ced: { $detail }

journal.cli.transcribe.sound.helper.large = a resposta do ced excedeu 64 MiB

journal.cli.transcribe.sound.helper.missing = falta o binário auxiliar do ced: { $path }

journal.cli.transcribe.sound.helper.parent = o executável atual não tem diretório pai

journal.cli.transcribe.sound.helper.response = a resposta do auxiliar do ced não era um JSON válido: { $detail }

journal.cli.transcribe.sound.helper.spawn = não foi possível iniciar o auxiliar do ced: { $detail }

journal.cli.transcribe.sound.helper.unresolved = auxiliar do ced sem resolução: { $detail }

journal.cli.transcribe.sound.helper.windows = o CED exige o chamador do host Windows

journal.cli.transcribe.sound.package.platform = plataforma CED não aceita: { $os }/{ $arch }

journal.cli.transcribe.sound.package.windows.runtime = a verificação do pacote CED do Windows exige um ambiente de execução do Windows

journal.cli.transcribe.sound.prepare = a etiquetagem de sons não conseguiu preparar o áudio: { $error }

journal.cli.transcribe.sound.probe.helper.unexpected = o auxiliar de sondagem do ced retornou uma resposta inesperada: { $response }

journal.cli.transcribe.sound.probe.unexpected = a sondagem do ced retornou uma resposta inesperada: { $response }

journal.cli.transcribe.sound.schema = a etiquetagem de sons retornou um esquema de resposta inesperado

journal.cli.transcribe.sound.unsupported = etiquetagem de sons desativada: os recursos do ced não são aceitos em { $os }/{ $arch }

journal.cli.transcribe.sound.window.count = a etiquetagem de sons retornou um número de janelas inesperado

journal.cli.transcribe.sound.window.ok = a etiquetagem de sons retornou uma janela sem o campo { $field }

journal.cli.transcribe.sound.windows.launch = falha ao iniciar o auxiliar do CED: { $error }

journal.cli.transcribe.sound.windows.library = a biblioteca de solicitação do CED não corresponde ao pacote assinado

journal.cli.transcribe.sound.windows.package.bin = o executável em execução não está no diretório bin do pacote

journal.cli.transcribe.sound.windows.package.member = a carga assinada do app CED recusa { $member }: { $error }

journal.cli.transcribe.sound.windows.package.parent = o executável em execução não tem um diretório que o contenha

journal.cli.transcribe.sound.windows.package.root = o diretório bin do pacote não tem raiz de pacote

journal.cli.transcribe.sound.windows.probe = o auxiliar do CED retornou uma resposta de sondagem inválida

journal.cli.transcribe.sound.windows.root = { $variable } não está definido

journal.cli.transcribe.sound.windows.signed = o CED do Windows exige o auxiliar do pacote assinado e o comando declarado dele

journal.cli.transcribe.stage.confidential.cap = o áudio tem { $seconds } s e enviaria { $bytes } bytes; o STT confidencial aceita no máximo { $limit } bytes

journal.cli.transcribe.stage.confidential.verification.clear = a verificação da transcrição confidencial não foi removida para { $path }: { $error }

journal.cli.transcribe.stage.confidential.verification.record = a verificação da transcrição confidencial não foi registrada para { $path }: { $error }

journal.cli.transcribe.stage.embedded.missing.draft = o percurso de reconhecimento não tem fila em disco de rascunho

journal.cli.transcribe.stage.embedded.range.missing = falta o intervalo do turno mesclado

journal.cli.transcribe.stage.embedded.scratch = não foi possível criar a área temporária incorporada: { $error }

journal.cli.transcribe.stage.output.parent = o caminho da transcrição não tem diretório pai

journal.cli.transcribe.stage.owner.deleted.unrecorded = o arquivo original somente de voz foi excluído, mas o evento de exclusão não foi registrado

journal.cli.transcribe.stage.owner.helper.outdated = o auxiliar de análise de quem falou é anterior aos intervalos de sobreposição e aos turnos de fala

journal.cli.transcribe.stage.owner.not.deleted = o arquivo original somente de voz não foi excluído agora: { $outcome }

journal.cli.transcribe.stage.owner.save.or.disable = salve uma voz na página quem falou ou desative { $setting }

journal.cli.transcribe.stage.owner.save.to.finish = salve uma voz na página quem falou para concluir esta gravação filtrada

journal.cli.transcribe.summary = { $processed } processados, { $skipped } ignorados (já transcritos)

journal.cli.transcribe.summary.deferred = { $processed } processados, { $skipped } ignorados (já transcritos), { $deferred } adiados (o provedor não está pronto, haverá nova tentativa)

journal.cli.transcribe.summary.deferred.failed = { $processed } processados, { $skipped } ignorados (já transcritos), { $deferred } adiados (o provedor não está pronto, haverá nova tentativa), { $failed } com falha

journal.cli.transcribe.summary.failed = { $processed } processados, { $skipped } ignorados (já transcritos), { $failed } com falha

journal.cli.transcribe.usage.error = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $command }: erro: { $message }

journal.cli.journal.recovery.retry.storage.needed = esta restauração copia do seu próprio armazenamento, e seu diário não tem as credenciais de armazenamento. abra seu diário em um navegador e digite-as lá. ou coloque os dados de armazenamento com que você começou em um arquivo JSON, com `repository`, `backend` e `credentials`, e execute isto de novo com `--byo-credentials-file` e o caminho do arquivo.

journal.cli.transcribe.claim.lock.entry.wrong.kind = { $kind ->
    [directory] a entrada da trava persistente precisa ser um arquivo comum, mas é um diretório: { $path }
    [symlink] a entrada da trava persistente precisa ser um arquivo comum, mas é um link simbólico: { $path }
    [fifo] a entrada da trava persistente precisa ser um arquivo comum, mas é um pipe nomeado: { $path }
    [socket] a entrada da trava persistente precisa ser um arquivo comum, mas é um socket: { $path }
    [reparse_point] a entrada da trava persistente precisa ser um arquivo comum, mas é um ponto de nova análise: { $path }
   *[other] a entrada da trava persistente não é um arquivo comum: { $path }
}

journal.cli.transcribe.claim.lock.parent.wrong.kind = { $kind ->
    [regular_file] o item pai da trava persistente precisa ser um diretório, mas é um arquivo comum: { $path }
    [symlink] o item pai da trava persistente precisa ser um diretório, mas é um link simbólico: { $path }
    [fifo] o item pai da trava persistente precisa ser um diretório, mas é um pipe nomeado: { $path }
    [socket] o item pai da trava persistente precisa ser um diretório, mas é um socket: { $path }
    [reparse_point] o item pai da trava persistente precisa ser um diretório, mas é um ponto de nova análise: { $path }
   *[other] o item pai da trava persistente não é um diretório: { $path }
}

journal.cli.transcribe.sound.helper.exit.code = o auxiliar do ced encerrou com código { $code }: { $stderr }

journal.cli.transcribe.sound.helper.exit.stopped = o auxiliar do ced foi encerrado antes de terminar: { $stderr }

journal.cli.transcribe.sound.helper.timeout.seconds = o auxiliar do ced não encerrou em { $seconds } segundos

journal.cli.transcribe.sound.probe.helper.exit.code = o auxiliar de sondagem do ced encerrou com código { $code }: { $stderr }

journal.cli.transcribe.sound.probe.helper.exit.stopped = o auxiliar de sondagem do ced foi encerrado antes de terminar: { $stderr }

journal.cli.client.erase.backups.unavailable.here = erro: seu diário não consegue remover itens dos seus backups. passe { $skip_backups } para apagar apenas do seu diário.

journal.cli.journal.archive.stopped.try.again = tente novamente e, se parar de novo, procure ajuda.

journal.cli.journal.help.overview.v3 = { $invocation } - o diário neste computador{ $line_break }{ $line_break }usage: { $syntax }{ $line_break }{ $line_break }comandos comuns:{ $line_break }{ $common }{ $line_break }{ $line_break }comandos locais e de manutenção:{ $line_break }{ $local }{ $line_break }{ $line_break }comandos de serviço e de pipeline:{ $line_break }{ $processes }{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }exibir esta ajuda{ $line_break }{ $indent_2 }{ $version_option }{ $gap_1 }exibir a versão{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_1 }ativar modo detalhado

journal.cli.journal.facet.retire.trashed = '{ $name }' está na lixeira; recupere em configurações ou apague primeiro para aposentar o nome

journal.cli.journal.archive.import.hidden.choices = os lugares ou nomes que você ocultou no arquivo compactado também estão ocultos aqui.

journal.cli.journal.archive.import.hidden.partial = alguns lugares ou nomes do arquivo compactado agora estão ocultos aqui.

journal.cli.journal.archive.space.floor = esta cópia pode deixar espaço de menos para o seu diário. a exportação será executada mesmo assim.

journal.cli.journal.archive.space.short = esta cópia pode não caber no disco que você escolheu. a exportação será executada mesmo assim.

journal.cli.transcribe.parakeet.not.installed = os arquivos de fala do Parakeet não estão neste computador. baixe-os com { $command } e execute isto novamente.
