journal.setup.heading = seu diário

journal.setup.refusal.action.is.required = a ação é obrigatória

journal.setup.refusal.attempt.id.is.required = { $attempt_id_value } é obrigatório

journal.setup.refusal.bad.request = Solicitação inválida

journal.setup.refusal.choice.is.required = a escolha é obrigatória

journal.setup.refusal.choose.local.thinking.before.starting.its.download = escolha o pensamento local antes de iniciar o download dele

journal.setup.refusal.choose.thinking.before.finishing.setup = escolha o pensamento antes de terminar a configuração inicial

journal.setup.refusal.clear.your.own.endpoint.first.to.run.the.bundled.local.model = primeiro limpe o seu próprio endpoint para executar o modelo local incluído.

journal.setup.refusal.conflict = Conflito

journal.setup.refusal.forbidden = Proibido

journal.setup.refusal.identity.proposal.conflict = conflito na proposta de identidade

journal.setup.refusal.internal.server.error = Erro interno do servidor

journal.setup.refusal.invalid.timezone = fuso horário inválido

journal.setup.refusal.journal.id.already.locked = o ID do diário já está bloqueado

journal.setup.refusal.journal.id.must.be.locked.before.setup.can.finish = o ID do diário precisa estar bloqueado antes de a configuração inicial terminar

journal.setup.refusal.lane.must.be.one.of.byo.confidential.local = a faixa precisa ser uma destas: { $byo_value }, confidential, local

journal.setup.refusal.local.thinking.is.not.available.on.your.journal.s.computer = o pensamento local não está disponível no computador do seu diário

journal.setup.refusal.malformed.json.request = solicitação JSON malformada

journal.setup.refusal.malformed.lock.request = solicitação de bloqueio malformada

journal.setup.refusal.not.found = não encontrado

journal.setup.refusal.owner.identity.failed = não foi possível salvar o perfil de titular do seu diário

journal.setup.refusal.proposal.id.is.required = { $proposal_id_value } é obrigatório

journal.setup.refusal.retention.days.must.be.a.positive.integer = retention_days precisa ser um número inteiro positivo

journal.setup.refusal.retry.continues.the.same.backup.restore = tentar novamente continua a mesma restauração de backup.

journal.setup.refusal.service.unavailable = Serviço indisponível

journal.setup.refusal.settings.lock.unavailable = trava das configurações indisponível

journal.setup.refusal.settings.read.failed = falha ao ler as configurações

journal.setup.refusal.settings.write.failed = falha ao gravar as configurações

journal.setup.refusal.setup.routes.require.a.localhost.connection = as rotas de configuração inicial exigem uma conexão localhost

journal.setup.refusal.setup.target.use.was.refused = o uso do alvo da configuração inicial foi recusado

journal.setup.refusal.speech.recognition.needs.repair = o reconhecimento de fala precisa de reparo

journal.setup.refusal.the.restore.didn.t.complete = a restauração não terminou

journal.setup.refusal.thinking.choice.is.required.before.setup.can.finish = é preciso escolher o pensamento antes de a configuração inicial terminar

journal.setup.refusal.thinking.download.could.not.start = não foi possível iniciar o download do pensamento

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.finish.setup = este diário ainda está sendo restaurado e não está pronto para terminar a configuração inicial.

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.use = este diário ainda está sendo restaurado e não está pronto para uso.

journal.setup.refusal.this.journal.isn.t.ready.to.use = este diário não está pronto para uso.

journal.setup.refusal.unknown.action = ação desconhecida

journal.setup.refusal.unknown.thinking.choice = escolha de pensamento desconhecida

journal.setup.refusal.whole.journal.restore.is.pending = a restauração do diário inteiro está pendente

journal.setup.refusal.your.journal.s.identity.couldn.t.be.set.up = não foi possível configurar a identidade do seu diário.

journal.setup.refusal.your.journal.settings.could.not.be.read = não foi possível ler as configurações do seu diário

journal.setup.refusal.your.thinking.choice.changed.review.it.before.trying.again = sua escolha de pensamento mudou; revise antes de tentar novamente

journal.setup.refusal.your.thinking.settings.changed.open.thinking.to.choose.what.to.use = suas configurações de pensamento mudaram; abra a página de pensamento para escolher o que usar

journal.window.body.accessible.name.body.views = visualizações do corpo

journal.window.body.accessible.name.close = fechar

journal.window.body.accessible.name.days.your.journal.holds.body.data = dias em que seu diário guarda dados do corpo

journal.window.body.accessible.name.empty.day = dia vazio

journal.window.body.button.label.delete = excluir

journal.window.body.count.day =
    { $quantity ->
        [one] { $count } dia
        [many] { $count } de dias
       *[other] { $count } dias
    }

journal.window.body.count.entry =
    { $quantity ->
        [one] { $count } entrada
        [many] { $count } de entradas
       *[other] { $count } entradas
    }

journal.window.body.count.interval =
    { $quantity ->
        [one] { $count } intervalo
        [many] { $count } de intervalos
       *[other] { $count } intervalos
    }

journal.window.body.count.reading =
    { $quantity ->
        [one] { $count } leitura
        [many] { $count } de leituras
       *[other] { $count } leituras
    }

journal.window.body.date.clock.afternoon = { $hour }:{ $minute } PM

journal.window.body.date.clock.morning = { $hour }:{ $minute } AM

journal.window.body.date.clock.range = { $first_clock }–{ $last_clock }

journal.window.body.date.full = {$day}{ $slot1 }de {$month}{ $slot2 }de {$year}

journal.window.body.date.month.year = {$month}{ $slot1 }de {$year}

journal.window.body.date.time.before = {$date},{ $slot1 }{$time}

journal.window.body.date.with.clock = {$day}{ $slot1 }de {$month}{ $slot2 }de {$year},{ $slot3 }{$time}

journal.window.body.day.invalid = não foi possível usar esse dia.

journal.window.body.day.invalid.detail = Dia inválido

journal.window.body.day.nearby.with.data = dias próximos com dados: { $nearby_days }

journal.window.body.document.dated = nesta data: { $name } { $value }

journal.window.body.document.dated.list =
    { $quantity ->
        [one] documento diário de { $source } nesta data: { $leading } e { $last }
        [many] documentos diários de { $source } nesta data: { $leading } e { $last }
       *[other] documentos diários de { $source } nesta data: { $leading } e { $last }
    }

journal.window.body.document.dated.one =
    { $quantity ->
        [one] documento diário de { $source } nesta data: { $last }
        [many] documentos diários de { $source } nesta data: { $last }
       *[other] documentos diários de { $source } nesta data: { $last }
    }

journal.window.body.document.experience.continuing.generic = vivência que continua: { $name }, de { $start } a { $end }

journal.window.body.document.experience.continuing.generic.recorder = vivência que continua: { $name }, de { $start } a { $end } ({ $recorder })

journal.window.body.document.experience.continuing.named = { $kind } que continua: { $name }, de { $start } a { $end }

journal.window.body.document.experience.continuing.named.recorder = { $kind } que continua: { $name }, de { $start } a { $end } ({ $recorder })

journal.window.body.document.experience.generic = vivência: { $name }, de { $start } a { $end }

journal.window.body.document.experience.generic.recorder = vivência: { $name }, de { $start } a { $end } ({ $recorder })

journal.window.body.document.experience.generic.recorder.words = vivência: { $name }, de { $start } a { $end } ({ $recorder }): { $words }

journal.window.body.document.experience.generic.words = vivência: { $name }, de { $start } a { $end }: { $words }

journal.window.body.document.experience.named = { $kind }: { $name }, de { $start } a { $end }

journal.window.body.document.experience.named.recorder = { $kind }: { $name }, de { $start } a { $end } ({ $recorder })

journal.window.body.document.experience.named.recorder.words = { $kind }: { $name }, de { $start } a { $end } ({ $recorder }): { $words }

journal.window.body.document.experience.named.words = { $kind }: { $name }, de { $start } a { $end }: { $words }

journal.window.body.document.heading = dados do corpo de { $weekday }, { $day } de { $month } de { $year }

journal.window.body.document.heading.raw = dados do corpo do dia { $day }

journal.window.body.document.tally.count.plain.at =
    { $quantity ->
        [one] { $name }: { $count } intervalo, { $start }
        [many] { $name }: { $count } de intervalos, { $start }
       *[other] { $name }: { $count } intervalos, { $start }
    }

journal.window.body.document.tally.count.plain.count =
    { $quantity ->
        [one] { $name }: { $count } intervalo
        [many] { $name }: { $count } de intervalos
       *[other] { $name }: { $count } intervalos
    }

journal.window.body.document.tally.count.plain.range =
    { $quantity ->
        [one] { $name }: { $count } intervalo, de { $start } a { $end }
        [many] { $name }: { $count } de intervalos, de { $start } a { $end }
       *[other] { $name }: { $count } intervalos, de { $start } a { $end }
    }

journal.window.body.document.tally.count.recorder.at =
    { $quantity ->
        [one] { $name }: { $count } intervalo, { $start } ({ $recorder })
        [many] { $name }: { $count } de intervalos, { $start } ({ $recorder })
       *[other] { $name }: { $count } intervalos, { $start } ({ $recorder })
    }

journal.window.body.document.tally.count.recorder.count =
    { $quantity ->
        [one] { $name }: { $count } intervalo ({ $recorder })
        [many] { $name }: { $count } de intervalos ({ $recorder })
       *[other] { $name }: { $count } intervalos ({ $recorder })
    }

journal.window.body.document.tally.count.recorder.range =
    { $quantity ->
        [one] { $name }: { $count } intervalo, de { $start } a { $end } ({ $recorder })
        [many] { $name }: { $count } de intervalos, de { $start } a { $end } ({ $recorder })
       *[other] { $name }: { $count } intervalos, de { $start } a { $end } ({ $recorder })
    }

journal.window.body.document.tally.count.value.plain.at =
    { $quantity ->
        [one] { $name }: { $value }, { $count } intervalo, { $start }
        [many] { $name }: { $value }, { $count } de intervalos, { $start }
       *[other] { $name }: { $value }, { $count } intervalos, { $start }
    }

journal.window.body.document.tally.count.value.plain.count =
    { $quantity ->
        [one] { $name }: { $value }, { $count } intervalo
        [many] { $name }: { $value }, { $count } de intervalos
       *[other] { $name }: { $value }, { $count } intervalos
    }

journal.window.body.document.tally.count.value.plain.range =
    { $quantity ->
        [one] { $name }: { $value }, { $count } intervalo, de { $start } a { $end }
        [many] { $name }: { $value }, { $count } de intervalos, de { $start } a { $end }
       *[other] { $name }: { $value }, { $count } intervalos, de { $start } a { $end }
    }

journal.window.body.document.tally.count.value.recorder.at =
    { $quantity ->
        [one] { $name }: { $value }, { $count } intervalo, { $start } ({ $recorder })
        [many] { $name }: { $value }, { $count } de intervalos, { $start } ({ $recorder })
       *[other] { $name }: { $value }, { $count } intervalos, { $start } ({ $recorder })
    }

journal.window.body.document.tally.count.value.recorder.count =
    { $quantity ->
        [one] { $name }: { $value }, { $count } intervalo ({ $recorder })
        [many] { $name }: { $value }, { $count } de intervalos ({ $recorder })
       *[other] { $name }: { $value }, { $count } intervalos ({ $recorder })
    }

journal.window.body.document.tally.count.value.recorder.range =
    { $quantity ->
        [one] { $name }: { $value }, { $count } intervalo, de { $start } a { $end } ({ $recorder })
        [many] { $name }: { $value }, { $count } de intervalos, de { $start } a { $end } ({ $recorder })
       *[other] { $name }: { $value }, { $count } intervalos, de { $start } a { $end } ({ $recorder })
    }

journal.window.body.document.tally.logged.owner.at =
    { $quantity ->
        [one] { $name }: { $count } entrada, { $start } (inserida pelo titular)
        [many] { $name }: { $count } de entradas, { $start } (inseridas pelo titular)
       *[other] { $name }: { $count } entradas, { $start } (inseridas pelo titular)
    }

journal.window.body.document.tally.logged.owner.count =
    { $quantity ->
        [one] { $name }: { $count } entrada (inserida pelo titular)
        [many] { $name }: { $count } de entradas (inseridas pelo titular)
       *[other] { $name }: { $count } entradas (inseridas pelo titular)
    }

journal.window.body.document.tally.logged.owner.range =
    { $quantity ->
        [one] { $name }: { $count } entrada, de { $start } a { $end } (inserida pelo titular)
        [many] { $name }: { $count } de entradas, de { $start } a { $end } (inseridas pelo titular)
       *[other] { $name }: { $count } entradas, de { $start } a { $end } (inseridas pelo titular)
    }

journal.window.body.document.tally.logged.owner.recorder.at =
    { $quantity ->
        [one] { $name }: { $count } entrada, { $start } (inserida pelo titular em { $recorder })
        [many] { $name }: { $count } de entradas, { $start } (inseridas pelo titular em { $recorder })
       *[other] { $name }: { $count } entradas, { $start } (inseridas pelo titular em { $recorder })
    }

journal.window.body.document.tally.logged.owner.recorder.count =
    { $quantity ->
        [one] { $name }: { $count } entrada (inserida pelo titular em { $recorder })
        [many] { $name }: { $count } de entradas (inseridas pelo titular em { $recorder })
       *[other] { $name }: { $count } entradas (inseridas pelo titular em { $recorder })
    }

journal.window.body.document.tally.logged.owner.recorder.range =
    { $quantity ->
        [one] { $name }: { $count } entrada, de { $start } a { $end } (inserida pelo titular em { $recorder })
        [many] { $name }: { $count } de entradas, de { $start } a { $end } (inseridas pelo titular em { $recorder })
       *[other] { $name }: { $count } entradas, de { $start } a { $end } (inseridas pelo titular em { $recorder })
    }

journal.window.body.document.tally.logged.plain.at =
    { $quantity ->
        [one] { $name }: { $count } entrada, { $start }
        [many] { $name }: { $count } de entradas, { $start }
       *[other] { $name }: { $count } entradas, { $start }
    }

journal.window.body.document.tally.logged.plain.count =
    { $quantity ->
        [one] { $name }: { $count } entrada
        [many] { $name }: { $count } de entradas
       *[other] { $name }: { $count } entradas
    }

journal.window.body.document.tally.logged.plain.range =
    { $quantity ->
        [one] { $name }: { $count } entrada, de { $start } a { $end }
        [many] { $name }: { $count } de entradas, de { $start } a { $end }
       *[other] { $name }: { $count } entradas, de { $start } a { $end }
    }

journal.window.body.document.tally.logged.recorder.at =
    { $quantity ->
        [one] { $name }: { $count } entrada, { $start } (registrada por { $recorder })
        [many] { $name }: { $count } de entradas, { $start } (registradas por { $recorder })
       *[other] { $name }: { $count } entradas, { $start } (registradas por { $recorder })
    }

journal.window.body.document.tally.logged.recorder.count =
    { $quantity ->
        [one] { $name }: { $count } entrada (registrada por { $recorder })
        [many] { $name }: { $count } de entradas (registradas por { $recorder })
       *[other] { $name }: { $count } entradas (registradas por { $recorder })
    }

journal.window.body.document.tally.logged.recorder.range =
    { $quantity ->
        [one] { $name }: { $count } entrada, de { $start } a { $end } (registrada por { $recorder })
        [many] { $name }: { $count } de entradas, de { $start } a { $end } (registradas por { $recorder })
       *[other] { $name }: { $count } entradas, de { $start } a { $end } (registradas por { $recorder })
    }

journal.window.body.document.tally.reading.plain.at =
    { $quantity ->
        [one] { $name }: { $count } leitura, { $start }
        [many] { $name }: { $count } de leituras, { $start }
       *[other] { $name }: { $count } leituras, { $start }
    }

journal.window.body.document.tally.reading.plain.count =
    { $quantity ->
        [one] { $name }: { $count } leitura
        [many] { $name }: { $count } de leituras
       *[other] { $name }: { $count } leituras
    }

journal.window.body.document.tally.reading.plain.range =
    { $quantity ->
        [one] { $name }: { $count } leitura, de { $start } a { $end }
        [many] { $name }: { $count } de leituras, de { $start } a { $end }
       *[other] { $name }: { $count } leituras, de { $start } a { $end }
    }

journal.window.body.document.tally.reading.recorder.at =
    { $quantity ->
        [one] { $name }: { $count } leitura, { $start } ({ $recorder })
        [many] { $name }: { $count } de leituras, { $start } ({ $recorder })
       *[other] { $name }: { $count } leituras, { $start } ({ $recorder })
    }

journal.window.body.document.tally.reading.recorder.count =
    { $quantity ->
        [one] { $name }: { $count } leitura ({ $recorder })
        [many] { $name }: { $count } de leituras ({ $recorder })
       *[other] { $name }: { $count } leituras ({ $recorder })
    }

journal.window.body.document.tally.reading.recorder.range =
    { $quantity ->
        [one] { $name }: { $count } leitura, de { $start } a { $end } ({ $recorder })
        [many] { $name }: { $count } de leituras, de { $start } a { $end } ({ $recorder })
       *[other] { $name }: { $count } leituras, de { $start } a { $end } ({ $recorder })
    }

journal.window.body.document.tally.reading.value.plain.at =
    { $quantity ->
        [one] { $name }: { $value }, { $count } leitura, { $start }
        [many] { $name }: { $value }, { $count } de leituras, { $start }
       *[other] { $name }: { $value }, { $count } leituras, { $start }
    }

journal.window.body.document.tally.reading.value.plain.count =
    { $quantity ->
        [one] { $name }: { $value }, { $count } leitura
        [many] { $name }: { $value }, { $count } de leituras
       *[other] { $name }: { $value }, { $count } leituras
    }

journal.window.body.document.tally.reading.value.plain.range =
    { $quantity ->
        [one] { $name }: { $value }, { $count } leitura, de { $start } a { $end }
        [many] { $name }: { $value }, { $count } de leituras, de { $start } a { $end }
       *[other] { $name }: { $value }, { $count } leituras, de { $start } a { $end }
    }

journal.window.body.document.tally.reading.value.recorder.at =
    { $quantity ->
        [one] { $name }: { $value }, { $count } leitura, { $start } ({ $recorder })
        [many] { $name }: { $value }, { $count } de leituras, { $start } ({ $recorder })
       *[other] { $name }: { $value }, { $count } leituras, { $start } ({ $recorder })
    }

journal.window.body.document.tally.reading.value.recorder.count =
    { $quantity ->
        [one] { $name }: { $value }, { $count } leitura ({ $recorder })
        [many] { $name }: { $value }, { $count } de leituras ({ $recorder })
       *[other] { $name }: { $value }, { $count } leituras ({ $recorder })
    }

journal.window.body.document.tally.reading.value.recorder.range =
    { $quantity ->
        [one] { $name }: { $value }, { $count } leitura, de { $start } a { $end } ({ $recorder })
        [many] { $name }: { $value }, { $count } de leituras, de { $start } a { $end } ({ $recorder })
       *[other] { $name }: { $value }, { $count } leituras, de { $start } a { $end } ({ $recorder })
    }

journal.window.body.document.tally.stage.plain.at =
    { $quantity ->
        [one] fase do sono { $name }: { $count } intervalo, { $start }
        [many] fase do sono { $name }: { $count } de intervalos, { $start }
       *[other] fase do sono { $name }: { $count } intervalos, { $start }
    }

journal.window.body.document.tally.stage.plain.count =
    { $quantity ->
        [one] fase do sono { $name }: { $count } intervalo
        [many] fase do sono { $name }: { $count } de intervalos
       *[other] fase do sono { $name }: { $count } intervalos
    }

journal.window.body.document.tally.stage.plain.range =
    { $quantity ->
        [one] fase do sono { $name }: { $count } intervalo, de { $start } a { $end }
        [many] fase do sono { $name }: { $count } de intervalos, de { $start } a { $end }
       *[other] fase do sono { $name }: { $count } intervalos, de { $start } a { $end }
    }

journal.window.body.document.tally.stage.recorder.at =
    { $quantity ->
        [one] fase do sono { $name }: { $count } intervalo, { $start } ({ $recorder })
        [many] fase do sono { $name }: { $count } de intervalos, { $start } ({ $recorder })
       *[other] fase do sono { $name }: { $count } intervalos, { $start } ({ $recorder })
    }

journal.window.body.document.tally.stage.recorder.count =
    { $quantity ->
        [one] fase do sono { $name }: { $count } intervalo ({ $recorder })
        [many] fase do sono { $name }: { $count } de intervalos ({ $recorder })
       *[other] fase do sono { $name }: { $count } intervalos ({ $recorder })
    }

journal.window.body.document.tally.stage.recorder.range =
    { $quantity ->
        [one] fase do sono { $name }: { $count } intervalo, de { $start } a { $end } ({ $recorder })
        [many] fase do sono { $name }: { $count } de intervalos, de { $start } a { $end } ({ $recorder })
       *[other] fase do sono { $name }: { $count } intervalos, de { $start } a { $end } ({ $recorder })
    }

journal.window.body.document.tally.stage.value.plain.at =
    { $quantity ->
        [one] fase do sono { $name }: { $value }, { $count } intervalo, { $start }
        [many] fase do sono { $name }: { $value }, { $count } de intervalos, { $start }
       *[other] fase do sono { $name }: { $value }, { $count } intervalos, { $start }
    }

journal.window.body.document.tally.stage.value.plain.count =
    { $quantity ->
        [one] fase do sono { $name }: { $value }, { $count } intervalo
        [many] fase do sono { $name }: { $value }, { $count } de intervalos
       *[other] fase do sono { $name }: { $value }, { $count } intervalos
    }

journal.window.body.document.tally.stage.value.plain.range =
    { $quantity ->
        [one] fase do sono { $name }: { $value }, { $count } intervalo, de { $start } a { $end }
        [many] fase do sono { $name }: { $value }, { $count } de intervalos, de { $start } a { $end }
       *[other] fase do sono { $name }: { $value }, { $count } intervalos, de { $start } a { $end }
    }

journal.window.body.document.tally.stage.value.recorder.at =
    { $quantity ->
        [one] fase do sono { $name }: { $value }, { $count } intervalo, { $start } ({ $recorder })
        [many] fase do sono { $name }: { $value }, { $count } de intervalos, { $start } ({ $recorder })
       *[other] fase do sono { $name }: { $value }, { $count } intervalos, { $start } ({ $recorder })
    }

journal.window.body.document.tally.stage.value.recorder.count =
    { $quantity ->
        [one] fase do sono { $name }: { $value }, { $count } intervalo ({ $recorder })
        [many] fase do sono { $name }: { $value }, { $count } de intervalos ({ $recorder })
       *[other] fase do sono { $name }: { $value }, { $count } intervalos ({ $recorder })
    }

journal.window.body.document.tally.stage.value.recorder.range =
    { $quantity ->
        [one] fase do sono { $name }: { $value }, { $count } intervalo, de { $start } a { $end } ({ $recorder })
        [many] fase do sono { $name }: { $value }, { $count } de intervalos, de { $start } a { $end } ({ $recorder })
       *[other] fase do sono { $name }: { $value }, { $count } intervalos, de { $start } a { $end } ({ $recorder })
    }

journal.window.body.document.words.owner = nas palavras do titular: { $words }

journal.window.body.document.words.source = nas palavras da fonte: { $words }

journal.window.body.empty.choice.apple = importar uma exportação do app Saúde

journal.window.body.empty.choice.garmin = conectar Garmin

journal.window.body.empty.choice.oura = conectar Oura

journal.window.body.empty.choice.strava = importar um download do Strava

journal.window.body.empty.computer = O app Saúde, o Oura e o Garmin precisam de um diário que rode em um computador.

journal.window.body.empty.lead = nada aqui ainda. importe seus treinos e outros dados do corpo:

