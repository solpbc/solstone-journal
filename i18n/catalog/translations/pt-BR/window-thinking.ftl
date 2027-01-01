journal.setup.installer.cleanup.failed = falha na limpeza da admissão do instalador: { $error }

journal.setup.installer.control.timed.out = o controle do instalador excedeu o tempo limite

journal.setup.installer.control.unavailable = controle do instalador indisponível

journal.setup.installer.directory.unavailable = diretório do instalador indisponível

journal.setup.installer.exited = o instalador encerrou antes da admissão ({ $code })

journal.setup.installer.identity.unavailable = identidade do instalador indisponível

journal.setup.installer.job.authority = autoridade sobre o Job do instalador indisponível

journal.setup.installer.job.cleanup = falha na limpeza do Job do instalador: { $error }

journal.setup.installer.lease.busy = a trava de instalação está ocupada

journal.setup.installer.process.identity.invalid = identidade do processo do instalador inválida

journal.setup.installer.process.identity.unavailable = identidade do processo do instalador indisponível

journal.setup.installer.process.observation.unavailable = observação do processo do instalador indisponível

journal.setup.installer.registry.unavailable = registro do instalador indisponível

journal.setup.installer.still.running = o instalador ainda está em execução

journal.setup.installer.stopped = o instalador foi parado

journal.setup.installer.timed.out = a admissão do instalador excedeu o tempo limite

journal.setup.installer.tree.not.reaped = árvore de processos não recolhida: { $reason }; survivors={ $survivors }

journal.setup.service.failed = falha ao iniciar o serviço (saída { $status })

journal.setup.step.exit = a etapa { $step } saiu com o código { $status }

journal.setup.step.failed = a etapa falhou

journal.setup.step.timeout = a etapa { $step } excedeu o tempo limite após { $seconds } s

journal.setup.step.warning = aviso da etapa

journal.setup.welcome.body = o app { $platform_name } recebe o que você compartilha com ele, e tudo vai para o seu diário.

journal.setup.welcome.title = boas-vindas ao { $platform_name }.

journal.window.describe.notification.blocked.chatgpt.not.eligible = esta conta do ChatGPT não pode ser usada para o pensamento. escolha outro provedor na página de pensamento

journal.window.describe.notification.blocked.chatgpt.sign.in.required = você saiu do ChatGPT. entre novamente na página de pensamento

journal.window.describe.notification.blocked.confidential.access.ended = o processamento confidencial não está ativo para este diário. abra a página de pensamento para ver o motivo

journal.window.describe.notification.blocked.provider.key.invalid = seu provedor de IA recusou a sua chave. verifique a chave na página de pensamento

journal.window.describe.notification.blocked.provider.key.missing = seu provedor de IA precisa de uma chave. adicione uma na página de pensamento

journal.window.describe.notification.blocked.title = as descrições de tela estão em pausa

journal.window.location.day.area.unnamed = sem nenhuma cidade com nome por perto ({ $area })

journal.window.location.day.checkin = um check-in { $location }, hora da publicação: { $time }.

journal.window.location.day.empty = a localização foi mantida, mas nenhuma leitura pôde ser nomeada.

journal.window.location.day.heading = localização em { $date }

journal.window.location.day.instant = às { $time }

journal.window.location.day.moment = { $date } às { $clock }

journal.window.location.day.nearby.list = perto de { $leading } e { $last }

journal.window.location.day.place.context = { $specific }; { $broader }

journal.window.location.day.place.inside = em { $place }, dentro de { $inside }

journal.window.location.day.place.named = em { $owner_name } (um lugar que você nomeou); { $location }

journal.window.location.day.readings.area = { $quantity ->
    [one] leituras { $area }, { $when }: { $count } leitura de { $device }.
    [many] leituras { $area }, { $when }: { $count } de leituras de { $device }.
   *[other] leituras { $area }, { $when }: { $count } leituras de { $device }.
}

journal.window.location.day.readings.area.approximate = { $quantity ->
    [one] leituras { $area }, { $when }: { $count } leitura aproximada de { $device }.
    [many] leituras { $area }, { $when }: { $count } de leituras aproximadas de { $device }.
   *[other] leituras { $area }, { $when }: { $count } leituras aproximadas de { $device }.
}

journal.window.location.day.readings.unlocated = { $quantity ->
    [one] leituras, { $when }: { $count } leitura de { $device }.
    [many] leituras, { $when }: { $count } de leituras de { $device }.
   *[other] leituras, { $when }: { $count } leituras de { $device }.
}

journal.window.location.day.readings.unlocated.approximate = { $quantity ->
    [one] leituras, { $when }: { $count } leitura aproximada de { $device }.
    [many] leituras, { $when }: { $count } de leituras aproximadas de { $device }.
   *[other] leituras, { $when }: { $count } leituras aproximadas de { $device }.
}

journal.window.location.day.stay = uma estadia que o seu diário calculou a partir de { $count } leituras de { $device } { $location }: primeira leitura { $first }, última { $last }.

journal.window.location.day.visit = uma visita informada por { $device } { $location }: { $arrival }, { $departure }.

journal.window.mcp.owner.diagnostic.activity.path = não foi possível ler o registro de atividade: { $error }

journal.window.mcp.owner.diagnostic.facet.id = a faceta { $name } não tem um id estável; execute { $command_solstone_journal_backfill_facet_ids }

journal.window.mcp.owner.diagnostic.facet.read = não foi possível ler a faceta { $name }: { $error }

journal.window.mcp.owner.diagnostic.facet.unknown = faceta desconhecida { $name }

journal.window.mcp.owner.diagnostic.facets.list = não foi possível listar as facetas declaradas: { $error }

journal.window.mcp.owner.diagnostic.label.ascii.control = bytes de controle { $literal_ascii } não são permitidos

journal.window.mcp.owner.diagnostic.label.boundary = o rótulo precisa começar e terminar com um caractere alfanumérico

journal.window.mcp.owner.diagnostic.label.disallowed.byte = só são permitidos letras { $literal_ascii }, dígitos, espaços, '.', '_' e '-'

journal.window.mcp.owner.diagnostic.label.empty = o rótulo não pode ficar vazio

journal.window.mcp.owner.diagnostic.label.too.long = o rótulo deve ter no máximo 64 bytes

journal.window.mcp.owner.diagnostic.oauth.binding.mismatch = a solicitação { $literal_oauth } não corresponde à transação vinculada

journal.window.mcp.owner.diagnostic.oauth.client.not.found = o cliente { $literal_oauth } não foi encontrado

journal.window.mcp.owner.diagnostic.oauth.code.expired = o código de autorização { $literal_oauth } expirou

journal.window.mcp.owner.diagnostic.oauth.directory = não foi possível preparar o diretório { $literal_mcp } { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.entry.too.large = a entrada do armazenamento { $literal_oauth } excede o limite de tamanho

journal.window.mcp.owner.diagnostic.oauth.invalid.grant = a concessão { $literal_oauth } é inválida

journal.window.mcp.owner.diagnostic.oauth.invalid.token = o token { $literal_oauth } é inválido

journal.window.mcp.owner.diagnostic.oauth.lock = não foi possível bloquear o armazenamento { $literal_mcp } { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.malformed = o armazenamento { $literal_mcp } { $literal_oauth } está malformado

journal.window.mcp.owner.diagnostic.oauth.no.active.pairing = nenhum código de pareamento ativo

journal.window.mcp.owner.diagnostic.oauth.pairing.locked = o código de pareamento está bloqueado

journal.window.mcp.owner.diagnostic.oauth.pairing.mismatch = o código de pareamento é inválido

journal.window.mcp.owner.diagnostic.oauth.permission = não foi possível armazenar a permissão escolhida

journal.window.mcp.owner.diagnostic.oauth.quota = cota do armazenamento { $literal_oauth } atingida

journal.window.mcp.owner.diagnostic.oauth.randomness = não foi possível obter aleatoriedade { $literal_oauth } completa

journal.window.mcp.owner.diagnostic.oauth.read = não foi possível ler o armazenamento { $literal_mcp } { $literal_oauth }

journal.window.mcp.owner.diagnostic.oauth.refresh.reused = o token de atualização { $literal_oauth } foi reutilizado

journal.window.mcp.owner.diagnostic.oauth.state.too.large = o armazenamento { $literal_oauth } excede o limite de tamanho

journal.window.mcp.owner.diagnostic.oauth.transaction.exhausted = a transação de autorização { $literal_oauth } está esgotada

journal.window.mcp.owner.diagnostic.oauth.transaction.expired = a transação de autorização { $literal_oauth } expirou

journal.window.mcp.owner.diagnostic.oauth.transaction.not.found = a transação de autorização { $literal_oauth } não foi encontrada

journal.window.mcp.owner.diagnostic.oauth.unsupported.schema = o armazenamento { $literal_mcp } { $literal_oauth } tem um esquema não aceito

journal.window.mcp.owner.diagnostic.oauth.write = não foi possível gravar o armazenamento { $literal_mcp } { $literal_oauth }

journal.window.mcp.owner.diagnostic.permission.agent.state.fault = não foi possível determinar se o estado do agente está em pausa

journal.window.mcp.owner.diagnostic.permission.connection.not.found = conexão não encontrada: { $key }

journal.window.mcp.owner.diagnostic.permission.directory = não foi possível preparar o diretório de permissões: { $error }

journal.window.mcp.owner.diagnostic.permission.invalid.connection.key = formato de chave de conexão inválido: { $key }

journal.window.mcp.owner.diagnostic.permission.lock = não foi possível bloquear o armazenamento de permissões: { $error }

journal.window.mcp.owner.diagnostic.permission.malformed = permissões malformadas em { $path }: { $reason }

journal.window.mcp.owner.diagnostic.permission.read = não foi possível ler as permissões em { $path }: { $error }

journal.window.mcp.owner.diagnostic.permission.unsupported.schema = versão de esquema { $schema } não aceita em { $path }

journal.window.mcp.owner.diagnostic.permission.write = não foi possível gravar as permissões: { $error }

journal.window.mcp.owner.diagnostic.token.directory = não foi possível preparar o diretório de tokens { $literal_mcp }: { $error }

journal.window.mcp.owner.diagnostic.token.duplicate.label = já existe um token Bearer com o rótulo { $label }

journal.window.mcp.owner.diagnostic.token.invalid.label = rótulo de token inválido: { $error }

journal.window.mcp.owner.diagnostic.token.invalid.token = o token Bearer é inválido

journal.window.mcp.owner.diagnostic.token.lock = não foi possível bloquear o armazenamento de tokens { $literal_mcp }: { $error }

journal.window.mcp.owner.diagnostic.token.malformed = o armazenamento de tokens { $literal_mcp } está malformado: { $path }

journal.window.mcp.owner.diagnostic.token.not.found = não existe nenhum token Bearer com o rótulo { $label }

journal.window.mcp.owner.diagnostic.token.randomness = não foi possível obter aleatoriedade completa para o token Bearer

journal.window.mcp.owner.diagnostic.token.read = não foi possível ler { $path }: { $error }

journal.window.mcp.owner.diagnostic.token.unsupported.schema = o armazenamento de tokens { $literal_mcp } tem um esquema { $schema } não aceito: { $path }

journal.window.mcp.owner.diagnostic.token.write = não foi possível gravar o armazenamento de tokens { $literal_mcp }: { $error }

journal.window.more.agents.count = { $quantity ->
    [one] { $count } conectado
    [many] { $count } conectados
   *[other] { $count } conectados
}

journal.window.more.coverage.start = desde { $date }

journal.window.more.entities.count = { $quantity ->
    [one] { $count } mantida
    [many] { $count } mantidas
   *[other] { $count } mantidas
}

journal.window.more.field.label.filter.views = filtrar páginas

journal.window.more.field.placeholder.type.to.filter.views = digite para filtrar páginas

journal.window.more.group.runs = como funciona

journal.window.more.group.shape = o que você organiza

journal.window.more.imports.count = { $quantity ->
    [one] { $count } importação
    [many] { $count } de importações
   *[other] { $count } importações
}

journal.window.more.items.count = { $quantity ->
    [one] { $count } item
    [many] { $count } de itens
   *[other] { $count } itens
}

journal.window.more.page.heading.more = mais

journal.window.more.pin.status.action.pin = { $view ->
    [agents] fixar agentes na barra lateral
    [activities] fixar atividades na barra lateral
    [backup] fixar backup na barra lateral
    [body] fixar corpo na barra lateral
    [curation] fixar sugestões na barra lateral
    [entities] fixar entidades na barra lateral
    [health] fixar estado na barra lateral
    [home] fixar hoje na barra lateral
    [import] fixar importação na barra lateral
    [map] fixar mapa na barra lateral
    [more] fixar mais na barra lateral
    [network] fixar rede na barra lateral
    [search] fixar busca na barra lateral
    [settings] fixar configurações na barra lateral
    [sources] fixar fontes na barra lateral
    [speakers] fixar quem falou na barra lateral
    [stats] fixar estatísticas na barra lateral
    [support] fixar suporte na barra lateral
    [thinking] fixar pensamento na barra lateral
    [transcripts] fixar transcrições na barra lateral
    [year] fixar ano na barra lateral
   *[other] fixar { $view_name } na barra lateral
}

journal.window.more.pin.status.action.unpin = { $view ->
    [agents] desafixar agentes da barra lateral
    [activities] desafixar atividades da barra lateral
    [backup] desafixar backup da barra lateral
    [body] desafixar corpo da barra lateral
    [curation] desafixar sugestões da barra lateral
    [entities] desafixar entidades da barra lateral
    [health] desafixar estado da barra lateral
    [home] desafixar hoje da barra lateral
    [import] desafixar importação da barra lateral
    [map] desafixar mapa da barra lateral
    [more] desafixar mais da barra lateral
    [network] desafixar rede da barra lateral
    [search] desafixar busca da barra lateral
    [settings] desafixar configurações da barra lateral
    [sources] desafixar fontes da barra lateral
    [speakers] desafixar quem falou da barra lateral
    [stats] desafixar estatísticas da barra lateral
    [support] desafixar suporte da barra lateral
    [thinking] desafixar pensamento da barra lateral
    [transcripts] desafixar transcrições da barra lateral
    [year] desafixar ano da barra lateral
   *[other] desafixar { $view_name } da barra lateral
}

journal.window.more.review.count = { $quantity ->
    [one] { $count } para revisar
    [many] { $count } para revisar
   *[other] { $count } para revisar
}

journal.window.more.suggestions.pending = { $count }{ $slot1 }para revisar

journal.window.more.text.no.devices.yet = nenhum dispositivo ainda

journal.window.more.text.none.yet = nada ainda

journal.window.more.text.not.set.up.yet = ainda não configurado

journal.window.more.text.nothing.to.review = nada para revisar

journal.window.more.text.nothing.yet = nada ainda

journal.window.more.tiles.state.counts = { $quantity ->
    [one] { $count } tile
    [many] { $count } de tiles
   *[other] { $count } tiles
}

journal.window.more.tiles.state.empty = nenhum ainda

journal.window.more.tiles.state.suggested = { $quantity ->
    [one] { $count } aguardando
    [many] { $count } aguardando
   *[other] { $count } aguardando
}

journal.window.more.tiles.state.updates = { $quantity ->
    [one] { $count } atualização
    [many] { $count } de atualizações
   *[other] { $count } atualizações
}

journal.window.more.tooltip.always.in.the.side.rail = sempre na barra lateral

journal.window.more.visible.text.couldn.t.save.that.try.again = não foi possível salvar isso. tente novamente.

journal.window.more.visible.text.every.view.your.journal.has.what = todas as páginas do seu diário: o que cada uma mostra e de onde vem o conteúdo.

journal.window.more.visible.text.no.views.match.that = nenhuma página corresponde a isso.

journal.window.more.window.explanation.fix.and.tidy.what.it.keeps = corrigir e organizar o que ele mantém

journal.window.more.window.explanation.set.it.up.and.keep.it = configurar e manter em funcionamento

journal.window.more.window.explanation.what.your.journal.keeps = o que o seu diário mantém

journal.window.more.window.explanation.your.days.as.your.journal.holds = os seus dias, como o seu diário os guarda

journal.window.speakers.accessible.name.apply.assignment = aplicar atribuição

journal.window.speakers.accessible.name.apply.correction = aplicar correção

journal.window.speakers.accessible.name.assign.speaker = atribuir quem falou

journal.window.speakers.accessible.name.correct.attribution = corrigir atribuição

journal.window.speakers.accessible.name.dismiss = dispensar

journal.window.speakers.accessible.name.find.a.voice.by.name = encontrar uma voz pelo nome

journal.window.speakers.accessible.name.segments = segmentos

journal.window.speakers.accessible.name.sort.voices = ordenar vozes

journal.window.speakers.attribution.attribution.response.a.required.field.is.missing = falta um campo obrigatório.

journal.window.speakers.attribution.attribution.response.detail.attribution.is.not.medium.confidence = a atribuição não é de confiança média

journal.window.speakers.attribution.attribution.response.detail.choose.two.different.speakers = Escolha duas pessoas diferentes.

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.is.hidden = A entidade '{ $speaker }' está oculta

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.is.not.a.person = A entidade '{ $speaker }' não é uma Pessoa. Selecione uma Pessoa existente que não esteja oculta.

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.not.found = Entidade '{ $speaker }' não encontrada

journal.window.speakers.attribution.attribution.response.detail.invalid.day.format = Formato de dia inválido

journal.window.speakers.attribution.attribution.response.detail.invalid.segment.key.or.stream = Chave de segmento ou fluxo inválido

journal.window.speakers.attribution.attribution.response.detail.invalid.stream = Fluxo inválido

journal.window.speakers.attribution.attribution.response.detail.invalid.stream.layout = Layout de fluxo inválido

journal.window.speakers.attribution.attribution.response.detail.missing.required.fields = Campos obrigatórios em falta

journal.window.speakers.attribution.attribution.response.detail.no.data.provided = Nenhum dado fornecido

journal.window.speakers.attribution.attribution.response.detail.no.speaker.labels.found = Nenhum rótulo de quem falou encontrado

journal.window.speakers.attribution.attribution.response.detail.pick.a.different.sentence.with.an = Escolha outra frase que tenha uma representação vetorial.

journal.window.speakers.attribution.attribution.response.detail.pick.a.sentence.without.a.speaker = Escolha uma frase sem pessoa atribuída.

journal.window.speakers.attribution.attribution.response.detail.regex.input.was.not.a.string = a entrada da expressão regular não era uma string

journal.window.speakers.attribution.attribution.response.detail.request.body.must.be.a.json = o corpo da solicitação precisa ser um objeto JSON

journal.window.speakers.attribution.attribution.response.detail.sentence.embedding.not.found = Representação vetorial da frase não encontrada

journal.window.speakers.attribution.attribution.response.detail.sentence.has.no.speaker.assignment.yet = a frase ainda não tem atribuição de quem falou

journal.window.speakers.attribution.attribution.response.detail.sentence.not.found.in.labels = Frase não encontrada nos rótulos

journal.window.speakers.attribution.attribution.response.detail.source.was.not.a.string = a fonte não era uma string

journal.window.speakers.attribution.attribution.response.detail.unknown.owner.contamination.reason.reason = motivo de voz misturada desconhecido:{ $slot1 }{ $reason }

journal.window.speakers.attribution.attribution.response.detail.use.a.valid.day.stream.and = Use um dia, um fluxo e um segmento válidos e depois escolha uma frase.

journal.window.speakers.attribution.attribution.response.detail.use.one.file.name.without.a = use um único nome de arquivo, sem caminho

journal.window.speakers.attribution.attribution.response.one.of.those.values.couldn.t = não foi possível usar um desses valores.

journal.window.speakers.attribution.attribution.response.source.name.is.invalid = o nome da fonte é inválido.

journal.window.speakers.attribution.attribution.response.that.change.couldn.t.be.applied = não foi possível aplicar essa alteração porque a frase não está no estado certo.

journal.window.speakers.attribution.attribution.response.that.day.couldn.t.be.used = não foi possível usar esse dia.

journal.window.speakers.attribution.attribution.response.that.json.request.couldn.t.be = não foi possível ler essa solicitação JSON.

journal.window.speakers.attribution.attribution.response.that.request.didn.t.finish = essa solicitação não terminou.

journal.window.speakers.attribution.attribution.response.that.request.had.no.data.in = essa solicitação não continha dados.

journal.window.speakers.attribution.attribution.response.that.segment.or.stream.couldn.t = não foi possível usar esse segmento ou fluxo.

journal.window.speakers.attribution.attribution.response.that.sentence.couldn.t.be.found = não foi possível encontrar essa frase. tente atualizar a página.

journal.window.speakers.attribution.attribution.response.that.speaker.command.can.t.run = esse comando sobre quem falou não pode ser executado até a sua voz estar configurada.

journal.window.speakers.attribution.attribution.response.that.speaker.command.couldn.t.run = não foi possível executar esse comando sobre quem falou porque a sua identidade configurada precisa de atenção.

journal.window.speakers.attribution.attribution.response.that.speaker.command.didn.t.finish = esse comando sobre quem falou não terminou.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.found = não foi possível encontrar essa pessoa.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.used = não foi possível usar essa entidade porque ela está oculta.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.used.variant2 = não foi possível usar essa entidade porque ela não é uma pessoa.

journal.window.speakers.attribution.attribution.response.that.speaker.review.couldn.t.be = não foi possível carregar essa revisão de quem falou.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.saved = não foi possível salvar essa voz porque ela é parecida demais com a sua.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.saved.variant2 = não foi possível salvar essa voz porque a referência da sua voz precisa de atenção.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.updated = não foi possível atualizar essa voz agora porque ela estava ocupada. tente novamente em instantes.

journal.window.speakers.attribution.attribution.response.those.speaker.attributions.couldn.t.be = não foi possível atualizar essas atribuições de quem falou agora porque elas estavam ocupadas. tente novamente em instantes.

journal.window.speakers.button.label.all = tudo

journal.window.speakers.button.label.confirm = confirmar ✓

journal.window.speakers.button.label.corrections = correções

journal.window.speakers.button.label.load.more.segments = carregar mais segmentos

journal.window.speakers.button.label.look.for.new.voices = procurar vozes sem nome

journal.window.speakers.button.label.needs.review = precisa de revisão

journal.window.speakers.button.label.show.sentences.and.details = mostrar frases e detalhes

journal.window.speakers.cli.owner.candidate.guidance = Confirme este candidato se for a sua voz.

journal.window.speakers.cli.suggest.candidate.pair = Par de vozes candidatas: similaridade { $similarity } ({ $source_intervals } vs. { $target_intervals } intervalos)

journal.window.speakers.cli.suggest.empty = Nenhuma sugestão de seleção de quem falou encontrada.

journal.window.speakers.cli.suggest.import.linkable = { $meetings_quantity ->
    [one]
        registro pronto para associar: { $name } ({ $entity_id }), com menção em { $meetings } reunião
          dias: { $days }
    [many]
        registro pronto para associar: { $name } ({ $entity_id }), com menção em { $meetings } de reuniões
          dias: { $days }
   *[other]
        registro pronto para associar: { $name } ({ $entity_id }), com menção em { $meetings } reuniões
          dias: { $days }
}

journal.window.speakers.cli.suggest.low.confidence = Revisão de baixa confiança: { $day }/{ $segment_key } — { $medium } de { $total } rótulos estão com confiança média/sem resolução

journal.window.speakers.confidence.accessible = { $confidence ->
    [high] confiança alta
   *[medium] confiança média
}

journal.window.speakers.confidence.label = { $confidence ->
    [high] alta
   *[medium] média
}

journal.window.speakers.copy.action.not.now = agora não

journal.window.speakers.copy.action.retry = tentar novamente

journal.window.speakers.copy.action.set.aside = deixar de lado

journal.window.speakers.copy.action.who.is.this = quem é?

journal.window.speakers.copy.anchor = no seu diário

journal.window.speakers.copy.anchor.has.voice = no seu diário · a voz dessa pessoa já está lá

journal.window.speakers.copy.check.name.error = não foi possível verificar esse nome. tente novamente.

journal.window.speakers.copy.correct.scope = esta fala foi corrigida.

journal.window.speakers.copy.discovery.error = não foi possível procurar vozes sem nome agora.

journal.window.speakers.copy.exit.not.person = não é uma pessoa

journal.window.speakers.copy.filter.by.prefix = filtrando por:

journal.window.speakers.copy.filter.no.segments.today = nenhum segmento para essa pessoa neste dia

journal.window.speakers.copy.grid.activity.one = segmento, nada para revisar

journal.window.speakers.copy.grid.activity.other = segmentos, nada para revisar

journal.window.speakers.copy.grid.body = dias em que algumas falas ainda precisam de nome ou de uma olhada

journal.window.speakers.copy.grid.title = segmentos para revisar

journal.window.speakers.copy.grid.unit.none = dia tranquilo

journal.window.speakers.copy.grid.unit.one = segmento para revisar

journal.window.speakers.copy.grid.unit.other = segmentos para revisar

journal.window.speakers.copy.keep.separate.confirm = sim, é uma pessoa nova

journal.window.speakers.copy.load.error = não foi possível carregar essa voz. tente novamente.

journal.window.speakers.copy.near.match.band = já está no seu diário?

journal.window.speakers.copy.overview.card.last.heard.prefix = última vez no seu diário

journal.window.speakers.copy.overview.card.samples.label = amostras

journal.window.speakers.copy.overview.card.segments.label = segmentos

journal.window.speakers.copy.overview.card.streams.prefix = fluxos

journal.window.speakers.copy.overview.cohesion.labels.item1 = aprendendo

journal.window.speakers.copy.overview.cohesion.labels.item2 = no início

journal.window.speakers.copy.overview.cohesion.labels.item3 = melhorando

journal.window.speakers.copy.overview.cohesion.labels.item4 = bom

journal.window.speakers.copy.overview.cohesion.labels.item5 = forte

journal.window.speakers.copy.overview.cohesion.labels.item6 = estável

journal.window.speakers.copy.overview.cohesion.unmeasured = ainda não medido

journal.window.speakers.copy.overview.known.voices.empty = nenhuma voz de outra pessoa foi aprendida ainda. quando a mesma voz aparecer em alguns segmentos, essa pessoa vai aparecer aqui. você também pode marcar vozes manualmente em qualquer segmento.

journal.window.speakers.copy.overview.known.voices.header = vozes conhecidas

journal.window.speakers.copy.overview.known.voices.quality.hint = os pontos mostram o quanto as amostras salvas soam parecidas.

journal.window.speakers.copy.overview.known.voices.sorts.item1 = recentes

journal.window.speakers.copy.overview.known.voices.sorts.item2 = mais amostras

journal.window.speakers.copy.overview.known.voices.sorts.item3 = ordem alfabética

journal.window.speakers.copy.overview.new.voices.header = vozes sem nome

journal.window.speakers.copy.overview.owner.build.from.tags.label = salvar a minha voz

journal.window.speakers.copy.overview.owner.built.prefix = criado

journal.window.speakers.copy.overview.owner.built.unknown = desconhecido

journal.window.speakers.copy.overview.owner.cohesion.label = consistência

journal.window.speakers.copy.overview.owner.help.label = ensinar o diário a reconhecer a minha voz

journal.window.speakers.copy.overview.owner.progress.unknown = progresso do aprendizado indisponível

journal.window.speakers.copy.overview.owner.refreshed.prefix = atualizado

journal.window.speakers.copy.overview.owner.samples.cap.suffix = (o limite de amostras)

journal.window.speakers.copy.overview.owner.samples.label = amostras de voz

journal.window.speakers.copy.overview.owner.status.error = não foi possível carregar o estado da voz

journal.window.speakers.copy.overview.owner.streams.label = onde essa voz aparece

journal.window.speakers.copy.overview.owner.streams.unknown = ainda não calculado

journal.window.speakers.copy.overview.quality.error.heading = não foi possível carregar a qualidade da voz

journal.window.speakers.copy.overview.quality.header = qualidade da voz

journal.window.speakers.copy.overview.quality.high.label = com nome

journal.window.speakers.copy.overview.quality.medium.label = nome sugerido, precisa de uma olhada

journal.window.speakers.copy.overview.quality.prebootstrap = o aprendizado da sua voz ainda está em andamento

journal.window.speakers.copy.overview.quality.unlabeled.label = ainda sem nome

journal.window.speakers.copy.overview.quality.unreadable.warning = não foi possível ler alguns arquivos locais de quem falou

journal.window.speakers.copy.overview.today.link.label = revisão de hoje →

journal.window.speakers.copy.overview.your.voice.confirmed = confirmada

journal.window.speakers.copy.overview.your.voice.header = sua voz

journal.window.speakers.copy.overview.your.voice.learning = ainda não confirmada

journal.window.speakers.copy.owner.build.failed = não foi possível salvar a sua voz. tente novamente em instantes.

journal.window.speakers.copy.owner.candidate.effect = se for você, as conversas passadas mostram as suas falas como "você". as atividades de hoje e dos últimos 7 dias têm as pessoas e o relato reescritos para corresponder, e as mais antigas ficam como foram escritas.

journal.window.speakers.copy.owner.candidate.title = é a sua voz?

journal.window.speakers.copy.owner.choose.heading = algo errado com a sua voz salva?

journal.window.speakers.copy.owner.confirm.label = sim, sou eu

journal.window.speakers.copy.owner.confirmed.summary = o seu diário usa a sua voz salva para rotular as suas falas em conversas passadas e novas.

journal.window.speakers.copy.owner.identity.needed = adicione o seu nome nas configurações para o seu diário saber qual voz é a sua.

journal.window.speakers.copy.owner.identity.needed.label = adicionar meu nome

journal.window.speakers.copy.owner.not.ready.needs.more = o seu diário procura a sua voz todos os dias e pergunta a você quando a encontra. você também pode ensinar o diário a reconhecê-la agora.

journal.window.speakers.copy.owner.not.ready.short.or.mixed = até agora, as suas falas são em sua maioria curtas ou misturadas com outras vozes, então ensinar o diário a reconhecer a sua voz é o que mais ajuda.

journal.window.speakers.copy.owner.redo.body = marque falas mais longas que você disse e depois escolha "atualizar a minha voz". a sua voz salva só é alterada se as novas falas corresponderem o bastante a ela e passarem na verificação de qualidade.

journal.window.speakers.copy.owner.redo.done = a sua voz foi atualizada

journal.window.speakers.copy.owner.redo.label = ensinar novamente o diário a reconhecer a minha voz

journal.window.speakers.copy.owner.redo.not.enough = ensine mais algumas falas longas e depois atualize a sua voz.

journal.window.speakers.copy.owner.redo.refused = as falas que você ensinou não correspondem o bastante à voz salva, por isso o seu diário a manteve. se a voz de outra pessoa foi salva, ou se a sua voz se alterou, remova primeiro a voz salva e ensine novamente.

journal.window.speakers.copy.owner.redo.refused.quality = as falas que você ensinou não passaram na verificação de qualidade para substituir a sua voz salva, por isso o seu diário a manteve. tente novamente com mais falas longas em que só você esteja falando.

journal.window.speakers.copy.owner.redo.refused.title = a sua voz salva não foi alterada

journal.window.speakers.copy.owner.redo.save.label = atualizar a minha voz

journal.window.speakers.copy.owner.redo.title = ensinar novamente o diário a reconhecer a sua voz

journal.window.speakers.copy.owner.redo.unchanged = a sua voz já corresponde ao que você ensinou, então nada foi alterado.

journal.window.speakers.copy.owner.refine.desc = ensinar novamente deixa o reconhecimento mais preciso. a sua voz salva só é alterada se o que você ensinar corresponder o bastante a ela e passar na verificação de qualidade.

journal.window.speakers.copy.owner.refine.title = a voz salva é a sua, mas muitas vezes não é reconhecida

journal.window.speakers.copy.owner.reject.label = não, não sou eu

journal.window.speakers.copy.owner.relabel.done = as conversas passadas agora mostram quais falas são suas.

journal.window.speakers.copy.owner.relabel.scope = as atividades de hoje e dos últimos 7 dias têm as pessoas e o relato reescritos para corresponder, e as mais antigas ficam como foram escritas. de agora em diante, as novas conversas mostram as suas falas como "você".

journal.window.speakers.copy.owner.relabel.started = a sua voz foi salva. o seu diário está rotulando novamente as conversas passadas de todos os meses, e você pode sair desta página.

journal.window.speakers.copy.owner.relabel.waiting = as conversas passadas serão atualizadas em até um dia.

journal.window.speakers.copy.owner.replace.desc = remova primeiro a voz salva e depois ensine o diário a reconhecer a sua. os rótulos automáticos de quem falou são apagados até você ensinar o diário a reconhecer uma nova voz.

journal.window.speakers.copy.owner.replace.title = a voz salva é de outra pessoa, ou você quer começar de novo

journal.window.speakers.copy.owner.reveal.close.label = continuar

journal.window.speakers.copy.owner.reveal.title = a sua voz está confirmada

journal.window.speakers.copy.owner.teach.body = marque falas mais longas que você disse. assim que passarem na verificação de qualidade, a sua voz é salva automaticamente e o seu diário começa a rotular novamente as conversas passadas de todos os meses.

journal.window.speakers.copy.owner.teach.busy = a atualização da voz está ocupada; tente a próxima fala em instantes

journal.window.speakers.copy.owner.teach.empty = ainda não há nada das últimas duas semanas pronto para ensinar

journal.window.speakers.copy.owner.teach.exhausted.title = por enquanto é só

journal.window.speakers.copy.owner.teach.failed = a atualização da voz não terminou; tente outra fala em instantes

journal.window.speakers.copy.owner.teach.instead.label = em vez disso, ensinar o diário a reconhecer a minha voz

journal.window.speakers.copy.owner.teach.loading = procurando falas para ensinar...

journal.window.speakers.copy.owner.teach.mine.label = sou eu

journal.window.speakers.copy.owner.teach.not.me.label = não sou eu

journal.window.speakers.copy.owner.teach.not.me.response = ok, seguindo em frente

journal.window.speakers.copy.owner.teach.partial = não foi possível incluir algumas gravações recentes

journal.window.speakers.copy.owner.teach.pause.label = pausar

journal.window.speakers.copy.owner.teach.paused = ensino em pausa

journal.window.speakers.copy.owner.teach.refused.title = ainda não está pronto

journal.window.speakers.copy.owner.teach.skip.label = pular por agora

journal.window.speakers.copy.owner.teach.start.label = começar a ensinar

journal.window.speakers.copy.owner.teach.title = ensinar o diário a reconhecer a sua voz

journal.window.speakers.copy.owner.undo.cancel.label = manter a voz salva

journal.window.speakers.copy.owner.undo.confirm.body = isso remove de vez a voz salva e apaga os rótulos automáticos de quem falou nas conversas passadas, inclusive os de outras pessoas, até você ensinar o diário a reconhecer uma nova voz.

journal.window.speakers.copy.owner.undo.confirm.label = remover a voz salva

journal.window.speakers.copy.owner.undo.confirm.safe = as suas gravações, os rótulos que você definiu à mão e as vozes salvas de outras pessoas continuam intactos. se em seguida você ensinar o diário a reconhecer a sua voz, as falas identificadas pela voz são rotuladas novamente em todos os meses, automaticamente.

journal.window.speakers.copy.owner.undo.confirm.title = remover a sua voz salva?

journal.window.speakers.copy.owner.undo.done = a voz salva foi removida. ensine agora o diário a reconhecer a sua voz, e ele rotula novamente, de forma automática, as falas identificadas pela voz em todos os meses.

journal.window.speakers.copy.owner.undo.failed = não foi possível remover a sua voz. tente novamente em instantes.

journal.window.speakers.copy.owner.undo.fold.item1 = o seu diário não vai oferecer novamente, de forma automática, a voz removida.

journal.window.speakers.copy.owner.undo.fold.item2 = os nomes deduzidos do que foi dito, sem uma voz salva, continuam apagados, a menos que você refaça aqueles dias.

journal.window.speakers.copy.owner.undo.fold.item3 = os textos gerados das atividades de hoje e dos últimos 7 dias se atualizam sozinhos; os mais antigos ficam como foram escritos, a menos que você refaça aqueles dias.

journal.window.speakers.copy.owner.undo.fold.item4 = você não precisa exportar antes: nada aqui remove gravações nem transcrições, e importar uma exportação acrescenta ao seu diário em vez de revertê-lo.

journal.window.speakers.copy.owner.undo.fold.summary = textos gerados antigos, nomes deduzidos e exportações

journal.window.speakers.copy.owner.undo.hold.note = "ensinar o diário a reconhecer a minha voz" fica disponível novamente quando isso terminar, e você pode sair desta página enquanto a limpeza acontece.

journal.window.speakers.copy.owner.undo.label = remover a voz salva

journal.window.speakers.copy.owner.undo.running.heading = apagando os rótulos automáticos de quem falou

journal.window.speakers.copy.play.from.here.label = reproduzir a partir daqui

journal.window.speakers.copy.preview.back = voltar

journal.window.speakers.copy.preview.body.fresh = em todo lugar onde essa voz apareceu, em todas as conversas, agora e daqui em diante.

journal.window.speakers.copy.receipt.undo = desfazer

journal.window.speakers.copy.sample.unavailable = essa amostra não está disponível

journal.window.speakers.copy.sample.unverified.evidence = indício não verificado

journal.window.speakers.copy.search.error = não foi possível buscar entre as suas pessoas. tente novamente.

journal.window.speakers.copy.search.label = outra pessoa

journal.window.speakers.copy.search.placeholder = buscar entre as suas pessoas

journal.window.speakers.copy.sheet.title = alguém continua aparecendo

journal.window.speakers.copy.shelf.candidates = estas pessoas estavam perto dessa voz:

journal.window.speakers.copy.shelf.mentions = também por perto, a partir de nomes que surgem junto com essa voz:

journal.window.speakers.copy.shelf.no.evidence = ninguém mais estava perto dessa voz. busque entre as suas pessoas:

journal.window.speakers.copy.this.is.me = sou eu

journal.window.speakers.copy.this.is.me.guidance = o diário aprende a sua voz no cartão "sua voz" desta página, em separado das vozes de outras pessoas.

journal.window.speakers.copy.this.is.me.jump = ir para a sua voz

journal.window.speakers.copy.tr.not.in.new.voices = essa voz ainda não está em "vozes sem nome". ela precisa aparecer mais algumas vezes.

journal.window.speakers.copy.undo.done = desfeito. essa voz voltou para "vozes sem nome".

journal.window.speakers.copy.view.voice.samples = ver amostras de voz

journal.window.speakers.day.discovery.more = { $count_quantity ->
    [one] mostrar mais { $count }
    [many] mostrar mais { $count }
   *[other] mostrar mais { $count }
}

journal.window.speakers.day.discovery.pattern.count = { $count_quantity ->
    [one] { $count } padrão de voz recorrente não corresponde a ninguém que você nomeou. ouça algumas amostras e dê um nome a ele.
    [many] { $count } de padrões de voz recorrentes não correspondem a ninguém que você nomeou. ouça algumas amostras e dê nomes a eles.
   *[other] { $count } padrões de voz recorrentes não correspondem a ninguém que você nomeou. ouça algumas amostras e dê nomes a eles.
}

journal.window.speakers.day.discovery.unnamed.count = { $count_quantity ->
    [one] voz sem nome no seu diário ({ $count })
    [many] vozes sem nome no seu diário ({ $count })
   *[other] vozes sem nome no seu diário ({ $count })
}

journal.window.speakers.disclosure.label.why.not.yet = por que ainda não?

journal.window.speakers.discovery.invalid.embeddings = algumas amostras de voz foram puladas porque não podiam ser usadas.

journal.window.speakers.discovery.labels.busy = não foi possível atualizar os rótulos de quem falou porque outra atualização está em andamento.

journal.window.speakers.discovery.not.ran = ainda não houve nenhuma busca por vozes sem nome. use "procurar vozes sem nome" acima para começar.

journal.window.speakers.discovery.owner.identity.invalid = a busca por vozes sem nome não pôde começar porque a sua identidade configurada precisa de atenção.

journal.window.speakers.discovery.owner.voice.unavailable = a sua voz precisa estar configurada antes que a busca por vozes sem nome possa começar.

journal.window.speakers.discovery.sample.count = { $count_quantity ->
    [one] { $count } amostra
    [many] { $count } de amostras
   *[other] { $count } amostras
}

journal.window.speakers.discovery.segment.count = { $count_quantity ->
    [one] { $count } segmento
    [many] { $count } de segmentos
   *[other] { $count } segmentos
}

journal.window.speakers.discovery.unlabeled.count = { $count_quantity ->
    [one] { $count } voz
    [many] { $count } de vozes
   *[other] { $count } vozes
    }

journal.window.speakers.discovery.unused.samples = { $samples_quantity ->
    [one] não foi possível usar a amostra de voz ({ $samples })
    [many] não foi possível usar algumas amostras de voz ({ $samples })
   *[other] não foi possível usar algumas amostras de voz ({ $samples })
}

journal.window.speakers.discovery.voice.changed = essa voz foi alterada desde que esta página foi carregada. tente atualizar a página.

journal.window.speakers.discovery.voice.not.found = não foi possível encontrar essa voz. tente atualizar a página.

journal.window.speakers.discovery.voice.owner.unavailable = a sua própria voz precisa ser configurada primeiro, para não ser nomeada como outra pessoa.

journal.window.speakers.discovery.voice.principal = a sua própria voz é configurada em separado, não aqui.

journal.window.speakers.discovery.voiceprint.busy = não foi possível atualizar essa voz porque outra atualização está em andamento.

journal.window.speakers.error.attribution.owner.identity.invalid = não foi possível alterar essa atribuição de quem falou porque a sua identidade configurada precisa de atenção.

journal.window.speakers.error.change.conflict = essa alteração de quem falou não pode ser executada agora.

journal.window.speakers.error.change.not.found = não foi possível encontrar essa alteração de quem falou.

journal.window.speakers.error.change.one.way = não é possível desfazer o nome dado a uma voz.

journal.window.speakers.error.change.recoverable = essa alteração de quem falou não terminou. tente novamente em instantes.

journal.window.speakers.error.change.repair.required = essa alteração de quem falou parou no meio e ainda não pode terminar.

journal.window.speakers.error.configured.owner.identity.is.not.admitted = a identidade configurada do titular não foi admitida

journal.window.speakers.error.embedding.too.similar.to.owner.voice.cannot.save = Representação vetorial parecida demais com a voz do titular; não é possível salvar

journal.window.speakers.error.files.busy = os arquivos de quem falou estão ocupados. tente novamente em instantes.

journal.window.speakers.error.invalid.day.format = Formato de dia inválido

journal.window.speakers.error.invalid.limit.offset.parameter = Parâmetro limit/offset inválido

journal.window.speakers.error.invalid.month.format.expected.yyyymm = Formato de mês inválido, esperado YYYYMM

journal.window.speakers.error.invalid.sort.parameter = Parâmetro de ordenação inválido

journal.window.speakers.error.invalid.speaker.parameter = Parâmetro de quem falou inválido

journal.window.speakers.error.naming.needs.request.id = isso precisa de uma versão mais recente do solstone no computador em que você executou o comando. atualize o solstone nele ou execute o comando novamente com --request-id e um valor que você ainda não usou.

journal.window.speakers.error.no.transcript.found = Nenhuma transcrição encontrada

journal.window.speakers.error.one.of.those.values.couldn.t.be.used = não foi possível usar um desses valores.

journal.window.speakers.error.owner.confirm.identity.invalid = não foi possível confirmar essa voz como sua porque a sua identidade configurada precisa de atenção.

journal.window.speakers.error.owner.confirm.review.required = Confirme esta voz candidata na página Quem falou no navegador.

journal.window.speakers.error.speaker.quality.couldn.t.be.loaded.because.your.configured.owner.identity = não foi possível carregar a qualidade de quem falou porque a sua identidade configurada precisa de atenção.

journal.window.speakers.error.status.owner.identity.invalid = não foi possível carregar o estado de quem falou porque a sua identidade configurada precisa de atenção.

journal.window.speakers.error.task.conflict = essa tarefa sobre quem falou já está em execução com opções diferentes.

journal.window.speakers.error.task.not.found = não foi possível encontrar essa tarefa sobre quem falou.

journal.window.speakers.error.that.day.couldn.t.be.used = não foi possível usar esse dia.

journal.window.speakers.error.that.month.couldn.t.be.used = não foi possível usar esse mês.

journal.window.speakers.error.that.request.couldn.t.be.used = não foi possível usar essa solicitação.

journal.window.speakers.error.that.request.didn.t.finish = essa solicitação não terminou.

journal.window.speakers.error.that.speaker.command.didn.t.finish = esse comando sobre quem falou não terminou.

journal.window.speakers.error.that.speaker.review.couldn.t.be.loaded = não foi possível carregar essa revisão de quem falou.

journal.window.speakers.error.voice.sentence.id.must.be.an.integer = voice_sentence_id precisa ser um número inteiro

journal.window.speakers.error.wipe.busy = o seu diário está ocupado com gravações agora; tente novamente em instantes.

journal.window.speakers.error.wipe.held = não foi possível apagar as suas vozes agora, então nada foi apagado.

journal.window.speakers.error.your.owner.voice.couldn.t.be.loaded.because.your.configured.owner.identity = não foi possível carregar a sua voz porque a sua identidade configurada precisa de atenção.

journal.window.speakers.field.placeholder.find.a.voice.by.name = encontrar uma voz pelo nome

journal.window.speakers.filter.clear = mostrar todas as pessoas que falaram

journal.window.speakers.grid.all.named.count = { $quantity ->
    [one] { $count } segmento, nada para revisar
    [many] { $count } de segmentos, nada para revisar
   *[other] { $count } segmentos, nada para revisar
    }

journal.window.speakers.grid.to.name.count = { $quantity ->
    [one] { $count } segmento para revisar
    [many] { $count } de segmentos para revisar
   *[other] { $count } segmentos para revisar
    }

journal.window.speakers.heading.couldn.t.load.review = não foi possível carregar a revisão

journal.window.speakers.heading.couldn.t.load.segments = não foi possível carregar os segmentos

journal.window.speakers.heading.couldn.t.load.speakers = não foi possível carregar quem falou

journal.window.speakers.heading.no.audio.sources = nenhuma fonte de áudio

journal.window.speakers.heading.no.sentences.to.review = nenhuma frase para revisar

journal.window.speakers.known.all.samples = { $samples_quantity ->
    [one] { $samples } amostra
    [many] todas as { $samples } de amostras
   *[other] todas as { $samples } amostras
}

journal.window.speakers.known.close.player = fechar o reprodutor

journal.window.speakers.known.count.sample.one = { $count }{ $slot1 }amostra

journal.window.speakers.known.count.sample.other = { $count }{ $slot1 }amostras

journal.window.speakers.known.count.segment.one = { $count }{ $slot1 }segmento

journal.window.speakers.known.count.segment.other = { $count }{ $slot1 }segmentos

journal.window.speakers.known.inactive = não usada na correspondência de voz

journal.window.speakers.known.listen = ouvir

journal.window.speakers.known.not.them.remove = não é { $name }, remover

journal.window.speakers.known.not.them.remove.unnamed = não é essa pessoa, remover

journal.window.speakers.known.open.recording = abrir a gravação

journal.window.speakers.known.placeholder.count = { $count_quantity ->
    [one] voz ainda com um nome provisório ({ $count })
    [many] vozes ainda com um nome provisório ({ $count })
   *[other] vozes ainda com um nome provisório ({ $count })
}

journal.window.speakers.known.sample.counter = amostra { $current } de { $total }

journal.window.speakers.known.sample.counter.capped = amostra { $current } de { $shown } ({ $total } salvas)

journal.window.speakers.known.sample.next = próxima

journal.window.speakers.known.sample.prev = anterior

journal.window.speakers.known.samples.empty = nenhuma amostra de voz salva encontrada.

journal.window.speakers.known.samples.error = não foi possível carregar as amostras de voz.

journal.window.speakers.known.samples.loading = carregando amostras de voz…

journal.window.speakers.known.search.empty = nenhuma voz conhecida corresponde a "{ $query }"

journal.window.speakers.known.show.all.count = { $count_quantity ->
    [one] mostrar { $count } voz
    [many] mostrar todas as { $count } de vozes
   *[other] mostrar todas as { $count } vozes
}

journal.window.speakers.media.error.file.not.found = esse arquivo não está disponível.

journal.window.speakers.media.error.invalid.path = não foi possível usar esse caminho.

journal.window.speakers.notice.couldn.t.load.voice.samples = não foi possível carregar as amostras de voz.

journal.window.speakers.option.label.assign = atribuir…

journal.window.speakers.option.label.correct = corrigir…

journal.window.speakers.owner.cooldown.until.day = essa voz não será oferecida novamente. o seu diário volta a procurar a sua voz depois de { $retry_day }, ou você pode ensiná-lo a reconhecê-la agora.

journal.window.speakers.owner.line.labels.error.entity.store.unreadable = não é possível ler as entidades do diário: { $detail }

journal.window.speakers.owner.line.labels.error.file.unreadable = não é possível ler os rótulos das falas do titular no segmento: { $detail }

journal.window.speakers.owner.line.labels.error.line.id.mismatch = a linha { $sentence_id } de { $audio_source } está armazenada com o id de frase { $stored }, e não com o número da linha

journal.window.speakers.owner.line.labels.error.line.not.found = a linha { $sentence_id } não é uma linha de { $audio_source }

journal.window.speakers.owner.line.labels.error.lock = os rótulos das falas do titular estão ocupados: { $detail }

journal.window.speakers.owner.line.labels.error.merge.recovery.pending = uma mesclagem de entidades interrompida está aguardando recuperação

journal.window.speakers.owner.line.labels.error.no.lines = nenhuma linha foi indicada

journal.window.speakers.owner.line.labels.error.not.a.person = { $id } não é uma pessoa

journal.window.speakers.owner.line.labels.error.owner.not.admitted = a identidade do titular no diário não está definida

journal.window.speakers.owner.line.labels.error.person.hidden = a pessoa { $id } está oculta

journal.window.speakers.owner.line.labels.error.person.merged = a pessoa { $id } foi mesclada em { $successor }

journal.window.speakers.owner.line.labels.error.person.not.found = a pessoa { $id } não foi encontrada

journal.window.speakers.owner.line.labels.error.segment.unavailable = o segmento não pode receber rótulos das falas do titular: { $detail }

journal.window.speakers.owner.line.labels.error.source.unsupported = as visualizações da transcrição do segmento não concordam sobre uma única fonte de áudio (rótulos: { $labelled }, página da transcrição: { $transcript_page })

journal.window.speakers.owner.line.labels.error.write = não foi possível gravar os rótulos das falas do titular: { $detail }

journal.window.speakers.owner.line.labels.error.wrong.source = não é possível rotular linhas de { $requested }; a fonte rotulada do segmento é { $labelled }

journal.window.speakers.owner.recordings.audio.count = { $recordings_quantity ->
    [one] { $recordings } gravação com áudio até agora
    [many] { $recordings } de gravações com áudio até agora
   *[other] { $recordings } gravações com áudio até agora
}

journal.window.speakers.owner.redo.progress.note = { $required_quantity ->
    [one] ao chegar a { $required } fala mais longa, escolha "atualizar a minha voz". a sua voz salva só é alterada se as novas falas corresponderem o bastante a ela e passarem na verificação de qualidade.
    [many] ao chegar a { $required } de falas mais longas, escolha "atualizar a minha voz". a sua voz salva só é alterada se as novas falas corresponderem o bastante a ela e passarem na verificação de qualidade.
   *[other] ao chegar a { $required } falas mais longas, escolha "atualizar a minha voz". a sua voz salva só é alterada se as novas falas corresponderem o bastante a ela e passarem na verificação de qualidade.
}

journal.window.speakers.owner.relabel.incomplete = { $count_quantity ->
    [one] as conversas passadas foram atualizadas, exceto { $count } gravação que não pôde ser atualizada.
    [many] as conversas passadas foram atualizadas, exceto { $count } de gravações que não puderam ser atualizadas.
   *[other] as conversas passadas foram atualizadas, exceto { $count } gravações que não puderam ser atualizadas.
}

journal.window.speakers.owner.relabel.progress = { $completed_quantity ->
    [one] atualizando conversas passadas: { $completed } de { $total_quantity ->
        [one] { $total } gravação
        [many] { $total } de gravações
       *[other] { $total } gravações
    }
    [many] atualizando conversas passadas: { $completed } de { $total_quantity ->
        [one] { $total } gravação
        [many] { $total } de gravações
       *[other] { $total } gravações
    }
   *[other] atualizando conversas passadas: { $completed } de { $total_quantity ->
        [one] { $total } gravação
        [many] { $total } de gravações
       *[other] { $total } gravações
    }
}

journal.window.speakers.owner.relabel.undo.progress = { $completed_quantity ->
    [one] apagando os rótulos automáticos de quem falou: { $completed } de { $total_quantity ->
        [one] { $total } gravação atualizada
        [many] { $total } de gravações atualizadas
       *[other] { $total } gravações atualizadas
    }
    [many] apagando os rótulos automáticos de quem falou: { $completed } de { $total_quantity ->
        [one] { $total } gravação atualizada
        [many] { $total } de gravações atualizadas
       *[other] { $total } gravações atualizadas
    }
   *[other] apagando os rótulos automáticos de quem falou: { $completed } de { $total_quantity ->
        [one] { $total } gravação atualizada
        [many] { $total } de gravações atualizadas
       *[other] { $total } gravações atualizadas
    }
}

journal.window.speakers.owner.reveal.stream.count = { $streams_quantity ->
    [one] aparece em { $streams } lugar
    [many] aparece em { $streams } de lugares
   *[other] aparece em { $streams } lugares
}

journal.window.speakers.owner.status.error = não foi possível carregar o estado da sua voz: { $detail }

journal.window.speakers.owner.teach.progress.note = { $required_quantity ->
    [one] marque { $required } fala mais longa que você disse. assim que ela passar na verificação de qualidade, a sua voz é salva automaticamente e começa a nova rotulagem das conversas passadas de todos os meses.
    [many] marque { $required } de falas mais longas que você disse. assim que passarem na verificação de qualidade, a sua voz é salva automaticamente e começa a nova rotulagem das conversas passadas de todos os meses.
   *[other] marque { $required } falas mais longas que você disse. assim que passarem na verificação de qualidade, a sua voz é salva automaticamente e começa a nova rotulagem das conversas passadas de todos os meses.
}

journal.window.speakers.owner.teaching.exhausted.progress = { $statements_quantity ->
    [one] { $statements } de { $required_quantity ->
        [one] { $required } fala mais longa ensinada
        [many] { $required } de falas mais longas ensinadas
       *[other] { $required } falas mais longas ensinadas
    }
    [many] { $statements } de { $required_quantity ->
        [one] { $required } fala mais longa ensinada
        [many] { $required } de falas mais longas ensinadas
       *[other] { $required } falas mais longas ensinadas
    }
   *[other] { $statements } de { $required_quantity ->
        [one] { $required } fala mais longa ensinada
        [many] { $required } de falas mais longas ensinadas
       *[other] { $required } falas mais longas ensinadas
    }
}

journal.window.speakers.owner.teaching.progress = { $statements_quantity ->
    [one] { $statements } de { $required_quantity ->
        [one] { $required } fala mais longa
        [many] { $required } de falas mais longas
       *[other] { $required } falas mais longas
    }
    [many] { $statements } de { $required_quantity ->
        [one] { $required } fala mais longa
        [many] { $required } de falas mais longas
       *[other] { $required } falas mais longas
    }
   *[other] { $statements } de { $required_quantity ->
        [one] { $required } fala mais longa
        [many] { $required } de falas mais longas
       *[other] { $required } falas mais longas
    }
}

journal.window.speakers.owner.teaching.statements = { $statements_quantity ->
    [one] { $statements } fala ensinada
    [many] { $statements } de falas ensinadas
   *[other] { $statements } falas ensinadas
}

journal.window.speakers.owner.voice.sample.count = { $statements_quantity ->
    [one] essa voz está em { $statements } fala no seu diário. ouça uma amostra antes de decidir.
    [many] essa voz está em { $statements } de falas no seu diário. ouça algumas amostras antes de decidir.
   *[other] essa voz está em { $statements } falas no seu diário. ouça algumas amostras antes de decidir.
}

journal.window.speakers.owner.write.owner.voice.error.detail.audio.sha256.must.be.a.non = audio_sha256 precisa ser um hash hexadecimal não vazio

journal.window.speakers.owner.write.owner.voice.error.detail.awareness.state.is.not.candidate = O estado de percepção não é o de candidato

journal.window.speakers.owner.write.owner.voice.error.detail.candidate.version.mismatch.or.stale.generation = A versão do candidato não confere ou a geração está desatualizada

journal.window.speakers.owner.write.owner.voice.error.detail.configured.owner.identity.is.not.admitted = a identidade configurada do titular não foi admitida

journal.window.speakers.owner.write.owner.voice.error.detail.invalid.day.format = Formato de dia inválido

journal.window.speakers.owner.write.owner.voice.error.detail.invalid.segment.key = Chave de segmento inválida

journal.window.speakers.owner.write.owner.voice.error.detail.missing.required.fields = Campos obrigatórios em falta

journal.window.speakers.owner.write.owner.voice.error.detail.no.candidate.available = Nenhuma voz candidata disponível

journal.window.speakers.owner.write.owner.voice.error.detail.no.data.provided = Nenhum dado fornecido

journal.window.speakers.owner.write.owner.voice.error.detail.no.owner.voice.is.saved = Nenhuma voz do titular está salva

journal.window.speakers.owner.write.owner.voice.error.detail.owner.build.failed = a criação da voz do titular falhou

journal.window.speakers.owner.write.owner.voice.error.detail.request.body.must.be.a.json = o corpo da solicitação precisa ser um objeto JSON

journal.window.speakers.owner.write.owner.voice.error.detail.sample.hash.verification.failed = Falha na verificação do hash da amostra

journal.window.speakers.owner.write.owner.voice.error.detail.sample.not.found.in.active.candidate = Amostra não encontrada entre as amostras da voz candidata ativa

journal.window.speakers.owner.write.owner.voice.error.detail.use.one.file.name.without.a = use um único nome de arquivo, sem caminho

journal.window.speakers.owner.write.owner.voice.guidance.owner.centroid.already.exists.run.solstone = O centroide do titular já existe. Execute { $slot1 } para atualizá-lo a partir das etiquetas manuais atuais.

journal.window.speakers.owner.write.owner.voice.response.a.required.field.is.missing = falta um campo obrigatório.

journal.window.speakers.owner.write.owner.voice.response.source.name.is.invalid = o nome da fonte é inválido.

journal.window.speakers.owner.write.owner.voice.response.that.day.couldn.t.be.used = não foi possível usar esse dia.

journal.window.speakers.owner.write.owner.voice.response.that.json.request.couldn.t.be = não foi possível ler essa solicitação JSON.

journal.window.speakers.owner.write.owner.voice.response.that.person.couldn.t.be.found = não foi possível encontrar essa pessoa.

journal.window.speakers.owner.write.owner.voice.response.that.request.had.no.data.in = essa solicitação não continha dados.

journal.window.speakers.owner.write.owner.voice.response.that.segment.or.stream.couldn.t = não foi possível usar esse segmento ou fluxo.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.candidate.is.no.longer = essa sugestão sobre quem falou está desatualizada.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.command.couldn.t.run = não foi possível executar esse comando sobre quem falou porque a sua identidade configurada precisa de atenção.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.command.didn.t.finish = esse comando sobre quem falou não terminou.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.review.couldn.t.be = não foi possível carregar essa revisão de quem falou.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.could.not.be = não foi possível verificar essa amostra de quem falou com os indícios em disco.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.does.not.have = essa amostra de quem falou não tem hashes de indício válidos.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.has.unverified.audio = essa amostra de quem falou tem indícios de áudio não verificados.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.is.not.part = essa amostra de quem falou não faz parte da voz candidata ativa.

journal.window.speakers.owner.write.owner.voice.response.that.voice.couldn.t.be.updated = não foi possível atualizar essa voz agora porque ela estava ocupada. tente novamente em instantes.

journal.window.speakers.owner.write.owner.voice.response.there.s.no.saved.voice.to = não há voz salva para desfazer.

journal.window.speakers.quality.progress.statements = { $count_quantity ->
    [one] { $count } fala mais longa
    [many] { $count } de falas mais longas
   *[other] { $count } falas mais longas
}

journal.window.speakers.sample.ordinal = amostra { $sample_number }

journal.window.speakers.section.heading.ready.to.review = pronto para revisar

journal.window.speakers.segment.lines.named = { $total_quantity ->
    [one] { $named } de { $total } linha com nome
    [many] { $named } de { $total } de linhas com nome
   *[other] { $named } de { $total } linhas com nome
}

journal.window.speakers.segment.meeting.matching.prompt = { $count_quantity ->
    [one] esta reunião tem { $count } pessoa com nome entre quem falou, mas ainda não é possível reconhecer a voz dela. atribuir mesmo que só algumas frases vai melhorar a correspondência de voz em próximas reuniões.
    [many] esta reunião tem { $count } de pessoas com nome entre quem falou, mas ainda não é possível reconhecer as vozes delas. atribuir mesmo que só algumas frases vai melhorar a correspondência de voz em próximas reuniões.
   *[other] esta reunião tem { $count } pessoas com nome entre quem falou, mas ainda não é possível reconhecer as vozes delas. atribuir mesmo que só algumas frases vai melhorar a correspondência de voz em próximas reuniões.
}

journal.window.speakers.segment.review.badge = { $quantity ->
    [one] { $count } para revisar
    [many] { $count } para revisar
   *[other] { $count } para revisar
}

journal.window.speakers.segment.speaker.count = { $count_quantity ->
    [one] { $count } pessoa falando
    [many] { $count } de pessoas falando
   *[other] { $count } pessoas falando
}

journal.window.speakers.segment.speakers = { $speakers_quantity ->
    [one] { $start_time } a { $end_time }, { $speakers } pessoa falando
    [many] { $start_time } a { $end_time }, { $speakers } de pessoas falando
   *[other] { $start_time } a { $end_time }, { $speakers } pessoas falando
    }

journal.window.speakers.segment.speakers.and.review = { $speakers_quantity ->
    [one] { $start_time } a { $end_time }, { $speakers } pessoa falando, { $review_quantity ->
        [one] { $needs_review } para revisar
        [many] { $needs_review } para revisar
       *[other] { $needs_review } para revisar
    }
    [many] { $start_time } a { $end_time }, { $speakers } de pessoas falando, { $review_quantity ->
        [one] { $needs_review } para revisar
        [many] { $needs_review } para revisar
       *[other] { $needs_review } para revisar
    }
   *[other] { $start_time } a { $end_time }, { $speakers } pessoas falando, { $review_quantity ->
        [one] { $needs_review } para revisar
        [many] { $needs_review } para revisar
       *[other] { $needs_review } para revisar
    }
    }

journal.window.speakers.segment.visible.total = { $visible_quantity ->
    [one] { $visible } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
    [many] { $visible } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
   *[other] { $visible } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    }
}

journal.window.speakers.segments.show.more = { $shown_quantity ->
    [one] carregar mais segmentos ({ $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    })
    [many] carregar mais segmentos ({ $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    })
   *[other] carregar mais segmentos ({ $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    })
}

journal.window.speakers.sentences.visible.range = { $shown_quantity ->
    [one] frases ({ $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    })
    [many] frases ({ $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    })
   *[other] frases ({ $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    })
}

journal.window.speakers.status.text.no.name.yet = ainda sem nome

journal.window.speakers.status.text.no.transcript = (sem transcrição)

journal.window.speakers.status.text.not.yet.named = voz sem nome

journal.window.speakers.status.text.play.from.here = reproduzir a partir daqui

journal.window.speakers.status.text.set.aside = deixar de lado

journal.window.speakers.status.text.this.sample.isn.t.available = essa amostra não está disponível

journal.window.speakers.status.text.try.again = tentar novamente

journal.window.speakers.status.text.unverified.evidence = indício não verificado

journal.window.speakers.text.loading.known.voices = carregando vozes conhecidas…

journal.window.speakers.text.loading.voice.quality = carregando a qualidade da voz…

journal.window.speakers.text.loading.your.voice = carregando a sua voz…

journal.window.speakers.tooltip.back.s = voltar 5 s

journal.window.speakers.tooltip.playback.speed = velocidade de reprodução

journal.window.speakers.visible.text.couldn.t.load.audio.the.file = não foi possível carregar o áudio. o arquivo pode estar faltando ou em um formato não aceito

journal.window.speakers.visible.text.couldn.t.load.this.audio = não foi possível carregar este áudio

journal.window.speakers.visible.text.loading = carregando…

journal.window.speakers.visible.text.loading.new.voices = carregando vozes sem nome…

journal.window.speakers.visible.text.needs.review = precisa de revisão

journal.window.speakers.visible.text.no.audio.file.available = nenhum arquivo de áudio disponível

journal.window.speakers.visible.text.no.sentences.match.this.filter = nenhuma frase corresponde a este filtro

journal.window.speakers.visible.text.not.yet.identified = ainda sem identificação

journal.window.speakers.visible.text.owner.voiceprint = Sua impressão de voz

journal.window.speakers.visible.text.select.a.segment.from.the.list = selecione um segmento da lista para revisar as atribuições de quem falou

journal.window.speakers.visible.text.speakers.haven.t.been.identified.yet = quem falou ainda não foi identificado. atribua algumas frases para melhorar a correspondência de voz.

journal.window.speakers.visible.text.unassigned = sem atribuição

journal.window.speakers.visible.text.unknown.speaker = voz sem nome

journal.window.speakers.voice.analysis.error = não foi possível analisar os padrões de voz: { $detail }

journal.window.speakers.who.conversations = { $count_quantity ->
    [one] esta voz apareceu em { $count } conversa. dar um nome a ela ajuda o seu diário a reconhecê-la de novo.
    [many] esta voz apareceu em { $count } de conversas. dar um nome a ela ajuda o seu diário a reconhecê-la de novo.
   *[other] esta voz apareceu em { $count } conversas. dar um nome a ela ajuda o seu diário a reconhecê-la de novo.
}

journal.window.speakers.who.create.named.person = adicionar "{ $person_name }" como uma pessoa nova

journal.window.speakers.who.evidence.meeting.notes = { $count_quantity ->
    [one] nas suas notas de reunião daquele dia
    [many] nas suas notas de reunião em { $count } desses dias
   *[other] nas suas notas de reunião em { $count } desses dias
}

journal.window.speakers.who.evidence.on.screen = { $count_quantity ->
    [one] na tela em { $count } dessas conversas
    [many] na tela em { $count } dessas conversas
   *[other] na tela em { $count } dessas conversas
}

journal.window.speakers.who.identify.confirm.first.name = sim, é { $first_name }

journal.window.speakers.who.identify.preview.existing.voice = { $person_name } já tem uma voz no seu diário. esta vai ser mantida como outro jeito de soar dessa pessoa.

journal.window.speakers.who.identify.preview.heading = essa voz passa a ser de { $person_name }

journal.window.speakers.who.identify.receipt.conversations = agora todas as conversas com essa voz mostram { $person_name }.

journal.window.speakers.who.identify.receipt.heading = a voz de { $person_name } agora está no seu diário

journal.window.speakers.who.keep.separate.decline = não, é { $person_name }

journal.window.speakers.who.keep.separate.heading = diferente de { $person_name }?

journal.window.speakers.who.keep.separate.reason = { $person_name } já está no seu diário. se for outra pessoa, ela fica separada e nunca é misturada.

journal.window.speakers.who.preview.fact.count = { $statements_quantity ->
    [one] { $statements } fala em { $conversations_quantity ->
        [one] { $conversations } conversa
        [many] { $conversations } de conversas
       *[other] { $conversations } conversas
    }, tudo no seu diário. você pode desfazer isso.
    [many] { $statements } de falas em { $conversations_quantity ->
        [one] { $conversations } conversa
        [many] { $conversations } de conversas
       *[other] { $conversations } conversas
    }, tudo no seu diário. você pode desfazer isso.
   *[other] { $statements } falas em { $conversations_quantity ->
        [one] { $conversations } conversa
        [many] { $conversations } de conversas
       *[other] { $conversations } conversas
    }, tudo no seu diário. você pode desfazer isso.
}

journal.window.speakers.who.search.no.person = ninguém no seu diário corresponde a "{ $query }"

journal.window.speakers.who.undo.partial.count = { $restored_quantity ->
    [one] desfazer recuperou parte dessa voz. { $restored } voltou ao que era; { $skipped_quantity ->
        [one] { $skipped } ficou como estava
        [many] { $skipped } ficaram como estavam
       *[other] { $skipped } ficaram como estavam
    }. tente novamente.
    [many] desfazer recuperou parte dessa voz. { $restored } voltaram ao que eram; { $skipped_quantity ->
        [one] { $skipped } ficou como estava
        [many] { $skipped } ficaram como estavam
       *[other] { $skipped } ficaram como estavam
    }. tente novamente.
   *[other] desfazer recuperou parte dessa voz. { $restored } voltaram ao que eram; { $skipped_quantity ->
        [one] { $skipped } ficou como estava
        [many] { $skipped } ficaram como estavam
       *[other] { $skipped } ficaram como estavam
    }. tente novamente.
}

journal.window.speakers.window.explanation.couldn.t.load.known.voices = não foi possível carregar as vozes conhecidas

journal.window.speakers.window.explanation.couldn.t.load.more.segments = não foi possível carregar mais segmentos

journal.window.speakers.window.explanation.couldn.t.load.new.voices.right = não foi possível carregar vozes sem nome agora.

journal.window.speakers.window.explanation.couldn.t.refresh.review.showing.last = não foi possível atualizar a revisão. mostrando o último estado conhecido.

journal.window.speakers.window.explanation.couldn.t.reload.segments.showing.the = não foi possível recarregar os segmentos. mostrando os últimos segmentos carregados.

journal.window.speakers.window.explanation.look.for.new.voices = procurar vozes sem nome

journal.window.speakers.window.explanation.looking.for.new.voices.waits.until = a procura por vozes sem nome espera você terminar com a voz que você veio ver aqui.

journal.window.speakers.window.explanation.no.new.voices.are.waiting = nenhuma voz sem nome está esperando.

journal.window.speakers.window.explanation.no.new.voices.are.waiting.check = nenhuma voz sem nome está esperando. verifique de novo quando quiser.

journal.window.speakers.window.explanation.no.speaker.segments.found.for.this = ainda não há segmentos com quem falou neste dia

journal.window.speakers.window.explanation.no.speakers.discovered.today = nenhuma pessoa que falou foi encontrada neste dia

journal.window.speakers.window.explanation.nothing.has.looked.for.new.voices = ainda não houve nenhuma busca por vozes sem nome.

journal.window.speakers.window.explanation.something.went.wrong.try.again = algo deu errado. tente novamente

journal.window.speakers.window.explanation.that.speaker.review.couldn.t.be = não foi possível carregar essa revisão de quem falou.

journal.window.speakers.window.explanation.this.segment.doesn.t.have.any = este segmento não tem nenhum áudio

journal.window.speakers.window.explanation.this.segment.doesn.t.have.any.variant2 = este segmento ainda não tem nenhuma frase para trabalhar

journal.window.speakers.window.state.text.attribution.confirmed = quem falou foi confirmado

journal.window.speakers.window.state.text.context.match = correspondência de contexto

journal.window.speakers.window.state.text.just.now = agora há pouco

journal.window.speakers.window.state.text.looking.for.new.voices = procurando vozes sem nome…

journal.window.speakers.window.state.text.only.speaker = única pessoa falando

journal.window.speakers.window.state.text.setting.match = correspondência pelo contexto da conversa

journal.window.speakers.window.state.text.voice.match = correspondência de voz

journal.window.speakers.window.state.text.voice.profile.match = correspondência de perfil de voz

journal.window.speakers.window.state.text.you.assigned = você atribuiu

journal.window.speakers.window.state.text.you.confirmed = você confirmou

journal.window.speakers.window.state.text.you.corrected = você corrigiu

journal.window.speakers.window.state.text.you.identified = você identificou

journal.window.speakers.wipe.error.not.utf8 = um nome no seu diário não pode ser lido: { $path }

journal.window.speakers.wipe.error.path = falha no caminho do artefato: { $error }

journal.window.speakers.wipe.error.read = falha ao ler o diretório de artefatos em { $path }: { $source }

journal.window.stats.accessible.name.day.token.activity.rollup = resumo da atividade de tokens em 30 dias

journal.window.stats.accessible.name.generate.and.cogitate.comparison = detalhamento da atividade de pensamento

journal.window.stats.accessible.name.model.token.activity.table = tabela de atividade de tokens por modelo

journal.window.stats.accessible.name.provider.token.activity.table = tabela de atividade de tokens por provedor

journal.window.stats.accessible.name.selected.token.day = dia de tokens selecionado

journal.window.stats.activities.accessible = contagem de atividades por tipo nos últimos 30 dias com atividades

journal.window.stats.activities.empty = nenhum dado de atividade ainda

journal.window.stats.backlog.action.contrast = processar agora conclui o trabalho pendente; refazer os textos gerados reescreve os resumos do dia.

journal.window.stats.backlog.automatic = o processamento continua automaticamente, do dia mais recente para o mais antigo.

journal.window.stats.backlog.catching.up = pondo em dia

journal.window.stats.backlog.caught.up = o seu diário está com tudo em dia.

journal.window.stats.backlog.details = detalhes do processamento

journal.window.stats.backlog.older.audio.count = { $quantity ->
    [one] { $count } segmento de áudio anterior aos últimos 30 dias ainda está esperando a transcrição.
    [many] { $count } de segmentos de áudio anteriores aos últimos 30 dias ainda estão esperando a transcrição.
   *[other] { $count } segmentos de áudio anteriores aos últimos 30 dias ainda estão esperando a transcrição.
}

journal.window.stats.backlog.process.now = processar agora

journal.window.stats.backlog.queued = na fila, trabalhando nisso agora

journal.window.stats.backlog.reason.context.window = um resumo era longo demais para o modelo ler de uma vez

journal.window.stats.backlog.reason.retry = não foi possível concluir, vai tentar novamente

journal.window.stats.backlog.reason.sensed = recebido, ainda não processado pelo pensamento

journal.window.stats.backlog.reason.unattempted = ainda não examinado

journal.window.stats.backlog.redo.cancel = deixar como está

journal.window.stats.backlog.redo.confirm = refazer os textos gerados deste dia? as suas gravações, transcrições, rótulos de quem falou e edições salvas ficam intactos. isso reescreve as atividades, as vivências, os outros resumos e o resumo diário daquele dia usando o modelo que você escolheu.

journal.window.stats.backlog.redo.confirm.day = refazer os textos gerados de { $day }? as suas gravações, transcrições, rótulos de quem falou e edições salvas ficam intactos. isso reescreve as atividades, as vivências, os outros resumos e o resumo diário daquele dia usando o modelo que você escolheu.

journal.window.stats.backlog.redo.confirm.day.own.key = refazer os textos gerados de { $day }? as suas gravações, transcrições, rótulos de quem falou e edições salvas ficam intactos. isso reescreve as atividades, as vivências, os outros resumos e o resumo diário daquele dia usando o modelo que você escolheu, o que pode gerar cobranças do seu provedor.

journal.window.stats.backlog.remaining.count = { $quantity ->
    [one] falta { $count } etapa
    [many] faltam { $count } de etapas
   *[other] faltam { $count } etapas
}

journal.window.stats.backlog.repair.fallback = uma etapa de processamento continua falhando. tente novamente

journal.window.stats.backlog.scope = últimos 30 dias

journal.window.stats.backlog.stuck.badge = travado

journal.window.stats.backlog.stuck.description = estes dias não puderam terminar sozinhos. cada dia mostra o estado atual.

journal.window.stats.backlog.stuck.heading = dias que precisam de ajuda

journal.window.stats.backlog.unfinished.multiple.days = { $quantity ->
    [one] o processamento de { $count } atividade não pôde ser concluído. mais antiga: { $oldest_day } →
    [many] o processamento de { $count } de atividades não pôde ser concluído. mais antiga: { $oldest_day } →
   *[other] o processamento de { $count } atividades não pôde ser concluído. mais antiga: { $oldest_day } →
}

journal.window.stats.backlog.unfinished.one.day = { $quantity ->
    [one] o processamento de { $count } atividade de { $oldest_day } não pôde ser concluído →
    [many] o processamento de { $count } de atividades de { $oldest_day } não pôde ser concluído →
   *[other] o processamento de { $count } atividades de { $oldest_day } não pôde ser concluído →
}

journal.window.stats.backlog.unknown = não está claro se o seu diário está em dia agora.

journal.window.stats.backlog.work.remaining = trabalho restante

journal.window.stats.button.label.cached = em cache

journal.window.stats.button.label.model = modelo

journal.window.stats.button.label.provider = provedor

journal.window.stats.button.label.requests = solicitações

journal.window.stats.button.label.token.share = participação de tokens

journal.window.stats.button.label.tokens = tokens

journal.window.stats.chart.categories.caption = { $day }: { $total } ({ $categories })

journal.window.stats.chart.category.value = { $name }: { $count }

journal.window.stats.chart.date = { $day } de { $month }

journal.window.stats.chart.empty = Nenhum dado disponível

journal.window.stats.chart.hours.accessible = gráfico de barras de horas de observação mostrando o tempo de áudio e de tela por dia

journal.window.stats.chart.hours.audio = áudio

journal.window.stats.chart.hours.caption = { $day }: { $total } h (áudio: { $audio } h, tela: { $screen } h)

journal.window.stats.chart.hours.caption.disk = { $day }: { $total } h (áudio: { $audio } h, tela: { $screen } h), disco: { $storage }

journal.window.stats.chart.hours.empty.detail = nenhuma atividade de áudio ou de tela ainda

journal.window.stats.chart.hours.empty.heading = nenhuma atividade ainda

journal.window.stats.chart.hours.screen = tela

journal.window.stats.chart.hours.tip = { $day } - Áudio: { $audio } h, Tela: { $screen } h

journal.window.stats.chart.hours.tip.disk = { $day } - Áudio: { $audio } h, Tela: { $screen } h, Disco: { $storage }

journal.window.stats.chart.hours.value = { $hours } h

journal.window.stats.chart.inspection.caption = dia{ $slot1 }

journal.window.stats.chart.inspection.empty = { $day }: 0

journal.window.stats.chart.inspection.label = dia

journal.window.stats.chart.other = outras

journal.window.stats.day.state.unknown = estado indisponível

journal.window.stats.empty.processing.link = { $heading_start }ainda não há estatísticas. { $heading_end }veja como está o processamento em { $health_start }estado{ $health_end }.

journal.window.stats.empty.processing.status.link = { $heading_start }ainda não há estatísticas. { $heading_end }verifique o processamento em { $health_start }estado{ $health_end }.

journal.window.stats.facets.accessible = contagem de atividades por faceta nos últimos 30 dias com atividades

journal.window.stats.facets.empty = nenhum dado de faceta ainda

journal.window.stats.facets.unassigned = sem atribuição

journal.window.stats.heatmap.accessible = mapa de atividade mostrando a atividade por dia da semana e hora

journal.window.stats.heatmap.cell = { $day }{ $slot1 }{ $hour }{ $slot2 }·{ $slot3 }{ $activity }

journal.window.stats.heatmap.cell.inactive = { $day } { $hour } · nenhuma atividade

journal.window.stats.heatmap.hour.am = { $hour }{ $slot1 }h

journal.window.stats.heatmap.hour.pm = { $hour }{ $slot1 }pm

journal.window.stats.heatmap.midnight = 0 h

journal.window.stats.heatmap.narrow.empty = nenhuma atividade para mostrar no gráfico ainda.

journal.window.stats.heatmap.narrow.peak.both = a sua hora mais movimentada é por volta de { $weekday_hour } nos dias de semana e por volta de { $weekend_hour } nos fins de semana. a grade hora a hora precisa de uma tela mais larga.

journal.window.stats.heatmap.narrow.peak.weekday = a sua hora mais movimentada é por volta de { $weekday_hour } nos dias de semana. a grade hora a hora precisa de uma tela mais larga.

journal.window.stats.heatmap.narrow.peak.weekend = a sua hora mais movimentada é por volta de { $weekend_hour } nos fins de semana. a grade hora a hora precisa de uma tela mais larga.

journal.window.stats.heatmap.noon = 12 h

journal.window.stats.heatmap.six.am = 6 h

journal.window.stats.heatmap.six.pm = 18 h

journal.window.stats.page.heading.stats = estatísticas

journal.window.stats.pending.stats = as suas estatísticas ainda não estão prontas. volte daqui a pouco.

journal.window.stats.progress.audio = processamento de áudio

journal.window.stats.progress.count.pending = { $quantity ->
    [one] { $count } pendente
    [many] { $count } de pendentes
   *[other] { $count } pendentes
}

journal.window.stats.progress.count.processed = { $quantity ->
    [one] { $count } processado
    [many] { $count } de processados
   *[other] { $count } processados
}

journal.window.stats.read.failure.retry = não foi possível carregar as estatísticas. tente novamente para atualizar esta visualização. { $retry_start }tentar novamente{ $retry_end }

journal.window.stats.refresh = atualizar

journal.window.stats.refresh.checked = verificado agora há pouco

journal.window.stats.reprocess.saved = solicitação salva.

journal.window.stats.reprocess.unconfirmed = não foi possível confirmar essa solicitação. tente novamente.

journal.window.stats.response.invalid.day.detail = Formato de dia inválido

journal.window.stats.response.invalid.day.error = não foi possível usar esse dia.

journal.window.stats.response.invalid.month.detail = Formato de mês inválido, esperado { $slot1 }

journal.window.stats.response.invalid.month.error = não foi possível usar esse mês.

journal.window.stats.response.read.failed.error = não foi possível ler esse arquivo.

journal.window.stats.response.read.stats.detail = Falha ao ler os dados de estatísticas

journal.window.stats.response.read.token.detail = Falha ao ler os dados de tokens

journal.window.stats.schema.regeneration.admin = estas estatísticas foram geradas com um formato mais antigo. abra o terminal de administrador pelo menu journal do app do diário, no mac em que o seu diário é executado, e execute { $command } para gerá-las novamente.

journal.window.stats.schema.regeneration.terminal = estas estatísticas foram geradas com um formato mais antigo. execute { $command } para gerá-las novamente.

journal.window.stats.section.heading.activities = atividades

journal.window.stats.section.heading.activity.heatmap.since.your.journal.began = mapa de atividade (desde que o seu diário começou)

journal.window.stats.section.heading.audio.and.screen.hours.in.your = horas de áudio e de tela por dia, contando os dois quando se sobrepõem

journal.window.stats.section.heading.facets = facetas

journal.window.stats.section.heading.selected.day = dia selecionado

journal.window.stats.section.heading.token.activity.last.days = atividade de tokens (últimos 30 dias)

journal.window.stats.tokens.cached.count = { $quantity ->
    [one] { $count } em cache
    [many] { $count } em cache
   *[other] { $count } em cache
}

journal.window.stats.tokens.day.error = a atividade de tokens não está disponível para este dia.

journal.window.stats.tokens.empty = nenhuma atividade de tokens neste dia.

journal.window.stats.tokens.exact.ids = ids exatos dos modelos

journal.window.stats.tokens.index.error = o histórico de 30 dias não está disponível. o dia selecionado continua disponível.

journal.window.stats.tokens.kind.cogitate = execuções de pensamento (formato antigo)

journal.window.stats.tokens.kind.generate = execuções de pensamento

journal.window.stats.tokens.model.single = um modelo neste dia:{ $slot1 }{ $model }.

journal.window.stats.tokens.model.single.unnamed = um modelo neste dia, sem nome informado.

journal.window.stats.tokens.model.single.with.provider = um modelo neste dia:{ $slot1 }{ $model }, por meio de{ $slot2 }{ $provider }.

journal.window.stats.tokens.models.empty = nenhum modelo neste dia.

journal.window.stats.tokens.provider.single = um provedor neste dia:{ $slot1 }{ $provider }.

journal.window.stats.tokens.provider.single.unnamed = um provedor neste dia, sem nome informado.

journal.window.stats.tokens.provider.unnamed = nenhum provedor informado

journal.window.stats.tokens.providers.empty = nenhum provedor neste dia.

journal.window.stats.tokens.request.count = { $quantity ->
    [one] { $count } solicitação
    [many] { $count } de solicitações
   *[other] { $count } solicitações
}

journal.window.stats.tokens.rollup.count = { $quantity ->
    [one] { $day }: { $count } token
    [many] { $day }: { $count } de tokens
   *[other] { $day }: { $count } tokens
}

journal.window.stats.tokens.rollup.peak = { $quantity ->
    [one] pico: { $count } token
    [many] pico: { $count } de tokens
   *[other] pico: { $count } tokens
}

journal.window.stats.tokens.share = { $percent }% dos tokens do dia

journal.window.stats.tokens.token.count = { $quantity ->
    [one] { $count } token
    [many] { $count } de tokens
   *[other] { $count } tokens
}

journal.window.stats.totals.audio = horas de áudio

journal.window.stats.totals.days = total de dias

journal.window.stats.totals.days.unit = dias

journal.window.stats.totals.disk = tamanho dos seus dias

journal.window.stats.totals.disk.unit = em disco

journal.window.stats.totals.hours.unit = horas

journal.window.stats.totals.screen = horas de tela

journal.window.stats.totals.tokens = total de tokens

journal.window.stats.totals.tokens.unit = tokens

journal.window.stats.try.again = tentar novamente

journal.window.stats.visible.text.loading.dashboard.data = carregando dados do painel…

journal.window.stats.visible.text.loading.token.activity = carregando a atividade de tokens…

journal.window.stats.visible.text.models = modelos

journal.window.stats.visible.text.providers = provedores

journal.window.stats.visible.text.since.your.journal.began = desde que o seu diário começou

journal.window.stats.visible.text.the.chart.shows.the.daily.summary = o gráfico mostra o resumo diário. os totais do dia selecionado incluem as entradas mais recentes, então podem diferir do gráfico por um instante.

journal.window.stats.visible.text.the.last.days.split.two.ways = contagem de atividades dos últimos 30 dias com atividades, primeiro por faceta, depois por tipo

journal.window.thinking.accessible.name.provider = provedor

journal.window.thinking.accessible.name.provider.choices = escolhas de provedor

journal.window.thinking.accessible.name.show.the.last = mostrar o período mais recente

journal.window.thinking.accessible.name.thinking.options = opções de pensamento

journal.window.thinking.accessible.name.thoughts.per.hour.chart.use.the = gráfico de pensamentos por hora. use as setas do teclado para ler cada barra.

journal.window.thinking.brain.action.local.setup = abrir a configuração local

journal.window.thinking.brain.action.open.thinking = abrir pensamento

journal.window.thinking.brain.age.d = { $age } d

journal.window.thinking.brain.age.h = { $age } h

journal.window.thinking.brain.age.m = { $age } min

journal.window.thinking.brain.age.s = { $age } s

journal.window.thinking.brain.cant.run.local = o computador do seu diário não consegue executar o pensamento local

journal.window.thinking.brain.register.mismatch = a medição{ $slot1 }{ $register }{ $slot2 }do serviço não corresponde ao valor publicado por ele

journal.window.thinking.brain.unsupported = o processamento confidencial ainda não está no windows

journal.window.thinking.budget.choice.tokens = { $token_budget } tokens

journal.window.thinking.budget.endpoint.current = folga de pensamento { $token_budget }

journal.window.thinking.budget.key.current = limite de pensamento { $token_budget }

journal.window.thinking.button.label.cancel = cancelar

journal.window.thinking.button.label.check.again = verificar de novo

journal.window.thinking.button.label.check.setup = verificar a configuração →

journal.window.thinking.button.label.check.this.key = verificar esta chave →

journal.window.thinking.button.label.choose.claude = escolher o Claude

journal.window.thinking.button.label.choose.gemini = escolher o Gemini

journal.window.thinking.button.label.choose.gpt = escolher o GPT

journal.window.thinking.button.label.clear.endpoint = limpar endpoint

journal.window.thinking.button.label.clear.key = limpar chave

journal.window.thinking.button.label.close = fechar

journal.window.thinking.button.label.days = 7 dias

journal.window.thinking.button.label.days.variant2 = 30 dias

journal.window.thinking.button.label.hours = 24 horas

journal.window.thinking.button.label.instructions = instruções

journal.window.thinking.button.label.output = saída

journal.window.thinking.button.label.run.log = registro de execução

journal.window.thinking.button.label.runs = execuções

journal.window.thinking.button.label.save.endpoint = salvar endpoint

journal.window.thinking.button.label.setup = configuração

journal.window.thinking.button.label.thinking = ‹ pensamento

journal.window.thinking.button.label.thoughts.per.hour = pensamentos por hora

journal.window.thinking.button.label.try.again = tentar novamente

journal.window.thinking.button.label.try.starting.local.again = tentar iniciar o local novamente

journal.window.thinking.button.label.turn.on.local = ativar o local

journal.window.thinking.byo.clear.key.confirm.action = limpar chave

journal.window.thinking.byo.clear.key.confirm.body = apaga do seu diário a chave salva de { $provider } e pausa os novos pensamentos até você adicionar uma chave ou escolher outra configuração. tudo o que já está no seu diário continua intacto, e isso não revoga a chave em { $provider }.

journal.window.thinking.byo.clear.key.confirm.cancel = manter chave

journal.window.thinking.byo.clear.key.confirm.title = limpar a sua chave de { $provider }?

journal.window.thinking.chatgpt.account.signed.in = você entrou no ChatGPT como { $account_email }

journal.window.thinking.chatgpt.model.lightness = um modelo menor e mais rápido funciona bem para os resumos do dia a dia do diário e faz o seu uso render mais. a opção de ajuste que deixa o modelo pensar por mais tempo vem desativada por padrão.

journal.window.thinking.chatgpt.signout.confirm.action = sair

journal.window.thinking.chatgpt.signout.confirm.body = pausa o pensamento até você entrar novamente ou escolher outra configuração. a associação com o ChatGPT continua pronta para você entrar novamente, e tudo o que já está no seu diário continua intacto.

journal.window.thinking.chatgpt.signout.confirm.cancel = manter o acesso

journal.window.thinking.chatgpt.signout.confirm.title = sair do ChatGPT?

journal.window.thinking.chatgpt.unlink.confirm.action = desassociar conta

journal.window.thinking.chatgpt.unlink.confirm.body = pausa o pensamento e desassocia a sua conta do ChatGPT imediatamente, mesmo que você pare antes de entrar de novo. para manter a associação pronta para entrar novamente, use "sair".

journal.window.thinking.chatgpt.unlink.confirm.body.inactive = desassocia a sua conta do ChatGPT imediatamente, mesmo que você pare antes de entrar de novo. para manter a associação pronta para entrar novamente, use "sair".

journal.window.thinking.chatgpt.unlink.confirm.body.signed.out = desassocia a sua conta do ChatGPT imediatamente, mesmo que você pare antes de entrar de novo.

journal.window.thinking.chatgpt.unlink.confirm.cancel = manter associada

journal.window.thinking.chatgpt.unlink.confirm.title = desassociar esta conta do ChatGPT?

journal.window.thinking.column.heading.hour = hora

journal.window.thinking.column.heading.older.days = dias mais antigos

journal.window.thinking.column.heading.recent.days = dias recentes

journal.window.thinking.column.heading.thoughts = pensamentos

journal.window.thinking.confidential.attestation.checked = o processamento confidencial está pronto · acessível { $checked_at }

journal.window.thinking.confidential.attestation.failed.detail.legacy = { $attestation_detail }

journal.window.thinking.confidential.off.body.chatgpt.local.speech = os novos pensamentos voltam para a sua conta do ChatGPT, e a transcrição de áudio volta para o computador do seu diário quando o reconhecimento de fala local estiver disponível. tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.chatgpt.no.speech = os novos pensamentos voltam para a sua conta do ChatGPT. tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.chatgpt.pause.speech = os novos pensamentos voltam para a sua conta do ChatGPT, e a transcrição de áudio fica em pausa até o processamento confidencial ser reativado ou o reconhecimento de fala local estar disponível. tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.dynamic.chatgpt = os novos pensamentos voltam para a sua conta do ChatGPT. { $speech_clause } tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.dynamic.endpoint = os novos pensamentos voltam para o seu endpoint personalizado. { $speech_clause } tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.dynamic.key = os novos pensamentos voltam para a sua chave de { $provider }. { $speech_clause } tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.dynamic.local = os novos pensamentos voltam para o seu modelo local. { $speech_clause } tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.dynamic.pause = os novos pensamentos ficam em pausa até você escolher outra forma de pensar. { $speech_clause } tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.endpoint.local.speech = os novos pensamentos voltam para o seu endpoint personalizado, e a transcrição de áudio volta para o computador do seu diário quando o reconhecimento de fala local estiver disponível. tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.endpoint.no.speech = os novos pensamentos voltam para o seu endpoint personalizado. tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.endpoint.pause.speech = os novos pensamentos voltam para o seu endpoint personalizado, e a transcrição de áudio fica em pausa até o processamento confidencial ser reativado ou o reconhecimento de fala local estar disponível. tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.key.local.speech = os novos pensamentos voltam para a sua chave de { $provider }, e a transcrição de áudio volta para o computador do seu diário quando o reconhecimento de fala local estiver disponível. tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.key.no.speech = os novos pensamentos voltam para a sua chave de { $provider }. tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.key.pause.speech = os novos pensamentos voltam para a sua chave de { $provider }, e a transcrição de áudio fica em pausa até o processamento confidencial ser reativado ou o reconhecimento de fala local estar disponível. tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.local.local.speech = os novos pensamentos voltam para o seu modelo local, e a transcrição de áudio volta para o computador do seu diário quando o reconhecimento de fala local estiver disponível. tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.local.no.speech = os novos pensamentos voltam para o seu modelo local. tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.local.pause.speech = os novos pensamentos voltam para o seu modelo local, e a transcrição de áudio fica em pausa até o processamento confidencial ser reativado ou o reconhecimento de fala local estar disponível. tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.pause.local.speech = os novos pensamentos ficam em pausa até você escolher outra forma de pensar, e a transcrição de áudio volta para o computador do seu diário quando o reconhecimento de fala local estiver disponível. tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.pause.no.speech = os novos pensamentos ficam em pausa até você escolher outra forma de pensar. tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.body.pause.pause.speech = os novos pensamentos ficam em pausa até você escolher um modelo ou reativar o processamento confidencial, e a transcrição de áudio fica em pausa até o processamento confidencial ser reativado ou o reconhecimento de fala local estar disponível. tudo o que já está no seu diário continua como está. desativar isso aqui não altera nada no portal de serviços.

journal.window.thinking.confidential.off.confirm.action.endpoint = desativar e usar o endpoint personalizado

journal.window.thinking.confidential.off.confirm.action.local = desativar e usar o modelo local

journal.window.thinking.confidential.off.confirm.action.pause = desativar e pausar o pensamento

journal.window.thinking.confidential.off.confirm.action.provider = desativar e usar { $provider }

journal.window.thinking.confidential.off.confirm.keep = manter ativado

journal.window.thinking.confidential.off.confirm.title = desativar o processamento confidencial?

journal.window.thinking.confidential.off.receipt.chatgpt = o processamento confidencial está desativado. os novos pensamentos usam a sua conta do ChatGPT.

journal.window.thinking.confidential.off.receipt.endpoint = o processamento confidencial está desativado. os novos pensamentos usam o seu endpoint personalizado.

journal.window.thinking.confidential.off.receipt.key = o processamento confidencial está desativado. os novos pensamentos usam a sua chave de { $provider }.

journal.window.thinking.confidential.off.receipt.local = o processamento confidencial está desativado. os novos pensamentos usam o seu modelo local.

journal.window.thinking.confidential.off.receipt.pause = o processamento confidencial está desativado. o pensamento fica em pausa até você escolher um modelo.

journal.window.thinking.confidential.off.speech.clause.manual = a transcrição em { $language } vai esperar até você instalar os arquivos de fala em { $language } nas configurações de transcrição.

journal.window.thinking.confidential.off.speech.clause.metered = a transcrição em { $language } vai esperar enquanto o computador do seu diário estiver em uma conexão limitada, ou você pode iniciar o download nas configurações de transcrição.

journal.window.thinking.confidential.off.speech.clause.needs.setup = as gravações definidas para { $language } vão esperar até você terminar a configuração de fala em { $language } nas configurações de transcrição.

journal.window.thinking.confidential.off.speech.clause.ready = a transcrição de áudio volta para o computador do seu diário.

journal.window.thinking.confidential.off.speech.clause.ready.predecessor = a transcrição de áudio volta para o computador do seu diário usando os arquivos de fala em { $language } instalados.

journal.window.thinking.confidential.off.speech.clause.ready.predecessor.update.failed = a transcrição de áudio volta para o computador do seu diário usando os arquivos de fala em { $language } instalados. não foi possível concluir uma atualização; abra as configurações de transcrição para tentar a atualização novamente.

journal.window.thinking.confidential.off.speech.clause.suppressed = as gravações definidas para { $language } vão esperar porque esses arquivos de fala foram desativados para este diário.

journal.window.thinking.confidential.off.speech.clause.unknown = não foi possível confirmar se os arquivos de fala locais em { $language } estão prontos no computador do seu diário, então as gravações definidas para { $language } podem esperar até que isso seja verificado.

journal.window.thinking.confidential.off.speech.clause.unknown.generic = não foi possível confirmar se os arquivos de fala locais estão prontos no computador do seu diário, então as gravações podem esperar até que isso seja verificado.

journal.window.thinking.confidential.off.speech.clause.unsupported.host = as gravações definidas para { $language } vão esperar porque o computador do seu diário não consegue transcrever { $language } localmente.

journal.window.thinking.confidential.off.speech.clause.unsupported.language = a transcrição em { $language } não está disponível, então as gravações definidas para { $language } vão esperar.

journal.window.thinking.confidential.off.speech.clause.will.download.model.only = a transcrição de áudio volta para o computador do seu diário, que vai baixar cerca de { $model_size } de arquivos de modelo em { $language }, mais o auxiliar local de fala, para as gravações em espera ou novas definidas para { $language }.

journal.window.thinking.confidential.off.speech.clause.will.download.total = a transcrição de áudio volta para o computador do seu diário, que vai baixar cerca de { $total_size } de arquivos de fala em { $language } para as gravações em espera ou novas definidas para { $language }.

journal.window.thinking.confidential.off.speech.clause.will.use.installed = a transcrição de áudio volta para o computador do seu diário, e { $language } vai usar os arquivos de fala que já estão lá, sem nenhum download adicional.

journal.window.thinking.confidential.open.portal = abrir o portal de serviços

journal.window.thinking.confidential.setup.status.heading = estado

journal.window.thinking.confidential.setup.trust.heading = como os seus dados são tratados

journal.window.thinking.confidential.status.unreachable = inacessível

journal.window.thinking.copy.a.chatgpt.usage.limit.was.reached = um limite de uso do ChatGPT foi atingido. verifique o uso e os limites do app nas configurações do ChatGPT.

journal.window.thinking.copy.a.model.is.running.on.your = um modelo está em execução no computador do seu diário.

journal.window.thinking.copy.a.model.on.your.device = um modelo no seu dispositivo

journal.window.thinking.copy.a.provider = um provedor

journal.window.thinking.copy.a.saved.key = uma chave salva

journal.window.thinking.copy.active = ativo

journal.window.thinking.copy.another.sign.in.finished.first = outro acesso foi concluído primeiro.

journal.window.thinking.copy.any.openai.compatible.url.your.server = qualquer URL compatível com a OpenAI. seu servidor, suas regras.

journal.window.thinking.copy.available = disponível

journal.window.thinking.copy.bring.your.own.model.sol.pbc = traga o seu próprio modelo. { $slot1 } nunca está no caminho. a sua chave ou o seu acesso ficam no seu diário.

journal.window.thinking.copy.can.t.reach.confidential.processing.right = não foi possível conectar ao processamento confidencial agora. nada está sendo enviado.

journal.window.thinking.copy.can.t.verify = não é possível verificar

journal.window.thinking.copy.cancel = cancelar

journal.window.thinking.copy.changing = alterando

journal.window.thinking.copy.chatgpt.no.longer.accepts.this.journal = o ChatGPT não aceita mais o acesso deste diário. recomece com o ChatGPT.

journal.window.thinking.copy.chatgpt.opened.in.a.new.tab = entre com o ChatGPT. esta página continua sozinha quando você entrar.

journal.window.thinking.copy.check = Verificar

journal.window.thinking.copy.check.again = verificar de novo

journal.window.thinking.copy.check.again.before.changing.local.setup = verifique novamente antes de alterar a configuração local.

journal.window.thinking.copy.check.this.key = verificar esta chave →

journal.window.thinking.copy.checking = verificando

journal.window.thinking.copy.checking.local.setup = verificando a configuração local

journal.window.thinking.copy.checking.the.hardware = verificando o hardware…

journal.window.thinking.copy.checking.the.model.before.using.it = verificando o modelo antes de usá-lo.

journal.window.thinking.copy.checking.the.selected.model.and.your = verificando o modelo selecionado e o computador do seu diário.

journal.window.thinking.copy.claude.key = chave do Claude

journal.window.thinking.copy.clear.key = Limpar Chave

journal.window.thinking.copy.confidential.processing = processamento confidencial

journal.window.thinking.copy.confidential.processing.is.available = o processamento confidencial está disponível.

journal.window.thinking.copy.confidential.processing.isn.t.active.for = o processamento confidencial não está mais ativo para o seu acesso, então o seu diário não está enviando o seu pensamento para ele. o portal de serviços mostra como recuperá-lo, e o seu diário volta a usá-lo sozinho.

journal.window.thinking.copy.confidential.processing.isn.t.on.yet = o processamento confidencial ainda não está ativado. termine de ativá-lo no portal de serviços, e o seu diário conclui sozinho enquanto ainda estiver esperando.

journal.window.thinking.copy.continue.with.chatgpt = Continuar com o ChatGPT

journal.window.thinking.copy.correct.the.local.file.access.problem = corrija o problema local de acesso a arquivos e verifique novamente.

journal.window.thinking.copy.couldn.t.check = não foi possível verificar

journal.window.thinking.copy.couldn.t.check.gpu.memory = não foi possível verificar a memória de GPU

journal.window.thinking.copy.couldn.t.check.gpu.memory.on = não foi possível verificar a memória de GPU no computador do seu diário.

journal.window.thinking.copy.couldn.t.check.local.setup = não foi possível verificar a configuração local

journal.window.thinking.copy.couldn.t.check.your.chatgpt.sign = não foi possível verificar o seu acesso ao ChatGPT. recarregue esta página para verificar novamente.

journal.window.thinking.copy.couldn.t.confirm.that.local.processing = não foi possível confirmar que o processamento local parou. a verificação vai continuar com segurança.

journal.window.thinking.copy.couldn.t.find.a.supported.gpu = não foi possível encontrar uma GPU compatível para o pensamento local.

journal.window.thinking.copy.couldn.t.finish = não foi possível concluir

journal.window.thinking.copy.couldn.t.finish.the.download.for = não foi possível concluir o download para o pensamento local. tente novamente.

journal.window.thinking.copy.couldn.t.load.your.chatgpt.models = não foi possível carregar os seus modelos do ChatGPT. recarregue esta página para tentar novamente.

journal.window.thinking.copy.couldn.t.reach.the.endpoint = não foi possível conectar ao endpoint

journal.window.thinking.copy.couldn.t.reach.your.journal.just = não foi possível conectar ao seu diário agora há pouco. ainda verificando…

journal.window.thinking.copy.couldn.t.read.gpu.memory.on = não foi possível ler a memória de GPU no computador do seu diário. tente verificar novamente em instantes.

journal.window.thinking.copy.couldn.t.refresh.the.local.status = não foi possível atualizar a verificação do estado local. nenhum substituto vai ser iniciado até a verificação responder.

journal.window.thinking.copy.couldn.t.save.that.choice.try = não foi possível salvar essa escolha. tente novamente em instantes.

journal.window.thinking.copy.couldn.t.sign.out.of.chatgpt = não foi possível sair do ChatGPT. tente novamente em instantes.

journal.window.thinking.copy.couldn.t.start.signing.in.try = não foi possível iniciar o acesso. tente novamente em instantes.

journal.window.thinking.copy.couldn.t.tell.why.local.setup = não foi possível saber por que a configuração local parou. veja os detalhes no console de diagnóstico.

journal.window.thinking.copy.couldn.t.verify.the.service.nothing = não foi possível verificar o serviço. nada está sendo enviado.

journal.window.thinking.copy.default = padrão

journal.window.thinking.copy.downloading = baixando

journal.window.thinking.copy.finish.signing.in = concluir a entrada

journal.window.thinking.copy.finish.signing.in.with.chatgpt = terminar de entrar com o ChatGPT

journal.window.thinking.copy.finish.turning.it.on.in.your = termine de ativar no seu navegador

journal.window.thinking.copy.finishing.the.local.change = concluindo a alteração local

journal.window.thinking.copy.gemini.key = chave do Gemini

journal.window.thinking.copy.get.a.key = obter uma chave ↗

journal.window.thinking.copy.gpt.key = chave do GPT

journal.window.thinking.copy.holding = em espera

journal.window.thinking.copy.how.it.works = como funciona

journal.window.thinking.copy.if.it.keeps.failing.start.over = se continuar falhando, recomece com o ChatGPT.

journal.window.thinking.copy.install = Instalar

journal.window.thinking.copy.install.local.model = instalar modelo local

journal.window.thinking.copy.installation.cancelled = instalação cancelada

journal.window.thinking.copy.installation.stopped = instalação interrompida

journal.window.thinking.copy.installing = instalando

journal.window.thinking.copy.it.didn.t.accept.the.key = não aceitou a chave

journal.window.thinking.copy.it.didn.t.answer.in.time = não respondeu a tempo

journal.window.thinking.copy.it.rejected.the.request = recusou a solicitação

journal.window.thinking.copy.it.sent.back.nothing.usable = não devolveu nada utilizável

journal.window.thinking.copy.it.will.start.when.your.journal = vai começar quando o computador do seu diário estiver pronto.

journal.window.thinking.copy.leave.room.for.the.model.to = deixar folga para o modelo pensar

journal.window.thinking.copy.let.the.model.think.longer.before = deixar o modelo pensar por mais tempo antes de responder

journal.window.thinking.copy.loading = carregando...

journal.window.thinking.copy.local = local

journal.window.thinking.copy.local.couldn.t.finish.changing.state = o local não conseguiu terminar a alteração de estado

journal.window.thinking.copy.local.setup.didn.t.finish = a configuração local não terminou

journal.window.thinking.copy.local.setup.stopped.before.it.finished = a configuração local parou antes de terminar.

journal.window.thinking.copy.local.status.can.t.be.confirmed = não é possível confirmar o estado local

journal.window.thinking.copy.local.status.can.t.be.read = não é possível ler o estado local

journal.window.thinking.copy.local.status.couldn.t.be.refreshed = não foi possível atualizar o estado local

journal.window.thinking.copy.local.thinking.couldn.t.start = não foi possível iniciar o pensamento local

journal.window.thinking.copy.local.thinking.is.ready = o pensamento local está pronto

journal.window.thinking.copy.local.thinking.is.recovering = o pensamento local está se recuperando

journal.window.thinking.copy.local.thinking.is.still.running = o pensamento local ainda está em execução

journal.window.thinking.copy.local.thinking.is.waiting = o pensamento local está esperando

journal.window.thinking.copy.local.thinking.needs.a.compatible.gpu = o pensamento local precisa de uma GPU compatível com pelo menos 6 GB de memória de GPU.

journal.window.thinking.copy.local.thinking.needs.supported.hardware.where = o pensamento local precisa de hardware compatível onde o seu diário fica.

journal.window.thinking.copy.local.thinking.ran.out.of.memory = o pensamento local ficou sem memória

journal.window.thinking.copy.local.thinking.will.stay.in.your = o pensamento local vai ficar no seu diário quando a configuração terminar.

journal.window.thinking.copy.local.variant2 = Local

journal.window.thinking.copy.manage.chatgpt = gerenciar o ChatGPT

journal.window.thinking.copy.manage.usage = Gerenciar uso

journal.window.thinking.copy.manage.usage.variant2 = Gerenciar uso ↗

journal.window.thinking.copy.model.id = id do modelo

journal.window.thinking.copy.needs.attention = precisa de atenção

journal.window.thinking.copy.no.content.is.retained.no.human = nenhum conteúdo é retido · nenhuma pessoa o revisa · nada é usado para treinar

journal.window.thinking.copy.not.on.your.journal.s.computer = não está no computador do seu diário?

journal.window.thinking.copy.not.ready = não está pronto

journal.window.thinking.copy.not.thinking.yet = ainda não está pensando

journal.window.thinking.copy.now = agora

journal.window.thinking.copy.on = ativado

journal.window.thinking.copy.on.needs.a.check = ativado, precisa de verificação

journal.window.thinking.copy.open.the.chatgpt.tab.again = abrir o ChatGPT novamente

journal.window.thinking.copy.open.the.services.portal = abrir o portal de serviços

journal.window.thinking.copy.openai.will.see.the.parts.of = a OpenAI vai ver as partes do seu diário que o processamento usa.

journal.window.thinking.copy.opening.your.browser.to.confirm = abrindo o seu navegador para confirmar…

journal.window.thinking.copy.operated.by.sol.pbc = operado por { $slot1 }

journal.window.thinking.copy.pair.a.device = parear um dispositivo

journal.window.thinking.copy.pick.a.model.first = escolha um modelo primeiro.

journal.window.thinking.copy.pick.another.provider = escolher outro provedor

journal.window.thinking.copy.pick.your.provider = escolha o seu provedor

journal.window.thinking.copy.point.processing.at.your.own.endpoint = direcione o processamento para o seu próprio endpoint

journal.window.thinking.copy.processing.checks.the.endpoint.works.before = o processamento verifica se o endpoint funciona antes de depender dele. se não conseguir conectar a ele, você vai ver. ele nunca passa para mais ninguém sem avisar.

journal.window.thinking.copy.processing.runs.at.the.endpoint.you = o processamento é executado no endpoint que você definiu. seu servidor, suas regras

journal.window.thinking.copy.processing.with = processando com

journal.window.thinking.copy.recovering = recuperando

journal.window.thinking.copy.refresh = Atualizar

journal.window.thinking.copy.remember.this.model = lembrar este modelo

journal.window.thinking.copy.resolving = resolvendo

journal.window.thinking.copy.retrying = tentando novamente

journal.window.thinking.copy.runs.right.on.your.journal.s = é executado no próprio computador do seu diário. nada sai dele para ser processado

journal.window.thinking.copy.save.key = Salvar Chave

journal.window.thinking.copy.saved = salvo

journal.window.thinking.copy.setting.up = configurando

journal.window.thinking.copy.sign.in.didn.t.finish.continue = o acesso não foi concluído. continue com o ChatGPT para tentar novamente.

journal.window.thinking.copy.sign.in.didn.t.finish.in = o acesso não foi concluído a tempo. continue com o ChatGPT para tentar novamente.

journal.window.thinking.copy.sign.in.finished.but.chatgpt.usage = o acesso foi concluído, mas o uso do ChatGPT não foi permitido para o solstone. continue com o ChatGPT novamente e permita quando o ChatGPT pedir.

journal.window.thinking.copy.sign.in.was.stopped.in.chatgpt = o acesso foi interrompido no ChatGPT. continue com o ChatGPT para tentar novamente.

journal.window.thinking.copy.sign.out = sair

journal.window.thinking.copy.signed.in = você entrou

journal.window.thinking.copy.signed.in.to.chatgpt = você entrou no ChatGPT

journal.window.thinking.copy.signed.out.of.chatgpt.continue.with = você saiu do ChatGPT. continue com o ChatGPT para entrar novamente.

journal.window.thinking.copy.signed.out.of.chatgpt.sign.in = você saiu do ChatGPT · entrar →

journal.window.thinking.copy.signed.out.on.this.journal.to = você saiu neste diário. para terminar, desconecte o solstone nas configurações do ChatGPT.

journal.window.thinking.copy.sol.pbc.runs.the.model.itself = { $slot1 } executa ela mesma o modelo em GPUs confidenciais na Microsoft Azure. a fronteira de hardware mantém o host da nuvem excluído do que é processado. nenhum provedor de IA de terceiros está no caminho.

journal.window.thinking.copy.some.files.needed.for.local.thinking = faltam alguns arquivos necessários para o pensamento local. atualize o diário e tente a configuração novamente.

journal.window.thinking.copy.some.files.needed.for.local.thinking.variant2 = não foi possível verificar alguns arquivos necessários para o pensamento local. atualize o diário e tente a configuração novamente.

journal.window.thinking.copy.something.went.wrong = algo deu errado

journal.window.thinking.copy.speech.becomes.text.on.your.device = a fala vira texto no seu dispositivo. o seu áudio não sai.

journal.window.thinking.copy.start.over.with.chatgpt = recomeçar com o ChatGPT

journal.window.thinking.copy.starting = iniciando

journal.window.thinking.copy.starting.a.new.recovery.attempt = iniciando uma nova tentativa de recuperação.

journal.window.thinking.copy.starting.it.again.shortly = vai ser iniciado novamente em breve.

journal.window.thinking.copy.starting.local.thinking = iniciando o pensamento local

journal.window.thinking.copy.switch = mudar

journal.window.thinking.copy.switch.how.processing.runs = mudar como o processamento é executado?

journal.window.thinking.copy.switch.to = mudar para

journal.window.thinking.copy.terms = termos ↗

journal.window.thinking.copy.that.address.isn.t.from.this = esse endereço não é deste acesso, ou está cortado. cole o endereço inteiro da última página.

journal.window.thinking.copy.that.page.s.address = o endereço dessa página

journal.window.thinking.copy.that.s.a.different.chatgpt.account = essa conta do ChatGPT é diferente da que foi usada no acesso anterior. para trocar de conta, recomece com o ChatGPT.

journal.window.thinking.copy.the.downloaded.files.couldn.t.be = não foi possível verificar os arquivos baixados. tente a configuração novamente.

journal.window.thinking.copy.the.gpu.didn.t.have.enough = a GPU não tinha memória disponível suficiente para iniciar o modelo local.

journal.window.thinking.copy.the.key.stays.in.your.journal = a chave fica no seu diário. { $slot1 } nunca a configura nem a vê. cole uma vez; o processamento passa a usá-la a partir daqui.

journal.window.thinking.copy.the.local.model.stopped.before.it = o modelo local parou antes de ficar pronto.

journal.window.thinking.copy.the.selected.gpu.has.less.than = a GPU selecionada tem menos que os 6 GB de memória de GPU necessários para o pensamento local.

journal.window.thinking.copy.the.selected.gpu.needs.more.memory = a GPU selecionada precisa de mais memória

journal.window.thinking.copy.the.services.portal.no.longer.recognizes = o portal de serviços não reconhece mais este diário para o processamento confidencial. desative e depois ative novamente.

journal.window.thinking.copy.there.isn.t.enough.free.disk = não há espaço livre em disco suficiente para o pensamento local. libere um pouco de espaço e tente novamente.

journal.window.thinking.copy.these.are.the.models.your.chatgpt = estes são os modelos que a sua conta do ChatGPT oferece. você pode alterar a sua escolha a qualquer momento.

journal.window.thinking.copy.they.all.work.the.same.in = todos funcionam do mesmo jeito no solstone. escolha um para o qual você tenha uma chave, ou entre com o ChatGPT.

journal.window.thinking.copy.thinking = pensamento

journal.window.thinking.copy.thinking.budget = limite de pensamento

journal.window.thinking.copy.thinking.may.improve.results.and.it = o pensamento pode melhorar os resultados e pode consumir o seu uso do ChatGPT mais rápido. o processamento é ajustado para funcionar bem sem ele.

journal.window.thinking.copy.thinking.may.improve.results.and.it.variant2 = o pensamento pode melhorar os resultados e custa mais no seu provedor. o processamento é ajustado para funcionar bem sem ele.

journal.window.thinking.copy.thinking.room = folga de pensamento

journal.window.thinking.copy.thinking.works.on.what.goes.into = o pensamento trabalha com o que entra no seu diário, e ainda não há nenhum dispositivo pareado para acrescentar algo a ele.

journal.window.thinking.copy.this.chatgpt.account.can.t.be = essa conta do ChatGPT não pode ser usada para processamento. recomece com o ChatGPT para usar outra conta ou escolha outro provedor.

journal.window.thinking.copy.this.local.model.isn.t.supported = este modelo local não é aceito no computador do seu diário.

journal.window.thinking.copy.transcribe.audio.on.the.service = transcrever áudio no serviço

journal.window.thinking.copy.transcription.is.waiting.nothing.is.sent = a transcrição está aguardando. nada é enviado até o seu diário verificar o serviço. o seu áudio fica no seu dispositivo e é transcrito depois, quando a verificação passar.

journal.window.thinking.copy.try.checking.again.in.a.moment = tente verificar de novo em instantes.

journal.window.thinking.copy.try.setup.again = tentar a configuração novamente

journal.window.thinking.copy.try.starting.local.again = tentar iniciar o local novamente

journal.window.thinking.copy.trying.local.thinking.again = tentando o pensamento local novamente

journal.window.thinking.copy.tuning = ajuste

journal.window.thinking.copy.turn.it.off.any.time.it = desative a qualquer momento. vale a partir da próxima coisa que você disser.

journal.window.thinking.copy.turn.off = desativar

journal.window.thinking.copy.turn.on.confidential.processing = ativar o processamento confidencial →

journal.window.thinking.copy.turning.it.on.didn.t.finish = a ativação não foi concluída, então o processamento confidencial não está ativado. ative novamente para recomeçar.

journal.window.thinking.copy.unavailable = indisponível

journal.window.thinking.copy.usage.limit.reached = limite de uso atingido

journal.window.thinking.copy.use.a.different.key = usar uma chave diferente

journal.window.thinking.copy.use.this.lane = Usar Esta Faixa

journal.window.thinking.copy.use.this.model = usar este modelo

journal.window.thinking.copy.use.your.chatgpt.plan.you.sign = use o seu plano do ChatGPT. você entra com o ChatGPT, então não há chave para colar.

journal.window.thinking.copy.using.chatgpt.manage = usando o ChatGPT · gerenciar →

journal.window.thinking.copy.using.chatgpt.plan = Usando o plano do ChatGPT

journal.window.thinking.copy.validating = validando...

journal.window.thinking.copy.verifying = verificando

journal.window.thinking.copy.waiting = aguardando

journal.window.thinking.copy.waiting.for.chatgpt = aguardando o ChatGPT…

journal.window.thinking.copy.waiting.for.current.local.work.to = aguardando o trabalho local atual terminar.

journal.window.thinking.copy.waiting.on = aguardando

journal.window.thinking.copy.what.leaves.your.device.the.text = o que sai do computador do seu diário: o texto e as imagens que um modelo precisa processar, e o seu áudio para transcrição. o diário em si nunca sai.

journal.window.thinking.copy.what.leaves.your.device.the.text.variant2 = o que sai do computador do seu diário: o texto e as imagens que um modelo precisa processar. o seu áudio fica no computador do seu diário; a fala vira texto lá.

journal.window.thinking.copy.when.you.finish.there.the.last = quando você terminar por lá, a última página diz que não pode ser acessada. isso é esperado. copie o endereço inteiro dessa página e cole aqui.

journal.window.thinking.copy.which.model.should.processing.use = qual modelo o processamento deve usar?

journal.window.thinking.copy.which.model.should.your.key.use = qual modelo a sua chave deve usar?

journal.window.thinking.copy.while.this.is.off.processing.asks = enquanto isto está desativado, o processamento pede ao seu modelo que não pense, embora alguns modelos pensem mesmo assim. ative para deixar o seu modelo pensar, com folga para terminar. o processamento é ajustado para funcionar bem sem pensamento.

journal.window.thinking.copy.you.can.try.setup.again.when = você pode tentar a configuração novamente quando quiser.

journal.window.thinking.copy.your.audio.is.transcribed.on.the = o seu áudio é transcrito no serviço: enviado pelo canal verificado, processado e não guardado. ativado enquanto o processamento confidencial estiver em uso.

journal.window.thinking.copy.your.browser.blocked.the.chatgpt.tab = o seu navegador bloqueou a página de acesso do ChatGPT. permita pop-ups nesta página e tente novamente.

journal.window.thinking.copy.your.chatgpt.account.no.longer.offers = a sua conta do ChatGPT não oferece mais o modelo que você escolheu. escolha outro.

journal.window.thinking.copy.your.endpoint = o seu endpoint

journal.window.thinking.copy.your.journal.can.t.read.its = o seu diário não consegue ler o acesso dele ao ChatGPT. recomece com o ChatGPT.

journal.window.thinking.copy.your.journal.is.here.choose.how = o seu diário está aqui. escolha abaixo como o processamento é executado.

journal.window.thinking.copy.your.journal.must.verify.the.service = o seu diário precisa verificar o serviço antes de qualquer envio. se não conseguir verificar, não envia.

journal.window.thinking.copy.your.journal.needs.to.re.check = o seu diário precisa verificar o serviço novamente antes de enviar.

journal.window.thinking.copy.your.journal.s.computer.can.t = o computador do seu diário não consegue executar este modelo local

journal.window.thinking.copy.your.journal.s.computer.doesn.t = o computador do seu diário não tem memória suficiente para o pensamento local.

journal.window.thinking.copy.your.journal.was.busy.try.again = o seu diário estava ocupado. tente novamente em instantes.

journal.window.thinking.copy.your.journal.was.busy.with.other = o seu diário estava ocupado com outro trabalho

journal.window.thinking.copy.your.own.endpoint = o seu próprio endpoint

journal.window.thinking.copy.your.own.model = seu próprio modelo

journal.window.thinking.copy.your.sign.in.doesn.t.have = o seu acesso não tem processamento confidencial. o portal de serviços mostra como obtê-lo.

journal.window.thinking.copy.your.sign.in.s.confidential.processing = o processamento confidencial do seu acesso já cobre outro diário, e ele cobre apenas um. para usá-lo aqui, desvincule o outro diário no portal de serviços e depois ative-o aqui novamente.

journal.window.thinking.disclosure.label.current.template = template atual

journal.window.thinking.disclosure.label.exact.ids = ids exatos

journal.window.thinking.disclosure.label.processing.details = detalhes do processamento

journal.window.thinking.disclosure.label.show.the.numbers = mostrar os números

journal.window.thinking.endpoint.clear.confirm.action = limpar endpoint

journal.window.thinking.endpoint.clear.confirm.body = remove as configurações do seu endpoint e faz o pensamento voltar para o seu modelo local, ou pausa o pensamento se o local não estiver configurado. tudo o que já está no seu diário continua intacto.

journal.window.thinking.endpoint.clear.confirm.cancel = manter endpoint

journal.window.thinking.endpoint.clear.confirm.title = limpar o seu endpoint personalizado?

journal.window.thinking.endpoint.model.image.checking = verificando se { $model_name } lê imagens…

journal.window.thinking.endpoint.model.image.not.read = endpoint salvo, mas { $model_name } não disse o nome da cor de uma imagem de teste, então as descrições de telas e fotos podem falhar ou sair erradas. se ele deveria ler imagens, tente outro modelo e salve novamente.

journal.window.thinking.endpoint.model.image.unchecked = { $reason ->
    [unreachable] endpoint salvo. não foi possível verificar se { $model_name } lê imagens: não foi possível conectar ao endpoint.
    [timeout] endpoint salvo. não foi possível verificar se { $model_name } lê imagens: ele não respondeu a tempo.
    [busy] endpoint salvo. não foi possível verificar se { $model_name } lê imagens: o seu diário estava ocupado com outro trabalho.
    [key] endpoint salvo. não foi possível verificar se { $model_name } lê imagens: ele não aceitou a chave.
    [rejected] endpoint salvo. não foi possível verificar se { $model_name } lê imagens: ele recusou a solicitação.
    [unusable] endpoint salvo. não foi possível verificar se { $model_name } lê imagens: ele não devolveu nada utilizável.
   *[other] endpoint salvo. não foi possível verificar se { $model_name } lê imagens: algo deu errado.
}

journal.window.thinking.endpoint.model.image.unchecked.legacy = endpoint salvo. não foi possível verificar se { $model_name } lê imagens: { $failure_reason }.

journal.window.thinking.endpoint.model.schema.not.followed = endpoint salvo, mas { $model_name } não respondeu no formato estruturado que o processamento pede, então a maior parte do processamento vai falhar. alguns servidores não conseguem fazer isso com todos os modelos: tente outro modelo ou servidor e salve novamente.

journal.window.thinking.error.confidential.platform = o processamento confidencial ainda não está disponível onde o seu diário fica.

journal.window.thinking.error.generic = algo deu errado. tente novamente e, se continuar acontecendo, verifique o estado do diário.

journal.window.thinking.error.save = não foi possível salvar essas configurações. tente novamente e, se continuar acontecendo, verifique o estado do diário.

journal.window.thinking.error.status.generic = algo deu errado. tente novamente e, se continuar acontecendo, verifique o estado do diário.

journal.window.thinking.error.status.save = não foi possível salvar essas configurações. tente novamente e, se continuar acontecendo, verifique o estado do diário.

journal.window.thinking.error.the.pace.read.stopped.before.it.finished = a leitura do ritmo parou antes de terminar

journal.window.thinking.error.thoughts.per.hour.couldn.t.be.read = não foi possível ler os pensamentos por hora.

journal.window.thinking.field.label.credential = credencial

journal.window.thinking.field.label.endpoint.url = URL do endpoint

journal.window.thinking.field.label.facet = faceta

journal.window.thinking.field.label.journal.day = dia do diário

journal.window.thinking.field.label.key = chave

journal.window.thinking.field.label.model = modelo

journal.window.thinking.field.label.provider = provedor

journal.window.thinking.field.label.served.model = modelo servido

journal.window.thinking.glance.byo.model = usando { $model_name }. uma chave que você adicionou, fica no seu diário, nunca é compartilhada

journal.window.thinking.glance.byo.provider = sua própria chave · { $provider_name }

journal.window.thinking.glance.lane.confirmed.elapsed = { $lane_label } · prontidão verificada há { $elapsed }

journal.window.thinking.glance.lane.details = { $lane_label }: { $failure_detail }

journal.window.thinking.heading.couldn.t.load.thinking.settings = Não foi possível carregar as configurações de pensamento

journal.window.thinking.keys.checking.provider = verificando a sua chave com { $provider_name }…

journal.window.thinking.keys.failed.by.reason.v2 = { $reason ->
    [rejected] esta chave não funcionou: { $provider_name } não aceitou. cole uma chave diferente, ou resolva com { $provider_name } e verifique novamente.
    [quota] esta chave não funcionou: { $provider_name } diz que está sem cota no momento. cole uma chave diferente, ou resolva com { $provider_name } e verifique novamente.
    [network] esta chave não funcionou: não foi possível conectar a { $provider_name }. verifique a sua conexão. cole uma chave diferente, ou resolva com { $provider_name } e verifique novamente.
   *[other] esta chave não funcionou: não foi possível verificar { $provider_name }. cole uma chave diferente, ou resolva com { $provider_name } e verifique novamente.
}

journal.window.thinking.keys.failed.legacy = esta chave não funcionou: { $failure_reason }. cole uma chave diferente, ou resolva com { $provider_name } e verifique novamente.

journal.window.thinking.keys.google.free.use = com uma chave grátis do Google (uma sem o faturamento da API ativado), o Google pode usar o que o seu diário envia para melhorar os próprios produtos e treinar a própria IA, e pessoas podem ler esse conteúdo. os termos do Google dizem para não usar chaves grátis para informações pessoais, confidenciais ou sensíveis, e o seu diário pode guardar os três tipos. sugerimos ativar o faturamento da API: o Google diz que, nesse caso, não usa o que o seu diário envia para melhorar os próprios produtos. no EEE, na Suíça e no Reino Unido, o Google também aplica isso às chaves grátis.

journal.window.thinking.keys.in.use.manage = usando a chave de { $provider_name } · gerenciar →

journal.window.thinking.keys.label.provider = a sua chave de { $provider_name }

journal.window.thinking.keys.manage.provider = gerenciar a chave de { $provider_name } →

journal.window.thinking.keys.model.absent = { $provider_name } não oferece "{ $model_name }" para esta chave. verifique a grafia ou tente outro id de modelo.

journal.window.thinking.keys.model.checking = verificando { $model_name } com a sua chave…

journal.window.thinking.keys.model.failed.by.reason.v2 = { $reason ->
    [rejected] a sua chave funciona, mas { $model_name } não respondeu: { $provider_name } não aceitou.
    [quota] a sua chave funciona, mas { $model_name } não respondeu: { $provider_name } diz que está sem cota no momento.
    [network] a sua chave funciona, mas { $model_name } não respondeu: não foi possível conectar a { $provider_name }. verifique a sua conexão.
   *[other] a sua chave funciona, mas { $model_name } não respondeu: não foi possível verificar { $provider_name }.
}

journal.window.thinking.keys.model.provider.instructions = digite o id do modelo exatamente como { $provider_name } o lista. o seu diário verifica com { $provider_name } antes de salvar, e você pode alterá-lo a qualquer momento.

journal.window.thinking.keys.model.restored = { $model_name } lembrado. o processamento confidencial continua ativado.

journal.window.thinking.keys.model.unresponsive.legacy = a sua chave funciona, mas { $model_name } não respondeu: { $failure_reason }.

journal.window.thinking.keys.openai.endpoint.option = use uma chave de API da OpenAI. isso conecta à própria OpenAI. para outro provedor compatível com a OpenAI, use { $endpoint_button }.

journal.window.thinking.keys.paste.provider = cole a sua chave de { $provider_name }

journal.window.thinking.keys.provider.processing.terms = { $provider_name } vai ver as partes do seu diário que o processamento usa, conforme o seu próprio acordo com esse provedor. { $terms_link }

journal.window.thinking.keys.provider.processing.terms.legacy = { $provider_name } vai ver as partes do seu diário que o processamento usa, conforme o seu próprio acordo com esse provedor.

journal.window.thinking.keys.reason.network = não foi possível conectar a { $provider_name }. verifique a sua conexão

journal.window.thinking.keys.reason.quota = { $provider_name } diz que está sem cota no momento

journal.window.thinking.keys.reason.rejected = { $provider_name } não aceitou

journal.window.thinking.keys.reason.unknown = não foi possível verificar { $provider_name }

journal.window.thinking.keys.verified.provider = a sua chave de { $provider_name } funciona, verificada { $checked_at }

journal.window.thinking.keys.worked.date = a sua chave de { $provider_name } funcionou em { $checked_at }

journal.window.thinking.keys.worked.undated = a sua chave de { $provider_name } funcionou na última verificação. a data é desconhecida.

journal.window.thinking.label.thinking.events = eventos de pensamento

journal.window.thinking.label.tool.calls = chamadas de ferramentas

journal.window.thinking.lane.attestation.your.journal.must.verify.the.service = o seu diário precisa verificar o serviço antes de qualquer envio. se não conseguir verificar, não envia.

journal.window.thinking.lane.check.failed.keep.active = não foi possível verificar a configuração local. você ainda pode usar { $active_lane }.

journal.window.thinking.lane.claims.no.content.is.retained.no.human = nenhum conteúdo é retido · nenhuma pessoa o revisa · nada é usado para treinar

journal.window.thinking.lane.current.can.continue = você ainda pode usar { $active_lane }.

journal.window.thinking.lane.description.model.requests.stay.on.your.journal = as solicitações ao modelo ficam no computador do seu diário.

journal.window.thinking.lane.description.sol.pbc.runs.the.model.on = { $slot1 } executa o modelo em GPUs confidenciais.

journal.window.thinking.lane.description.your.journal.sends.model.requests.to = o seu diário envia as solicitações ao modelo para o provedor ou o endpoint que você escolher. as chaves dos provedores ficam no seu diário.

journal.window.thinking.lane.early.access.the.services.portal.shows.how.to = o portal de serviços mostra como obtê-lo.

journal.window.thinking.lane.egress.when.it.s.on.the.thinking = quando está ativado, o pensamento sai do seu dispositivo. o diário em si nunca sai.

journal.window.thinking.lane.endpoint.check = verifique o endpoint em { $active_lane } e tente novamente.

journal.window.thinking.lane.fact.byo.computer = sem modelo de pensamento local · a fala continua local

journal.window.thinking.lane.fact.byo.where = o provedor ou o endpoint que você escolher

journal.window.thinking.lane.fact.computer.label = no computador do seu diário

journal.window.thinking.lane.fact.confidential.computer = sem modelo de pensamento local

journal.window.thinking.lane.fact.confidential.where = GPUs confidenciais operadas por sol pbc

journal.window.thinking.lane.fact.local.computer = usa vários GB de memória enquanto está ativo · a fala continua local

journal.window.thinking.lane.fact.local.where = fica no computador do seu diário

journal.window.thinking.lane.fact.where.label = onde o pensamento é executado

journal.window.thinking.lane.heading.confidential.processing = processamento confidencial

journal.window.thinking.lane.label.byo.short = próprio

journal.window.thinking.lane.label.confidential.processing = processamento confidencial

journal.window.thinking.lane.label.local = local

journal.window.thinking.lane.label.your.own.model = seu próprio modelo

journal.window.thinking.lane.languages.confidential = o processamento confidencial usa o mesmo modelo, com os mesmos pontos fortes em cada idioma.

journal.window.thinking.lane.languages.local = o modelo local escreve melhor em inglês, espanhol, francês, italiano e chinês. em outros idiomas ele comete mais erros, e em tailandês e birmanês erra com frequência. o seu próprio modelo tem os pontos fortes dele.

journal.window.thinking.lane.mechanism.sol.pbc.runs.the.model.itself = { $slot1 } executa ela mesma o modelo em GPUs confidenciais na Microsoft Azure. a fronteira de hardware mantém o host da nuvem excluído do que é processado. nenhum provedor de IA de terceiros está no caminho.

journal.window.thinking.lane.retry.or.use.active = tente novamente ou use { $active_lane }.

journal.window.thinking.lane.schedule.display = fora do horário · quando a tela entra em repouso

journal.window.thinking.lane.schedule.paused = fora do horário · em pausa

journal.window.thinking.lane.schedule.realtime = é executado imediatamente

journal.window.thinking.lane.schedule.window = fora do horário · { $start } a { $end }

journal.window.thinking.lane.sub.on.your.journal.s.computer = no computador do seu diário

journal.window.thinking.lane.sub.operated.by.sol.pbc = operado por { $slot1 }

journal.window.thinking.lane.sub.your.key.or.your.own.endpoint = plano do ChatGPT, chave de provedor ou endpoint

journal.window.thinking.lane.switch.byo = o processamento vai usar o seu próprio modelo. { $saved_setup } continua aqui.

journal.window.thinking.lane.switch.keep.current = continuar usando { $current_setup }

journal.window.thinking.lane.switch.local = o processamento vai ser executado direto no computador do seu diário. a sua configuração de { $current_setup } continua salva. volte quando quiser.

journal.window.thinking.lane.unsupported.keep.active = o computador do seu diário não tem uma GPU compatível, então um modelo local seria lento demais para usar. você ainda pode usar { $active_lane }.

journal.window.thinking.link.label.minimum.requirements = requisitos mínimos ↗

journal.window.thinking.local.download.quantity = { $received }{ $slot1 }{ $slot2 } de{ $slot3 }{ $total }{ $slot4 }{ $slot5 }

journal.window.thinking.local.hardware.gpu.required = o computador do seu diário ainda não consegue executar um modelo local. ele precisa de uma GPU compatível.

journal.window.thinking.local.install.button.sized = instalar modelo local ({ $size })

journal.window.thinking.local.install.note.sized = baixa cerca de { $size } para o computador do seu diário. isso não altera o pensamento sozinho e não pode ser removido de dentro do seu diário.

journal.window.thinking.local.install.note.unsized = baixa o modelo local para o computador do seu diário. isso não altera o pensamento sozinho e não pode ser removido de dentro do seu diário.

journal.window.thinking.local.requirements.or.own.model = { $requirements_link } ou use { $own_model_button }

journal.window.thinking.local.standby.battery.pill = na bateria

journal.window.thinking.local.standby.battery.reason = o modelo local fica fora da memória até o computador do seu diário ser ligado na tomada.

journal.window.thinking.local.standby.battery.verdict = em pausa enquanto está na bateria

journal.window.thinking.local.standby.deferred.pill = fora do horário

journal.window.thinking.local.standby.deferred.reason = o modelo local fica fora da memória para mantê-la livre. ele é carregado automaticamente quando começa o período fora do horário.

journal.window.thinking.local.standby.deferred.verdict = aguardando o período fora do horário

journal.window.thinking.local.standby.idle.pill = de prontidão

journal.window.thinking.local.standby.idle.reason = o modelo local liberou a memória por estar em dia. ele é carregado automaticamente quando chega trabalho novo.

journal.window.thinking.local.standby.idle.verdict = fora da memória enquanto está inativo

journal.window.thinking.local.standby.paused.pill = em pausa

journal.window.thinking.local.standby.paused.reason = ative pelo menos uma regra de fora do horário abaixo, ou o processamento vai continuar em pausa.

journal.window.thinking.local.standby.paused.verdict = o processamento fora do horário está em pausa

journal.window.thinking.local.status.endpoint = endpoint

journal.window.thinking.notice.check.again.after.the.local.service = verifique novamente depois que o serviço local se estabilizar.

journal.window.thinking.notice.choose.another.thinking.option = escolha outra opção de pensamento.

journal.window.thinking.notice.finish.local.setup.before.turning.on = termine a configuração local antes de ativar o pensamento local.

journal.window.thinking.notice.local.thinking.will.stay.in.your = o pensamento local vai ficar no seu diário quando o modelo estiver pronto.

journal.window.thinking.notice.try.checking.again.in.a.moment = tente verificar de novo em instantes.

journal.window.thinking.notice.you.re.pointed.at.your.own = você está apontando para o seu próprio endpoint. limpe-o para executar o modelo incluído

journal.window.thinking.option.label.all = todas

journal.window.thinking.option.label.claude = Claude

journal.window.thinking.option.label.gemini = Gemini

journal.window.thinking.option.label.gpt = GPT

journal.window.thinking.pace.counted.through = contado até { $through_time }.

journal.window.thinking.pace.counted.through.with.thoughts = { $thoughts_quantity ->
    [one] contado até { $through_time }. nesta hora, até agora: { $thoughts_count } pensamento.
    [many] contado até { $through_time }. nesta hora, até agora: { $thoughts_count } de pensamentos.
   *[other] contado até { $through_time }. nesta hora, até agora: { $thoughts_count } pensamentos.
}

journal.window.thinking.pace.day.summary = { $day_quantity ->
    [one] { $period }: { $day_count } pensamento em uma hora típica, { $thoughts_quantity ->
        [one] { $thoughts_count } pensamento
        [many] { $thoughts_count } de pensamentos
       *[other] { $thoughts_count } pensamentos
    } em { $hours_quantity ->
        [one] { $hours_count } hora
        [many] { $hours_count } de horas
       *[other] { $hours_count } horas
    } de pensamento, { $older_share } sobre dias mais antigos
    [many] { $period }: { $day_count } de pensamentos em uma hora típica, { $thoughts_quantity ->
        [one] { $thoughts_count } pensamento
        [many] { $thoughts_count } de pensamentos
       *[other] { $thoughts_count } pensamentos
    } em { $hours_quantity ->
        [one] { $hours_count } hora
        [many] { $hours_count } de horas
       *[other] { $hours_count } horas
    } de pensamento, { $older_share } sobre dias mais antigos
   *[other] { $period }: { $day_count } pensamentos em uma hora típica, { $thoughts_quantity ->
        [one] { $thoughts_count } pensamento
        [many] { $thoughts_count } de pensamentos
       *[other] { $thoughts_count } pensamentos
    } em { $hours_quantity ->
        [one] { $hours_count } hora
        [many] { $hours_count } de horas
       *[other] { $hours_count } horas
    } de pensamento, { $older_share } sobre dias mais antigos
}

journal.window.thinking.pace.first.hour.thoughts = { $thoughts_quantity ->
    [one] o seu diário está pensando: { $thoughts_count } pensamento até agora nesta hora. o ritmo dele aparece aqui quando a hora terminar.
    [many] o seu diário está pensando: { $thoughts_count } de pensamentos até agora nesta hora. o ritmo dele aparece aqui quando a hora terminar.
   *[other] o seu diário está pensando: { $thoughts_count } pensamentos até agora nesta hora. o ritmo dele aparece aqui quando a hora terminar.
}

journal.window.thinking.pace.glance.typical.thoughts = { $thoughts_quantity ->
    [one] { $thoughts_count } pensamento em uma hora típica de pensamento nas últimas 24 horas →
    [many] { $thoughts_count } de pensamentos em uma hora típica de pensamento nas últimas 24 horas →
   *[other] { $thoughts_count } pensamentos em uma hora típica de pensamento nas últimas 24 horas →
}

journal.window.thinking.pace.hour.summary = { $thoughts_quantity ->
    [one] { $period }: { $thoughts_count } pensamento, { $older_quantity ->
        [one] { $older_count }
        [many] { $older_count }
       *[other] { $older_count }
    } sobre dias mais antigos
    [many] { $period }: { $thoughts_count } de pensamentos, { $older_quantity ->
        [one] { $older_count }
        [many] { $older_count }
       *[other] { $older_count }
    } sobre dias mais antigos
   *[other] { $period }: { $thoughts_count } pensamentos, { $older_quantity ->
        [one] { $older_count }
        [many] { $older_count }
       *[other] { $older_count }
    } sobre dias mais antigos
}

journal.window.thinking.pace.none.finished.hours = { $hours_quantity ->
    [one] nada foi concluído na última { $hours_count } hora.
    [many] nada foi concluído nas últimas { $hours_count } de horas.
   *[other] nada foi concluído nas últimas { $hours_count } horas.
}

journal.window.thinking.pace.period.none.finished = { $period }: nada concluído

journal.window.thinking.pace.thinking.hours = { $hours_quantity ->
    [one] em uma hora típica de pensamento. o seu diário concluiu pensamentos em { $finished_quantity ->
        [one] { $finished_count }
        [many] { $finished_count }
       *[other] { $finished_count }
    } da última { $hours_count } hora.
    [many] em uma hora típica de pensamento. o seu diário concluiu pensamentos em { $finished_quantity ->
        [one] { $finished_count }
        [many] { $finished_count }
       *[other] { $finished_count }
    } das últimas { $hours_count } de horas.
   *[other] em uma hora típica de pensamento. o seu diário concluiu pensamentos em { $finished_quantity ->
        [one] { $finished_count }
        [many] { $finished_count }
       *[other] { $finished_count }
    } das últimas { $hours_count } horas.
}

journal.window.thinking.pace.typical.level = típico: { $level }

journal.window.thinking.pace.unfinished.share = { $share } do que o seu diário executou

journal.window.thinking.pressure.dismiss = dispensar

journal.window.thinking.pressure.local.body = várias execuções recentes de pensamento local não terminaram. você pode passar o processamento para fora do horário, mudar para uma opção fora desta máquina ou executar o seu diário em um computador reserva.

journal.window.thinking.pressure.local.body.gpu = a GPU não tinha memória disponível suficiente para iniciar o modelo local. você pode passar o processamento para fora do horário, mudar para uma opção fora desta máquina ou executar o seu diário em um computador reserva.

journal.window.thinking.pressure.local.heading = o pensamento local está exigindo muito do computador do seu diário

journal.window.thinking.pressure.local.primary = programar para fora do horário

journal.window.thinking.pressure.local.secondary = ver opções fora desta máquina

journal.window.thinking.pressure.local.tertiary = usar um computador reserva

journal.window.thinking.pressure.stt.body.fallback = a transcrição de fala local foi pausada enquanto aguarda memória livre. as suas gravações estão seguras e vão ser postas em dia quando houver memória livre, ou você pode abrir o processamento confidencial para transcrever fora desta máquina.

journal.window.thinking.pressure.stt.body.measured = a transcrição de fala local foi pausada porque a memória livre caiu abaixo de { $floor } GB ({ $available } GB livres). as suas gravações estão seguras e vão ser postas em dia quando houver memória livre, ou você pode abrir o processamento confidencial para transcrever fora desta máquina.

journal.window.thinking.pressure.stt.heading = a transcrição de fala está aguardando memória

journal.window.thinking.pressure.stt.primary = abrir o processamento confidencial

journal.window.thinking.pressure.stt.secondary = mover o seu diário para um computador reserva

journal.window.thinking.provider.local = Local

journal.window.thinking.response.error.confidential.off.status = não foi possível desativar o processamento confidencial. tente novamente e, se continuar acontecendo, verifique o estado do diário.

journal.window.thinking.response.error.confidential.on.status = não foi possível ativar o processamento confidencial. tente novamente e, se continuar acontecendo, verifique o estado do diário.

journal.window.thinking.response.error.key.check.status = não foi possível verificar a sua chave. tente novamente e, se continuar acontecendo, verifique o estado do diário.

journal.window.thinking.response.error.log.unconfirmed.status = a sua alteração foi salva, mas o seu diário não conseguiu confirmar a entrada dela no registro. verifique o estado do diário.

journal.window.thinking.runs.all.completed = { $runs_quantity ->
    [one] { $runs_count } execução neste dia foi concluída.
    [many] todas as { $runs_count } de execuções deste dia foram concluídas.
   *[other] todas as { $runs_count } execuções deste dia foram concluídas.
}

journal.window.thinking.runs.answer.truncated = o modelo atingiu o limite antes de terminar a resposta.

journal.window.thinking.runs.column.facet = faceta

journal.window.thinking.runs.column.model = modelo

journal.window.thinking.runs.column.output = saída

journal.window.thinking.runs.column.provider = provedor

journal.window.thinking.runs.column.runtime = duração

journal.window.thinking.runs.column.status = estado

journal.window.thinking.runs.confirmation.time = última confirmação: { $confirmation_time }

journal.window.thinking.runs.day.none.in.facet = { $runs_quantity ->
    [one] { $runs_count } execução neste dia, nenhuma em { $facet_name }.
    [many] { $runs_count } de execuções neste dia, nenhuma em { $facet_name }.
   *[other] { $runs_count } execuções neste dia, nenhuma em { $facet_name }.
}

journal.window.thinking.runs.facet.all.completed = { $runs_quantity ->
    [one] { $runs_count } execução em { $facet_name } neste dia foi concluída.
    [many] todas as { $runs_count } de execuções em { $facet_name } neste dia foram concluídas.
   *[other] todas as { $runs_count } execuções em { $facet_name } neste dia foram concluídas.
}

journal.window.thinking.runs.failed.total = { $failed_quantity ->
    [one] { $failed_count } com falha
    [many] { $failed_count } com falha
   *[other] { $failed_count } com falha
}

journal.window.thinking.runs.filter.failed.only = só execuções com falha

journal.window.thinking.runs.group.model.line = executadas em { $model_name }.

journal.window.thinking.runs.group.summary.model = { $runs_quantity ->
    [one] { $runs_count } execução de { $talent_name } em { $model_name }.
    [many] { $runs_count } de execuções de { $talent_name } em { $model_name }.
   *[other] { $runs_count } execuções de { $talent_name } em { $model_name }.
}

journal.window.thinking.runs.group.summary.model.duration = { $runs_quantity ->
    [one] { $runs_count } execução de { $talent_name } em { $model_name }, { $duration }.
    [many] { $runs_count } de execuções de { $talent_name } em { $model_name }, { $duration } cada.
   *[other] { $runs_count } execuções de { $talent_name } em { $model_name }, { $duration } cada.
}

journal.window.thinking.runs.group.total.and.failed = { $runs_quantity ->
    [one] { $runs_count } execução · { $failed_quantity ->
        [one] { $failed_count }
        [many] { $failed_count }
       *[other] { $failed_count }
    } com falha
    [many] { $runs_count } de execuções · { $failed_quantity ->
        [one] { $failed_count }
        [many] { $failed_count }
       *[other] { $failed_count }
    } com falha
   *[other] { $runs_count } execuções · { $failed_quantity ->
        [one] { $failed_count }
        [many] { $failed_count }
       *[other] { $failed_count }
    } com falha
}

journal.window.thinking.runs.none.for.facet = nenhuma execução neste dia traz { $facet_name }.

journal.window.thinking.runs.show.more = { $next_quantity ->
    [one] mostrar mais { $next_count } execução · { $remaining_quantity ->
        [one] { $remaining_count } restante
        [many] { $remaining_count } restantes
       *[other] { $remaining_count } restantes
    }
    [many] mostrar mais { $next_count } de execuções · { $remaining_quantity ->
        [one] { $remaining_count } restante
        [many] { $remaining_count } restantes
       *[other] { $remaining_count } restantes
    }
   *[other] mostrar mais { $next_count } execuções · { $remaining_quantity ->
        [one] { $remaining_count } restante
        [many] { $remaining_count } restantes
       *[other] { $remaining_count } restantes
    }
}

journal.window.thinking.runs.status.failed = falha

journal.window.thinking.runs.status.unknown = desconhecido

journal.window.thinking.runs.talent.exact.id = id exato: { $talent_id }

journal.window.thinking.runs.total = { $runs_quantity ->
    [one] { $runs_count } execução
    [many] { $runs_count } de execuções
   *[other] { $runs_count } execuções
}

journal.window.thinking.runs.updated.days.reason = algo foi adicionado ou alterado nestes dias depois do último pensamento diário deles, ou esse pensamento ainda não terminou.

journal.window.thinking.runs.updated.days.summary = { $quantity ->
    [one] o pensamento ainda não ficou em dia com { $count } dia
    [many] o pensamento ainda não ficou em dia com { $count } de dias
   *[other] o pensamento ainda não ficou em dia com { $count } dias
}

journal.window.thinking.runs.updated.days.year = { $quantity ->
    [one] { $year } · { $count } dia
    [many] { $year } · { $count } de dias
   *[other] { $year } · { $count } dias
}

journal.window.thinking.schedule.awake.mac.desktop = o seu diário só processa durante esta janela enquanto o seu mac está acordado. abra os Ajustes do Sistema, escolha Energia e ative "Impedir a suspensão automática quando a tela estiver desligada". o seu diário deixa o trabalho do modelo em espera durante os despertares breves em segundo plano.

journal.window.thinking.schedule.awake.mac.laptop = o seu diário só processa durante esta janela enquanto o seu mac está acordado. abra os Ajustes do Sistema, escolha Bateria, depois Opções, e ative "Impedir a suspensão automática no adaptador de energia quando a tela estiver desligada", que funciona enquanto ele está na tomada com a tampa aberta. o seu diário deixa o trabalho do modelo em espera durante os despertares breves em segundo plano.

journal.window.thinking.schedule.awake.other = o seu diário só processa durante esta janela enquanto o computador do seu diário continua acordado.

journal.window.thinking.schedule.battery.label = pausar o processamento enquanto estiver na bateria

journal.window.thinking.schedule.battery.note = deixa o pensamento em espera e tira o modelo local da memória até o computador do seu diário ser ligado na tomada.

journal.window.thinking.schedule.display.label = quando a tela está em repouso

journal.window.thinking.schedule.display.sub = espera dois minutos depois que a tela desliga antes de começar.

journal.window.thinking.schedule.display.windows = a detecção de repouso da tela ainda não está disponível no windows.

journal.window.thinking.schedule.heading = quando o seu diário processa

journal.window.thinking.schedule.intro = mantenha o computador do seu diário tranquilo durante o dia passando o processamento para fora do horário ou tirando o modelo local da memória quando ele estiver em dia.

journal.window.thinking.schedule.mode.deferred.label = só fora do horário

journal.window.thinking.schedule.mode.deferred.sub = deixa o processamento em espera até que uma das regras abaixo se cumpra.

journal.window.thinking.schedule.mode.realtime.label = imediatamente

journal.window.thinking.schedule.mode.realtime.sub = processa gravações e telas novas assim que chegam.

journal.window.thinking.schedule.no.active.rule = ative pelo menos uma regra de fora do horário, ou o processamento vai continuar em pausa.

journal.window.thinking.schedule.save = salvar programação

journal.window.thinking.schedule.save.error = não foi possível salvar a programação. tente novamente.

journal.window.thinking.schedule.saved = programação salva.

journal.window.thinking.schedule.unload.label = tirar o modelo local da memória quando não estiver pensando

journal.window.thinking.schedule.unload.note = libera a memória do modelo local depois de 10 minutos inativo ou quando não é o período fora do horário, e recarrega automaticamente quando necessário.

journal.window.thinking.schedule.window.from = de

journal.window.thinking.schedule.window.label = durante uma janela de horário diária

journal.window.thinking.schedule.window.same.time = os horários de início e de fim precisam ser diferentes, ou a janela fica fechada.

journal.window.thinking.schedule.window.to = até

journal.window.thinking.section.heading.claude = Claude

journal.window.thinking.section.heading.gemini = Gemini

journal.window.thinking.section.heading.gpt = GPT

journal.window.thinking.section.heading.local = local

journal.window.thinking.section.heading.run.instructions = instruções da execução

journal.window.thinking.section.heading.runs = execuções

journal.window.thinking.section.heading.saved.request = solicitação salva

journal.window.thinking.section.heading.thoughts.per.hour = pensamentos por hora

journal.window.thinking.section.heading.where.the.thinking.happens = onde o pensamento acontece

journal.window.thinking.section.heading.your.journal.s.computer.can.t = o computador do seu diário não consegue executar o pensamento local

journal.window.thinking.setup.spare.body = você também pode executar o seu diário em um computador de mesa reserva ou em um computador que fica sempre ligado, e se conectar a ele a partir deste pela sua rede. termine a configuração aqui primeiro ou instale o solstone direto naquele computador.

journal.window.thinking.setup.spare.summary = prefere usar um computador reserva para o seu diário?

journal.window.thinking.spare.footer.link = executar o seu diário em um computador reserva →

journal.window.thinking.spare.footer.prompt = quer manter o computador do dia a dia totalmente leve?

journal.window.thinking.spare.heading = executar o seu diário em um computador reserva

journal.window.thinking.spare.intro = o seu diário pode ficar em um computador de mesa mais antigo ou em um computador sempre ligado em casa, enquanto o seu computador do dia a dia continua leve e se conecta pela sua rede. o seu diário continua privado e só seu.

journal.window.thinking.spare.step1.action = abrir backup

journal.window.thinking.spare.step1.body = ative o backup criptografado e salve a sua chave de recuperação para o seu histórico passar sem problemas.

journal.window.thinking.spare.step1.heading = 1. faça backup deste diário

journal.window.thinking.spare.step2.action = abrir o guia de instalação

journal.window.thinking.spare.step2.body = instale o solstone no computador reserva e escolha "restaurar de um backup" durante a configuração.

journal.window.thinking.spare.step2.heading = 2. instale o solstone no computador reserva

journal.window.thinking.spare.step3.body = quando o computador reserva estiver funcionando, abra a página de rede nele para parear o seu computador do dia a dia e poder ler, buscar e compartilhar com o seu diário pela sua rede.

journal.window.thinking.spare.step3.heading = 3. pareie o seu computador do dia a dia

journal.window.thinking.status.active = ativo

journal.window.thinking.status.off = desativado

journal.window.thinking.status.text.about.older.days = sobre dias mais antigos

journal.window.thinking.status.text.add.a.key.or.endpoint = ou usar uma chave / um endpoint →

journal.window.thinking.status.text.continue.in.browser = continuar no navegador →

journal.window.thinking.status.text.details = detalhes →

journal.window.thinking.status.text.downloading.the.local.model = baixando o modelo local.

journal.window.thinking.status.text.manage = gerenciar →

journal.window.thinking.status.text.manage.endpoint = gerenciar endpoint →

journal.window.thinking.status.text.no.busy.hour.yet = nenhuma hora movimentada ainda

journal.window.thinking.status.text.not.available = não disponível

journal.window.thinking.status.text.not.in.use.while.confidential.processing = não está em uso enquanto o processamento confidencial está ativado.

journal.window.thinking.status.text.not.in.use.while.your.own = não está em uso enquanto o seu próprio endpoint está definido.

journal.window.thinking.status.text.of.the.thinking.was.about.older = do pensamento foi sobre dias mais antigos

journal.window.thinking.status.text.older.days = dias mais antigos

journal.window.thinking.status.text.one.at.a.time.the.one = um de cada vez. o que está com o ponto está ativo agora.

journal.window.thinking.status.text.pick.a.different.provider = ‹ escolher outro provedor

journal.window.thinking.status.text.pick.one.of.these.or.choose = escolha um destes ou deixe para depois.

journal.window.thinking.status.text.pick.one.use.local.when.it = escolha um: executar localmente no computador do seu diário, usar o processamento confidencial ou conectar o seu próprio modelo.

journal.window.thinking.status.text.recent.days = dias recentes

journal.window.thinking.status.text.right.now = agora mesmo

journal.window.thinking.status.text.run.a.thinking.model.right.in = execute um modelo de pensamento direto no seu diário.

journal.window.thinking.status.text.set.up = configurar →

journal.window.thinking.status.text.set.up.the.bundled.model = configurar o modelo incluído →

journal.window.thinking.status.text.thinking = ‹ pensamento

journal.window.thinking.status.text.thoughts.that.day = pensamentos naquele dia

journal.window.thinking.status.text.turn.off.confidential.processing.first.then = desative o processamento confidencial primeiro e depois mude para o modelo local incluído.

journal.window.thinking.status.text.turn.on.local = ativar o local →

journal.window.thinking.status.text.typical.hour = hora típica

journal.window.thinking.status.text.use.a.google.ai.studio.key = use uma chave do Google AI Studio.

journal.window.thinking.status.text.using.endpoint.manage = usando endpoint · gerenciar →

journal.window.thinking.status.text.you.can.switch.back.anytime = você pode voltar quando quiser.

journal.window.thinking.status.text.you.re.pointed.at.your.own = você está apontando para o seu próprio endpoint. limpe-o para executar o modelo incluído

journal.window.thinking.status.text.your.journal.hasn.t.finished.any = o seu diário não concluiu nenhum pensamento nos últimos 30 dias. quando concluir, o ritmo dele aparece aqui.

journal.window.thinking.sub.bundled.local.thinking.isn.t.available = o pensamento local incluído não está disponível onde o seu diário fica.

journal.window.thinking.sub.checking.local.readiness = verificando a prontidão local.

journal.window.thinking.sub.couldn.t.check.local.setup = não foi possível verificar a configuração local

journal.window.thinking.sub.couldn.t.get.local.thinking.ready = não foi possível preparar o pensamento local

journal.window.thinking.sub.local.setup.is.not.finished.yet = a configuração local não está concluída

journal.window.thinking.sub.local.thinking.isn.t.ready.yet = o pensamento local ainda não está pronto

journal.window.thinking.sub.setting.up.a.local.model = configurando um modelo local…

journal.window.thinking.sub.starting.the.local.model = iniciando o modelo local…

journal.window.thinking.sub.you.re.pointed.at.your.own = você está apontando para o seu próprio endpoint

journal.window.thinking.sub.your.journal.s.computer.can.run = o computador do seu diário consegue executar um modelo local

journal.window.thinking.sub.your.journal.s.computer.can.t = o computador do seu diário ainda não consegue executar um modelo local

journal.window.thinking.sub.your.journal.s.computer.can.t.variant2 = o computador do seu diário não consegue executar o pensamento local

journal.window.thinking.sub.your.journal.s.computer.needs.more = o computador do seu diário precisa de mais memória para o pensamento local

journal.window.thinking.sub.your.own.endpoint.didn.t.answer = o seu próprio endpoint não respondeu

journal.window.thinking.text.loading.thinking.settings = carregando configurações de pensamento…

journal.window.thinking.thinking.brain.headline.can.t.reach.confidential.processing.right = não foi possível conectar ao processamento confidencial agora

journal.window.thinking.thinking.brain.headline.checking.on.thinking = verificando o pensamento

journal.window.thinking.thinking.brain.headline.confidential.processing.isn.t.active.for = o processamento confidencial não está ativo para este acesso

journal.window.thinking.thinking.brain.headline.local.thinking.isn.t.running = o pensamento local não está em execução

journal.window.thinking.thinking.brain.headline.setting.up.local.thinking = configurando o pensamento local

journal.window.thinking.thinking.brain.headline.thinking.is.ready = o pensamento está pronto

journal.window.thinking.thinking.brain.headline.thinking.isn.t.set.up.yet = o pensamento ainda não está configurado

journal.window.thinking.thinking.brain.headline.thinking.needs.attention = o pensamento precisa de atenção

journal.window.thinking.thinking.brain.headline.thinking.status.unavailable = estado do pensamento indisponível

journal.window.thinking.thinking.brain.reason.a.check.is.already.running = uma verificação já está em andamento

journal.window.thinking.thinking.brain.reason.chatgpt.usage.limit.reached = limite de uso do ChatGPT atingido

journal.window.thinking.thinking.brain.reason.checking.now = verificando agora

journal.window.thinking.thinking.brain.reason.confidential.processing.isn.t.active.for = o processamento confidencial não está ativo para este acesso

journal.window.thinking.thinking.brain.reason.couldn.t.connect.to.the.model = não foi possível conectar ao modelo

journal.window.thinking.thinking.brain.reason.couldn.t.connect.to.the.provider = não foi possível conectar ao provedor

journal.window.thinking.thinking.brain.reason.couldn.t.reach.the.service.to = não foi possível conectar ao serviço para verificá-lo

journal.window.thinking.thinking.brain.reason.hardware.verification.is.unavailable = a verificação de hardware está indisponível

journal.window.thinking.thinking.brain.reason.it.needs.supported.hardware = precisa de hardware compatível

journal.window.thinking.thinking.brain.reason.no.key.added.yet = nenhuma chave adicionada ainda

journal.window.thinking.thinking.brain.reason.not.checked.yet = ainda não verificado

journal.window.thinking.thinking.brain.reason.nothing.chosen.yet = nada escolhido ainda

journal.window.thinking.thinking.brain.reason.ok = ok

journal.window.thinking.thinking.brain.reason.signed.out.of.chatgpt = você saiu do ChatGPT

journal.window.thinking.thinking.brain.reason.the.answer.couldn.t.be.read = não foi possível ler a resposta

journal.window.thinking.thinking.brain.reason.the.check.couldn.t.finish = a verificação não conseguiu terminar

journal.window.thinking.thinking.brain.reason.the.check.was.cut.short = a verificação foi interrompida

journal.window.thinking.thinking.brain.reason.the.key.was.refused = a chave foi recusada

journal.window.thinking.thinking.brain.reason.the.last.check.can.t.be = não é possível ler a última verificação

journal.window.thinking.thinking.brain.reason.the.last.check.didn.t.finish = a última verificação não terminou

journal.window.thinking.thinking.brain.reason.the.last.check.is.out.of = a última verificação está desatualizada

journal.window.thinking.thinking.brain.reason.the.last.check.was.interrupted = a última verificação foi interrompida

journal.window.thinking.thinking.brain.reason.the.local.model.changed.since.it = o modelo local foi alterado desde que foi verificado

journal.window.thinking.thinking.brain.reason.the.local.model.isn.t.installed = o modelo local ainda não está instalado

journal.window.thinking.thinking.brain.reason.the.local.model.isn.t.running = o modelo local não está em execução

journal.window.thinking.thinking.brain.reason.the.local.model.s.status.can = não é possível ler o estado do modelo local

journal.window.thinking.thinking.brain.reason.the.local.model.s.status.is = o estado do modelo local está desatualizado

journal.window.thinking.thinking.brain.reason.the.local.model.stopped.responding = o modelo local parou de responder

journal.window.thinking.thinking.brain.reason.the.model.didn.t.answer.the = o modelo não respondeu à verificação

journal.window.thinking.thinking.brain.reason.the.model.didn.t.answer.the.variant2 = o modelo não respondeu como deveria

journal.window.thinking.thinking.brain.reason.the.model.isn.t.available.right = o modelo não está disponível agora

journal.window.thinking.thinking.brain.reason.the.model.wasn.t.found = o modelo não foi encontrado

journal.window.thinking.thinking.brain.reason.the.provider.s.usage.limit.was = o limite de uso do provedor foi atingido

journal.window.thinking.thinking.brain.reason.the.request.was.turned.down = a solicitação foi recusada

journal.window.thinking.thinking.brain.reason.the.service.didn.t.pass.verification = o serviço não passou na verificação

journal.window.thinking.thinking.brain.reason.the.thinking.settings.need.fixing = as configurações de pensamento precisam ser corrigidas

journal.window.thinking.thinking.brain.reason.this.chatgpt.account.isn.t.eligible = essa conta do ChatGPT não é elegível

journal.window.thinking.thinking.brain.reason.your.endpoint.isn.t.fully.set = o seu endpoint ainda não está totalmente configurado

journal.window.thinking.thinking.brain.reason.your.journal.needs.to.verify.the = o seu diário precisa verificar o serviço novamente

journal.window.thinking.thinking.component.status.unknown.unknown = desconhecido

journal.window.thinking.thinking.response.error.or.detail.a.required.field.is.missing = falta um campo obrigatório.

journal.window.thinking.thinking.response.error.or.detail.attempt.id.is.required = attempt_id é obrigatório

journal.window.thinking.thinking.response.error.or.detail.byo.local.endpoint.is.active = o endpoint local BYO está ativo

journal.window.thinking.thinking.response.error.or.detail.choose.which.model.to.use.with = primeiro escolha qual modelo usar com a sua chave.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.couldn.t.be.turned = não foi possível desativar o processamento confidencial. tente novamente e, se continuar acontecendo, verifique o estado do diário.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.couldn.t.be.turned.variant2 = não foi possível ativar o processamento confidencial. tente novamente e, se continuar acontecendo, verifique o estado do diário.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.already.being.turned = o processamento confidencial já está sendo ativado. termine de ativá-lo no portal de serviços.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.already.set.up = o processamento confidencial já está configurado.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.not.active = o processamento confidencial não está ativo.

journal.window.thinking.thinking.response.error.or.detail.endpoint.url.must.be.an.http = endpoint_url precisa ser uma URL http ou https com um host

journal.window.thinking.thinking.response.error.or.detail.local.status.can.t.be.changed = não é possível alterar o estado local agora; verifique novamente

journal.window.thinking.thinking.response.error.or.detail.local.status.changed.check.again = o estado local foi alterado; verifique novamente

journal.window.thinking.thinking.response.error.or.detail.local.thinking.can.t.start.on = o pensamento local não pode ser iniciado no computador do seu diário.

journal.window.thinking.thinking.response.error.or.detail.model.must.be.a.non.empty = model precisa ser uma string não vazia.

journal.window.thinking.thinking.response.error.or.detail.no.data.provided = Nenhum dado fornecido

journal.window.thinking.thinking.response.error.or.detail.one.of.those.values.couldn.t = não foi possível usar um desses valores.

journal.window.thinking.thinking.response.error.or.detail.operation.already.running = operação já em execução

journal.window.thinking.thinking.response.error.or.detail.runtime.retry.requires.the.current.recovery = uma nova tentativa do ambiente de execução exige o estado atual de recuperação

journal.window.thinking.thinking.response.error.or.detail.that.request.had.no.data.in = essa solicitação não continha dados.

journal.window.thinking.thinking.response.error.or.detail.that.setting.couldn.t.be.saved = não foi possível salvar essa configuração porque um valor era inválido.

journal.window.thinking.thinking.response.error.or.detail.that.url.needs.to.start.with = essa URL precisa começar com http:// ou https:// e informar um host.

journal.window.thinking.thinking.response.error.or.detail.those.settings.couldn.t.be.saved = não foi possível salvar essas configurações agora porque elas estavam ocupadas. tente novamente em instantes.

journal.window.thinking.thinking.response.error.or.detail.value.must.be.a.string = o valor precisa ser uma string

journal.window.thinking.thinking.response.error.or.detail.value.must.not.be.empty = o valor não pode estar vazio

journal.window.thinking.thinking.response.error.or.detail.your.change.was.saved.but.your = a sua alteração foi salva, mas o seu diário não conseguiu confirmar a entrada dela no registro. verifique o estado do diário.

journal.window.thinking.thinking.response.error.or.detail.your.key.couldn.t.be.checked = não foi possível verificar a sua chave. tente novamente e, se continuar acontecendo, verifique o estado do diário.

journal.window.thinking.thinking.response.error.or.detail.your.settings.are.busy.try.again = as suas configurações estão ocupadas. tente novamente.

journal.window.thinking.tooltip.this.run.left.no.log = esta execução não deixou registro

journal.window.thinking.visible.text.active = ativo

journal.window.thinking.visible.text.all = todas

journal.window.thinking.visible.text.all.runs.for.this.day = todas as execuções deste dia

journal.window.thinking.visible.text.busiest.hour = hora mais movimentada

journal.window.thinking.visible.text.catching.up = pondo em dia

journal.window.thinking.visible.text.check.back.soon = volte daqui a pouco.

journal.window.thinking.visible.text.checking = verificando

journal.window.thinking.visible.text.checking.local.readiness = verificando a prontidão local

journal.window.thinking.visible.text.couldn.t.load.runs = não foi possível carregar as execuções

journal.window.thinking.visible.text.couldn.t.load.that.output = não foi possível carregar essa saída

journal.window.thinking.visible.text.couldn.t.load.that.run = não foi possível carregar essa execução

journal.window.thinking.visible.text.couldn.t.load.the.current.template = não foi possível carregar o template atual

journal.window.thinking.visible.text.didn.t.finish = não terminou

journal.window.thinking.visible.text.each.thought.is.one.run.your = cada pensamento é uma execução que o seu diário concluiu, contada na hora em que terminou.

journal.window.thinking.visible.text.it.needs.supported.hardware = precisa de hardware compatível.

journal.window.thinking.visible.text.loading.current.template = carregando o template atual…

journal.window.thinking.visible.text.loading.output = carregando a saída…

journal.window.thinking.visible.text.loading.run.details = carregando os detalhes da execução…

journal.window.thinking.visible.text.loading.runs = carregando as execuções…

journal.window.thinking.visible.text.loading.thinking.settings = carregando configurações de pensamento…

journal.window.thinking.visible.text.loading.your.processing.setup = carregando a sua configuração de processamento…

journal.window.thinking.visible.text.minimum.requirements = requisitos mínimos ↗

journal.window.thinking.visible.text.no.failed.runs.match.this.view = nenhuma execução com falha corresponde a esta visualização

journal.window.thinking.visible.text.no.request.text.was.saved.for = nenhum texto de solicitação foi salvo para esta execução.

journal.window.thinking.visible.text.no.runs.in.this.facet.on = nenhuma execução nesta faceta neste dia

journal.window.thinking.visible.text.no.runs.of.this.kind.on = nenhuma execução deste tipo neste dia

journal.window.thinking.visible.text.no.runs.on.this.day = nenhuma execução neste dia

journal.window.thinking.visible.text.no.runs.on.this.day.match = nenhuma execução neste dia corresponde à visualização atual. tente todas as execuções ou outro dia.

journal.window.thinking.visible.text.off = desativado

journal.window.thinking.visible.text.older.days = dias mais antigos

journal.window.thinking.visible.text.one.at.a.time.the.one = um de cada vez. o que está com o ponto está ativo agora.

journal.window.thinking.visible.text.pick = escolher

journal.window.thinking.visible.text.reading.your.journal.s.thinking = lendo o pensamento do seu diário…

journal.window.thinking.visible.text.recent.days = dias recentes

journal.window.thinking.visible.text.run.a.thinking.model.right.in = execute um modelo de pensamento direto no seu diário.

journal.window.thinking.visible.text.run.log = registro de execução

journal.window.thinking.visible.text.runs.appear.here.when.processing.takes = as execuções aparecem aqui quando o processamento acontece.

journal.window.thinking.visible.text.show.all.facets = mostrar todas as facetas

journal.window.thinking.visible.text.show.all.runs = mostrar todas as execuções

journal.window.thinking.visible.text.still.working = ainda em andamento…

journal.window.thinking.visible.text.stored.text = texto armazenado

journal.window.thinking.visible.text.thinking.hasn.t.caught.up.with = o pensamento ainda não ficou em dia com estes dias:

journal.window.thinking.visible.text.this.run.doesn.t.have.a = esta execução não tem uma saída salva.

journal.window.thinking.visible.text.this.run.is.still.in.progress = esta execução ainda está em andamento.

journal.window.thinking.visible.text.this.uses.the.current.template.and = isto usa o template e as configurações atuais, não as instruções completas usadas por esta execução. os espaços reservados podem ficar sem preenchimento.

journal.window.thinking.visible.text.thoughts.per.hour = pensamentos por hora

journal.window.thinking.visible.text.thoughts.per.hour.couldn.t.be = não foi possível ler os pensamentos por hora.

journal.window.thinking.visible.text.try.again = tentar novamente

journal.window.thinking.visible.text.typical.hour = hora típica

journal.window.thinking.visible.text.use.a.google.ai.studio.key = use uma chave do Google AI Studio.

journal.window.thinking.visible.text.use.an.anthropic.api.key = use uma chave de API da Anthropic.

journal.window.thinking.visible.text.use.an.openai.api.key = use uma chave de API da OpenAI.

journal.window.thinking.visible.text.you.re.pointed.at.your.own = você está apontando para o seu próprio endpoint. limpe-o para executar o modelo incluído

journal.window.thinking.window.explanation.checking.whether.your.journal.s.computer = verificando se o computador do seu diário consegue executar um modelo local.

journal.window.thinking.window.explanation.choose.another.thinking.option.your.journal = escolha outra opção de pensamento. o seu diário mantém tudo até você fazer isso.

journal.window.thinking.window.explanation.choose.or.check.your.model.in = escolha ou verifique o seu modelo na configuração.

journal.window.thinking.window.explanation.choose.where.the.thinking.happens.your = escolha onde o pensamento acontece. o seu diário mantém tudo até você fazer isso.

journal.window.thinking.window.explanation.couldn.t.check.local.setup = não foi possível verificar a configuração local.

journal.window.thinking.window.explanation.couldn.t.check.local.setup.check = não foi possível verificar a configuração local. verifique novamente em instantes.

journal.window.thinking.window.explanation.couldn.t.finish.that.request = não foi possível concluir essa solicitação.

journal.window.thinking.window.explanation.couldn.t.get.local.thinking.ready = não foi possível preparar o pensamento local.

journal.window.thinking.window.explanation.couldn.t.tell.whether.your.journal = não foi possível saber se o computador do seu diário consegue executar um modelo local.

journal.window.thinking.window.explanation.each.day.of.the.last.by = cada um dos últimos 30 dias, pela hora típica daquele dia

journal.window.thinking.window.explanation.each.hour.of.the.last = cada hora das últimas 24

journal.window.thinking.window.explanation.each.hour.of.the.last.days = cada hora dos últimos 7 dias

journal.window.thinking.window.explanation.finish.setting.up.confidential.processing = conclua a configuração do processamento confidencial

journal.window.thinking.window.explanation.finish.setting.up.confidential.processing.your = conclua a configuração do processamento confidencial. o seu diário mantém tudo até você fazer isso.

journal.window.thinking.window.explanation.finish.setting.up.local.thinking = conclua a configuração do pensamento local

journal.window.thinking.window.explanation.finish.setting.up.local.thinking.your = conclua a configuração do pensamento local. o seu diário mantém tudo até você fazer isso.

journal.window.thinking.window.explanation.finish.setting.up.your.own.model = conclua a configuração do seu próprio modelo

journal.window.thinking.window.explanation.finish.setting.up.your.own.model.variant2 = conclua a configuração do seu próprio modelo. o seu diário mantém tudo até você fazer isso.

journal.window.thinking.window.explanation.installed.but.it.won.t.start = instalado, mas não vai iniciar no computador do seu diário.

journal.window.thinking.window.explanation.installed.waiting.for.processing.to.confirm = instalado. aguardando o processamento confirmar que está pronto.

journal.window.thinking.window.explanation.local.setup.couldn.t.be.cancelled = não foi possível cancelar a configuração local. verifique novamente em instantes.

journal.window.thinking.window.explanation.local.setup.didn.t.start.check = a configuração local não começou. verifique novamente em instantes.

journal.window.thinking.window.explanation.local.setup.is.already.running.check = a configuração local já está em andamento. verifique novamente em instantes.

journal.window.thinking.window.explanation.local.thinking.couldn.t.be.turned = não foi possível ativar o pensamento local. tente novamente em instantes.

journal.window.thinking.window.explanation.local.thinking.is.getting.ready.your = o pensamento local está se preparando. o seu diário mantém tudo até ele estar pronto.

journal.window.thinking.window.explanation.local.thinking.isn.t.available.where = o pensamento local não está disponível onde o seu diário fica

journal.window.thinking.window.explanation.local.thinking.isn.t.ready.yet = o pensamento local ainda não está pronto.

journal.window.thinking.window.explanation.no.detail.was.recorded.for.this = nenhum detalhe foi registrado para esta etapa

journal.window.thinking.window.explanation.not.set.up.on.your.journal = ainda não está configurado no computador do seu diário.

journal.window.thinking.window.explanation.point.at.a.bar.or.select = toque ou aponte para uma barra, ou selecione o gráfico e use as setas do teclado.

journal.window.thinking.window.explanation.qwen.b.local = Qwen 3.5 4B (local)

journal.window.thinking.window.explanation.some.run.details.aren.t.available = alguns detalhes da execução não estão disponíveis agora.

journal.window.thinking.window.explanation.that.run.isn.t.available = essa execução não está disponível.

journal.window.thinking.window.explanation.tool.call.did.not.complete = a chamada de ferramenta não foi concluída

journal.window.thinking.window.explanation.your.journal.s.computer.can.t = o computador do seu diário não consegue executar o pensamento local

journal.window.thinking.window.explanation.your.journal.s.computer.can.t.variant2 = o computador do seu diário não consegue executar o pensamento local. escolha outra forma quando quiser. o seu diário mantém tudo até lá.

journal.window.thinking.window.explanation.your.model.is.ready.you.can = o seu modelo está pronto. você pode alterá-lo na configuração.

journal.window.thinking.window.explanation.your.own.endpoint.couldn.t.be = não foi possível limpar o seu próprio endpoint. tente novamente em instantes.

journal.window.thinking.window.state.text.a.saved.key = uma chave salva

journal.window.thinking.window.state.text.confidential.processing = Processamento confidencial

journal.window.thinking.window.state.text.continue.in.browser = continuar no navegador →

journal.window.thinking.window.state.text.couldn.t.check = não foi possível verificar

journal.window.thinking.window.state.text.did.not.complete = não concluído

journal.window.thinking.window.state.text.endpoint.cleared = endpoint limpo

journal.window.thinking.window.state.text.endpoint.saved = endpoint salvo

journal.window.thinking.window.state.text.entity.detection = detecção de entidades

journal.window.thinking.window.state.text.entity.facts = fatos sobre entidades

journal.window.thinking.window.state.text.just.now = agora há pouco

journal.window.thinking.window.state.text.not.active = não está ativo

journal.window.thinking.window.state.text.not.ready = não está pronto

journal.window.thinking.window.state.text.not.yet = ainda não

journal.window.thinking.window.state.text.possible.names = nomes possíveis

journal.window.thinking.window.state.text.run.log = registro de execução

journal.window.thinking.window.state.text.screen.descriptions = descrições de tela

journal.window.thinking.window.state.text.setup.needed = configuração necessária

journal.window.thinking.window.state.text.still.running = ainda em execução

journal.window.thinking.window.state.text.thinking.events = eventos de pensamento

journal.window.thinking.window.state.text.tool.calls = chamadas de ferramentas

journal.window.thinking.window.state.text.under = menos de 1%

journal.window.thinking.window.state.text.your.endpoint = o seu endpoint

journal.window.speakers.owner.reveal.evidence.standard = indícios padrão

journal.window.speakers.owner.reveal.evidence.strong = indícios fortes

journal.window.speakers.quality.details = detalhes

journal.window.speakers.quality.segments.aside = { $count_quantity ->
    [one] { $count } segmento foi separado por enquanto.
    [many] { $count } de segmentos foram separados por enquanto.
   *[other] { $count } segmentos foram separados por enquanto.
    }

journal.window.speakers.quality.segments.unchecked = { $count_quantity ->
    [one] { $count } segmento ainda não passou pela verificação de nomes.
    [many] { $count } de segmentos ainda não passaram pela verificação de nomes.
   *[other] { $count } segmentos ainda não passaram pela verificação de nomes.
    }

journal.window.speakers.quality.sentence.named = { $named_quantity ->
    [one] { $days_quantity ->
        [one] no último { $days } dia
        [many] nos últimos { $days } de dias
       *[other] nos últimos { $days } dias
    }, { $named } de { $total_quantity ->
        [one] { $total } fala
        [many] { $total } de falas
       *[other] { $total } falas
    } tem nome. nenhum nome sugerido precisa de uma olhada.
    [many] { $days_quantity ->
        [one] no último { $days } dia
        [many] nos últimos { $days } de dias
       *[other] nos últimos { $days } dias
    }, { $named } de { $total_quantity ->
        [one] { $total } fala
        [many] { $total } de falas
       *[other] { $total } falas
    } têm nome. nenhum nome sugerido precisa de uma olhada.
   *[other] { $days_quantity ->
        [one] no último { $days } dia
        [many] nos últimos { $days } de dias
       *[other] nos últimos { $days } dias
    }, { $named } de { $total_quantity ->
        [one] { $total } fala
        [many] { $total } de falas
       *[other] { $total } falas
    } têm nome. nenhum nome sugerido precisa de uma olhada.
    }

journal.window.speakers.quality.sentence.none = { $days_quantity ->
    [one] nenhuma fala para nomear no último { $days } dia.
    [many] nenhuma fala para nomear nos últimos { $days } de dias.
   *[other] nenhuma fala para nomear nos últimos { $days } dias.
    }

journal.window.speakers.quality.sentence.review = { $named_quantity ->
    [one] { $days_quantity ->
        [one] no último { $days } dia
        [many] nos últimos { $days } de dias
       *[other] nos últimos { $days } dias
    }, { $named } de { $total_quantity ->
        [one] { $total } fala
        [many] { $total } de falas
       *[other] { $total } falas
    } tem nome e { $review_quantity ->
        [one] { $review } precisa de uma olhada.
        [many] { $review } precisam de uma olhada.
       *[other] { $review } precisam de uma olhada.
    }
    [many] { $days_quantity ->
        [one] no último { $days } dia
        [many] nos últimos { $days } de dias
       *[other] nos últimos { $days } dias
    }, { $named } de { $total_quantity ->
        [one] { $total } fala
        [many] { $total } de falas
       *[other] { $total } falas
    } têm nome e { $review_quantity ->
        [one] { $review } precisa de uma olhada.
        [many] { $review } precisam de uma olhada.
       *[other] { $review } precisam de uma olhada.
    }
   *[other] { $days_quantity ->
        [one] no último { $days } dia
        [many] nos últimos { $days } de dias
       *[other] nos últimos { $days } dias
    }, { $named } de { $total_quantity ->
        [one] { $total } fala
        [many] { $total } de falas
       *[other] { $total } falas
    } têm nome e { $review_quantity ->
        [one] { $review } precisa de uma olhada.
        [many] { $review } precisam de uma olhada.
       *[other] { $review } precisam de uma olhada.
    }
    }

journal.window.speakers.segment.times = { $start_time } – { $end_time }

journal.window.stats.backlog.older.waiting.count = { $quantity ->
    [one] { $count } item anterior aos últimos 30 dias ainda aguarda o texto gerado.
    [many] { $count } de itens anteriores aos últimos 30 dias ainda aguardam o texto gerado.
   *[other] { $count } itens anteriores aos últimos 30 dias ainda aguardam o texto gerado.
    }

journal.window.stats.backlog.waiting.count = { $quantity ->
    [one] { $count } item no seu diário ainda aguarda o texto gerado.
    [many] { $count } de itens no seu diário ainda aguardam o texto gerado.
   *[other] { $count } itens no seu diário ainda aguardam o texto gerado.
    }

journal.window.thinking.chatgpt.training = em um plano pessoal do ChatGPT, a OpenAI pode usar o que o seu diário envia para treinar a IA dela. você pode desativar "Melhorar o modelo para todo mundo" nos { $controls_start }controles de dados do ChatGPT{ $controls_end }, embora a OpenAI não diga se isso vale para apps como este.

journal.window.thinking.run.read.activities = { $quantity ->
    [one] leu { $count } atividade de { $day }.
    [many] leu { $count } de atividades de { $day }.
   *[other] leu { $count } atividades de { $day }.
    }

journal.window.thinking.run.read.activities.since = { $quantity ->
    [one] leu { $count } atividade de { $day } e o que seu diário processou desde { $start_time }.
    [many] leu { $count } de atividades de { $day } e o que seu diário processou desde { $start_time }.
   *[other] leu { $count } atividades de { $day } e o que seu diário processou desde { $start_time }.
    }

journal.window.thinking.run.read.activities.stories = { $quantity ->
    [one] leu { $count } atividade de { $day } e o relato completo dela.
    [many] leu { $count } de atividades de { $day } e o relato completo de { $stories } delas.
   *[other] leu { $count } atividades de { $day } e o relato completo de { $stories } delas.
    }

journal.window.thinking.run.read.entries = { $quantity ->
    [one] leu { $count } entrada de { $day }.
    [many] leu { $count } de entradas de { $day }.
   *[other] leu { $count } entradas de { $day }.
    }

journal.window.thinking.run.read.incomplete = não conseguiu ler tudo daquele dia.

journal.window.thinking.runs.column.ran = executada

journal.window.thinking.runs.group.completed = { $runs_quantity ->
    [one] { $runs_count } execução de { $talent_name } concluída.
    [many] { $runs_count } de execuções de { $talent_name } concluídas.
   *[other] { $runs_count } execuções de { $talent_name } concluídas.
    }

journal.window.thinking.runs.group.completed.duration = { $runs_quantity ->
    [one] { $runs_count } execução de { $talent_name } concluída, { $duration }.
    [many] { $runs_count } de execuções de { $talent_name } concluídas, { $duration } cada.
   *[other] { $runs_count } execuções de { $talent_name } concluídas, { $duration } cada.
    }

journal.window.thinking.runs.group.completed.model = { $runs_quantity ->
    [one] { $runs_count } execução de { $talent_name } concluída em { $model_name }.
    [many] { $runs_count } de execuções de { $talent_name } concluídas em { $model_name }.
   *[other] { $runs_count } execuções de { $talent_name } concluídas em { $model_name }.
    }

journal.window.thinking.runs.group.completed.model.duration = { $runs_quantity ->
    [one] { $runs_count } execução de { $talent_name } concluída em { $model_name }, { $duration }.
    [many] { $runs_count } de execuções de { $talent_name } concluídas em { $model_name }, { $duration } cada.
   *[other] { $runs_count } execuções de { $talent_name } concluídas em { $model_name }, { $duration } cada.
    }

journal.window.thinking.runs.group.failed = { $runs_quantity ->
    [one] { $runs_count } execução de { $talent_name } falhou.
    [many] { $runs_count } de execuções de { $talent_name } falharam.
   *[other] { $runs_count } execuções de { $talent_name } falharam.
    }

journal.window.thinking.runs.group.failed.duration = { $runs_quantity ->
    [one] { $runs_count } execução de { $talent_name } falhou, { $duration }.
    [many] { $runs_count } de execuções de { $talent_name } falharam, { $duration } cada.
   *[other] { $runs_count } execuções de { $talent_name } falharam, { $duration } cada.
    }

journal.window.thinking.runs.group.failed.model = { $runs_quantity ->
    [one] { $runs_count } execução de { $talent_name } falhou em { $model_name }.
    [many] { $runs_count } de execuções de { $talent_name } falharam em { $model_name }.
   *[other] { $runs_count } execuções de { $talent_name } falharam em { $model_name }.
    }

journal.window.thinking.runs.group.failed.model.duration = { $runs_quantity ->
    [one] { $runs_count } execução de { $talent_name } falhou em { $model_name }, { $duration }.
    [many] { $runs_count } de execuções de { $talent_name } falharam em { $model_name }, { $duration } cada.
   *[other] { $runs_count } execuções de { $talent_name } falharam em { $model_name }, { $duration } cada.
    }

journal.window.thinking.runs.group.running = { $runs_quantity ->
    [one] { $runs_count } execução de { $talent_name } ainda em execução.
    [many] { $runs_count } de execuções de { $talent_name } ainda em execução.
   *[other] { $runs_count } execuções de { $talent_name } ainda em execução.
    }

journal.window.thinking.runs.group.running.model = { $runs_quantity ->
    [one] { $runs_count } execução de { $talent_name } ainda em execução em { $model_name }.
    [many] { $runs_count } de execuções de { $talent_name } ainda em execução em { $model_name }.
   *[other] { $runs_count } execuções de { $talent_name } ainda em execução em { $model_name }.
    }

journal.window.thinking.runs.status.completed = concluída

journal.window.thinking.runs.status.running = em execução

journal.window.speakers.who.voice.changed = a lista de vozes mudou desde que você abriu esta voz. procure-a em "vozes sem nome".

journal.window.thinking.lane.switch.local.from.endpoint = o processamento vai ser executado direto no computador do seu diário. seu endpoint continua salvo. você pode voltar quando quiser.

journal.window.thinking.chatgpt.store.unavailable = seu diário não consegue abrir o acesso dele ao ChatGPT agora. recarregue esta página para tentar novamente. se continuar acontecendo, verifique se o armazenamento de chaves no computador do seu diário, como o chaveiro no linux, está em execução e desbloqueado.

journal.window.speakers.heading.named.here = com nome aqui

journal.window.speakers.line.picked = { $name }, ainda sem salvar

journal.window.speakers.line.search.hint = digite um nome para encontrar outra pessoa

journal.window.speakers.line.search.more = { $count_quantity ->
        [one] { $count } correspondência a mais. continue digitando para refinar.
        [many] { $count } de correspondências a mais. continue digitando para refinar.
        *[other] { $count } correspondências a mais. continue digitando para refinar.
    }

journal.window.speakers.named.line.count = { $count_quantity ->
        [one] { $count } linha
        [many] { $count } de linhas
        *[other] { $count } linhas
    }

journal.setup.welcome.speech.waits = transformar fala em { $language } em texto ainda não está pronto, então suas gravações de áudio ficam aguardando no seu diário. elas são transcritas automaticamente assim que isso estiver pronto para o seu diário.

journal.window.more.dock.pins = a barra inferior mostra as duas páginas fixadas primeiro.

journal.window.more.unfinished.heading = retome de onde você parou

journal.window.more.unfinished.position = { $at } de { $of }

journal.window.speakers.copy.exit.off.list = tirar esta voz da lista

journal.window.speakers.copy.not.person.off.list.done = entendi, não é uma pessoa. essa voz saiu da lista e volta se aparecer bem mais vezes.

journal.window.speakers.copy.off.list.done = ela saiu da lista e volta se aparecer bem mais vezes.

journal.window.speakers.day.up = voltar para quem falou

journal.window.speakers.known.fix.lines = corrigir quem disse o quê

journal.window.thinking.runs.all.day = execuções de { $day }

journal.window.thinking.runs.find.experiences = encontrar vivências em uma faceta

journal.window.thinking.runs.quoted.task = "{ $task }"

journal.window.thinking.runs.review.experiences = verificar se há vivências sobrepostas

journal.window.thinking.runs.suggest.facts = sugerir fatos sobre entidades

journal.window.speakers.source.system = áudio do sistema

journal.window.speakers.source.imported = importado

journal.window.speakers.error.voice.required = abra a voz de novo. no terminal, execute `solstone call speakers presence CLUSTER_ID`. depois, tente nomear ou dispensar a voz de novo com `--lines-digest CODE`.

journal.window.speakers.error.voice.update = atualize o solstone para nomear esta voz.

journal.window.speakers.line.confirm.refresh = quem falou foi confirmado. seu diário vai atualizar o resumo.

journal.window.speakers.line.correct.refresh = linha corrigida. seu diário vai atualizar o resumo.