journal.window.body.empty.workouts.import.resources = se o seu diário roda em um computador, você também pode importar uma exportação do app Saúde na página de importações, ou dados do Oura pela linha de comando desse computador. { $docs_link_start }saiba mais sobre a importação de dados do corpo{ $docs_link_end }.

journal.window.body.error.day.detail = Dia inválido

journal.window.body.error.day.invalid = não foi possível usar esse dia.

journal.window.body.error.hidden.body = O corpo precisa ser um objeto JSON

journal.window.body.error.hidden.days.empty = days precisa incluir pelo menos um dia

journal.window.body.error.hidden.days.list = days precisa ser uma lista de dias

journal.window.body.error.hidden.hidden = hidden precisa ser true ou false

journal.window.body.error.hidden.unreadable = seu diário não consegue ler quais dias você ocultou.

journal.window.body.error.hidden.unreadable.detail = não é possível ler os dias ocultos do corpo

journal.window.body.error.hidden.unsaved = não foi possível salvar essa alteração.

journal.window.body.error.invalid.request = não foi possível usar um desses valores.

journal.window.body.error.limit.integer = limit deve ser um número inteiro

journal.window.body.error.limit.minimum = limit precisa ser pelo menos 1

journal.window.body.error.month.invalid = Mês inválido

journal.window.body.error.unreadable = a visualização do corpo não conseguiu ler seu diário.

journal.window.body.error.window.bounds = A janela exige data e hora ISO válidas em from e to.

journal.window.body.error.window.order = O fim da janela precisa ser depois do início.

journal.window.body.error.window.span =
    { $quantity ->
        [one] A janela não pode passar de { $maximum_days } dia.
        [many] A janela não pode passar de { $maximum_days } de dias.
       *[other] A janela não pode passar de { $maximum_days } dias.
    }

journal.window.body.experience.continuing.generic = vivência que continua

journal.window.body.experience.continuing.named = { $experience_kind } que continua

journal.window.body.experience.fallback = vivência

journal.window.body.grid.empty = {$date}{ $slot1 }· nada aqui

journal.window.body.grid.held = {$date}{ $slot1 }· guardado em uma importação anterior

journal.window.body.grid.held.month = {$date}{ $slot1 }· em um mês guardado por uma importação anterior

journal.window.body.grid.hidden = {$date}{ $slot1 }· você ocultou este dia

journal.window.body.grid.source.all = { $date } · { $slot1 }, { $slot2 } e { $slot3 }

journal.window.body.grid.source.apple = { $date } · { $slot1 }

journal.window.body.grid.source.apple.oura = { $date } · { $slot1 } e { $slot2 }

journal.window.body.grid.source.apple.strava = { $date } · { $slot1 } e { $slot2 }

journal.window.body.grid.source.list = { $date } · { $sources }

journal.window.body.grid.source.oura = { $date } · { $slot1 }

journal.window.body.grid.source.oura.strava = { $date } · { $slot1 } e { $slot2 }

journal.window.body.grid.source.strava = { $date } · { $slot1 }

journal.window.body.hide.copy.grid.foot.striped.days.are.ones.you.hid = os dias listrados são os que você ocultou.

journal.window.body.hide.copy.hide.failed.couldn.t.hide.this.day.nothing = não foi possível ocultar este dia. nada mudou.

journal.window.body.hide.copy.hide.hide.this.day = ocultar este dia

journal.window.body.hide.copy.mark.head.you.hid.this.day.s.body = você ocultou os dados do corpo deste dia

journal.window.body.hide.copy.mark.line1.it.s.still.in.your.journal = eles continuam no seu diário e continuam ocultos quando você os importa ou sincroniza de novo.

journal.window.body.hide.copy.mark.line2.search.and.the.activities.page.leave = a busca e a página de atividades os deixam de fora, e os agentes conectados não conseguem acessá-los. uma noite que começa neste dia fica oculta junto, também depois da meia-noite.

journal.window.body.hide.copy.mark.unhide.unhide.this.day = mostrar este dia de novo

journal.window.body.hide.copy.no.answer.your.journal.didn.t.answer = seu diário não respondeu

journal.window.body.hide.copy.receipt.message.it.stays.hidden.when.you.import = eles continuam ocultos quando você os importa ou sincroniza de novo.

journal.window.body.hide.copy.receipt.no.search.search.and.connected.agents.may.still = a busca e os agentes conectados ainda podem encontrar esses dados.

journal.window.body.hide.copy.try.again.try.again = tentar novamente

journal.window.body.hide.copy.unhide.failed.couldn.t.unhide.this.day.nothing = não foi possível mostrar este dia de novo. nada mudou.

journal.window.body.hide.copy.unhide.unhide = mostrar de novo

journal.window.body.hide.copy.unreadable.your.journal.can.t.read.which = seu diário não consegue ler quais dias você ocultou, por isso todos os dias aparecem aqui, e você não pode ocultar nem mostrar de novo nenhum deles. até ele conseguir, a busca e os agentes conectados deixam de fora todos os seus dados do corpo.

journal.window.body.hide.data.from.day = ocultar os dados do corpo de { $day }

journal.window.body.hide.data.receipt = os dados do corpo de { $day } estão ocultos.

journal.window.body.hide.previous.day.carryover = o resto de uma noite ou de um treino de { $hidden_day_link }, um dia que você ocultou, também fica oculto aqui.

journal.window.body.import.again.apple.health = importe de novo a partir de uma nova exportação do app Saúde para trazer esses dados.

journal.window.body.import.again.dexcom = não há importador para o Dexcom Clarity no momento, então tudo continua como está.

journal.window.body.import.again.oura = importe de novo pela sua conta Oura para trazer esses dados.

journal.window.body.import.old.day = uma importação anterior de{ $slot1 }{$source}{ $slot2 }guarda os dados do corpo deste dia, mantidos, mas não lidos aqui.{ $slot3 }{$action}

journal.window.body.import.old.listing = {$source}{ $slot1 }de{ $slot2 }{$span}: dados guardados, mas não lidos aqui.{ $slot3 }{$action}

journal.window.body.import.old.month = uma importação anterior de{ $slot1 }{$source}{ $slot2 }guarda dados do corpo de{ $slot3 }{$month}, mantidos, mas não lidos aqui, por isso eles não aparecem nesta página.{ $slot4 }{$action}

journal.window.body.import.progress.running.days =
    { $total_quantity ->
        [one] { $done_quantity ->
            [one] ainda em andamento: { $done_days } de { $total_days } dia concluído.
            [many] ainda em andamento: { $done_days } de { $total_days } dia concluído.
           *[other] ainda em andamento: { $done_days } de { $total_days } dia concluído.
        }
        [many] { $done_quantity ->
            [one] ainda em andamento: { $done_days } de { $total_days } de dias concluído.
            [many] ainda em andamento: { $done_days } de { $total_days } de dias concluídos.
           *[other] ainda em andamento: { $done_days } de { $total_days } de dias concluídos.
        }
       *[other] { $done_quantity ->
            [one] ainda em andamento: { $done_days } de { $total_days } dias concluído.
            [many] ainda em andamento: { $done_days } de { $total_days } dias concluídos.
           *[other] ainda em andamento: { $done_days } de { $total_days } dias concluídos.
        }
    }

journal.window.body.import.progress.running.empty = ainda em andamento, sem nada salvo ainda.

journal.window.body.import.progress.running.entries =
    { $quantity ->
        [one] ainda em andamento: { $entry_count } entrada lida até agora.
        [many] ainda em andamento: { $entry_count } de entradas lidas até agora.
       *[other] ainda em andamento: { $entry_count } entradas lidas até agora.
    }

journal.window.body.import.progress.stopped.days =
    { $total_quantity ->
        [one] { $done_quantity ->
            [one] parou no meio: { $done_days } de { $total_days } dia concluído.
            [many] parou no meio: { $done_days } de { $total_days } dia concluído.
           *[other] parou no meio: { $done_days } de { $total_days } dia concluído.
        }
        [many] { $done_quantity ->
            [one] parou no meio: { $done_days } de { $total_days } de dias concluído.
            [many] parou no meio: { $done_days } de { $total_days } de dias concluídos.
           *[other] parou no meio: { $done_days } de { $total_days } de dias concluídos.
        }
       *[other] { $done_quantity ->
            [one] parou no meio: { $done_days } de { $total_days } dias concluído.
            [many] parou no meio: { $done_days } de { $total_days } dias concluídos.
           *[other] parou no meio: { $done_days } de { $total_days } dias concluídos.
        }
    }

journal.window.body.import.progress.stopped.empty = parou no meio, sem nada salvo ainda.

journal.window.body.import.progress.stopped.entries =
    { $quantity ->
        [one] parou no meio: { $entry_count } entrada lida até agora.
        [many] parou no meio: { $entry_count } de entradas lidas até agora.
       *[other] parou no meio: { $entry_count } entradas lidas até agora.
    }

journal.window.body.import.span.counted.days =
    { $quantity ->
        [one] { $first } a { $last }, { $count } dia
        [many] { $first } a { $last }, { $count } de dias
       *[other] { $first } a { $last }, { $count } dias
    }

journal.window.body.import.span.counted.months =
    { $quantity ->
        [one] { $first } a { $last } ({ $count } mês)
        [many] { $first } a { $last } ({ $count } de meses)
       *[other] { $first } a { $last } ({ $count } meses)
    }

journal.window.body.import.span.month = {$month}{ $slot1 }(por mês)

journal.window.body.import.span.unknown = um período desconhecido

journal.window.body.link.label.body.overview = visão geral do corpo →

journal.window.body.link.label.body.overview.variant2 = ← visão geral do corpo

journal.window.body.link.label.body.overview.variant3 = visão geral do corpo

journal.window.body.logged.who.by = você, em{ $slot1 }{$source}

journal.window.body.logged.who.you = você

journal.window.body.message.it.may.already.be.back.in = talvez já tenha voltado para o seu diário. recarregue para verificar.

journal.window.body.message.it.may.already.be.erased.reload = talvez já tenha sido apagado. recarregue para verificar.

journal.window.body.message.it.may.already.be.in.the = talvez já esteja na lixeira. recarregue para verificar.

journal.window.body.message.it.s.back.in.your.journal = voltou para o seu diário.

journal.window.body.message.it.s.in.the.trash.you = está na lixeira. de lá você pode tentar novamente.

journal.window.body.message.it.s.still.in.the.trash = continua na lixeira. de lá você pode tentar novamente.

journal.window.body.message.it.s.still.in.your.journal = continua no seu diário.

journal.window.body.section.heading.counts = contagens

journal.window.body.section.heading.earlier.imports.kept.but.not.read = importações anteriores, guardadas, mas não lidas aqui

journal.window.body.section.heading.every.day.held = todos os dias guardados

journal.window.body.section.heading.for.this.date = nesta data

journal.window.body.section.heading.imports = importações

journal.window.body.section.heading.logged = registros

journal.window.body.section.heading.readings = leituras

journal.window.body.section.heading.sources.held = fontes guardadas

journal.window.body.section.heading.strava = Strava

journal.window.body.sleep.stage = fase do sono{ $slot1 }{$stage}

journal.window.body.status.text.couldn.t.load.body.day = não foi possível carregar o dia do corpo

journal.window.body.status.text.couldn.t.load.your.body.data = não foi possível carregar seus dados do corpo

journal.window.body.strava.commute = deslocamento

journal.window.body.strava.distance = {$distance}{ $slot1 }km

journal.window.body.strava.duration.hours = {$hours}{ $slot1 }h

journal.window.body.strava.duration.minutes = {$minutes}{ $slot1 }min

journal.window.body.strava.duration.time = {$hours}{ $slot1 }h{ $slot2 }{$minutes}{ $slot3 }min

journal.window.body.strava.elevation = ganho de elevação{ $slot1 }{$metres}{ $slot2 }m

journal.window.body.strava.energy = {$value}{ $slot1 }kcal

journal.window.body.strava.heart = frequência cardíaca média{ $slot1 }{$average}, máx.{ $slot2 }{$maximum}{ $slot3 }bpm

journal.window.body.strava.heart.average = frequência cardíaca média{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.heart.maximum = frequência cardíaca máxima{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.manual = inserido manualmente

journal.window.body.strava.moving.hours = em movimento: { $hours } h

journal.window.body.strava.moving.minutes = em movimento: { $minutes } min

journal.window.body.strava.moving.time = em movimento: { $hours } h { $minutes } min

journal.window.body.strava.power = potência média{ $slot1 }{$average}{ $slot2 }W, ponderada{ $slot3 }{$weighted}{ $slot4 }W

journal.window.body.strava.power.average = potência média{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.power.weighted = potência ponderada{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.workout = treino

journal.window.body.title.couldn.t.erase.that.workout = não foi possível apagar esse treino

journal.window.body.title.couldn.t.move.that.to.the = não foi possível mover isso para a lixeira

journal.window.body.title.couldn.t.recover.that.workout = não foi possível recuperar esse treino

journal.window.body.title.delete.this.workout = excluir este treino?

journal.window.body.title.erase.this.workout.now = apagar este treino agora?

journal.window.body.title.moved.to.the.trash = movido para a lixeira

journal.window.body.title.workout.erased.from.your.journal = treino apagado do seu diário

journal.window.body.title.workout.recovered = treino recuperado

journal.window.body.title.your.journal.didn.t.answer = seu diário não respondeu

journal.window.body.visible.text.nothing.for.this.day = nada neste dia.

journal.window.body.visible.text.part.of.this.day.couldn.t = não foi possível ler parte deste dia.

journal.window.body.visible.text.strava = · Strava

journal.window.body.visible.text.strava.variant2 = Strava

journal.window.body.window.explanation.your.body.brought.into.your.journal = seu corpo, trazido para o seu diário.

journal.window.body.window.state.text.loading.body.data = carregando dados do corpo…

journal.window.body.window.state.text.loading.body.day = carregando o dia do corpo…

journal.window.body.workout.copy.again.importing.a.strava.download.again.brings = importar de novo um download do Strava traz este treino de volta. um dia que você oculta continua oculto quando você o importa de novo.

journal.window.body.workout.copy.back.back = voltar

journal.window.body.workout.copy.cancel.cancel = cancelar

journal.window.body.workout.copy.erase.now.erase.now = apagar agora

journal.window.body.workout.copy.move.to.trash.move.to.trash = mover para a lixeira

journal.window.body.workout.copy.open.trash.open.trash = abrir a lixeira

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and = ele sai do seu diário agora e não pode ser recuperado.

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and.variant2 = ele sai do seu diário agora e fica na lixeira; depois é apagado. você pode recuperá-lo até lá.

journal.window.body.workout.copy.recover.recover = recuperar

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from = atividades, resumos e entidades criados a partir dele em outras partes do seu diário não são apagados e ainda podem mencioná-lo.

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from.variant2 = atividades, resumos e entidades criados a partir dele em outras partes do seu diário permanecem onde estão e ainda podem mencioná-lo.

journal.window.body.workout.delete.name = excluir { $workout_name }

journal.window.body.workout.strava.additional.count =
    { $quantity ->
        [one] mais do Strava · { $count }
        [many] mais do Strava · { $count }
       *[other] mais do Strava · { $count }
    }

journal.window.body.workout.strava.figures = números do Strava: { $figures }

journal.window.import.accessible.label.notebook = caderno

journal.window.import.accessible.name.choose.file.to.upload = escolher arquivo para enviar

journal.window.import.accessible.name.close = fechar

journal.window.import.accessible.name.filter.by.month = filtrar por mês

journal.window.import.answer.yes = sim

journal.window.import.apple.export.too.large = esta exportação é maior que 4,3 { $slot1 }, o máximo que esta página envia. em vez disso, execute: { $slot2 }

journal.window.import.apple.words.cancel.cancel = cancelar

journal.window.import.apple.words.keeps.running.this.keeps.running.if.you.close = isso continua em execução se você fechar esta página. um histórico longo pode levar uma hora ou mais.

journal.window.import.apple.words.reading.reading.your.export = lendo sua exportação…

journal.window.import.body.facet.apple.ask.make.body = criar uma faceta de corpo para seus treinos, sono e outros dados do corpo?

journal.window.import.body.facet.apple.ask.named = arquivar seus treinos, sono e outros dados do corpo na faceta que você chamou de { $facet_name }?

journal.window.import.body.facet.apple.ask.unmute = sua faceta de corpo está em pausa. reativar para seus treinos, sono e outros dados do corpo?

journal.window.import.body.facet.apple.files.named = isso arquiva tudo desta exportação em { $facet_name }, inclusive o que já aparece na página de atividades. a prévia informa quantos desses podem ser movidos, no máximo.

journal.window.import.body.facet.apple.no.means = se você disser não, treinos e sono novos não aparecem na página de atividades, e agentes limitados a algumas facetas não os verão. a busca e a visualização do corpo ainda os mostram.

journal.window.import.body.facet.apple.none.hint = os treinos e o sono novos desta importação não aparecem na página de atividades, e agentes limitados a algumas facetas não os verão. a busca e a visualização do corpo ainda os mostram.

journal.window.import.body.facet.shared.answer.failed = não foi possível salvar sua resposta. tente novamente.

journal.window.import.body.facet.shared.ask.make.body = criar uma faceta de corpo para seus treinos?

journal.window.import.body.facet.shared.ask.named = arquivar seus treinos na faceta que você chamou de { $facet_name }?

journal.window.import.body.facet.shared.ask.unmute = sua faceta de corpo está em pausa. reativar para seus treinos?

journal.window.import.body.facet.shared.files.named = isso arquiva todos os treinos deste download em { $facet_name }, inclusive os que já aparecem na página de atividades. a prévia informa quantos deles seriam movidos.

journal.window.import.body.facet.shared.heading = faceta

journal.window.import.body.facet.shared.no = não

journal.window.import.body.facet.shared.no.means = se você disser não, treinos novos não aparecem na página de atividades, nenhuma pessoa ou coisa surge deles, e agentes limitados a algumas facetas não os verão. a busca e a visualização do corpo ainda os mostram.

journal.window.import.body.facet.shared.none.hint = os treinos novos desta importação não aparecem na página de atividades, nenhuma pessoa ou coisa surge deles, e agentes limitados a algumas facetas não os verão. a busca e a visualização do corpo ainda os mostram.

journal.window.import.body.facet.shared.none.option = nenhuma faceta

journal.window.import.body.facet.shared.offer.changed = a pergunta sobre a faceta mudou depois que você a viu, por isso sua resposta não foi salva. o cartão agora mostra a situação atual.

journal.window.import.body.facet.shared.this.import = faceta desta importação

journal.window.import.body.facet.shared.unanswered = responda primeiro à pergunta sobre a faceta e depois veja a prévia de novo.

journal.window.import.body.facet.shared.yes = sim

journal.window.import.body.history.busy = { $reason }{ $slot1 }quando terminar, importe a exportação de novo.

journal.window.import.body.history.carried = parou antes de terminar. a sua importação de{ $slot1 }{ $time } deu continuidade.

journal.window.import.body.history.carried.running = parou antes de terminar. a sua importação de{ $slot1 }{ $time }, que está em andamento agora, deu continuidade.

journal.window.import.body.history.followed.done = parou antes de terminar. a sua importação de{ $slot1 }{ $time }{ $slot2 }veio depois.

journal.window.import.body.history.followed.running = parou antes de terminar. a sua importação de{ $slot1 }{ $time }{ $slot2 }está em andamento agora.

journal.window.import.body.history.partly.saved.many = { $count }{ $slot1 }partes do seu diário não terminaram de ser salvas. importar de novo qualquer exportação do { $slot2 } tenta salvá-las.

journal.window.import.body.history.partly.saved.one = 1 parte do seu diário não terminou de ser salva. importar de novo qualquer exportação do { $slot1 } tenta salvá-la.

journal.window.import.body.history.partly.saved.unknown = algumas partes do seu diário não terminaram de ser salvas. importar de novo qualquer exportação do { $slot1 } tenta salvá-las.

journal.window.import.body.history.stopped.default = parou antes de terminar. importe a exportação de novo para concluir.

journal.window.import.body.history.time.label = { $day }{ $slot1 }de { $month },{ $slot2 }{ $clock }

journal.window.import.body.label.didnt.start = não começou

journal.window.import.body.label.failed = não importada

journal.window.import.body.label.partly.saved = salva em parte

journal.window.import.body.label.saved = salva

journal.window.import.body.label.stopped = parada

journal.window.import.body.phase.words.place.sorting.what.it.read = organizando o que foi lido

journal.window.import.body.phase.words.repair.checking.what.an.earlier.import.left = verificando o que uma importação anterior deixou

journal.window.import.body.phase.words.retry.trying.again.what.didn.t.save = tentando de novo o que não foi salvo

journal.window.import.body.phase.words.scan.reading.your.export = lendo sua exportação

journal.window.import.body.phase.words.write.saving = salvando

journal.window.import.body.status.reason.busy = outra importação do { $slot1 } estava em andamento, por isso esta não começou.

journal.window.import.body.status.reason.disk.full = o disco do computador onde seu diário é executado encheu antes de terminar.

journal.window.import.body.status.reason.export.incomplete = esta exportação parece incompleta, por isso nada dela foi salvo. exporte-a de novo pelo { $slot1 } e importe a nova cópia.

journal.window.import.body.status.reason.export.too.large = esta exportação, descompactada, passa de 68,7 { $slot1 }, o máximo que uma importação lê.

journal.window.import.body.status.reason.export.unreadable = não foi possível ler esta exportação. exporte-a de novo pelo { $slot1 } e importe a nova cópia.

journal.window.import.body.status.reason.facet = a faceta escolhida para ela está em pausa ou não existe mais, por isso nada foi importado.

journal.window.import.body.status.reason.go.ahead = ela não teve a sua autorização, por isso nada foi importado.

journal.window.import.body.status.reason.no.room = não havia espaço no computador onde seu diário é executado para iniciá-la, por isso nada foi importado. libere espaço e importe a exportação de novo.

journal.window.import.body.status.reason.not.started = ela não começou, por isso nada foi importado.

journal.window.import.body.status.reason.not.this.import = esta importação não contém essa exportação, por isso nada foi importado.

journal.window.import.body.status.reason.other = ela parou antes de terminar.

journal.window.import.body.status.reason.permission = o diário não teve permissão para abrir a exportação.

journal.window.import.body.status.reason.preview.again = a faceta, o fuso horário ou a exportação mudaram depois da prévia, por isso nada foi importado. importe a exportação de novo pelo cartão do { $slot1 }.

journal.window.import.body.status.reason.whole.export = uma importação do { $slot1 } sempre lê a exportação inteira, por isso nada foi importado.

journal.window.import.body.status.reason.windows.not.saving = muitas partes seguidas do seu diário não puderam ser salvas, por isso ela parou.

journal.window.import.body.status.stop.disk = { $reason }{ $slot1 }libere espaço e importe a exportação de novo.

journal.window.import.body.status.stop.resume = { $reason }{ $slot1 }importe a exportação de novo para concluir.

journal.window.import.body.status.upload.limit.mac = esta exportação é maior que 4,3 { $slot1 }, o máximo que esta página envia. em vez disso, no menu journal do app do diário, escolha abrir o terminal de administrador e execute: { $slot2 }

journal.window.import.body.status.upload.limit.other = esta exportação é maior que 4,3 { $slot1 }, o máximo que esta página envia. em vez disso, execute num terminal do computador onde seu diário é executado: { $slot2 }

journal.window.import.bulk.keep.file = guardar uma cópia deste arquivo

journal.window.import.bulk.keep.zip = guardar uma cópia do { $slot1 } inteiro

journal.window.import.bulk.paused = o processamento de dias mais antigos está em pausa. esses dias vão aguardar até você retomar.

journal.window.import.bulk.thoughts.zero = 0 pensamento

journal.window.import.button.label.check.status = verificar o estado

journal.window.import.button.label.choose.folder = escolher pasta

journal.window.import.button.label.next = avançar

journal.window.import.button.label.prev = anterior

journal.window.import.button.label.preview.import = ver prévia da importação

journal.window.import.button.label.validate = validar

journal.window.import.catalog.empty = nenhum importador corresponde a "{ $query }".

journal.window.import.catalog.facets.aria = filtrar importadores por categoria

journal.window.import.catalog.heading = importar de um app ou de uma exportação

journal.window.import.catalog.reset = mostrar todos os importadores

journal.window.import.catalog.search.aria = buscar importadores

journal.window.import.catalog.search.clear = limpar a busca

journal.window.import.catalog.search.placeholder = buscar apps ou formatos…

journal.window.import.column.heading.entries = entradas

journal.window.import.column.heading.file = arquivo

journal.window.import.column.heading.imported.at = importado em

journal.window.import.column.heading.imported.to = importado para

journal.window.import.column.heading.source = fonte

journal.window.import.column.heading.status = estado

journal.window.import.consent.import.removal.erasenow.erase.now = apagar agora

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and = as entidades detectadas também a descartam, e quaisquer amostras de voz dela saem das suas vozes conhecidas. as entidades de que você cuida permanecem, e o que o seu diário escreveu sobre elas ainda pode mencionar a importação.

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and.variant2 = as entidades detectadas também a descartam, e quaisquer amostras de voz dela saem das suas vozes conhecidas. as entidades de que você cuida não são apagadas, e o que o seu diário escreveu sobre elas ainda pode mencionar a importação.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and = as entidades detectadas também as descartam, e quaisquer amostras de voz delas saem das suas vozes conhecidas. as entidades de que você cuida permanecem, e o que o seu diário escreveu sobre elas ainda pode mencionar as importações.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and.variant2 = as entidades detectadas também as descartam, e quaisquer amostras de voz delas saem das suas vozes conhecidas. as entidades de que você cuida não são apagadas, e o que o seu diário escreveu sobre elas ainda pode mencionar as importações.

journal.window.import.consent.import.removal.lead.this.erases.the.import.s.own = isto apaga, da própria importação:

journal.window.import.consent.import.removal.lead.this.moves.the.import.s.own = isto move, da própria importação:

journal.window.import.consent.import.removal.movetotrash.move.to.trash = mover para a lixeira

journal.window.import.consent.import.removal.ownmany.this.erases.each.import.s.own = isto apaga os segmentos de cada importação, qualquer arquivo original que ela tenha guardado e a linha dela no seu histórico de importações.

journal.window.import.consent.import.removal.ownmany.this.moves.each.import.s.own = isto move os segmentos de cada importação, qualquer arquivo original que ela tenha guardado e a linha dela no seu histórico de importações.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and = ela sai do seu diário agora e não pode ser recuperada.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and.variant2 = ela sai do seu diário agora e fica na lixeira; depois é apagada. você pode recuperá-la até lá.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and = elas saem do seu diário agora e não podem ser recuperadas.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and.variant2 = elas saem do seu diário agora e ficam na lixeira; depois são apagadas. você pode recuperar cada uma até lá.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in = parte do que elas trouxeram pode permanecer, porque uma importação anterior no seu diário trouxe primeiro. vai embora junto com essa importação.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in.variant2 = parte do que elas trouxeram pode permanecer e não ser apagada, porque uma importação anterior no seu diário trouxe primeiro. vai embora junto com essa importação.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in = parte do que ela trouxe pode permanecer, porque uma importação anterior no seu diário trouxe primeiro. vai embora junto com essa importação.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in.variant2 = parte do que ela trouxe pode permanecer e não ser apagada, porque uma importação anterior no seu diário trouxe primeiro. vai embora junto com essa importação.

journal.window.import.consent.import.removal.stays.activities.made.from.it.drop.it = as atividades criadas a partir dela a descartam agora, e os textos gerados dos dias e semanas dela saem da busca. depois o seu diário os escreve de novo com o que restou, usando o pensamento que você escolheu.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from = atividades, resumos e entidades criados a partir dela em outras partes do seu diário não são apagados e ainda podem mencioná-la.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from.variant2 = atividades, resumos e entidades criados a partir dela em outras partes do seu diário permanecem onde estão e ainda podem mencioná-la.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from = atividades, resumos e entidades criados a partir delas em outras partes do seu diário não são apagados e ainda podem mencioná-las.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from.variant2 = atividades, resumos e entidades criados a partir delas em outras partes do seu diário permanecem onde estão e ainda podem mencioná-las.

journal.window.import.consent.import.removal.staysmany.activities.made.from.them.drop.them = as atividades criadas a partir delas as descartam agora, e os textos gerados dos dias e semanas delas saem da busca. depois o seu diário os escreve de novo com o que restou, usando o pensamento que você escolheu.

journal.window.import.consent.import.removal.title.delete.this.import = excluir esta importação?

journal.window.import.consent.import.removal.title.erase.this.import.now = apagar esta importação agora?

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.and = tudo o que ela trouxe permanece e não é apagado, porque uma importação anterior no seu diário trouxe primeiro. vai embora junto com essa importação.

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.because = tudo o que ela trouxe permanece, porque uma importação anterior no seu diário trouxe primeiro. vai embora junto com essa importação.

journal.window.import.consent.removal.again.apple.health.erase = cada exportação do app Saúde contém todo o seu histórico, por isso importar uma de novo traz de volta o que isto apaga.

journal.window.import.consent.removal.again.apple.health.move = cada exportação do app Saúde contém todo o seu histórico, por isso importar uma de novo traz de volta o que isto exclui.

journal.window.import.consent.removal.again.oura.erase = uma sincronização do Oura deixa de fora o que isto apaga. uma que você pedir para os dias que ela abrangeu traz tudo de volta.

journal.window.import.consent.removal.again.oura.move = uma sincronização do Oura deixa de fora o que isto exclui. uma que você pedir para os dias que ela abrangeu traz tudo de volta.

journal.window.import.consent.removal.again.strava.erase = importar de novo um download do Strava traz de volta os treinos que isto apaga.

journal.window.import.consent.removal.again.strava.move = importar de novo um download do Strava traz de volta os treinos que isto exclui.

journal.window.import.consent.removal.multiple.erase =
    { $quantity ->
        [one] apagar { $import_count } importação agora?
        [many] apagar { $import_count } de importações agora?
       *[other] apagar { $import_count } importações agora?
    }

journal.window.import.consent.removal.multiple.move =
    { $quantity ->
        [one] excluir { $import_count } importação?
        [many] excluir { $import_count } de importações?
       *[other] excluir { $import_count } importações?
    }

journal.window.import.consent.removal.storage.total = tamanho total: { $storage }

journal.window.import.content.fallback.activity.numbered = Atividade { $number }

journal.window.import.content.fallback.audio = Importação de áudio

journal.window.import.content.fallback.conversation.numbered = Conversa { $number }

journal.window.import.content.fallback.conversation.segment = Segmento de conversa

journal.window.import.content.fallback.event.untitled = Evento sem título

journal.window.import.content.fallback.image = Importação de imagem

journal.window.import.content.fallback.note = Nota

journal.window.import.content.month.heading.count =
    { $quantity ->
        [one] { $month } de { $year }, { $count } item
        [many] { $month } de { $year }, { $count } de itens
       *[other] { $month } de { $year }, { $count } itens
    }

journal.window.import.content.speaker.assistant = Assistente

journal.window.import.content.speaker.human = Pessoa

journal.window.import.content.speaker.unknown = Desconhecido

journal.window.import.content.speaker.you = Você

journal.window.import.content.type.audio = áudio

journal.window.import.content.type.conversation = conversa

journal.window.import.content.type.document = documento

journal.window.import.content.type.event = evento

journal.window.import.content.type.highlight.group = destaques

journal.window.import.content.type.image = imagem

journal.window.import.content.type.note = nota

journal.window.import.content.type.pdf = pdf

journal.window.import.day.one.conflicts = entradas com versões conflitantes

journal.window.import.day.one.damaged = anexos que não puderam ser lidos

journal.window.import.day.one.files = seu diário não conseguiu ler os arquivos deste { $slot2 }. tente uma nova exportação do { $slot1 }.

journal.window.import.day.one.future = entradas com data depois de hoje

journal.window.import.day.one.identity = entradas sem ID do { $slot1 }

journal.window.import.day.one.invalid = seu diário não conseguiu ler as entradas desta exportação. tente uma nova exportação do { $slot1 }.

journal.window.import.day.one.matched = entradas que já estão no seu diário

journal.window.import.day.one.missing = anexos que faltam na exportação

journal.window.import.day.one.removed = entradas que você removeu antes

journal.window.import.day.one.saved = seu diário não conseguiu identificar onde tinha salvo uma entrada do { $slot1 }.

journal.window.import.day.one.size = esta exportação é grande demais para ler. tente uma exportação menor do { $slot1 }.

journal.window.import.day.one.unlinked = arquivos sem entrada correspondente

journal.window.import.day.one.unplaced = entradas sem uma data utilizável

journal.window.import.day.one.unsupported = anexos em um formato que seu diário não consegue ler

journal.window.import.day.one.verify = seu diário não conseguiu verificar um anexo desta exportação.

journal.window.import.day.one.version = seu diário consegue ler exportações { $slot2 } do { $slot1 } na versão de formato 1.0.

journal.window.import.daylio.added =
    { $count ->
        [one] { $count } entrada adicionada.
        [many] { $count } de entradas adicionadas.
       *[other] { $count } entradas adicionadas.
    }

journal.window.import.daylio.choice.add = adicionar { $sample } como uma entrada própria

journal.window.import.daylio.choice.edit = atualizar { $sample } com esta entrada do Daylio

journal.window.import.daylio.choice.include = importar { $sample }

journal.window.import.daylio.choice.keep = manter a entrada que já está no seu diário para { $sample }

journal.window.import.daylio.choice.keep.on = manter esta entrada em { $when }

journal.window.import.daylio.choice.move.to = mover esta entrada para { $when }

journal.window.import.daylio.choice.omit = deixar { $sample } de fora

journal.window.import.daylio.choice.replace = mover { $sample } para o horário mostrado nesta prévia.

journal.window.import.daylio.conflict = esses dias mudaram. nada foi gravado.

journal.window.import.daylio.days =
    { $count ->
        [one] { $count } dia.
        [many] { $count } de dias.
       *[other] { $count } dias.
    }

journal.window.import.daylio.edited =
    { $count ->
        [one] { $count } entrada atualizada.
        [many] { $count } de entradas atualizadas.
       *[other] { $count } entradas atualizadas.
    }

journal.window.import.daylio.fold.ask = { $when } aconteceu duas vezes. qual das duas vezes você quis dizer?

journal.window.import.daylio.fold.earlier = a primeira

journal.window.import.daylio.fold.later = a segunda

journal.window.import.daylio.interrupted = a importação parou antes de terminar. o arquivo continua aqui para tentar novamente.

journal.window.import.daylio.kept = o arquivo original continua no seu diário.

journal.window.import.daylio.moved =
    { $count ->
        [one] { $count } entrada movida.
        [many] { $count } de entradas movidas.
       *[other] { $count } entradas movidas.
    }

journal.window.import.daylio.page = página

journal.window.import.daylio.review.add =
    { $count ->
        [one] { $count } entrada a adicionar.
        [many] { $count } de entradas a adicionar.
       *[other] { $count } entradas a adicionar.
    }

journal.window.import.daylio.review.move =
    { $count ->
        [one] { $count } entrada a mover.
        [many] { $count } de entradas a mover.
       *[other] { $count } entradas a mover.
    }

journal.window.import.daylio.review.omit =
    { $count ->
        [one] { $count } entrada a deixar de fora.
        [many] { $count } de entradas a deixar de fora.
       *[other] { $count } entradas a deixar de fora.
    }

journal.window.import.daylio.review.update =
    { $count ->
        [one] { $count } entrada a atualizar.
        [many] { $count } de entradas a atualizar.
       *[other] { $count } entradas a atualizar.
    }

journal.window.import.daylio.row.date = não foi possível ler a data da entrada { $record }.

journal.window.import.daylio.row.fields = a entrada { $record } tem um número de colunas diferente do cabeçalho do CSV.

journal.window.import.daylio.row.gap = os relógios pularam o horário da entrada { $record } no fuso horário selecionado.

journal.window.import.daylio.row.time = não foi possível ler o horário da entrada { $record }.

journal.window.import.daylio.selection = uma das suas escolhas de importação não está mais disponível. revise suas escolhas e tente novamente.

journal.window.import.daylio.skipped =
    { $count ->
        [one] { $count } entrada deixada de fora.
        [many] { $count } de entradas deixadas de fora.
       *[other] { $count } entradas deixadas de fora.
    }

journal.window.import.daylio.stale = esta prévia não corresponde mais ao seu diário. revise a importação de novo.

journal.window.import.daylio.unchanged = nenhuma entrada nova foi adicionada.

journal.window.import.daylio.zone = fuso horário

journal.window.import.daylio.zone.unknown = o fuso horário { $zone } não é reconhecido.

journal.window.import.detail.content.attendees =
    { $quantity ->
        [one] { $count } participante
        [many] { $count } de participantes
       *[other] { $count } participantes
    }

journal.window.import.detail.content.duration.minutes = { $minutes } min

journal.window.import.detail.content.highlights =
    { $quantity ->
        [one] { $count } destaque
        [many] { $count } de destaques
       *[other] { $count } destaques
    }

journal.window.import.detail.content.messages =
    { $quantity ->
        [one] { $count } mensagem
        [many] { $count } de mensagens
       *[other] { $count } mensagens
    }

journal.window.import.detail.content.summary.count =
    { $quantity ->
        [one] { $source_name }, { $count } item
        [many] { $source_name }, { $count } de itens
       *[other] { $source_name }, { $count } itens
    }

journal.window.import.detail.count.entities =
    { $quantity ->
        [one] { $count } entidade
        [many] { $count } de entidades
       *[other] { $count } entidades
    }

journal.window.import.detail.count.entries =
    { $quantity ->
        [one] { $count } entrada
        [many] { $count } de entradas
       *[other] { $count } entradas
    }

journal.window.import.detail.count.files =
    { $quantity ->
        [one] { $count } arquivo
        [many] { $count } de arquivos
       *[other] { $count } arquivos
    }

journal.window.import.detail.duration.completed.day =
    { $quantity ->
        [one] concluída em { $count } dia
        [many] concluída em { $count } de dias
       *[other] concluída em { $count } dias
    }

journal.window.import.detail.duration.completed.hour =
    { $quantity ->
        [one] concluída em { $count } hora
        [many] concluída em { $count } de horas
       *[other] concluída em { $count } horas
    }

journal.window.import.detail.duration.completed.minute =
    { $quantity ->
        [one] concluída em { $count } minuto
        [many] concluída em { $count } de minutos
       *[other] concluída em { $count } minutos
    }

journal.window.import.detail.duration.completed.short = concluída em menos de um minuto

journal.window.import.detail.duration.elapsed.day =
    { $quantity ->
        [one] { $count } dia
        [many] { $count } de dias
       *[other] { $count } dias
    }

journal.window.import.detail.duration.elapsed.hour =
    { $quantity ->
        [one] { $count } hora
        [many] { $count } de horas
       *[other] { $count } horas
    }

journal.window.import.detail.duration.elapsed.minute =
    { $quantity ->
        [one] { $count } minuto
        [many] { $count } de minutos
       *[other] { $count } minutos
    }

journal.window.import.detail.duration.elapsed.short = menos de um minuto

journal.window.import.detail.failed.lead.detect = esta importação falhou ao verificar o arquivo.

journal.window.import.detail.failed.lead.execution = esta importação falhou ao processar o arquivo.

journal.window.import.detail.failed.lead.generic = esta importação falhou durante o processamento.

journal.window.import.detail.failed.lead.publication = esta importação falhou ao salvar no seu diário.

journal.window.import.detail.failed.lead.timeout = esta importação atingiu o tempo limite antes de terminar.

journal.window.import.detail.heading.timestamp = importação: { $date } · { $clock_time }

journal.window.import.detail.merge.body.days.hidden =
    { $quantity ->
        [one] { $count } dia de dados do corpo estava oculto no arquivo compactado, por isso também está oculto neste diário.
        [many] { $count } de dias de dados do corpo estavam ocultos no arquivo compactado, por isso também estão ocultos neste diário.
       *[other] { $count } dias de dados do corpo estavam ocultos no arquivo compactado, por isso também estão ocultos neste diário.
    }

journal.window.import.detail.merge.clock.hours =
    { $quantity ->
        [one] { $count } hora de { $source } pode aparecer no horário errado: ela foi salva em um fuso horário diferente daquele que este diário guarda para { $source }.
        [many] { $count } de horas de { $source } podem aparecer no horário errado: elas foram salvas em um fuso horário diferente daquele que este diário guarda para { $source }.
       *[other] { $count } horas de { $source } podem aparecer no horário errado: elas foram salvas em um fuso horário diferente daquele que este diário guarda para { $source }.
    }

journal.window.import.detail.merge.clock.under.hour = menos de uma hora de { $source } pode aparecer no horário errado: ela foi salva em um fuso horário diferente daquele que este diário guarda para { $source }.

journal.window.import.detail.merge.copied =
    { $quantity ->
        [one] cópia: { $count }
        [many] cópias: { $count }
       *[other] cópias: { $count }
    }

journal.window.import.detail.merge.errored =
    { $quantity ->
        [one] { $count } com erro
        [many] { $count } com erro
       *[other] { $count } com erro
    }

journal.window.import.detail.merge.links.left.out =
    { $quantity ->
        [one] { $count } associação de entidade deixada de fora
        [many] { $count } de associações de entidade deixadas de fora
       *[other] { $count } associações de entidade deixadas de fora
    }

journal.window.import.detail.merge.owner.collision = este diário é de { $journal_owner }, e o diário importado marca { $archive_owner } como titular. a titularidade deste diário não mudou; a outra pessoa entrou como uma entidade comum.

journal.window.import.detail.merge.owner.collision.staged = este diário pertence a { $journal_owner }, e o diário importado marca { $archive_owner } como titular. a titularidade deste diário não mudou; os detalhes da outra pessoa ficaram retidos e não foram adicionados.

journal.window.import.detail.merge.skipped =
    { $quantity ->
        [one] { $count } ignorado
        [many] { $count } ignorados
       *[other] { $count } ignorados
    }

journal.window.import.detail.merge.staged = { $quantity ->
    [one] { $count } retida, não adicionada
    [many] { $count } retidas, não adicionadas
   *[other] { $count } retidas, não adicionadas
    }

journal.window.import.detail.merge.staged.omitted = { $quantity ->
    [one] mais { $count } retida
    [many] mais { $count } retidas
   *[other] mais { $count } retidas
    }

journal.window.import.detail.outcome.next.check.before.reimport = antes de importar este arquivo de novo, confira no seu diário se já há algo dele lá.

journal.window.import.detail.outcome.next.detect = confira se o arquivo abre normalmente e está em um formato aceito; depois tente importá-lo de novo.

journal.window.import.detail.outcome.next.execution = confira se o arquivo abre normalmente e está em um formato aceito, e verifique seu diário antes de importá-lo de novo.

journal.window.import.detail.outcome.next.failed.generic = verifique o arquivo e o seu diário e depois tente importá-lo de novo.

journal.window.import.detail.outcome.next.interrupted = seu diário pode ter reiniciado enquanto esta importação estava em andamento. antes de importar o arquivo de novo, confira se já há algo dele no diário.

journal.window.import.detail.outcome.next.publication.failed = confira se o seu diário tem espaço livre e, antes de importar o arquivo de novo, verifique se já há algo dele lá.

journal.window.import.detail.outcome.next.reload.or.check = recarregue esta página ou confira no seu diário se já há algo deste arquivo lá.

journal.window.import.detail.outcome.next.timeout = antes de tentar novamente, confira no seu diário se já há algo deste arquivo lá.

journal.window.import.detail.preview.other.units = { $count } { $unit }

journal.window.import.detail.preview.pages.unavailable =
    { $quantity ->
        [one] { $count } página não pôde ser extraída
        [many] { $count } de páginas não puderam ser extraídas
       *[other] { $count } páginas não puderam ser extraídas
    }

journal.window.import.detail.preview.recordings =
    { $recording_quantity ->
        [one] { $day_quantity ->
            [one] { $recordings } segmento em { $days } dia
            [many] { $recordings } segmento em { $days } de dias
           *[other] { $recordings } segmento em { $days } dias
        }
        [many] { $day_quantity ->
            [one] { $recordings } de segmentos em { $days } dia
            [many] { $recordings } de segmentos em { $days } de dias
           *[other] { $recordings } de segmentos em { $days } dias
        }
       *[other] { $day_quantity ->
            [one] { $recordings } segmentos em { $days } dia
            [many] { $recordings } segmentos em { $days } de dias
           *[other] { $recordings } segmentos em { $days } dias
        }
    }

journal.window.import.detail.provenance.importer = importador { $source_type }

journal.window.import.detail.provenance.processed = processada em { $finished_at }

journal.window.import.detail.unavailable.lead.storage = seu diário não conseguiu verificar o estado salvo desta importação.

journal.window.import.detail.unconfirmed.lead.finalization = seu diário não conseguiu confirmar que esta importação terminou.

journal.window.import.detail.unconfirmed.lead.interrupted = esta importação foi interrompida antes de terminar.

journal.window.import.detail.unconfirmed.lead.publication = seu diário não conseguiu confirmar que esta importação terminou de salvar.

journal.window.import.detail.unconfirmed.lead.timeout = esta importação atingiu o tempo limite antes que seu diário pudesse confirmar que ela terminou.

journal.window.import.drop.already.imported = já está no seu diário.

journal.window.import.drop.analyzing = verificando { $filename }…

journal.window.import.drop.aria = solte arquivos para importar

journal.window.import.drop.choose = escolher arquivos…

journal.window.import.drop.clear = limpar

journal.window.import.drop.confirm.cta = confirmar detalhes

journal.window.import.drop.continue.cta = continuar com { $source }

journal.window.import.drop.error.generic = não foi possível ler este arquivo. tente novamente.

journal.window.import.drop.fallback = { $source } · { $filename }

journal.window.import.drop.heading = solte arquivos aqui

journal.window.import.drop.open.existing = abrir importação existente

journal.window.import.drop.override.error = não foi possível trocar de importador. tente novamente.

journal.window.import.drop.override.label = importador errado?

journal.window.import.drop.override.saving = trocando de importador…

journal.window.import.drop.paste = colar texto

journal.window.import.drop.recognized = reconhecido como { $source } · { $filename }

journal.window.import.drop.review.cta = revisar antes de importar

journal.window.import.drop.subtitle = Day One, Google Takeout, ChatGPT, PDF, áudio ou imagens. seu diário descobre o que é.

journal.window.import.drop.sync.prompt.ics.body = você pode trazer eventos de calendário continuamente pelo app solstone no iphone, ipad ou android, ou importar este arquivo uma única vez.

journal.window.import.drop.sync.prompt.ics.heading = trazer eventos de calendário continuamente ou importar este arquivo uma única vez?

journal.window.import.drop.sync.prompt.ics.once = importar este arquivo uma vez

journal.window.import.drop.sync.prompt.ics.sync = ver o calendário em fontes

journal.window.import.field.label.context = contexto

journal.window.import.field.label.date = data

journal.window.import.field.label.keep.originals = manter originais

journal.window.import.field.label.manifest.filename = nome do arquivo de manifesto

journal.window.import.field.label.source = fonte

journal.window.import.field.label.time.zone.in.recording.filenames = fuso horário nos nomes dos arquivos de gravação

journal.window.import.field.placeholder.e.g.paste.from.notes.app = ex.: colado do app de notas

journal.window.import.field.placeholder.e.g.rae.lunch.with.joe = ex.: rae, almoço com joe

journal.window.import.field.placeholder.e.g.weekly.planning = ex.: planejamento semanal

journal.window.import.field.placeholder.paste.text.here = cole o texto aqui…

journal.window.import.field.placeholder.search.items = buscar itens…

journal.window.import.guide.apple.health.line1 = obtenha sua exportação do { $slot1 }

journal.window.import.guide.apple.health.line11 = antes de importar

journal.window.import.guide.apple.health.line13 = esta importação lê treinos, sono, tempo de atenção plena, frequência cardíaca e outras leituras, totais diários como passos e distância, e entradas registradas como alimentação e sintomas. todo o restante da exportação fica de fora, e o resumo cita os outros tipos de registro que foram ignorados. o que é lido fica na pasta do seu diário, portanto vai para onde essa pasta for copiada, e o backup criptografado, se você o usar, inclui isso. a exportação em si não é guardada depois da importação.

journal.window.import.guide.apple.health.line15 = importar a mesma exportação de novo traz de volta apenas o que você excluiu, e uma exportação mais nova também adiciona o que há de novo. um dia que você ocultou na visualização do corpo continua oculto.

journal.window.import.guide.apple.health.line6 = envie o { $slot1 } para o dispositivo que você vai usar no envio. { $slot2 } para um mac, ou salvar em Arquivos e copiar, os dois funcionam

journal.window.import.guide.apple.health.line7 = envie aqui

journal.window.import.guide.apple.health.line9 = se a exportação terminar quase na hora e o arquivo for minúsculo, não funcionou. exporte de novo.

journal.window.import.guide.apple.journal.line1 = obtenha sua exportação do { $slot1 }

journal.window.import.guide.apple.journal.line11 = importar a mesma exportação de novo ignora as entradas, fotos e gravações que já estão aqui, e uma exportação mais nova adiciona o que mudou ou é novo. a exportação em si não é guardada depois da importação.

journal.window.import.guide.apple.journal.line5 = compacte a pasta { $slot1 } em um .zip para enviar aqui, ou importe a pasta pelo app solstone no seu iphone, ipad ou mac.

journal.window.import.guide.apple.journal.line7 = antes de importar

journal.window.import.guide.apple.journal.line9 = esta importação lê suas entradas, perguntas, humores, lugares, cartões de treino, fotos e gravações de voz. as gravações de voz são transcritas em segundo plano. para incluir fotos HEIC, importe a pasta pelo app solstone no seu iphone, ipad ou mac, que as converte para JPEG antes de entrarem no seu diário. enviar um .zip direto ignora as fotos HEIC e informa quantas ficaram de fora.

journal.window.import.guide.chatgpt.line1 = exporte seu histórico do { $slot1 }

journal.window.import.guide.chatgpt.line3 = abra o [{ $slot1 }]({ $slot2 })

journal.window.import.guide.chatgpt.line4 = clique no ícone do seu perfil no canto inferior esquerdo

journal.window.import.guide.chatgpt.line5 = selecione { $slot1 }

journal.window.import.guide.chatgpt.line6 = vá até { $slot1 }

journal.window.import.guide.chatgpt.line7 = clique em { $slot1 }

journal.window.import.guide.chatgpt.line8 = você vai receber um e-mail com um link de download. isso pode levar alguns minutos

journal.window.import.guide.chatgpt.line9 = baixe o arquivo { $slot1 } do e-mail

journal.window.import.guide.claude.line1 = exporte seu histórico do { $slot1 }

journal.window.import.guide.claude.line3 = abra o [{ $slot1 }]({ $slot2 })

journal.window.import.guide.claude.line4 = clique no ícone do seu perfil no canto inferior esquerdo

journal.window.import.guide.claude.line5 = selecione { $slot1 }

journal.window.import.guide.claude.line6 = selecione { $slot1 } na barra lateral e depois role até a seção { $slot2 }

journal.window.import.guide.claude.line7 = clique em { $slot1 }

journal.window.import.guide.claude.line8 = você vai receber um e-mail com um link de download

journal.window.import.guide.claude.line9 = baixe o arquivo { $slot1 } do e-mail

journal.window.import.guide.day.one.copy = guardar o original salva o { $slot1 } inteiro, inclusive entradas fora das datas que você escolher.

journal.window.import.guide.day.one.export = no { $slot1 }, exporte seu diário como { $slot2 } e inclua a mídia que quiser importar. mantenha a exportação compactada.

journal.window.import.guide.day.one.review = depois que seu diário verificar o { $slot1 }, escolha um intervalo de datas para ver quantos dias a importação vai mudar.

journal.window.import.guide.daylio.export = no { $slot1 }, abra { $slot2 }, depois { $slot3 } e escolha { $slot4 }.

journal.window.import.guide.daylio.media = as fotos e os memorandos de voz ficam no { $slot1 }. o { $slot2 } inclui suas entradas como texto.

journal.window.import.guide.daylio.share = compartilhe o arquivo com o app solstone ou escolha-o aqui.

journal.window.import.guide.daylio.title = obtenha sua exportação do { $slot1 }

journal.window.import.guide.facebook.download = o { $slot1 } avisa quando seus arquivos ficam prontos. baixe-os logo, porque os links expiram.

journal.window.import.guide.facebook.encrypted = as conversas do { $slot1 } com criptografia de ponta a ponta vêm em um download separado. esta importação não pode trazer esse { $slot2 }.

journal.window.import.guide.facebook.format = escolha { $slot1 } como formato e todo o período como intervalo de datas. eles podem estar definidos com outro valor.

journal.window.import.guide.facebook.left = seu diário guarda cópias pequenas das imagens das suas publicações e dos seus álbuns, e das que estão nas suas conversas se você quiser. esta importação não traz vídeos, mensagens de voz do { $slot1 } nem imagens em tamanho original.

journal.window.import.guide.facebook.open = no { $slot1 }, abra as configurações e procure a opção de exportar suas informações. escolha exportar para o seu dispositivo.

journal.window.import.guide.facebook.several = se você receber mais de um { $slot1 }, comece pelo que tem suas publicações ou conversas. você pode adicionar a ele os que só têm imagens e vídeos antes de iniciar a importação.

journal.window.import.guide.facebook.sign.in = seu diário não guarda o { $slot1 } depois da importação. o que você baixou pode conter um acesso salvo ao { $slot2 }, então exclua-o quando terminar.

journal.window.import.guide.gemini.line1 = exporte seu histórico do { $slot1 }

journal.window.import.guide.gemini.line10 = baixe o arquivo { $slot1 } quando estiver pronto

journal.window.import.guide.gemini.line3 = acesse o [{ $slot1 }]({ $slot2 })

journal.window.import.guide.gemini.line4 = clique em { $slot1 }

journal.window.import.guide.gemini.line5 = role para baixo e selecione apenas { $slot1 }

journal.window.import.guide.gemini.line6 = clique em { $slot1 } e depois desmarque tudo, exceto { $slot2 }

journal.window.import.guide.gemini.line7 = clique em { $slot1 }, role para baixo e clique em { $slot2 }

journal.window.import.guide.gemini.line8 = escolha { $slot1 }, o tipo de arquivo { $slot2 } e o tamanho que preferir

journal.window.import.guide.gemini.line9 = clique em { $slot1 }. isso pode levar de minutos a horas, dependendo do seu histórico

journal.window.import.guide.ics.line1 = { $slot1 }

journal.window.import.guide.ics.line10 = selecione na barra lateral o calendário que você quer exportar

journal.window.import.guide.ics.line11 = vá até { $slot1 }

journal.window.import.guide.ics.line12 = salve o arquivo { $slot1 }

journal.window.import.guide.ics.line13 = envie aqui

journal.window.import.guide.ics.line15 = { $slot1 }

journal.window.import.guide.ics.line17 = abra o [Calendário do { $slot1 }]({ $slot2 })

journal.window.import.guide.ics.line18 = vá até { $slot1 }

journal.window.import.guide.ics.line19 = selecione { $slot1 }

journal.window.import.guide.ics.line20 = em { $slot1 }, selecione o calendário e escolha { $slot2 }

journal.window.import.guide.ics.line21 = clique no link { $slot1 } para baixar

journal.window.import.guide.ics.line22 = envie o arquivo { $slot1 } aqui

journal.window.import.guide.ics.line3 = abra as [configurações do { $slot1 }]({ $slot2 })

journal.window.import.guide.ics.line4 = clique em { $slot1 }. isso baixa um arquivo { $slot2 } com arquivos { $slot3 } para cada calendário

journal.window.import.guide.ics.line5 = envie o arquivo { $slot1 } aqui

journal.window.import.guide.ics.line7 = { $slot1 }

journal.window.import.guide.ics.line9 = abra o app { $slot1 } no seu Mac

journal.window.import.guide.journal.archive.line1 = mover um diário

journal.window.import.guide.journal.archive.line3 = no diário que você quer mover, abra a tela de importação dele.

journal.window.import.guide.journal.archive.line4 = escolha { $slot1 } e selecione { $slot2 }.

journal.window.import.guide.journal.archive.line5 = traga o { $slot1 } baixado para este diário.

journal.window.import.guide.journal.archive.line6 = envie o { $slot1 } aqui, selecione { $slot2 } para verificar os dias que ele contém e depois selecione { $slot3 } para mesclá-lo.

journal.window.import.guide.journal.archive.line8 = se o outro diário estiver em outra máquina, baixe primeiro o { $slot1 } dele pela tela de importação daquele diário e depois envie-o aqui.

journal.window.import.guide.journal.archive.v2.heading = mesclar a exportação de outro diário

journal.window.import.guide.journal.archive.v2.intro = mesclar adiciona conteúdo a este diário; não é possível reverter nada.

journal.window.import.guide.journal.archive.v2.note = o .zip é uma cópia legível do seu diário. remova-o dos seus downloads quando a mesclagem terminar.

journal.window.import.guide.journal.archive.v2.step1 = no outro diário, abra exportar para preparar uma cópia .zip completa.

journal.window.import.guide.journal.archive.v2.step2 = traga esse arquivo .zip para este computador e envie-o abaixo.

journal.window.import.guide.journal.archive.v2.step3 = selecione prévia para verificar o que ele contém e depois confirme para mesclá-lo neste diário.

journal.window.import.guide.linkedin.also = esta importação também traz seus artigos, recomendações e perfil, e as conversas em que você escreveu.

journal.window.import.guide.linkedin.choose = escolha o arquivo de dados maior e depois solicite-o. as opções menores deixam de fora suas publicações, comentários e reações.

journal.window.import.guide.linkedin.discard = seu diário não guarda o { $slot1 } depois da importação. o que você baixou ainda pode conter suas mensagens e dados da conta, então exclua-o quando terminar.

journal.window.import.guide.linkedin.download = baixe o { $slot1 } logo depois desse e-mail. o link deixa de funcionar após 72 horas.

journal.window.import.guide.linkedin.left = ela não importa fotos nem vídeos, nem arquivos enviados em mensagens.

journal.window.import.guide.linkedin.open = num computador, abra as configurações de privacidade de dados no { $slot1 } e procure a opção de obter uma cópia dos seus dados.

journal.window.import.guide.linkedin.wait = o { $slot1 } pode enviar um e-mail em poucos minutos e outro até dois dias depois. espere o segundo, que tem tudo.

journal.window.import.guide.mem.also = cada nota vai para o dia em que você a criou no { $slot1 }, com os nomes das coleções. as imagens dela vão para o mesmo dia. a transcrição de uma reunião entra quando está na nota ou em um arquivo de texto para o qual a nota tem link.

journal.window.import.guide.mem.choose = escolha "{ $slot1 }" e comece a exportação.

journal.window.import.guide.mem.discard = seu diário exclui a cópia dele do { $slot1 } depois da importação. guarde o que você baixou. o { $slot2 } será encerrado em 15 de janeiro de 2027, e não será possível exportar de novo depois disso.

journal.window.import.guide.mem.download = quando estiver pronto, baixe o { $slot1 } e importe-o como está. não descompacte.

journal.window.import.guide.mem.left = gravações, PDFs e outros arquivos ainda não entram. para guardar suas gravações, faça uma segunda exportação com as gravações de áudio selecionadas e guarde esse { $slot1 }.

journal.window.import.guide.mem.open = no { $slot1 }, em um computador, abra as configurações, escolha "{ $slot2 }" e depois "{ $slot3 }".

journal.window.import.guide.step.number = etapa { $step_number }

journal.window.import.guide.strava.line1 = obtenha seu download do { $slot1 }

journal.window.import.guide.strava.line10 = o download pode ser grande, porque contém suas fotos e mais. esta importação abre apenas a lista dos seus treinos que está dentro dele, { $slot1 }. se preferir não enviar o resto, descompacte e envie só esse arquivo.

journal.window.import.guide.strava.line12 = antes de importar

journal.window.import.guide.strava.line14 = esses treinos ficam na pasta do seu diário, portanto vão para onde essa pasta for copiada, e o backup criptografado, se você o usar, inclui todos eles. o seu download do { $slot1 } em si não é guardado depois da importação.

journal.window.import.guide.strava.line3 = entre em strava.com em um computador. o { $slot1 } só oferece o download no site, não no app

journal.window.import.guide.strava.line4 = passe o cursor sobre o seu nome no canto superior direito e escolha { $slot1 }

journal.window.import.guide.strava.line5 = escolha { $slot1 } e depois { $slot2 } em { $slot3 }

journal.window.import.guide.strava.line6 = escolha { $slot1 }

journal.window.import.guide.strava.line7 = o { $slot1 } envia um link por e-mail. isso pode levar algumas horas. baixe o arquivo { $slot2 }

journal.window.import.guide.strava.line8 = envie aqui

journal.window.import.handoff.busy = o app ainda está adicionando arquivos. tente novamente em instantes.

journal.window.import.handoff.cancelled = nenhum arquivo escolhido

journal.window.import.handoff.date = escolha uma data ou deixe em branco para o seu diário escolher.

journal.window.import.handoff.delivered = { $name } chegou ao seu diário

journal.window.import.handoff.device = de { $device }

journal.window.import.handoff.health.expiry = revise esta exportação em até uma hora, antes que seu diário remova a cópia que aguarda.

journal.window.import.handoff.health.review = revisar a importação do app Saúde

journal.window.import.handoff.health.unavailable = não foi possível abrir esta exportação. escolha-a de novo para revisar.

journal.window.import.handoff.notebook = nome do caderno (opcional)

journal.window.import.handoff.origin.android = do app solstone para android

journal.window.import.handoff.origin.browser = do seu navegador

journal.window.import.handoff.origin.cli = da linha de comando

journal.window.import.handoff.origin.desktop = de um computador

journal.window.import.handoff.origin.ios = do app solstone para iphone e ipad

journal.window.import.handoff.origin.linux = do app solstone para linux

journal.window.import.handoff.origin.macos = do app solstone para mac

journal.window.import.handoff.origin.mobile = de um dispositivo móvel

journal.window.import.handoff.origin.windows = do app solstone para windows

journal.window.import.handoff.refused = o app não conseguiu adicionar este arquivo. tente novamente.

journal.window.import.handoff.sending = enviando { $name }

journal.window.import.handoff.waiting = aguardando para enviar { $name }

journal.window.import.history.archive.left.out =
    { $quantity ->
        [one] { $count } item deixado de fora
        [many] { $count } de itens deixados de fora
       *[other] { $count } itens deixados de fora
    }

journal.window.import.history.archive.processing =
    { $quantity ->
        [one] { $count } aguardando processamento
        [many] { $count } aguardando processamento
       *[other] { $count } aguardando processamento
    }

journal.window.import.history.archive.rejected =
    { $quantity ->
        [one] { $count } parte rejeitada
        [many] { $count } de partes rejeitadas
       *[other] { $count } partes rejeitadas
    }

journal.window.import.history.archive.remaining =
    { $quantity ->
        [one] { $count } por salvar
        [many] { $count } por salvar
       *[other] { $count } por salvar
    }

journal.window.import.history.archive.saved =
    { $quantity ->
        [one] { $count } parte salva
        [many] { $count } de partes salvas
       *[other] { $count } partes salvas
    }

journal.window.import.history.archive.unavailable =
    { $quantity ->
        [one] { $count } indisponível
        [many] { $count } indisponíveis
       *[other] { $count } indisponíveis
    }

journal.window.import.history.count.entries.unknown =
    { $import_quantity ->
        [one] { $imports } importação, contagem indisponível.
        [many] { $imports } de importações, contagem indisponível.
       *[other] { $imports } importações, contagem indisponível.
    }

journal.window.import.history.count.summary =
    { $import_quantity ->
        [one] { $entry_quantity ->
            [one] { $imports } importação, { $entries } entrada.
            [many] { $imports } importação, { $entries } de entradas.
           *[other] { $imports } importação, { $entries } entradas.
        }
        [many] { $entry_quantity ->
            [one] { $imports } de importações, { $entries } entrada.
            [many] { $imports } de importações, { $entries } de entradas.
           *[other] { $imports } de importações, { $entries } entradas.
        }
       *[other] { $entry_quantity ->
            [one] { $imports } importações, { $entries } entrada.
            [many] { $imports } importações, { $entries } de entradas.
           *[other] { $imports } importações, { $entries } entradas.
        }
    }

journal.window.import.history.label.added = adicionada

journal.window.import.history.load.more.count =
    { $total_quantity ->
        [one] { $shown_quantity ->
            [one] carregar mais (mostrando { $shown_count } de { $total_count })
            [many] carregar mais (mostrando { $shown_count } de { $total_count })
           *[other] carregar mais (mostrando { $shown_count } de { $total_count })
        }
        [many] { $shown_quantity ->
            [one] carregar mais (mostrando { $shown_count } de { $total_count })
            [many] carregar mais (mostrando { $shown_count } de { $total_count })
           *[other] carregar mais (mostrando { $shown_count } de { $total_count })
        }
       *[other] { $shown_quantity ->
            [one] carregar mais (mostrando { $shown_count } de { $total_count })
            [many] carregar mais (mostrando { $shown_count } de { $total_count })
           *[other] carregar mais (mostrando { $shown_count } de { $total_count })
        }
    }

journal.window.import.history.stalled.import = parada: sem atualizações há 10 minutos. id da importação: { $import_id }.

journal.window.import.import.delete.copy.back.back = voltar

journal.window.import.import.delete.copy.bodyunknown.the.body.data.it.brought.in = os dados do corpo que ela trouxe

journal.window.import.import.delete.copy.busy.this.is.already.being.moved.or = isto já está sendo movido ou apagado. recarregue em um minuto para verificar.

journal.window.import.import.delete.copy.cancel.cancel = cancelar

journal.window.import.import.delete.copy.delete.delete = excluir

journal.window.import.import.delete.copy.done.done = concluído

journal.window.import.import.delete.copy.eraseimporting.this.wasn.t.erased.because.it = isto não foi apagado porque ainda está sendo importado. tente novamente quando terminar.

journal.window.import.import.delete.copy.eraseother.this.wasn.t.erased.try.again = isto não foi apagado. tente novamente.

journal.window.import.import.delete.copy.hideday.a.day.you.hide.on.the = um dia que você oculta na visualização do corpo continua oculto quando você o importa ou sincroniza de novo.

journal.window.import.import.delete.copy.importing.this.wasn.t.moved.because.it = isto não foi movido porque ainda está sendo importado. tente novamente quando terminar.

journal.window.import.import.delete.copy.message.it.may.already.be.back.in = talvez já tenha voltado para o seu diário. recarregue para verificar.

journal.window.import.import.delete.copy.message.it.may.already.be.erased.reload = talvez já tenha sido apagado. recarregue para verificar.

journal.window.import.import.delete.copy.message.it.may.already.be.in.the = talvez já esteja na lixeira. recarregue para verificar.

journal.window.import.import.delete.copy.message.it.s.back.in.your.journal = voltou para o seu diário.

journal.window.import.import.delete.copy.message.it.s.in.the.trash.you = está na lixeira. de lá você pode tentar novamente.

journal.window.import.import.delete.copy.message.it.s.still.in.the.trash = continua na lixeira. de lá você pode tentar novamente.

journal.window.import.import.delete.copy.message.it.s.still.in.your.journal = continua no seu diário.

journal.window.import.import.delete.copy.message.they.may.already.be.back.in = talvez já tenham voltado para o seu diário. recarregue para verificar.

journal.window.import.import.delete.copy.message.they.may.already.be.erased.reload = talvez já tenham sido apagados. recarregue para verificar.

journal.window.import.import.delete.copy.message.they.may.already.be.in.the = talvez já estejam na lixeira. recarregue para verificar.

journal.window.import.import.delete.copy.message.they.re.back.in.your.journal = voltaram para o seu diário.

journal.window.import.import.delete.copy.message.they.re.still.in.the.trash = continuam na lixeira. de lá você pode tentar novamente.

journal.window.import.import.delete.copy.oneunknown.any.of.its.segments.waiting.in = quaisquer segmentos dela que estejam aguardando separadamente na lixeira são apagados junto com ela.

journal.window.import.import.delete.copy.opentrash.open.trash = abrir a lixeira

journal.window.import.import.delete.copy.originalunknown.any.original.file.it.kept = qualquer arquivo original que ela tenha guardado

journal.window.import.import.delete.copy.other.this.wasn.t.moved.try.again = isto não foi movido. tente novamente.

journal.window.import.import.delete.copy.recover.recover = recuperar

journal.window.import.import.delete.copy.row.its.row.in.your.import.history = a linha dela no seu histórico de importações

journal.window.import.import.delete.copy.segmentsunknown.the.segments.it.brought.in = os segmentos que ela trouxe

journal.window.import.import.delete.copy.select.select = selecionar

journal.window.import.import.delete.copy.selectall.select.all = selecionar tudo

journal.window.import.import.delete.copy.title.couldn.t.erase.those = não foi possível apagar esses itens

journal.window.import.import.delete.copy.title.couldn.t.move.that.to.the = não foi possível mover isso para a lixeira

journal.window.import.import.delete.copy.title.couldn.t.move.those.to.the = não foi possível mover esses itens para a lixeira

journal.window.import.import.delete.copy.title.couldn.t.recover.those = não foi possível recuperar esses itens

journal.window.import.import.delete.copy.title.moved.to.the.trash = movido para a lixeira

journal.window.import.import.delete.copy.title.your.journal.didn.t.answer = seu diário não respondeu

journal.window.import.import.delete.copy.workoutsunknown.the.workouts.it.brought.in = os treinos que ela trouxe

journal.window.import.import.source.names.audio.archive.audio.archive = acervo de áudio

journal.window.import.import.source.names.audio.audio.folder = pasta de áudio

journal.window.import.import.source.names.document.document = documento

journal.window.import.import.source.names.ics.calendar = calendário

journal.window.import.import.source.names.image.image = imagem

journal.window.import.import.source.names.journal.archive.journal = diário

journal.window.import.import.source.names.quick.quick.import = importação rápida

journal.window.import.import.source.names.recording.meeting.audio = áudio de reunião

journal.window.import.import.source.names.text.text = texto

journal.window.import.import.view.choose.the.time.zone.in.the = escolha o fuso horário nos nomes dos arquivos de gravação ou informe o nome do arquivo de manifesto.

journal.window.import.import.view.could.not.read.the.archive.size = não foi possível ler o tamanho do arquivo compactado

journal.window.import.import.view.could.not.read.the.import.size = não foi possível ler o tamanho da importação

journal.window.import.import.view.import.failed = falha na importação

journal.window.import.import.view.import.status.unavailable = estado da importação indisponível

journal.window.import.import.view.import.unconfirmed = importação não confirmada

journal.window.import.import.view.nothing.new = nada de novo

journal.window.import.import.view.path.not.found = Caminho não encontrado

journal.window.import.import.view.please.enter.the.path.to.your = Informe o caminho da sua pasta.

journal.window.import.import.view.please.select.a.file.to.import = Selecione um arquivo para importar.

journal.window.import.import.view.recordings.saved = importação salva

journal.window.import.import.view.recordings.saved.processing.continues = gravações salvas; o processamento continua

journal.window.import.import.view.validation.failed = Falha na validação

journal.window.import.journal.archive.confirm.action = mesclar no diário

journal.window.import.journal.archive.confirm.body.days =
    { $days_quantity ->
        [one] adiciona a este diário { $days } dia, pessoas, facetas e importações. esta mesclagem não pode ser desfeita nem removida como uma única importação, e as configurações, conexões e o backup deste diário continuam como estão.
        [many] adiciona a este diário { $days } de dias, pessoas, facetas e importações. esta mesclagem não pode ser desfeita nem removida como uma única importação, e as configurações, conexões e o backup deste diário continuam como estão.
       *[other] adiciona a este diário { $days } dias, pessoas, facetas e importações. esta mesclagem não pode ser desfeita nem removida como uma única importação, e as configurações, conexões e o backup deste diário continuam como estão.
    }

journal.window.import.journal.archive.confirm.body.generic = adiciona a este diário dias, pessoas, facetas e importações. esta mesclagem não pode ser desfeita nem removida como uma única importação, e as configurações, conexões e o backup deste diário continuam como estão.

journal.window.import.journal.archive.confirm.cancel = manter separados

journal.window.import.journal.archive.confirm.title = mesclar esta exportação no seu diário?

journal.window.import.journal.archive.start.merge = começar a mesclagem

journal.window.import.keep.description = importe suas notas, checklists e anexos do Google Keep e seus blogs do Blogger a partir de uma exportação do Google Takeout

journal.window.import.keep.guide = no Google Takeout, selecione Keep, Blogger ou ambos e exporte como ZIP. escolha o ZIP aqui para revisar o que entra. para notas do Keep, você também pode escolher se quer guardar cópias dos anexos.

journal.window.import.keep.name = Google Takeout

journal.window.import.keep.pick = escolha seu ZIP do Google Takeout

journal.window.import.label.source.obsidian = { $slot1 }

journal.window.import.label.source.oura = { $slot1 }

journal.window.import.label.source.plaud = { $slot1 }

journal.window.import.link.label.back.to.imports = ← voltar para importações

journal.window.import.link.label.back.to.sources = ← voltar às fontes

journal.window.import.link.label.browse.by.kind = explorar por tipo

journal.window.import.link.label.browse.what.was.imported = explorar o que foi importado →

journal.window.import.link.label.choose.a.source = escolher uma fonte →

journal.window.import.link.label.download.this.journal = baixar este diário

journal.window.import.link.label.import.another.source = importar outra fonte

journal.window.import.link.label.open.export = abrir a exportação

journal.window.import.link.label.see.it.in.the.body.app = ver na visualização do corpo →

journal.window.import.link.label.see.when.your.devices.last.added.something = ver quando seus dispositivos adicionaram algo pela última vez →

journal.window.import.link.label.view.import.details = ver detalhes da importação

journal.window.import.link.label.view.imported.content = ver o conteúdo importado

journal.window.import.option.label.all.months = todos os meses

journal.window.import.option.label.all.sources = todas as fontes

journal.window.import.option.label.choose.a.time.zone = escolha um fuso horário

journal.window.import.owner.desc.import.from.any.source.above = importe de qualquer fonte acima.

journal.window.import.owner.heading.couldn.t.load.your.import.history = não foi possível carregar seu histórico de importações

journal.window.import.owner.heading.no.imports.match.this.filter = nenhuma importação corresponde a este filtro

journal.window.import.owner.heading.no.imports.yet = nenhuma importação ainda

journal.window.import.owner.message.check.your.import.history.before.trying = verifique seu histórico de importações antes de tentar novamente.

journal.window.import.owner.title.upload.interrupted = envio interrompido

journal.window.import.ox.detail.add.zip.adding = adicionando as imagens desse { $slot1 }…

journal.window.import.ox.detail.add.zip.button = adicionar outro { $slot1 }

journal.window.import.ox.detail.add.zip.done = você adicionou um { $slot1 } de imagens a esta importação.

journal.window.import.ox.detail.add.zip.hint = o { $slot2 } pode dividir uma exportação em vários { $slot1 }s. adicione aqui os que só têm imagens e vídeos antes de iniciar a importação.

journal.window.import.ox.detail.back.to.imports = voltar para importações

journal.window.import.ox.detail.checking = verificando o que há em { $name }…

journal.window.import.ox.detail.context.hint = uma nota curta sobre o que é isto, para ser mais fácil de achar depois

journal.window.import.ox.detail.context.label = contexto (opcional)

journal.window.import.ox.detail.discard.body = isso remove do seu diário o arquivo que não foi iniciado. nada foi importado ainda.

journal.window.import.ox.detail.discard.button = descartar cópia que aguarda

journal.window.import.ox.detail.discard.cancel = cancelar

journal.window.import.ox.detail.discard.confirm = descartar

journal.window.import.ox.detail.discard.title = descartar esta cópia que aguarda?

journal.window.import.ox.detail.expired.badge = expirada

journal.window.import.ox.detail.expired.body = esta cópia que aguardava foi removida depois de uma hora sem ser iniciada.

journal.window.import.ox.detail.expired.recovery = se você a adicionou por um app solstone, abra importar por lá para enviá-la de novo, ou volte para importações para escolher o arquivo de novo.

journal.window.import.ox.detail.expiry.note = se você sair sem iniciar, seu diário remove a cópia que aguarda depois de uma hora.

journal.window.import.ox.detail.facet.label = em qual faceta isso deve entrar?

journal.window.import.ox.detail.found.heading = o que seu diário encontrou

journal.window.import.ox.detail.keep.originals.hint = vale para esta importação e para futuras importações deste tipo. quando desativado, as cópias enviadas são removidas do seu diário depois da leitura; as importações anteriores continuam como estão.

journal.window.import.ox.detail.no.facet = nenhuma faceta

journal.window.import.ox.detail.nothing.new = nada novo para importar deste arquivo.

journal.window.import.ox.detail.space.available = precisa de cerca de { $need } · { $free } livres onde fica o seu diário

journal.window.import.ox.detail.space.insufficient = não há espaço livre suficiente onde fica o seu diário para importar isto. libere espaço lá e tente novamente.

journal.window.import.ox.detail.try.preview.again = tentar a prévia novamente

journal.window.import.ox.discard.already.started = a importação já começou ou foi processada

journal.window.import.ox.discard.import.active = a importação está ativa no momento

journal.window.import.ox.discard.import.locked = a importação está bloqueada

journal.window.import.ox.discard.journal.busy = o diário está ocupado

journal.window.import.ox.discard.metadata.unverified = não é possível verificar os metadados da importação

journal.window.import.ox.discard.not.waiting = a importação não está mais aguardando para começar

journal.window.import.ox.history.review.link = revisar e confirmar

journal.window.import.ox.status.ready.to.review = pronta para revisar

journal.window.import.ox.tray.attention.badge = precisa de atenção

journal.window.import.ox.tray.attention.remove = abra importar no app solstone para removê-la.

journal.window.import.ox.tray.attention.retryable = abra importar no app solstone para tentar novamente ou remover.

journal.window.import.ox.tray.completed.summary = concluída · { $summary }

journal.window.import.ox.tray.heading = deste dispositivo

journal.window.import.ox.tray.in.journal = no seu diário

journal.window.import.ox.tray.in.journal.stage = no seu diário · { $stage }

journal.window.import.ox.tray.review.action = revisar e confirmar

journal.window.import.ox.tray.review.detail = salva no seu diário. veja a prévia e confirme para começar.

journal.window.import.ox.tray.review.heading = aguardando sua revisão

journal.window.import.ox.tray.sending.device = enviando do seu { $device }…

journal.window.import.ox.tray.sending.generic = enviando para o seu diário…

journal.window.import.ox.tray.view.import = ver importação

journal.window.import.ox.tray.waiting = aguardando no app solstone

journal.window.import.preview.apple.daily.totals =
    { $quantity ->
        [one] { $count } total diário
        [many] { $count } de totais diários
       *[other] { $count } totais diários
    }

journal.window.import.preview.apple.daily.totals.label =
    { $quantity ->
        [one] total diário
        [many] de totais diários
       *[other] totais diários
    }

journal.window.import.preview.apple.left.out =
    { $quantity ->
        [one] { $count } outro tipo deixado de fora, citado no resumo
        [many] { $count } de outros tipos deixados de fora, citados no resumo
       *[other] { $count } outros tipos deixados de fora, citados no resumo
    }

journal.window.import.preview.apple.logged =
    { $quantity ->
        [one] { $count } entrada registrada
        [many] { $count } de entradas registradas
       *[other] { $count } entradas registradas
    }

journal.window.import.preview.apple.logged.label =
    { $quantity ->
        [one] entrada registrada
        [many] de entradas registradas
       *[other] entradas registradas
    }

journal.window.import.preview.apple.mindful =
    { $quantity ->
        [one] { $count } sessão de atenção plena
        [many] { $count } de sessões de atenção plena
       *[other] { $count } sessões de atenção plena
    }

journal.window.import.preview.apple.mindful.label =
    { $quantity ->
        [one] sessão de atenção plena
        [many] de sessões de atenção plena
       *[other] sessões de atenção plena
    }

journal.window.import.preview.apple.move.listed =
    { $quantity ->
        [one] dizer sim pode mover até { $count } registro já listado na página de atividades para a faceta desta importação
        [many] dizer sim pode mover até { $count } de registros já listados na página de atividades para a faceta desta importação
       *[other] dizer sim pode mover até { $count } registros já listados na página de atividades para a faceta desta importação
    }

journal.window.import.preview.apple.nights =
    { $quantity ->
        [one] { $count } noite montada a partir das fases do sono
        [many] { $count } de noites montadas a partir das fases do sono
       *[other] { $count } noites montadas a partir das fases do sono
    }

journal.window.import.preview.apple.nights.label =
    { $quantity ->
        [one] noite montada a partir das fases do sono
        [many] de noites montadas a partir das fases do sono
       *[other] noites montadas a partir das fases do sono
    }

journal.window.import.preview.apple.readings =
    { $quantity ->
        [one] { $count } leitura
        [many] { $count } de leituras
       *[other] { $count } leituras
    }

journal.window.import.preview.apple.readings.label =
    { $quantity ->
        [one] leitura
        [many] de leituras
       *[other] leituras
    }

journal.window.import.preview.apple.workouts =
    { $quantity ->
        [one] { $count } treino
        [many] { $count } de treinos
       *[other] { $count } treinos
    }

journal.window.import.preview.apple.workouts.label =
    { $quantity ->
        [one] treino
        [many] de treinos
       *[other] treinos
    }

journal.window.import.preview.archive.days =
    { $quantity ->
        [one] { $count } dia
        [many] { $count } de dias
       *[other] { $count } dias
    }

journal.window.import.preview.archive.left.out =
    { $quantity ->
        [one] { $count } deixado de fora
        [many] { $count } deixados de fora
       *[other] { $count } deixados de fora
    }

journal.window.import.preview.archive.recording.bytes =
    { $quantity ->
        [one] { $count } byte de gravação
        [many] { $count } de bytes de gravação
       *[other] { $count } bytes de gravação
    }

journal.window.import.preview.archive.saved =
    { $quantity ->
        [one] { $count } parte de áudio já salva
        [many] { $count } de partes de áudio já salvas
       *[other] { $count } partes de áudio já salvas
    }

journal.window.import.preview.archive.source.files =
    { $quantity ->
        [one] { $count } arquivo de origem
        [many] { $count } de arquivos de origem
       *[other] { $count } arquivos de origem
    }

journal.window.import.preview.date.range = { $first_date } a { $last_date }

journal.window.import.preview.skipped =
    { $quantity ->
        [one] { $count } ignorado
        [many] { $count } ignorados
       *[other] { $count } ignorados
    }

journal.window.import.preview.storage.available = precisa de cerca de { $needed } livres, e há { $free } livres

journal.window.import.preview.workouts.move.listed =
    { $quantity ->
        [one] { $count } treino já listado na página de atividades seria movido de { $sources } para a faceta desta importação
        [many] { $count } de treinos já listados na página de atividades seriam movidos de { $sources } para a faceta desta importação
       *[other] { $count } treinos já listados na página de atividades seriam movidos de { $sources } para a faceta desta importação
    }

journal.window.import.progress.archive.left.out =
    { $quantity ->
        [one] { $count } deixado de fora
        [many] { $count } deixados de fora
       *[other] { $count } deixados de fora
    }

journal.window.import.progress.archive.processed =
    { $quantity ->
        [one] { $count } processado
        [many] { $count } processados
       *[other] { $count } processados
    }

journal.window.import.progress.archive.processing =
    { $quantity ->
        [one] { $count } aguardando processamento
        [many] { $count } aguardando processamento
       *[other] { $count } aguardando processamento
    }

journal.window.import.progress.archive.remaining =
    { $quantity ->
        [one] { $count } por salvar
        [many] { $count } por salvar
       *[other] { $count } por salvar
    }

journal.window.import.progress.archive.saved =
    { $quantity ->
        [one] { $count } parte de áudio salva
        [many] { $count } de partes de áudio salvas
       *[other] { $count } partes de áudio salvas
    }

journal.window.import.progress.body.days = dia { $days_done } de { $days_total }

journal.window.import.progress.completed.pages =
    { $quantity ->
        [one] extração parcial ({ $count } página indisponível)
        [many] extração parcial ({ $count } de páginas indisponíveis)
       *[other] extração parcial ({ $count } páginas indisponíveis)
    }

journal.window.import.progress.completed.time = levou { $elapsed_time }

journal.window.import.progress.count.entities =
    { $quantity ->
        [one] { $count } entidade
        [many] { $count } de entidades
       *[other] { $count } entidades
    }

journal.window.import.progress.count.entities.found =
    { $quantity ->
        [one] { $count } entidade encontrada
        [many] { $count } de entidades encontradas
       *[other] { $count } entidades encontradas
    }

journal.window.import.progress.count.entries =
    { $quantity ->
        [one] { $count } entrada
        [many] { $count } de entradas
       *[other] { $count } entradas
    }

journal.window.import.progress.date.end = a { $last_date }

journal.window.import.progress.date.start = de { $first_date }

journal.window.import.progress.items.ratio =
    { $total_quantity ->
        [one] { $processed }/{ $total } item
        [many] { $processed }/{ $total } de itens
       *[other] { $processed }/{ $total } itens
    }

journal.window.import.progress.reading.source = lendo { $source }…

journal.window.import.progress.repeat.document = importar outro documento

journal.window.import.progress.repeat.image = importar outra imagem

journal.window.import.progress.stage.saving = Salvando…

journal.window.import.progress.thinking.held =
    { $quantity ->
        [one] { $count } retida · { $health_link_start }revisar na página de estado{ $health_link_end }
        [many] { $count } retidas · { $health_link_start }revisar na página de estado{ $health_link_end }
       *[other] { $count } retidas · { $health_link_start }revisar na página de estado{ $health_link_end }
    }

journal.window.import.progress.thinking.held.status =
    { $quantity ->
        [one] { $count } retida · { $health_link_start }revisar na página de estado{ $health_link_end }
        [many] { $count } retidas · { $health_link_start }revisar na página de estado{ $health_link_end }
       *[other] { $count } retidas · { $health_link_start }revisar na página de estado{ $health_link_end }
    }

journal.window.import.progress.thinking.ready =
    { $total_quantity ->
        [one] { $ready } de { $total } segmento pronto para busca
        [many] { $ready } de { $total } de segmentos prontos para busca
       *[other] { $ready } de { $total } segmentos prontos para busca
    }

journal.window.import.progress.thinking.unreadable =
    { $quantity ->
        [one] { $count } não pôde ser verificado
        [many] { $count } não puderam ser verificados
       *[other] { $count } não puderam ser verificados
    }

journal.window.import.progress.thinking.waiting =
    { $quantity ->
        [one] { $count } aguardando
        [many] { $count } aguardando
       *[other] { $count } aguardando
    }

journal.window.import.progress.time.elapsed = tempo decorrido: { $elapsed_time }

journal.window.import.progress.time.hours.minutes = { $hours } h { $minutes } min

journal.window.import.progress.time.minutes.seconds = { $minutes } min { $seconds } s

journal.window.import.progress.time.seconds = { $seconds } s

journal.window.import.progress.time.stage.total = { $stage_time } ({ $total_time } no total)

journal.window.import.removal.date.imported = importada { $day }

journal.window.import.removal.items.body.day = dados do corpo de { $day }

journal.window.import.removal.items.body.span = dados do corpo de { $first_day } a { $last_day }

journal.window.import.removal.items.originals =
    { $quantity ->
        [one] o arquivo original que ela guardou
        [many] os { $original_count } de arquivos originais que ela guardou
       *[other] os { $original_count } arquivos originais que ela guardou
    }

journal.window.import.removal.items.segment.day =
    { $quantity ->
        [one] { $segment_count } segmento de { $day }
        [many] { $segment_count } de segmentos de { $day }
       *[other] { $segment_count } segmentos de { $day }
    }

journal.window.import.removal.items.segment.span =
    { $quantity ->
        [one] { $segment_count } segmento de { $first_day } a { $last_day }
        [many] { $segment_count } de segmentos de { $first_day } a { $last_day }
       *[other] { $segment_count } segmentos de { $first_day } a { $last_day }
    }

journal.window.import.removal.items.workout.day =
    { $quantity ->
        [one] { $workout_count } treino de { $day }
        [many] { $workout_count } de treinos de { $day }
       *[other] { $workout_count } treinos de { $day }
    }

journal.window.import.removal.items.workout.span =
    { $quantity ->
        [one] { $workout_count } treino de { $first_day } a { $last_day }
        [many] { $workout_count } de treinos de { $first_day } a { $last_day }
       *[other] { $workout_count } treinos de { $first_day } a { $last_day }
    }

journal.window.import.removal.receipt.erased.import = importação apagada do seu diário

journal.window.import.removal.receipt.erased.imports =
    { $quantity ->
        [one] { $import_count } importação apagada do seu diário
        [many] { $import_count } de importações apagadas do seu diário
       *[other] { $import_count } importações apagadas do seu diário
    }

journal.window.import.removal.receipt.gone.more =
    { $quantity ->
        [one] mais { $no_longer_listed } já não aparece na lista.
        [many] mais { $no_longer_listed } já não aparecem na lista.
       *[other] mais { $no_longer_listed } já não aparecem na lista.
    }

journal.window.import.removal.receipt.import.erase.failed = não foi possível apagar essa importação

journal.window.import.removal.receipt.import.recover.failed = não foi possível recuperar essa importação

journal.window.import.removal.receipt.marked =
    { $quantity ->
        [one] { $marked_count } não pôde ser movida e está marcada abaixo.
        [many] { $marked_count } não puderam ser movidas e estão marcadas abaixo.
       *[other] { $marked_count } não puderam ser movidas e estão marcadas abaixo.
    }

journal.window.import.removal.receipt.moved.imports =
    { $quantity ->
        [one] { $import_count } importação movida para a lixeira
        [many] { $import_count } de importações movidas para a lixeira
       *[other] { $import_count } importações movidas para a lixeira
    }

journal.window.import.removal.receipt.none.erased.note =
    { $quantity ->
        [one] procure-a abaixo ou na lixeira.
        [many] procure-as abaixo ou na lixeira.
       *[other] procure-as abaixo ou na lixeira.
    }

journal.window.import.removal.receipt.none.gone =
    { $quantity ->
        [one] ela já não aparece aqui.
        [many] elas já não aparecem aqui.
       *[other] elas já não aparecem aqui.
    }

journal.window.import.removal.receipt.none.still =
    { $quantity ->
        [one] { $still_listed } continua no seu diário, marcada abaixo.
        [many] { $still_listed } continuam no seu diário, marcadas abaixo.
       *[other] { $still_listed } continuam no seu diário, marcadas abaixo.
    }

journal.window.import.removal.receipt.others.gone =
    { $quantity ->
        [one] a outra já não aparece aqui.
        [many] as outras já não aparecem aqui.
       *[other] as outras já não aparecem aqui.
    }

journal.window.import.removal.receipt.part.erased.note =
    { $quantity ->
        [one] a outra não foi apagada. procure-a abaixo ou na lixeira.
        [many] as outras não foram apagadas. procure-as abaixo ou na lixeira.
       *[other] as outras não foram apagadas. procure-as abaixo ou na lixeira.
    }

journal.window.import.removal.receipt.part.recovered.note =
    { $quantity ->
        [one] a outra continua na lixeira. de lá você pode tentar novamente.
        [many] as outras continuam na lixeira. de lá você pode tentar novamente.
       *[other] as outras continuam na lixeira. de lá você pode tentar novamente.
    }

journal.window.import.removal.receipt.partial.erase =
    { $quantity ->
        [one] { $completed_quantity ->
            [one] { $completed_count } de { $import_count } apagada
            [many] { $completed_count } de { $import_count } apagadas
           *[other] { $completed_count } de { $import_count } apagadas
        }
        [many] { $completed_quantity ->
            [one] { $completed_count } de { $import_count } apagada
            [many] { $completed_count } de { $import_count } apagadas
           *[other] { $completed_count } de { $import_count } apagadas
        }
       *[other] { $completed_quantity ->
            [one] { $completed_count } de { $import_count } apagada
            [many] { $completed_count } de { $import_count } apagadas
           *[other] { $completed_count } de { $import_count } apagadas
        }
    }

journal.window.import.removal.receipt.partial.move =
    { $quantity ->
        [one] { $completed_quantity ->
            [one] { $completed_count } de { $import_count } movida para a lixeira
            [many] { $completed_count } de { $import_count } movidas para a lixeira
           *[other] { $completed_count } de { $import_count } movidas para a lixeira
        }
        [many] { $completed_quantity ->
            [one] { $completed_count } de { $import_count } movida para a lixeira
            [many] { $completed_count } de { $import_count } movidas para a lixeira
           *[other] { $completed_count } de { $import_count } movidas para a lixeira
        }
       *[other] { $completed_quantity ->
            [one] { $completed_count } de { $import_count } movida para a lixeira
            [many] { $completed_count } de { $import_count } movidas para a lixeira
           *[other] { $completed_count } de { $import_count } movidas para a lixeira
        }
    }

journal.window.import.removal.receipt.partial.recover =
    { $quantity ->
        [one] { $completed_quantity ->
            [one] { $completed_count } de { $import_count } recuperada
            [many] { $completed_count } de { $import_count } recuperadas
           *[other] { $completed_count } de { $import_count } recuperadas
        }
        [many] { $completed_quantity ->
            [one] { $completed_count } de { $import_count } recuperada
            [many] { $completed_count } de { $import_count } recuperadas
           *[other] { $completed_count } de { $import_count } recuperadas
        }
       *[other] { $completed_quantity ->
            [one] { $completed_count } de { $import_count } recuperada
            [many] { $completed_count } de { $import_count } recuperadas
           *[other] { $completed_count } de { $import_count } recuperadas
        }
    }

journal.window.import.removal.receipt.recovered.import = importação recuperada

journal.window.import.removal.receipt.recovered.imports =
    { $quantity ->
        [one] { $import_count } importação recuperada
        [many] { $import_count } de importações recuperadas
       *[other] { $import_count } importações recuperadas
    }

journal.window.import.removal.receipt.still =
    { $quantity ->
        [one] { $still_listed } não pôde ser movida e continua no seu diário, marcada abaixo.
        [many] { $still_listed } não puderam ser movidas e continuam no seu diário, marcadas abaixo.
       *[other] { $still_listed } não puderam ser movidas e continuam no seu diário, marcadas abaixo.
    }

journal.window.import.removal.shared.erase =
    { $quantity ->
        [one] em { $shared_days } dia, parte do que ela trouxe permanece e não é apagada, porque uma importação anterior no seu diário trouxe primeiro. vai embora junto com essa importação.
        [many] em { $shared_days } de dias, parte do que ela trouxe permanece e não é apagada, porque uma importação anterior no seu diário trouxe primeiro. vai embora junto com essa importação.
       *[other] em { $shared_days } dias, parte do que ela trouxe permanece e não é apagada, porque uma importação anterior no seu diário trouxe primeiro. vai embora junto com essa importação.
    }

journal.window.import.removal.shared.move =
    { $quantity ->
        [one] em { $shared_days } dia, parte do que ela trouxe permanece, porque uma importação anterior no seu diário trouxe primeiro. vai embora junto com essa importação.
        [many] em { $shared_days } de dias, parte do que ela trouxe permanece, porque uma importação anterior no seu diário trouxe primeiro. vai embora junto com essa importação.
       *[other] em { $shared_days } dias, parte do que ela trouxe permanece, porque uma importação anterior no seu diário trouxe primeiro. vai embora junto com essa importação.
    }

journal.window.import.removal.waiting.many.imports =
    { $quantity ->
        [one] o segmento delas que aguarda separadamente na lixeira é apagado junto com elas.
        [many] os { $waiting_segments } de segmentos delas que aguardam separadamente na lixeira são apagados junto com elas.
       *[other] os { $waiting_segments } segmentos delas que aguardam separadamente na lixeira são apagados junto com elas.
    }

journal.window.import.removal.waiting.one.import =
    { $quantity ->
        [one] o segmento dela que aguarda separadamente na lixeira é apagado junto com ela.
        [many] os { $waiting_segments } de segmentos dela que aguardam separadamente na lixeira são apagados junto com ela.
       *[other] os { $waiting_segments } segmentos dela que aguardam separadamente na lixeira são apagados junto com ela.
    }

journal.window.import.response.apple.insufficient.space = esta importação precisa de cerca de{ $slot1 }{ $need }{ $slot2 }livres, e este disco tem{ $slot3 }{ $free }{ $slot4 }livres, segundo o sistema. libere cerca de{ $slot5 }{ $difference } e depois inicie a importação.

journal.window.import.response.apple.journal.heic.skipped =
    { $quantity ->
        [one] { $count } foto HEIC ficou de fora. importe a pasta pelo app solstone no seu iphone, ipad ou mac para incluir as fotos HEIC.
        [many] { $count } de fotos HEIC ficaram de fora. importe a pasta pelo app solstone no seu iphone, ipad ou mac para incluir as fotos HEIC.
       *[other] { $count } fotos HEIC ficaram de fora. importe a pasta pelo app solstone no seu iphone, ipad ou mac para incluir as fotos HEIC.
    }

journal.window.import.response.error.a.required.field.is.missing = falta um campo obrigatório.

journal.window.import.response.error.add.already.there = as imagens desse { $slot1 } já foram adicionadas.

journal.window.import.response.error.add.encrypted.chats = esse { $slot1 } é o download separado das suas conversas criptografadas, que ainda não podem ser importadas.

journal.window.import.response.error.add.holds.records = esse { $slot1 } tem publicações, conversas ou outras atividades, então precisa ser importado separadamente. as imagens dele que pertencem a esta importação não podem ser adicionadas.

journal.window.import.response.error.add.no.space = o computador em que o seu diário é executado não tem espaço livre suficiente para adicionar esse { $slot1 }. libere espaço e adicione-o de novo.

journal.window.import.response.error.add.none.wanted = nenhuma das imagens desse { $slot1 } corresponde às publicações e conversas que você escolheu importar.

journal.window.import.response.error.add.not.waiting = esse { $slot1 } não foi adicionado porque esta importação foi iniciada, descartada ou alterada em outro lugar. volte às suas importações para ver como elas estão agora.

journal.window.import.response.error.add.several.folders = esse { $slot1 } tem mais de um download, então nada foi adicionado. adicione cada { $slot1 } do jeito que o { $slot2 } entregou a você.

journal.window.import.response.error.add.too.large = com esse { $slot1 }, esta importação ficaria grande demais. escolha aqui um período mais curto e adicione esse { $slot1 } de novo, ou inicie a importação com o que já está aqui.

journal.window.import.response.error.add.unreadable = não foi possível ler esse { $slot1 } ou as imagens que ele contém e que são necessárias para esta importação. baixe-o de novo e depois adicione-o aqui.

journal.window.import.response.error.could.not.read.progress = não foi possível ler o progresso da importação

journal.window.import.response.error.one.of.those.values.couldn.t = não foi possível usar um desses valores.

journal.window.import.response.error.something.changed.so.choose.the.source = algo mudou, então escolha a fonte de novo.

journal.window.import.response.error.that.action.isn.t.available.in = essa ação não está disponível no estado atual.

journal.window.import.response.error.that.archive.couldn.t.be.previewed = não foi possível ver a prévia desse arquivo compactado.

journal.window.import.response.error.that.delete.couldn.t.be.read = não foi possível ler essa exclusão, por isso nada foi excluído.

journal.window.import.response.error.that.file.is.too.large.to = esse arquivo é grande demais para importar.

journal.window.import.response.error.that.file.isn.t.available = esse arquivo não está disponível.

journal.window.import.response.error.that.import.couldn.t.be.moved = não foi possível mover essa importação, por isso nada foi excluído.

journal.window.import.response.error.that.import.couldn.t.be.started = não foi possível iniciar essa importação porque ela já existe.

journal.window.import.response.error.that.import.isn.t.in.your = essa importação não está no seu diário.

journal.window.import.response.error.that.import.metadata.couldn.t.be = não foi possível atualizar os metadados dessa importação.

journal.window.import.response.error.that.import.metadata.couldn.t.be.variant2 = não foi possível ler os metadados dessa importação.

journal.window.import.response.error.that.imported.content.couldn.t.be = não foi possível ler esse conteúdo importado.

journal.window.import.response.error.the.import.could.not.be.prepared = a importação não pôde ser preparada.

journal.window.import.response.error.there.are.no.files.to.bring = não há arquivos para importar.

journal.window.import.response.error.there.is.nothing.new.in.this = não há nada novo nesta fonte para importar.

journal.window.import.response.error.there.s.nothing.to.browse.for = não há nada para explorar nesta importação.

journal.window.import.response.error.this.export.is.over.gb.in = esta exportação passa de 2 { $slot1 }. no { $slot2 }, exporte-a de novo em partes menores.

journal.window.import.response.error.this.import.can.t.be.deleted = não é possível excluir esta importação aqui.

journal.window.import.response.error.this.import.has.already.started = esta importação já começou.

journal.window.import.response.error.this.import.or.its.source.wasn = esta importação ou a fonte dela não foi encontrada, então escolha a fonte de novo.

journal.window.import.response.error.this.import.s.source.or.date = a fonte ou a data desta importação não é válida.

journal.window.import.response.error.this.journal.couldn.t.be.exported = não foi possível exportar este diário.

journal.window.import.response.error.this.looks.like.a.strava.download = isto parece um download do { $slot1 }, por isso seu diário não o guardou. use o cartão do { $slot2 } para que só os seus treinos sejam lidos.

journal.window.import.response.error.your.journal.can.t.open.heic = seu diário não consegue abrir fotos { $slot1 } ou { $slot2 } diretamente. adicione a foto pelo app solstone no seu celular ou computador, ou converta-a para { $slot3 } antes.

journal.window.import.response.error.your.journal.couldn.t.finish.that = seu diário não conseguiu concluir essa exclusão. recarregue para verificar.

journal.window.import.response.error.your.journal.couldn.t.move.that = seu diário não conseguiu mover isso para a lixeira, por isso nada foi excluído.

journal.window.import.response.error.your.journal.s.background.service.isn = o serviço em segundo plano do seu diário não está em execução. inicie-o e tente novamente.

journal.window.import.response.evernote.count.attachment =
    { $quantity ->
        [one] { $count } anexo
        [many] { $count } de anexos
       *[other] { $count } anexos
    }

journal.window.import.response.evernote.count.note =
    { $quantity ->
        [one] { $count } nota
        [many] { $count } de notas
       *[other] { $count } notas
    }

journal.window.import.response.evernote.empty = esta exportação não tem notas.

journal.window.import.response.evernote.ended.empty = esta exportação terminou antes da hora. nenhuma nota entrou.

journal.window.import.response.evernote.finish.already.in.journal = essas notas já estão no seu diário.

journal.window.import.response.evernote.finish.attachments =
    { $quantity ->
        [one] { $count } anexo entrou junto com elas.
        [many] { $count } de anexos entraram junto com elas.
       *[other] { $count } anexos entraram junto com elas.
    }

journal.window.import.response.evernote.finish.attachments.single.note =
    { $quantity ->
        [one] { $count } anexo entrou junto com ela.
        [many] { $count } de anexos entraram junto com ela.
       *[other] { $count } anexos entraram junto com ela.
    }

journal.window.import.response.evernote.finish.brought.in =
    { $quantity ->
        [one] { $count } nota importada.
        [many] { $count } de notas importadas.
       *[other] { $count } notas importadas.
    }

journal.window.import.response.evernote.finish.brought.in.both = { $new_part } { $changed_part }

journal.window.import.response.evernote.finish.brought.in.changed =
    { $quantity ->
        [one] alterações importadas em { $count } nota que já estava aqui.
        [many] alterações importadas em { $count } de notas que já estavam aqui.
       *[other] alterações importadas em { $count } notas que já estavam aqui.
    }

journal.window.import.response.evernote.finish.dated.after.today =
    { $quantity ->
        [one] { $count } nota tem data posterior a hoje e ficou de fora.
        [many] { $count } de notas têm data posterior a hoje e ficaram de fora.
       *[other] { $count } notas têm data posterior a hoje e ficaram de fora.
    }

journal.window.import.response.evernote.finish.ended.early =
    { $quantity ->
        [one] esta exportação terminou antes da hora. { $count } nota entrou.
        [many] esta exportação terminou antes da hora. { $count } de notas entraram.
       *[other] esta exportação terminou antes da hora. { $count } notas entraram.
    }

journal.window.import.response.evernote.finish.no.date =
    { $quantity ->
        [one] { $count } nota não tem data e ficou de fora.
        [many] { $count } de notas não têm data e ficaram de fora.
       *[other] { $count } notas não têm data e ficaram de fora.
    }

journal.window.import.response.evernote.notebook = as notas com este nome ficam juntas.

journal.window.import.response.evernote.preview.dated = { $notes }, de { $first } a { $last }. { $attachments }.

journal.window.import.response.evernote.preview.encrypted =
    { $quantity ->
        [one] { $count } nota tem uma parte criptografada que ficará de fora.
        [many] { $count } de notas têm uma parte criptografada que ficará de fora.
       *[other] { $count } notas têm uma parte criptografada que ficará de fora.
    }

journal.window.import.response.evernote.preview.undated = { $notes }. { $attachments }.

journal.window.import.response.evernote.type = este arquivo não é uma exportação do { $slot1 }.

journal.window.import.response.originals.read = não foi possível carregar esta escolha.

journal.window.import.response.originals.unknown.source = fonte de importação desconhecida

journal.window.import.response.originals.write = não foi possível salvar esta escolha. tente novamente.

journal.window.import.response.preview.apple.go.ahead = salvar uma exportação do { $slot1 } precisa da sua autorização, por isso nada dela foi importado.{ $slot2 }{ $where }: { $slot3 }{ $slot4 }

journal.window.import.response.preview.apple.other.records = registros do { $slot1 }

journal.window.import.response.preview.archive.other.files = outros arquivos do pacote

journal.window.import.response.preview.embedded.body = as exportações do { $slot1 } e os dados do { $slot2 } são importados por um diário em um computador, por isso nada foi importado.

journal.window.import.response.preview.force.day = aviso: este arquivo é de{ $slot1 }{ $fileday }, e uma importação anterior usou{ $slot2 }{ $previous }. esta importação com { $slot3 } vai usar{ $slot4 }{ $planned }. os segmentos existentes não serão movidos.{ $slot5 }

journal.window.import.response.removal.set.failed = seu diário não conseguiu movê-la para a lixeira.

journal.window.import.response.removal.set.held = { $reason }.

journal.window.import.response.removal.set.not.allowed = não é possível excluir esta importação aqui.

journal.window.import.response.removal.set.unreadable = não foi possível ler parte desta importação, por isso nada dela foi excluído

journal.window.import.scope.audio.video = áudio ou vídeo

journal.window.import.scope.blog.export = exportação de blog

journal.window.import.scope.calendar.file = arquivo de calendário

journal.window.import.scope.desktop.export.zip = exportação ZIP · melhor no computador

journal.window.import.scope.document.file = documento

journal.window.import.scope.export.csv = exportação CSV

journal.window.import.scope.export.zip = exportação ZIP

journal.window.import.scope.export.zip.csv = exportação ZIP ou CSV

journal.window.import.scope.export.zip.json = exportação ZIP ou JSON

journal.window.import.scope.image.file = imagem

journal.window.import.scope.local.folder = pasta local

journal.window.import.scope.notebook.file = arquivo de caderno

journal.window.import.scope.paste.text = texto colado

journal.window.import.section.heading.confirm.import.details = confirmar detalhes da importação

journal.window.import.section.heading.import.history = histórico de importações

journal.window.import.section.heading.quick.import = importação rápida

journal.window.import.section.heading.sync.sources = fontes de sincronização

journal.window.import.selection.additional =
    { $quantity ->
        [one] e mais { $additional_count }
        [many] e mais { $additional_count }
       *[other] e mais { $additional_count }
    }

journal.window.import.selection.count =
    { $quantity ->
        [one] { $selected_count } selecionada
        [many] { $selected_count } selecionadas
       *[other] { $selected_count } selecionadas
    }

journal.window.import.selection.file.name = selecionar { $file_name }

journal.window.import.source.apple.health.description = importe seus treinos, sono e leituras de uma exportação do { $slot1 }

journal.window.import.source.apple.health.name = { $slot1 }

journal.window.import.source.apple.health.upload.prompt = envie o export.zip do app Saúde no seu iphone

journal.window.import.source.apple.journal.description = importe entradas, fotos e gravações de voz de uma exportação do { $slot1 }

journal.window.import.source.apple.journal.name = { $slot1 }

journal.window.import.source.apple.journal.upload.prompt = envie o { $slot1 } do seu iphone, ipad ou mac

journal.window.import.source.apple.notes.name = { $slot1 }

journal.window.import.source.audio.archive.description = importe gravações { $slot1 } com os horários originais de gravação

journal.window.import.source.audio.archive.name = acervo de áudio

journal.window.import.source.audio.archive.upload.prompt = cole o caminho completo da sua pasta de gravações

journal.window.import.source.blog.description = traga para o seu diário publicações e comentários de um blog antigo

journal.window.import.source.blog.name = blogs antigos

journal.window.import.source.blog.upload.prompt = escolha a exportação do seu blog

journal.window.import.source.chatgpt.description = importe seu histórico de conversas do { $slot1 }

journal.window.import.source.chatgpt.name = { $slot1 }

journal.window.import.source.chatgpt.upload.prompt = envie seu arquivo { $slot2 } de exportação do { $slot1 }

journal.window.import.source.claude.description = importe seu histórico de conversas do { $slot1 }

journal.window.import.source.claude.name = { $slot1 }

journal.window.import.source.claude.upload.prompt = envie seu arquivo { $slot2 } de exportação do { $slot1 }

journal.window.import.source.day.one.description = entradas e anexos de um diário do { $slot1 }

journal.window.import.source.day.one.name = { $slot1 }

journal.window.import.source.day.one.upload.prompt = escolha o { $slot3 } de uma exportação { $slot2 } do { $slot1 }

journal.window.import.source.daylio.choose = escolha seu arquivo { $slot2 } do { $slot1 }

journal.window.import.source.daylio.description = importe os humores, atividades e notas que você salvou no { $slot1 }

journal.window.import.source.daylio.name = { $slot1 }

journal.window.import.source.document.description = importar um documento { $slot1 }

journal.window.import.source.document.name = documento

journal.window.import.source.document.upload.prompt = envie um arquivo { $slot1 }

journal.window.import.source.evernote.description = importe notas de uma exportação do { $slot1 }

journal.window.import.source.evernote.name = { $slot1 }

journal.window.import.source.evernote.upload.prompt = envie uma exportação do { $slot1 }

journal.window.import.source.facebook.description = publicações, comentários, eventos e conversas de uma exportação do { $slot1 }

journal.window.import.source.facebook.name = { $slot1 }

journal.window.import.source.facebook.upload.prompt = escolha o { $slot2 } da sua exportação do { $slot1 }

journal.window.import.source.gemini.description = importe seu histórico de atividades do Google { $slot1 }

journal.window.import.source.gemini.name = { $slot1 }

journal.window.import.source.gemini.upload.prompt = envie seu arquivo { $slot2 } do { $slot1 }

journal.window.import.source.ics.description = importe eventos do { $slot1 }, do { $slot2 } ou do { $slot3 }

journal.window.import.source.ics.name = calendário

journal.window.import.source.ics.upload.prompt = envie seu arquivo { $slot1 } ou sua exportação { $slot2 }

journal.window.import.source.image.description = adicione uma foto ou captura de tela e deixe um modelo descrever o que há nela

journal.window.import.source.image.name = imagem

journal.window.import.source.image.upload.prompt = envie uma imagem ({ $slot1 }, { $slot2 }, { $slot3 }, { $slot4 })

journal.window.import.source.journal.archive.description = importe uma exportação completa de outro diário

journal.window.import.source.journal.archive.name = diário

journal.window.import.source.journal.archive.upload.prompt = envie o arquivo { $slot1 } de exportação do seu diário

journal.window.import.source.linkedin.description = publicações, comentários, conexões, eventos e mensagens de uma exportação do { $slot1 }

journal.window.import.source.linkedin.name = { $slot1 }

journal.window.import.source.linkedin.upload.prompt = escolha o { $slot1 } da sua exportação do { $slot2 }

journal.window.import.source.mem.description = notas e imagens de uma exportação do { $slot1 }

journal.window.import.source.mem.name = { $slot1 }

journal.window.import.source.mem.upload.prompt = escolha o { $slot1 } da sua exportação do { $slot2 }

journal.window.import.source.quick.description = cole um texto ou solte qualquer arquivo para uma importação rápida

journal.window.import.source.quick.name = importação rápida

journal.window.import.source.quick.upload.prompt = cole um texto ou arraste e solte um arquivo

journal.window.import.source.recording.description = importe áudio de reuniões ou conversas

journal.window.import.source.recording.name = áudio de reunião

journal.window.import.source.recording.upload.prompt = envie um arquivo de áudio, vídeo ou imagem

journal.window.import.source.strava.description = importe seus treinos de um download do { $slot1 }

journal.window.import.source.strava.name = { $slot1 }

journal.window.import.source.strava.upload.prompt = envie seu download { $slot2 } do { $slot1 }, ou apenas o { $slot3 } que está dentro dele

journal.window.import.stage.names.audio.segmenting.splitting.audio = dividindo o áudio…

journal.window.import.stage.names.cleanup.finishing.up = finalizando…

journal.window.import.stage.names.detection.detecting.content.type = detectando o tipo de conteúdo…

journal.window.import.stage.names.entities.merging.entities = mesclando entidades…

journal.window.import.stage.names.execution.reading.the.import = lendo a importação…

journal.window.import.stage.names.facets.merging.facets = mesclando facetas…

journal.window.import.stage.names.importing.reading.the.import = lendo a importação…

journal.window.import.stage.names.imports.copying.prior.imports = copiando importações anteriores…

journal.window.import.stage.names.indexing.building.search.index = criando o índice de busca…

journal.window.import.stage.names.initialization.preparing = preparando…

journal.window.import.stage.names.processing.processing.entries = processando entradas…

journal.window.import.stage.names.segmenting.preparing.segments = preparando segmentos…

journal.window.import.stage.names.segments.merging.segments = mesclando segmentos…

journal.window.import.stage.names.transcribing.transcribing.audio = transcrevendo áudio…

journal.window.import.stage.names.transcription.transcribing.audio = transcrevendo áudio…

journal.window.import.stage.names.writing.writing.to.journal = gravando no diário…

journal.window.import.status.completed = concluída

journal.window.import.status.conflict.already.imported = você já importou este arquivo. se excluiu parte dele, recupere essa parte na lixeira ou exclua a importação inteira e importe o arquivo de novo.

journal.window.import.status.conflict.already.started = esta importação já começou. acompanhe o andamento nas suas importações.

journal.window.import.status.conflict.changed = esta importação mudou. atualize a página e tente novamente.

journal.window.import.status.error.failed = falha na importação

journal.window.import.status.error.never.completed = A importação não chegou a terminar

journal.window.import.status.error.unavailable = estado da importação indisponível

journal.window.import.status.error.unconfirmed = não foi possível confirmar que esta importação terminou.

journal.window.import.status.error.with.stage = { $error } ({ $stage })

journal.window.import.status.failed = falha

journal.window.import.status.failed.line.detect = falhou ao verificar o arquivo

journal.window.import.status.failed.line.execution = falhou ao processar o arquivo

journal.window.import.status.failed.line.publication = falhou ao salvar no seu diário

journal.window.import.status.failed.line.timeout = atingiu o tempo limite antes de terminar

journal.window.import.status.pending = pendente

journal.window.import.status.running = em execução

journal.window.import.status.stage.detect = verificando o arquivo

journal.window.import.status.stage.execution = processando o arquivo

journal.window.import.status.stage.finalization = finalizando

journal.window.import.status.stage.interrupted = interrompida

journal.window.import.status.stage.publication = salvando no seu diário

journal.window.import.status.stage.storage = verificando o estado salvo

journal.window.import.status.stage.timeout = tempo limite atingido

journal.window.import.status.stage.unknown = processando

journal.window.import.status.status.unavailable = estado indisponível

journal.window.import.status.stopped = parada

journal.window.import.status.text.any.supported.file = qualquer arquivo compatível

journal.window.import.status.text.failed = falha

journal.window.import.status.text.paste.the.full.path.to.your = cole o caminho completo da sua pasta

journal.window.import.status.text.please.provide.a.file.or.paste = Informe um arquivo ou cole um texto

journal.window.import.status.text.select.a.file.to.import = selecione um arquivo para importar

journal.window.import.status.text.the.date.is.required.before.starting = é preciso informar a data antes de iniciar a importação.

journal.window.import.status.text.unknown.error = erro desconhecido

journal.window.import.status.text.validation.failed = Falha na validação

journal.window.import.status.unavailable.line.storage = não foi possível verificar o estado salvo

journal.window.import.status.unconfirmed = não confirmada

journal.window.import.status.unconfirmed.line.finalization = não foi possível confirmar que terminou

journal.window.import.status.unconfirmed.line.interrupted = interrompida antes de terminar

journal.window.import.status.unconfirmed.line.publication = não foi possível confirmar que foi salva no seu diário

journal.window.import.status.unconfirmed.line.timeout = tempo limite atingido sem confirmação

journal.window.import.strings.activities.activities = atividades

journal.window.import.strings.artifact.paths.artifact.paths = caminhos dos artefatos

journal.window.import.strings.body.didnt.start.didn.t.start = não começou

journal.window.import.strings.body.failed.not.brought.in = não importada

journal.window.import.strings.body.partly.saved.partly.saved = salva em parte

journal.window.import.strings.body.stopped.stopped = parada

journal.window.import.strings.check.status.check.status = verificar o estado

journal.window.import.strings.checking.status.checking.status = verificando o estado…

journal.window.import.strings.collision.title.owner.identity.differs.between.journals = a identidade de titular difere entre os diários

journal.window.import.strings.completed.at.completed.at = concluída em

journal.window.import.strings.completed.completed = concluída

journal.window.import.strings.created.files.created.files = arquivos criados

journal.window.import.strings.date.range.date.range = período

journal.window.import.strings.date.source.date.source = origem da data

journal.window.import.strings.date.source.fallback.import.time.no.date.in.photo = horário da importação (sem data na foto)

journal.window.import.strings.date.source.owner.chosen.by.you = escolhida por você

journal.window.import.strings.date.source.photo.from.photo = da foto

journal.window.import.strings.decisions.decisions = decisões

journal.window.import.strings.delete.import.delete.this.import = excluir esta importação

journal.window.import.strings.detected.time.detected.time = horário detectado

journal.window.import.strings.drawer.unavailable.drawer.renderer.unavailable = exibição do painel indisponível

journal.window.import.strings.entities.entities = entidades

journal.window.import.strings.entries.entries = entradas

journal.window.import.strings.error.error = erro

journal.window.import.strings.facets.facets = facetas

journal.window.import.strings.failed.at.failed.at = falhou em

journal.window.import.strings.failed.failed = falha

journal.window.import.strings.failed.line.failed.while.processing = falhou durante o processamento

journal.window.import.strings.failed.stage.failed.stage = etapa da falha

journal.window.import.strings.file.file = arquivo

journal.window.import.strings.file.size.file.size = tamanho do arquivo

journal.window.import.strings.files.created.files.created = arquivos criados

journal.window.import.strings.files.files = arquivos

journal.window.import.strings.has.gaps.contains.gaps = contém intervalos em falta

journal.window.import.strings.image.description.gap.detail.image.saved.without.visual.description = imagem salva sem descrição visual

journal.window.import.strings.import.time.import.time = horário da importação

journal.window.import.strings.imports.imports = importações

journal.window.import.strings.merge.highlights.merge.highlights = destaques da mesclagem

journal.window.import.strings.merge.summary.merge.summary = resumo da mesclagem

journal.window.import.strings.mime.type.mime.type = tipo MIME

journal.window.import.strings.not.started.not.started = não iniciada

journal.window.import.strings.nothing.to.import.nothing.to.import = nada para importar

journal.window.import.strings.original.file.original.file = arquivo original

journal.window.import.strings.pending.pending = pendente

journal.window.import.strings.photo.fallback.notice.no.date.in.photo.placed.at = sem data na foto · colocada no horário da importação

journal.window.import.strings.preparing.preview.preparing.preview = preparando a prévia…

journal.window.import.strings.preview.failed.couldn.t.prepare.a.preview.try = não foi possível preparar uma prévia. tente novamente.

journal.window.import.strings.preview.import.preview.import = ver prévia da importação

journal.window.import.strings.processing.facts.processing.facts = dados do processamento

journal.window.import.strings.processing.processing = processando…

journal.window.import.strings.profile.link.review.profile.settings = revisar as configurações do perfil

journal.window.import.strings.raw.payload.raw.payload = carga bruta

journal.window.import.strings.running.running = em execução

journal.window.import.strings.saved.saved = salva

journal.window.import.strings.segments.segments = segmentos

journal.window.import.strings.setting.setting = contexto

journal.window.import.strings.source.source = fonte

journal.window.import.strings.stage.stage = etapa

journal.window.import.strings.staged.entities.staged.entities = entidades retidas, não adicionadas

journal.window.import.strings.staging.staging = preparação

journal.window.import.strings.start.import.start.import = iniciar importação

journal.window.import.strings.start.unconfirmed.couldn.t.confirm.whether.the.import = não foi possível confirmar se a importação começou. verifique o estado antes de fazer qualquer outra coisa.

journal.window.import.strings.start.unknown.detail.this.file.is.saved.but.its = este arquivo está salvo, mas o histórico dele não confirma se a importação começou.

journal.window.import.strings.start.unknown.start.status.unknown = estado de início desconhecido

journal.window.import.strings.starting.starting = iniciando…

journal.window.import.strings.status.failed.couldn.t.load.the.import.s = não foi possível carregar o estado da importação. verifique de novo.

journal.window.import.strings.status.unavailable.import.status.unavailable = estado da importação indisponível

journal.window.import.strings.summary.errors.summary.errors = erros do resumo

journal.window.import.strings.target.day.target.day = dia de destino

journal.window.import.strings.unavailable.pages.unavailable.pages = páginas indisponíveis

journal.window.import.strings.unconfirmed.explanation.this.import.couldn.t.be.confirmed = não foi possível confirmar que esta importação terminou.

journal.window.import.strings.unconfirmed.import.unconfirmed = importação não confirmada

journal.window.import.strings.untimed.transcript = nenhum horário de fala foi encontrado neste arquivo, por isso ele entrou como um único segmento no horário de início da importação, com cada linha como está escrita. se suas transcrições marcam horários de um jeito que o diário ainda não lê, { $ask_start }peça para adicionarmos{ $ask_end }.

journal.window.import.strings.upload.facts.upload.facts = dados do envio

journal.window.import.strings.uploaded.at.uploaded.at = enviado em

journal.window.import.strings.view.day.view.that.day = ver esse dia

journal.window.import.switcher.lede = arquivos e exportações que você escolheu importar.

journal.window.import.switcher.review.sr = ({ $count } para revisar)

journal.window.import.takeoutphotos.action.cancel = cancelar a importação

journal.window.import.takeoutphotos.action.confirm =
    { $quantity ->
        [one] importar { $display } foto
        [many] importar { $display } de fotos
       *[other] importar { $display } fotos
    }

journal.window.import.takeoutphotos.action.confirmremaining =
    { $quantity ->
        [one] importar { $display } foto restante
        [many] importar { $display } de fotos restantes
       *[other] importar { $display } fotos restantes
    }

journal.window.import.takeoutphotos.action.finish = concluir importação

journal.window.import.takeoutphotos.action.tryagain = tentar novamente

journal.window.import.takeoutphotos.action.viewimport = ver esta importação

journal.window.import.takeoutphotos.back = voltar para importações

journal.window.import.takeoutphotos.cancelled.heading = importação cancelada

journal.window.import.takeoutphotos.cancelled.nomore = não vão entrar mais fotos. a sua exportação continua onde está.

journal.window.import.takeoutphotos.cancelled.none = nada foi adicionado ao seu diário. a sua exportação continua onde está.

journal.window.import.takeoutphotos.checked =
    { $quantity ->
        [one] { $display } foto verificada onde está.
        [many] { $display } de fotos verificadas onde estão.
       *[other] { $display } fotos verificadas onde estão.
    }

journal.window.import.takeoutphotos.confirmed.body = confirmado. o app solstone no seu computador já pode importar as fotos que você escolheu. volte ao app solstone para acompanhar o andamento. sua exportação continua onde está, como sua cópia principal.

journal.window.import.takeoutphotos.confirmed.bodydevice = confirmado. o app solstone em { $device } já pode importar as fotos que você escolheu. volte ao app solstone para acompanhar o andamento. sua exportação continua onde está, como sua cópia principal.

journal.window.import.takeoutphotos.confirmed.heading = importando suas fotos do Google Takeout

journal.window.import.takeoutphotos.confirmed.waitingclaim = aguardando o app solstone começar a importá-las.

journal.window.import.takeoutphotos.fromdevice = de { $device }

journal.window.import.takeoutphotos.heading = revisar fotos do Google Takeout

journal.window.import.takeoutphotos.heading.finish = concluir a importação de fotos do Google Takeout

journal.window.import.takeoutphotos.heading.resuming = confirmar as fotos restantes do Google Takeout

journal.window.import.takeoutphotos.idle.body = inicie uma análise em importar, no app solstone do seu computador, e depois abra por lá o link de revisão.

journal.window.import.takeoutphotos.idle.heading = nenhuma foto do Google Takeout aguardando revisão

journal.window.import.takeoutphotos.leftout.ambiguous = data ou correspondência incerta

journal.window.import.takeoutphotos.leftout.busymoments = fotos extras em momentos agitados

journal.window.import.takeoutphotos.leftout.footer = nenhum conteúdo de foto é guardado do que ficou de fora. sua exportação fica intacta.

journal.window.import.takeoutphotos.leftout.localdups = duplicatas nesta exportação

journal.window.import.takeoutphotos.leftout.localdupsnote = cópias extras dentro da exportação, consolidadas localmente

journal.window.import.takeoutphotos.leftout.neardups = quase duplicatas

journal.window.import.takeoutphotos.leftout.noise = outras fotos deixadas de fora

journal.window.import.takeoutphotos.leftout.other = outros itens deixados de fora

journal.window.import.takeoutphotos.leftout.outsiderange = fora do período escolhido

journal.window.import.takeoutphotos.leftout.rejected = na lixeira ou deixados de fora

journal.window.import.takeoutphotos.leftout.screenshots = capturas de tela

journal.window.import.takeoutphotos.leftout.shared = fotos compartilhadas

journal.window.import.takeoutphotos.leftout.sharednote = fotos compartilhadas ou de parceiros que você não marcou como favoritas

journal.window.import.takeoutphotos.leftout.trigger =
    { $quantity ->
        [one] { $display } item deixado de fora
        [many] { $display } de itens deixados de fora
       *[other] { $display } itens deixados de fora
    }

journal.window.import.takeoutphotos.leftout.uncertain = origem ou detalhes incertos

journal.window.import.takeoutphotos.leftout.undated = sem data de captura

journal.window.import.takeoutphotos.leftout.undatednote = itens sem uma data de captura confiável ficam de fora

journal.window.import.takeoutphotos.leftout.unreadable = itens ilegíveis

journal.window.import.takeoutphotos.leftout.unsupportedformat = fotos em formatos sem suporte

journal.window.import.takeoutphotos.leftout.unsupportedformatnote = formatos diferentes de JPEG e PNG, como HEIC

journal.window.import.takeoutphotos.leftout.videos = vídeos

journal.window.import.takeoutphotos.localdups =
    { $quantity ->
        [one] { $display } duplicata dentro desta exportação foi consolidada localmente.
        [many] { $display } de duplicatas dentro desta exportação foram consolidadas localmente.
       *[other] { $display } duplicatas dentro desta exportação foram consolidadas localmente.
    }

journal.window.import.takeoutphotos.pinnedrange = período mantido da sua escolha anterior: { $range }.

journal.window.import.takeoutphotos.range.all = tudo

journal.window.import.takeoutphotos.range.allsince = tudo (desde { $earliest })

journal.window.import.takeoutphotos.range.empty = nenhuma foto escolhida neste período. escolha um período maior para importar fotos.

journal.window.import.takeoutphotos.range.heading = quais datas importar

journal.window.import.takeoutphotos.range.oneyear = o último ano

journal.window.import.takeoutphotos.range.sixmonths = os últimos 6 meses

journal.window.import.takeoutphotos.range.thirtydays = os últimos 30 dias

journal.window.import.takeoutphotos.recap.leftout =
    { $quantity ->
        [one] { $display } foto escolhida já tinha sido deixada de fora no seu diário e continuou de fora.
        [many] { $display } de fotos escolhidas já tinham sido deixadas de fora no seu diário e continuaram de fora.
       *[other] { $display } fotos escolhidas já tinham sido deixadas de fora no seu diário e continuaram de fora.
    }

journal.window.import.takeoutphotos.recap.matched =
    { $quantity ->
        [one] { $display } foto escolhida correspondeu a uma foto que já está no seu diário e continua associada a ela.
        [many] { $display } de fotos escolhidas corresponderam a fotos que já estão no seu diário e continuam associadas a elas.
       *[other] { $display } fotos escolhidas corresponderam a fotos que já estão no seu diário e continuam associadas a elas.
    }

journal.window.import.takeoutphotos.recap.received =
    { $quantity ->
        [one] { $display } foto já chegou ao seu diário e continua lá.
        [many] { $display } de fotos já chegaram ao seu diário e continuam lá.
       *[other] { $display } fotos já chegaram ao seu diário e continuam lá.
    }

journal.window.import.takeoutphotos.recap.suppressed =
    { $quantity ->
        [one] { $display } foto escolhida já tinha sido removida do seu diário e continuou de fora.
        [many] { $display } de fotos escolhidas já tinham sido removidas do seu diário e continuaram de fora.
       *[other] { $display } fotos escolhidas já tinham sido removidas do seu diário e continuaram de fora.
    }

journal.window.import.takeoutphotos.resuming.lostack = todas as fotos escolhidas já tinham sido contabilizadas no seu diário. confirme para concluir esta importação sem enviar mais fotos.

journal.window.import.takeoutphotos.resuming.remaining =
    { $quantity ->
        [one] falta { $display } foto para importar.
        [many] faltam { $display } de fotos para importar.
       *[other] faltam { $display } fotos para importar.
    }

journal.window.import.takeoutphotos.stale.body = esta revisão pode ter terminado, sido cancelada ou expirado. inicie uma análise ou uma nova análise em importar, no app solstone do seu computador.

journal.window.import.takeoutphotos.stale.heading = este link de revisão não está mais ativo

journal.window.import.takeoutphotos.stalenotice = esta revisão mudou, então as contagens mais recentes aparecem abaixo.

journal.window.import.takeoutphotos.summary.plain =
    { $quantity ->
        [one] seu diário escolheu { $display } foto memorável.
        [many] seu diário escolheu { $display } de fotos memoráveis.
       *[other] seu diário escolheu { $display } fotos memoráveis.
    }

journal.window.import.takeoutphotos.summary.single =
    { $quantity ->
        [one] seu diário escolheu { $display } foto memorável ({ $date }).
        [many] seu diário escolheu { $display } de fotos memoráveis ({ $date }).
       *[other] seu diário escolheu { $display } fotos memoráveis ({ $date }).
    }

journal.window.import.takeoutphotos.summary.span = seu diário escolheu { $display } fotos memoráveis ({ $earliest } a { $latest }).

journal.window.import.takeoutphotos.tgznote = os arquivos TGZ precisam de uma segunda leitura local no seu computador depois que você confirmar.

journal.window.import.takeoutphotos.thinkingnotsetup = o pensamento ainda não está configurado. essas fotos já podem entrar agora e aguardar para serem descritas.

journal.window.import.takeoutphotos.unavailable.body = seu diário ainda não oferece a revisão de fotos do Google Takeout. atualize seu diário e depois inicie uma análise em importar, no app solstone do seu computador.

journal.window.import.takeoutphotos.unavailable.heading = atualize seu diário para revisar fotos do Google Takeout

journal.window.import.takeoutphotos.units.days =
    { $quantity ->
        [one] { $display } dia
        [many] { $display } de dias
       *[other] { $display } dias
    }

journal.window.import.takeoutphotos.units.gloss = cada foto nova é descrita uma vez para você poder buscá-la. quando seu diário encontra uma cópia exata que já está lá, ele a associa na chegada sem adicionar outra cópia. os dias mais antigos são processados do mais novo para o mais antigo, atrás dos dias recentes. sua exportação continua onde está, como sua cópia principal.

journal.window.import.takeoutphotos.units.heading = o que esta importação vai processar

journal.window.import.takeoutphotos.units.photos =
    { $quantity ->
        [one] { $display } foto
        [many] { $display } de fotos
       *[other] { $display } fotos
    }

journal.window.import.takeoutphotos.units.segments =
    { $quantity ->
        [one] ~{ $display } segmento
        [many] ~{ $display } de segmentos
       *[other] ~{ $display } segmentos
    }

journal.window.import.takeoutphotos.units.thoughts =
    { $quantity ->
        [one] ~{ $display } pensamento
        [many] ~{ $display } de pensamentos
       *[other] ~{ $display } pensamentos
    }

journal.window.import.takeoutphotos.unreadableskipped =
    { $quantity ->
        [one] { $display } item não pôde ser lido durante a análise e foi ignorado.
        [many] { $display } de itens não puderam ser lidos durante a análise e foram ignorados.
       *[other] { $display } itens não puderam ser lidos durante a análise e foram ignorados.
    }

journal.window.import.takeoutphotos.unsupportedskipped =
    { $quantity ->
        [one] { $display } foto em um formato sem suporte foi ignorada durante a análise.
        [many] { $display } de fotos em formatos sem suporte foram ignoradas durante a análise.
       *[other] { $display } fotos em formatos sem suporte foram ignoradas durante a análise.
    }

journal.window.import.takeoutphotos.updateerror = não foi possível conectar ao seu diário para atualizar esta revisão. tente novamente.

journal.window.import.transfer.action.cancel = cancelar

journal.window.import.transfer.browser.note = deixe esta página aberta até terminar. se parar, escolher o mesmo arquivo de novo neste navegador continua de onde parou.

journal.window.import.transfer.checking = { $filename } · verificando o arquivo completo

journal.window.import.transfer.detail.progress = { $filename } · { $sent } de { $total } ({ $percent }%)

journal.window.import.transfer.discard.action = descartar envio

journal.window.import.transfer.discard.body.device = descarta os { $sent } enviados até agora para o seu diário, então você vai precisar começar o envio de novo. nada muda no seu { $device }.

journal.window.import.transfer.discard.body.empty = interrompe este envio, então você vai precisar começar de novo. nada muda no seu dispositivo.

journal.window.import.transfer.discard.body.generic = descarta os { $sent } enviados até agora para o seu diário, então você vai precisar começar o envio de novo. nada muda no seu dispositivo.

journal.window.import.transfer.discard.keep.paused = manter o envio em pausa

journal.window.import.transfer.discard.keep.uploading = continuar enviando

journal.window.import.transfer.discard.title = descartar este envio?

journal.window.import.transfer.error.expired = esta importação não concluída não está mais aberta. tente novamente para começar do zero.

journal.window.import.transfer.error.integrity = o arquivo não chegou intacto. tente enviar de novo.

journal.window.import.transfer.error.no.space = não há espaço suficiente para este arquivo de { $total } agora. libere espaço onde o seu diário fica ou cancele as importações não concluídas e tente novamente.

journal.window.import.transfer.paused.device.detail = { $filename } · { $sent } de { $total } · vai continuar daqui quando o envio for retomado no seu { $device }

journal.window.import.transfer.paused.device.heading = em pausa · do seu { $device }

journal.window.import.transfer.paused.generic.detail = { $filename } · { $sent } de { $total } · vai continuar daqui quando o envio for retomado

journal.window.import.transfer.paused.generic.heading = em pausa · de um dispositivo pareado

journal.window.import.transfer.paused.other.browser.detail = { $filename } · { $sent } de { $total } · escolha o mesmo arquivo de novo naquele navegador para continuar daqui

journal.window.import.transfer.paused.other.browser.heading = em pausa · de um navegador

journal.window.import.transfer.paused.retrying.detail = { $filename } · { $sent } de { $total } · vai continuar tentando enquanto esta página estiver aberta

journal.window.import.transfer.paused.this.browser.detail = { $filename } · { $sent } de { $total } · escolha o mesmo arquivo de novo neste navegador para continuar daqui

journal.window.import.transfer.paused.this.browser.heading = em pausa · deste navegador

journal.window.import.transfer.receiving.browser = recebendo de um navegador

journal.window.import.transfer.receiving.device = recebendo do seu { $device }

journal.window.import.transfer.receiving.generic = recebendo de um dispositivo pareado

journal.window.import.transfer.sending.this.browser = enviando deste navegador

journal.window.import.unit.record = item

journal.window.import.unit.records = itens

journal.window.import.upload.accepted.formats = aceita { $formats }

journal.window.import.upload.duplicate.running = esta importação já está em andamento.

journal.window.import.upload.duplicate.running.named = esta importação já está em andamento como { $import_id }.

journal.window.import.upload.duplicate.saved = este arquivo já tinha sido preparado.

journal.window.import.upload.duplicate.saved.named = este arquivo já tinha sido preparado como { $import_id }.

journal.window.import.upload.saved.named = { $name }: salvo

journal.window.import.upload.saved.setup.unconfirmed = { $name }: salvo, mas não foi possível confirmar a configuração da importação. verifique suas importações antes de escolher de novo.

journal.window.import.visible.text.a.short.note.about.what.this = uma nota curta sobre o que é isto, para ser mais fácil de achar depois

journal.window.import.visible.text.checking.import = verificando a importação…

journal.window.import.visible.text.completed = concluída

journal.window.import.visible.text.configure.and.start = opções

journal.window.import.visible.text.contains.gaps = contém intervalos em falta

journal.window.import.visible.text.content = conteúdo

journal.window.import.visible.text.couldn.t.check.status.reload.to = não foi possível verificar o estado. recarregue para tentar novamente.

journal.window.import.visible.text.couldn.t.load.import.details = não foi possível carregar os detalhes da importação.

journal.window.import.visible.text.couldn.t.load.more.imports = não foi possível carregar mais importações.

journal.window.import.visible.text.couldn.t.load.this.choice.reopen = não foi possível carregar esta escolha. abra a importação de novo para tentar novamente.

journal.window.import.visible.text.couldn.t.save.this.choice.try = não foi possível salvar esta escolha. tente novamente.

journal.window.import.visible.text.date.range = período:

journal.window.import.visible.text.drop.a.file.here.or.choose = solte um arquivo aqui ou escolha um

journal.window.import.visible.text.duration = duração:

journal.window.import.visible.text.entities.seeded = entidades criadas:

journal.window.import.visible.text.entries.written = entradas gravadas:

journal.window.import.visible.text.error = erro:

journal.window.import.visible.text.error.loading.content = erro ao carregar o conteúdo

journal.window.import.visible.text.error.loading.content.variant2 = Erro ao carregar o conteúdo

journal.window.import.visible.text.folder.saved.but.import.setup.could = pasta salva, mas não foi possível confirmar a configuração da importação. verifique suas importações antes de escolhê-la de novo.

journal.window.import.visible.text.import.id = id da importação:

journal.window.import.visible.text.leave.this.empty.to.use.recording = deixe isto vazio para usar os nomes de arquivo das gravações. um manifesto e as gravações dele precisam estar juntos na pasta selecionada. o manifesto pode indicar os próprios horários.

journal.window.import.visible.text.loading = carregando…

journal.window.import.visible.text.loading.content = carregando o conteúdo…

journal.window.import.visible.text.loading.imports = carregando as importações…

journal.window.import.visible.text.no.content.available = Nenhum conteúdo disponível

journal.window.import.visible.text.no.creation.date.was.found.in = nenhuma data de criação foi encontrada neste arquivo. escolha a data dele ou mantenha a data do envio.

journal.window.import.visible.text.no.items.found = nenhum item encontrado

journal.window.import.visible.text.optional = (opcional)

journal.window.import.visible.text.original.saved.description.unavailable = arquivo original salvo (descrição indisponível)

journal.window.import.visible.text.overview = visão geral

journal.window.import.visible.text.overview.unavailable = visão geral indisponível

journal.window.import.visible.text.paste.text.or.drop.a.file = cole um texto ou solte um arquivo. você vai confirmar a data antes de ele entrar.

journal.window.import.visible.text.preparing.preview = preparando a prévia…

journal.window.import.visible.text.preview.import = ver prévia da importação

journal.window.import.visible.text.preview.then.merge.your.archive = veja a prévia e depois mescle seu arquivo compactado

journal.window.import.visible.text.preview.your.recordings = ver prévia das suas gravações

journal.window.import.visible.text.progress = progresso

journal.window.import.visible.text.ready.to.sync.recordings.into.your = pronto para sincronizar as gravações com o seu diário.

journal.window.import.visible.text.saving.folder.this.can.take.a = salvando a pasta… isso pode demorar em uma pasta grande.

journal.window.import.visible.text.select.this.tab.to.browse.imported = selecione esta aba para explorar o conteúdo importado

journal.window.import.visible.text.stalled = parada sem avançar

journal.window.import.visible.text.stalled.no.updates.in.minutes = parada: sem atualizações há 10 minutos.

journal.window.import.visible.text.start.import = iniciar importação

journal.window.import.visible.text.starting = iniciando

journal.window.import.visible.text.status.unavailable = estado indisponível

journal.window.import.visible.text.still.working = ainda em andamento…

journal.window.import.visible.text.the.zip.includes.your.settings.and = o ZIP inclui suas configurações e credenciais. os registros de processamento, os índices e caches que podem ser recriados, as travas e os arquivos temporários ficam de fora. a mesclagem mantém as configurações e as conexões do diário que recebe.

journal.window.import.visible.text.this.import.could.not.be.confirmed = não foi possível confirmar esta importação. verifique suas importações antes de escolher de novo.

journal.window.import.visible.text.this.import.couldn.t.be.confirmed = não foi possível confirmar que esta importação terminou.

journal.window.import.visible.text.this.pdf.uses.its.own.dates = este { $slot1 } usa as próprias datas. você pode escolher uma data para este arquivo.

journal.window.import.visible.text.to.take.a.copy.out.of.this.journal = para tirar uma cópia deste diário, prepare-a na página de exportação.

journal.window.import.visible.text.turn.this.on.if.you.want = vale para esta importação e para futuras importações deste tipo. quando desativado, as cópias enviadas são removidas do seu diário depois da leitura; as importações anteriores continuam como estão.

journal.window.import.visible.text.unconfirmed = não confirmada

journal.window.import.visible.text.unknown.import.source = fonte de importação desconhecida

journal.window.import.visible.text.upload.your.file = envie seu arquivo

journal.window.import.visible.text.uploading.your.file.keep.this.page = enviando seu arquivo… deixe esta página aberta até terminar.

journal.window.import.visible.text.validate = validar

journal.window.import.visible.text.validating = validando

journal.window.import.waiting.heading = aguardando sua revisão

journal.window.import.waiting.review = revisar

journal.window.import.window.explanation.could.not.preview.this.import = não foi possível ver a prévia desta importação

journal.window.import.window.explanation.failed.to.save.import = Falha ao salvar a importação

journal.window.import.window.explanation.failed.to.save.import.settings = Falha ao salvar as configurações da importação

journal.window.import.window.explanation.failed.to.start.import = Falha ao iniciar a importação

journal.window.import.window.explanation.malformed.import.history.response = Resposta do histórico de importações malformada

journal.window.import.window.explanation.stalled.no.updates.in.minutes = parada: sem atualizações há 10 minutos

journal.window.import.window.explanation.thinking.progress.is.unavailable = o andamento do pensamento está indisponível

journal.window.ingest.notice.app.newer = o app solstone nele é mais novo que o seu diário. atualize seu diário.

journal.window.ingest.notice.app.older = o app solstone nele é antigo demais para o seu diário. atualize o app solstone nele.

journal.window.ingest.notice.cleared.named = seu diário voltou a aceitar envios de { $device_name }

journal.window.ingest.notice.cleared.unnamed = seu diário voltou a aceitar envios de um dos seus dispositivos

journal.window.ingest.notice.raised.named = seu diário está recusando envios de { $device_name }

journal.window.ingest.notice.raised.unnamed = seu diário está recusando envios de um dos seus dispositivos

journal.window.ingest.notice.tmux.newer = o solstone for tmux nele é mais novo que o seu diário. atualize seu diário.

journal.window.ingest.notice.tmux.older = o solstone for tmux nele é antigo demais para o seu diário. atualize o solstone for tmux.

journal.window.loading.activities = carregando atividades…

journal.window.loading.agents = carregando agentes…

journal.window.loading.backup = carregando o backup…

journal.window.loading.day = carregando o dia…

journal.window.loading.entities = carregando entidades…

journal.window.loading.facets = carregando as facetas…

journal.window.loading.health = carregando o estado do sistema…

journal.window.loading.home = carregando seu dia…

journal.window.loading.import = carregando as importações…

journal.window.loading.map = carregando o mapa…

journal.window.loading.memories = carregando as lembranças…

journal.window.loading.more = carregando mais…

journal.window.loading.network = carregando dispositivos…

journal.window.loading.profile = carregando o perfil…

journal.window.loading.records = carregando os registros…

journal.window.loading.search = carregando a busca…

journal.window.loading.settings = carregando configurações…

journal.window.loading.sources = carregando as fontes…

journal.window.loading.speakers = carregando vozes…

journal.window.loading.stats = carregando as estatísticas…

journal.window.loading.status = carregando o estado…

journal.window.loading.support = carregando o suporte…

journal.window.loading.thinking = carregando configurações de pensamento…

journal.window.loading.threads = carregando os fios…

journal.window.loading.transcripts = carregando as transcrições…

journal.window.loading.year = carregando o ano…

journal.window.local.access.consent.needed = abrir o acesso local permite que qualquer conta no computador do seu diário, e qualquer programa em execução nele, abra o seu diário sem perguntar. confirme para ativar.

journal.window.local.access.heading = abra o seu diário

journal.window.local.access.instruction.other = abra seu diário pelo app do diário em um mac ou execute { $open_command } em um terminal.

journal.window.local.access.instruction.windows = se este diário for seu, abra-o pelo app do diário ou execute { $open_command } em um terminal.

journal.window.local.access.invalid.open = informe se o acesso local está aberto: { $slot1 } ou { $slot2 }.

journal.window.local.access.link.expired = este link já foi usado ou expirou.

journal.window.local.access.save.failed = não foi possível salvar sua escolha. tente novamente, por favor.

journal.window.local.access.unavailable = esta escolha precisa da conexão privada do seu diário, que não está em execução no computador do seu diário agora. o acesso local continua aberto até ela estar em execução.

journal.window.not.found.detail = A URL solicitada não foi encontrada no servidor. Se você digitou a URL manualmente, verifique a ortografia e tente novamente.

journal.window.not.found.heading = Não encontrado

journal.window.not.found.title = 404 Não encontrado

journal.window.notifications.back = notificações

journal.window.notifications.device.mac.update.named.body = abra o app solstone em { $device_name } para verificar. talvez ainda seja preciso baixar.

journal.window.notifications.device.mac.update.named.title = uma atualização do solstone estava disponível em { $device_name }

journal.window.notifications.device.mac.update.unnamed.body = abra o app solstone naquele mac para verificar. talvez ainda seja preciso baixar.

journal.window.notifications.device.mac.update.unnamed.title = uma atualização do solstone estava disponível em um dos seus macs

journal.window.notifications.device.windows.offline.named.body = não foi possível conectar ao seu diário a partir de { $device_name }. os itens ficam salvos naquele PC enquanto não há conexão. abra o app solstone em { $device_name } para verificar a conexão.

journal.window.notifications.device.windows.offline.named.title = { $device_name } não conseguiu se conectar ao seu diário

journal.window.notifications.device.windows.offline.resolved.named.body = não foi possível conectar ao seu diário a partir de { $device_name }, e depois a conexão voltou. abra o app solstone em { $device_name } se quiser verificar a conexão dele.

journal.window.notifications.device.windows.offline.resolved.unnamed.body = não foi possível conectar ao seu diário a partir daquele PC, e depois a conexão voltou. abra o app solstone lá se quiser verificar a conexão dele.

journal.window.notifications.device.windows.offline.unnamed.body = não foi possível conectar ao seu diário a partir daquele PC. os itens ficam salvos naquele PC enquanto não há conexão. abra o app solstone lá para verificar a conexão.

journal.window.notifications.device.windows.offline.unnamed.title = um dos seus PCs com windows não conseguiu se conectar ao seu diário

journal.window.notifications.device.windows.permission.named.body = uma fonte em { $device_name } precisava de permissão no windows. abra o app solstone em { $device_name } para verificar as fontes dele.

journal.window.notifications.device.windows.permission.named.title = uma fonte em { $device_name } precisava da sua permissão

journal.window.notifications.device.windows.permission.resolved.named.body = uma fonte em { $device_name } precisava de permissão no windows, e isso foi resolvido depois. abra o app solstone em { $device_name } se quiser verificar as fontes dele.

journal.window.notifications.device.windows.permission.resolved.unnamed.body = uma fonte naquele PC precisava de permissão no windows, e isso foi resolvido depois. abra o app solstone naquele PC se quiser verificar as fontes dele.

journal.window.notifications.device.windows.permission.unnamed.body = uma fonte naquele PC precisava de permissão no windows. abra o app solstone naquele PC para verificar as fontes dele.

journal.window.notifications.device.windows.permission.unnamed.title = uma fonte em um dos seus PCs com windows precisava da sua permissão

journal.window.notifications.device.windows.stopped.named.body = a recepção em { $device_name } teve um problema. abra o app solstone em { $device_name } para ver o que aconteceu.

journal.window.notifications.device.windows.stopped.named.title = a recepção teve um problema em { $device_name }

journal.window.notifications.device.windows.stopped.resolved.named.body = a recepção em { $device_name } teve um problema, e isso foi resolvido depois. abra o app solstone em { $device_name } se quiser verificar.

journal.window.notifications.device.windows.stopped.resolved.unnamed.body = a recepção naquele PC teve um problema, e isso foi resolvido depois. abra o app solstone naquele PC se quiser verificar.

journal.window.notifications.device.windows.stopped.unnamed.body = a recepção naquele PC teve um problema. abra o app solstone naquele PC para ver o que aconteceu.

journal.window.notifications.device.windows.stopped.unnamed.title = a recepção teve um problema em um dos seus PCs com windows

journal.window.notifications.devices.empty = nenhum dispositivo está com os alertas ativados

journal.window.notifications.devices.failed = não foi possível carregar esta lista de dispositivos

journal.window.notifications.door.count =
    { $count ->
        [one] { $count } notificação não lida no seu diário
        [many] { $count } de notificações não lidas no seu diário
       *[other] { $count } notificações não lidas no seu diário
    }

journal.window.notifications.door.cta = abrir notificações

journal.window.notifications.door.unknown = notificações recentes

journal.window.notifications.door.zero = tudo em dia

journal.window.notifications.empty = nenhuma notificação ainda

journal.window.notifications.failed = não foi possível abrir este aviso

journal.window.notifications.filter.all = todas

journal.window.notifications.filter.unread =
    { $count ->
        [one] não lida ({ $count })
        [many] não lidas ({ $count })
       *[other] não lidas ({ $count })
    }

journal.window.notifications.group.earlier = anteriores

journal.window.notifications.group.today = hoje

journal.window.notifications.group.yesterday = ontem

journal.window.notifications.kind.security = segurança

journal.window.notifications.loading = carregando notificações...

journal.window.notifications.locked = este diário está bloqueado

journal.window.notifications.mark.all = { $count ->
    [one] marcar { $count } como lida
    [many] marcar todas as { $count } como lidas
   *[other] marcar todas as { $count } como lidas
}

journal.window.notifications.mark.read = marcar como lida

journal.window.notifications.mark.shown = { $count ->
    [one] marcar { $count } exibida aqui como lida
    [many] marcar as { $count } exibidas aqui como lidas
   *[other] marcar as { $count } exibidas aqui como lidas
}

journal.window.notifications.mark.unread = marcar como não lida

journal.window.notifications.more = carregar notificações mais antigas

journal.window.notifications.offline = não é possível conectar ao seu diário agora

journal.window.notifications.old = este diário ainda não guarda um histórico de avisos

journal.window.notifications.open = abrir

journal.window.notifications.open.agents = abrir agentes

journal.window.notifications.open.backup = abrir backup

journal.window.notifications.open.device = ver este dispositivo

journal.window.notifications.open.network = abrir rede

journal.window.notifications.open.status = abrir o estado

journal.window.notifications.open.storage = abrir as configurações de armazenamento

journal.window.notifications.open.thinking = abrir pensamento

journal.window.notifications.page.lede = salvas no seu diário. ler uma aqui fecha o alerta dela nos seus navegadores.

journal.window.notifications.page.title = notificações

journal.window.notifications.permission.allow = permitir alertas

journal.window.notifications.permission.allowed = alertas permitidos

journal.window.notifications.permission.blocked = alertas bloqueados

journal.window.notifications.placeholder.body = você também pode marcar notificações como lidas sem abri-las.

journal.window.notifications.placeholder.title = selecione uma notificação

journal.window.notifications.read = lida

journal.window.notifications.registration = estes dispositivos podem mostrar um alerta. os avisos ficam nesta lista de qualquer forma.

journal.window.notifications.rejected = seu diário não guardou essa mudança

journal.window.notifications.remote.sync = atualizado a partir de outro dispositivo.

journal.window.notifications.remove = remover

journal.window.notifications.remove.confirm.body = isso a tira do seu histórico de notificações em todos os dispositivos.

journal.window.notifications.remove.confirm.cancel = cancelar

journal.window.notifications.remove.confirm.ok = remover

journal.window.notifications.remove.confirm.title = remover esta notificação da sua lista?

journal.window.notifications.remove.note = isso só a remove desta lista. não resolve o problema.

journal.window.notifications.remove.short = remover

journal.window.notifications.remove.warning = isso remove apenas a notificação da sua lista. o aviso em si continua ativo até ser corrigido.

journal.window.notifications.retry = tentar novamente

journal.window.notifications.settings.browser.default = mostrar banners do sistema enquanto uma aba do diário estiver aberta neste navegador.

journal.window.notifications.settings.browser.denied = este navegador bloqueou as notificações deste endereço. permita as notificações deste site nas configurações do navegador e depois recarregue esta visualização.

journal.window.notifications.settings.browser.embedded = quando seu diário é aberto dentro do app solstone, esse app cuida dos alertas deste dispositivo.

journal.window.notifications.settings.browser.granted = os alertas estão ativados neste navegador.

journal.window.notifications.settings.browser.test = enviar alerta de teste

journal.window.notifications.settings.browser.test.failed = o diário não confirmou o teste.

journal.window.notifications.settings.browser.test.saved = salvo no histórico de notificações.

journal.window.notifications.settings.browser.title = alertas neste navegador

journal.window.notifications.settings.browser.turn.on = ativar alertas do navegador

journal.window.notifications.settings.browser.unsupported = este navegador não aceita banners de notificação do sistema. você ainda pode ler tudo no histórico de notificações.

journal.window.notifications.settings.devices.ambiguous = não é possível pausar daqui

journal.window.notifications.settings.devices.ambiguous.note = não é possível associar este registro de alertas a um dispositivo aqui. em vez disso, altere os alertas naquele dispositivo.

journal.window.notifications.settings.devices.empty = nenhum dispositivo pareado se registrou para alertas ainda. ative os alertas no app solstone do seu celular ou computador.

journal.window.notifications.settings.devices.failed = não foi possível carregar a lista de dispositivos pareados.

journal.window.notifications.settings.devices.lede = última vez que cada dispositivo se registrou para alertas. pausar interrompe novos alertas nesse dispositivo sem despareá-lo.

journal.window.notifications.settings.devices.network = abrir rede

journal.window.notifications.settings.devices.pause = pausar alertas

journal.window.notifications.settings.devices.paused = alertas em pausa

journal.window.notifications.settings.devices.paused.note = retomar só tira da pausa os alertas do seu diário. os alertas ainda precisam estar ativados nas configurações desse dispositivo.

journal.window.notifications.settings.devices.registered = último registro: { $time }

journal.window.notifications.settings.devices.resume = retomar alertas

journal.window.notifications.settings.devices.this = este dispositivo

journal.window.notifications.settings.devices.title = dispositivos que recebem alertas

journal.window.notifications.settings.devices.unpair = para desparear um dispositivo do seu diário, abra rede.

journal.window.notifications.settings.history.body = leia todas as notificações salvas no seu diário, mesmo com os alertas desativados.

journal.window.notifications.settings.history.title = histórico de notificações

journal.window.notifications.settled = não há mais nada a fazer aqui.

journal.window.notifications.settled.day = não há mais nada a fazer aqui. isto foi resolvido em { $day }.

journal.window.notifications.stale = a contagem pode estar desatualizada

journal.window.notifications.stale.saved = mostrando notificações salvas de { $time }. a contagem de não lidas pode estar desatualizada.

journal.window.notifications.state.resolved = resolvido

journal.window.notifications.state.withdrawn = retirado

journal.window.notifications.today = ir para hoje

journal.window.notifications.today.count =
    { $count ->
        [one] notificação · { $count }
        [many] notificações · { $count }
       *[other] notificações · { $count }
    }

journal.window.notifications.today.stale = notificações · a contagem pode estar desatualizada

journal.window.notifications.today.unknown = notificações

journal.window.notifications.today.zero = notificações

journal.window.notifications.undo.action = desfazer

journal.window.notifications.undo.text =
    { $count ->
        [one] { $count } notificação marcada como lida. as mais novas continuam não lidas.
        [many] { $count } de notificações marcadas como lidas. as mais novas continuam não lidas.
       *[other] { $count } notificações marcadas como lidas. as mais novas continuam não lidas.
    }

journal.window.notifications.unread = não lida

journal.window.notifications.unread.empty = nenhuma não lida

journal.window.notifications.week.deleted.body = essa reflexão da semana foi excluída, por isso o resumo dela foi removido desta notificação.

journal.window.notifications.week.deleted.title = esta semana não está mais no seu diário

journal.window.notifications.week.failed.body = esta notificação continua não lida até a semana carregar na tela.

journal.window.notifications.week.failed.title = não foi possível carregar esta semana

journal.window.notifications.week.loading = carregando esta semana do seu diário...

journal.window.notifications.week.open = abrir a página da semana

journal.window.security.notice.device.body = o app solstone de lá está sem uma correção de segurança. atualize-o para a versão { $version } ou posterior.

journal.window.security.notice.device.named.title = há uma atualização de segurança pronta para o app solstone em "{ $device_name }"

journal.window.security.notice.device.unnamed.title = há uma atualização de segurança pronta para o app solstone em um dos seus dispositivos

journal.window.security.notice.journal.title = há uma atualização de segurança pronta para o seu diário

journal.window.security.notice.restart.title = reinicie para concluir uma atualização de segurança

journal.window.import.detail.merge.entities.created = { $quantity ->
    [one] { $count } criada
    [many] { $count } criadas
   *[other] { $count } criadas
    }

journal.window.import.detail.merge.entities.merged = { $quantity ->
    [one] { $count } mesclada
    [many] { $count } mescladas
   *[other] { $count } mescladas
    }

journal.window.import.detail.merge.facets.created = { $quantity ->
    [one] { $count } criada
    [many] { $count } criadas
   *[other] { $count } criadas
    }

journal.window.import.detail.merge.facets.merged = { $quantity ->
    [one] { $count } mesclada
    [many] { $count } mescladas
   *[other] { $count } mescladas
    }

journal.window.import.detail.merge.imports.copied = { $quantity ->
    [one] { $count } copiada
    [many] { $count } copiadas
   *[other] { $count } copiadas
    }

journal.window.import.detail.merge.imports.skipped = { $quantity ->
    [one] { $count } ignorada
    [many] { $count } ignoradas
   *[other] { $count } ignoradas
    }

journal.window.import.guide.apple.health.line3.v2 = no seu iphone, abra o app **Saúde**

journal.window.import.guide.apple.health.line4.v2 = toque em **Resumo** e depois na sua foto ou nas suas iniciais, no canto superior direito

journal.window.import.guide.apple.health.line5.v2 = toque em **Exportar Todos os Dados de Saúde** e depois em **Exportar**. um histórico longo pode demorar, então deixe o app aberto até terminar

journal.window.import.guide.apple.journal.line3.v2 = no seu iphone ou ipad, abra **Ajustes**, toque em **Apps**, toque em **Diário**, depois toque em **Exportar Todas as Entradas do Diário** e salve a pasta { $slot1 } em **Arquivos**.

journal.window.import.guide.apple.journal.line4.v2 = no seu mac, abra o **Diário**, escolha **Arquivo > Exportar** e salve a pasta { $slot1 }.

journal.window.notifications.notice.unread = não lida

journal.window.notifications.unread.count = { $count ->
    [one] { $count } não lida
    [many] { $count } não lidas
   *[other] { $count } não lidas
    }

journal.window.body.workout.trash.recovers.until.when = { $when ->
    [today] será apagado hoje a menos que você o recupere.
    [tomorrow] será apagado amanhã a menos que você o recupere.
   *[date] será apagado em { $erase_day } a menos que você o recupere.
    }

journal.window.import.removal.receipt.erase.when.many = { $when ->
    [today] serão apagadas hoje a menos que você as recupere.
    [tomorrow] serão apagadas amanhã a menos que você as recupere.
   *[date] serão apagadas em { $erase_day } a menos que você as recupere.
    }

journal.window.import.removal.receipt.erase.when.one = { $when ->
    [today] será apagada hoje a menos que você a recupere.
    [tomorrow] será apagada amanhã a menos que você a recupere.
   *[date] será apagada em { $erase_day } a menos que você a recupere.
    }

journal.window.import.consent.removal.never.started.many = elas nunca começaram, então não trouxeram nada para o seu diário.

journal.window.import.consent.removal.never.started.one = ela nunca começou, então não trouxe nada para o seu diário.

journal.window.import.consent.removal.never.started.own.erase = isto apaga qualquer arquivo original que cada importação guardou e a linha dela no seu histórico de importações.

journal.window.import.consent.removal.never.started.own.move = isto move para a lixeira qualquer arquivo original que cada importação guardou e a linha dela no seu histórico de importações.

journal.window.import.detail.audio.gap.part = { $start } a { $end } da gravação

journal.window.import.detail.audio.gap.recording = { $start } a { $end } da gravação de { $recorded }

journal.window.import.detail.audio.gap.said = { $quantity ->
        [one] parte de uma gravação não pôde ser lida, então ela não está no seu diário. o resto da gravação está.
        [many] partes de { $count } de gravações não puderam ser lidas, então elas não estão no seu diário. o resto de cada uma está.
       *[other] partes de { $count } gravações não puderam ser lidas, então elas não estão no seu diário. o resto de cada uma está.
    }

journal.window.import.detail.audio.gap.step.app = se o arquivo original ainda estiver em { $app }, reproduza-o lá para verificar o que falta. seu diário não vai tentar novamente.

journal.window.import.detail.audio.gap.step.file = se você ainda tiver o arquivo original, reproduza-o para verificar o que falta. seu diário não vai tentar novamente.

journal.window.import.detail.details.label = detalhes

journal.window.import.history.count.imports = { $import_quantity ->
        [one] { $imports } importação
        [many] { $imports } de importações
       *[other] { $imports } importações
    }

journal.window.import.import.delete.copy.waits.erase = isto não foi apagado porque uma importação ou outra exclusão ainda está em andamento. tente novamente quando ela terminar.

journal.window.import.import.delete.copy.waits.move = isto não foi movido porque uma importação ou outra exclusão ainda está em andamento. tente novamente quando ela terminar.

journal.window.import.removal.date.added = adicionada em { $day }

journal.window.import.import.delete.copy.originals.go.many = a mídia original dos segmentos delas que está na lixeira é apagada junto com elas.

journal.window.import.import.delete.copy.originals.go.one = a mídia original dos segmentos dela que está na lixeira é apagada junto com ela.

journal.window.import.import.delete.copy.originals.stay.many = os originais danificados dos segmentos delas continuam na lixeira até a data em que serão apagados. depois que as importações forem apagadas, não será possível recuperá-los.

journal.window.import.import.delete.copy.originals.stay.one = os originais danificados dos segmentos dela continuam na lixeira até a data em que serão apagados. depois que a importação for apagada, não será possível recuperá-los.

journal.window.import.import.delete.copy.shared.note = isto ficou porque o registro do seu diário da entrada ({ $day }, { $time }) está danificado. essa entrada, compartilhada com outra importação, talvez seja a única cópia que restou. exclua essa entrada na página de lembranças e tente novamente.

journal.window.body.hide.copy.check = verificar

journal.window.body.hide.copy.no.answer.hide.day = os dados do corpo de { $day } talvez já estejam ocultos.

journal.window.body.hide.copy.no.answer.unhide.day = os dados do corpo de { $day } talvez já não estejam mais ocultos.

journal.window.body.hide.data.not.hidden = os dados do corpo de { $day } não estão ocultos.

journal.window.import.leave.file.question = o arquivo que você escolheu não foi importado. se você sair agora, vai precisar escolhê-lo de novo. sair mesmo assim?

journal.setup.request.failed = não foi possível concluir essa etapa. tente novamente.

journal.setup.request.unanswered = sem resposta

journal.window.notifications.security.original = aviso original: { $title }

journal.window.notifications.security.resolved = aviso de atualização de segurança resolvido

journal.window.notifications.security.withdrawn = aviso de atualização de segurança retirado

journal.window.import.ox.detail.document.choice = este arquivo não é uma exportação que o seu diário reconhece. mesmo assim, você pode trazê-lo como documento para ler e buscar.

journal.window.notifications.security.resolved.device = aviso de atualização de segurança para "{ $device_name }" resolvido

journal.window.notifications.security.withdrawn.device = aviso de atualização de segurança para "{ $device_name }" retirado

journal.window.import.detail.merge.choices.hidden = os lugares ou nomes que você ocultou no arquivo compactado também estão ocultos aqui.
