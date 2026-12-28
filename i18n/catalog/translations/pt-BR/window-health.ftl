journal.setup.doctor.blocked = falha bloqueante no doctor

journal.setup.doctor.failed.status = doctor concluído com estado { $status }

journal.setup.doctor.incomplete = o fluxo JSONL do doctor terminou sem { $event }

journal.setup.doctor.silent = doctor não informou progresso por { $seconds } s

journal.setup.doctor.timeout = doctor esgotou o tempo após { $seconds } s

journal.setup.doctor.unreadable = falha ao interpretar o JSON do doctor

journal.setup.mark.error = não foi possível carregar a marca do seu diário. tente novamente.

journal.setup.mark.help = uma marca única para o seu diário. um celular ou outro computador que você parear também a mostra, para você verificar.

journal.setup.mark.permanence = continuar faz desta a marca do seu diário de vez.

journal.setup.mark.title = marca do seu diário

journal.setup.mark.try.another = tentar outra

journal.window.calendar.note.added = Evento de calendário adicionado

journal.window.calendar.note.added.titled = Evento de calendário adicionado: { $title }

journal.window.calendar.note.attendee.owner = { $name }, você

journal.window.calendar.note.attendee.pair = { $attendees }; { $attendee }

journal.window.calendar.note.attendee.status = { $name } ({ $status })

journal.window.calendar.note.calendar = Calendário: { $calendar }

journal.window.calendar.note.calendar.account = Calendário: { $calendar } ({ $account })

journal.window.calendar.note.changed = Evento de calendário alterado

journal.window.calendar.note.changed.titled = Evento de calendário alterado: { $title }

journal.window.calendar.note.date = { $weekday }, { $day } de { $month } de { $year }

journal.window.calendar.note.invited = Pessoas convidadas: { $attendees }

journal.window.calendar.note.invited.more =
    { $remaining ->
        [one] Pessoas convidadas: { $attendees }; e mais { $remaining }
        [many] Pessoas convidadas: { $attendees }; e mais { $remaining }
       *[other] Pessoas convidadas: { $attendees }; e mais { $remaining }
    }

journal.window.calendar.note.notes = Notas: { $notes }

journal.window.calendar.note.recorded = Registrado em: { $date }, { $time } ({ $offset })

journal.window.calendar.note.removed = Evento de calendário removido

journal.window.calendar.note.removed.titled = Evento de calendário removido: { $title }

journal.window.calendar.note.repeats = Repetição: { $repeats }

journal.window.calendar.note.when.across.days = Quando: { $start_date }, { $start_time } até { $end_date }, { $end_time }

journal.window.calendar.note.when.across.days.zoned = Quando: { $start_date }, { $start_time } até { $end_date }, { $end_time } ({ $zone })

journal.window.calendar.note.when.all.day = Quando: { $date }, o dia todo

journal.window.calendar.note.when.all.days = Quando: { $start_date } até { $end_date }, o dia todo

journal.window.calendar.note.when.same.day = Quando: { $date }, { $start_time } até { $end_time }

journal.window.calendar.note.when.same.day.zoned = Quando: { $date }, { $start_time } até { $end_time } ({ $zone })

journal.window.calendar.note.when.time = Quando: { $date }, { $time }

journal.window.calendar.note.when.time.zoned = Quando: { $date }, { $time } ({ $zone })

journal.window.calendar.note.where = Local: { $location }

journal.window.export.action.prepare.full = preparar cópia completa

journal.window.export.action.prepare.light = preparar cópia sem mídia processada

journal.window.export.breakdown.always.excluded = registros de processamento, índices de busca reconstruíveis, caches, arquivos de trava e arquivos temporários ficam de fora.

journal.window.export.breakdown.col.category = categoria

journal.window.export.breakdown.col.size = tamanho

journal.window.export.breakdown.col.status = nesta cópia

journal.window.export.breakdown.counting = contando…

journal.window.export.breakdown.external.note = as fontes em que você escolheu não manter os arquivos originais contêm o que seu diário extraiu, junto com referências.

journal.window.export.breakdown.intro = uma gravação só pode ficar de fora depois que seu diário tiver uma transcrição ou descrição dela, ou confirmar que ela está vazia.

journal.window.export.breakdown.offloaded.amount = { $size } · { $days }

journal.window.export.breakdown.offloaded.note = não armazenada neste diário; o registro da liberação de espaço e as configurações de backup ficam no ZIP

journal.window.export.breakdown.offloaded.title = já está só no backup

journal.window.export.breakdown.processed.note = { $files }, incluindo áudio importado · transcrições e descrições permanecem

journal.window.export.breakdown.processed.title = áudio e vídeo processados

journal.window.export.breakdown.rest.note = { $files } · transcrições, resumos, fotos, arquivos originais de importação que você manteve, configurações e credenciais

journal.window.export.breakdown.rest.title = todo o restante

journal.window.export.breakdown.status.backup = só no backup

journal.window.export.breakdown.status.included = incluído

journal.window.export.breakdown.status.none = nenhum

journal.window.export.breakdown.status.omitted = de fora

journal.window.export.breakdown.status.unreadable = registro ilegível

journal.window.export.breakdown.summary = o que está incluído e o que fica de fora

journal.window.export.breakdown.unknown = desconhecido

journal.window.export.breakdown.unprocessed.note = { $files } · ainda não processados, com falha ou mantidos pelas verificações do seu diário

journal.window.export.breakdown.unprocessed.title = outros áudios e vídeos

journal.window.export.browser.hint = você vai precisar de cerca de { $size } livres onde quer que salve esta cópia.

journal.window.export.browser.started.body = seu navegador ou app define onde o arquivo é salvo e quando termina. se parar, retome por lá ou selecione baixar cópia de novo enquanto esta cópia continuar pronta.

journal.window.export.browser.started.title = download iniciado

journal.window.export.busy.other = outro dispositivo está preparando ou baixando uma cópia do seu diário no momento. tente novamente quando ele terminar.

journal.window.export.cancelled.body = a cópia parcial foi removida e o espaço foi liberado no { $drive }.

journal.window.export.cancelled.title = preparação cancelada

journal.window.export.check.again = verificar de novo

journal.window.export.days.count =
    { $count ->
        [one] { $count } dia
        [many] { $count } de dias
       *[other] { $count } dias
    }

journal.window.export.days.formatted =
    { $quantity ->
        [one] { $count } dia
        [many] { $count } de dias
       *[other] { $count } dias
    }

journal.window.export.disambig.backup = backup: cópias criptografadas contínuas, em uma programação. configure ou restaure na página de backup.

journal.window.export.disambig.export = exportar: um ZIP portátil e avulso deste diário, incluindo suas configurações e credenciais.

journal.window.export.disambig.merge = mesclar: junte dias, entidades, facetas e importações de outro diário neste aqui, sem alterar as configurações e conexões deste diário. comece pela página de importações.

journal.window.export.disambig.summary = exportar, fazer backup ou mesclar?

journal.window.export.drive.journal = disco do seu diário

journal.window.export.drive.label.journal = disco do diário

journal.window.export.drive.label.temp = disco temporário do diário

journal.window.export.drive.temp = disco temporário do seu diário

journal.window.export.err.checksum.action = tentar salvar novamente

journal.window.export.err.checksum.body = o arquivo baixado não passou na verificação, então qualquer arquivo que já existia nesse local ficou intacto. tente salvar novamente.

journal.window.export.err.checksum.title = o arquivo salvo não correspondeu ao seu diário

journal.window.export.err.copy.unconfirmed.action = verificar a cópia atual

journal.window.export.err.copy.unconfirmed.body = não foi possível confirmar que esta ainda é a mesma cópia preparada, então o salvamento incompleto foi descartado e qualquer arquivo que já existia nesse local ficou intacto. verifique a cópia atual antes de salvar novamente.

journal.window.export.err.copy.unconfirmed.title = não foi possível confirmar esta cópia preparada

journal.window.export.err.dest.write.body = o disco foi desconectado ou recusou a gravação. não foi possível salvar seu progresso nele. reconecte o disco ou escolha outro local.

journal.window.export.err.dest.write.title = não foi possível terminar de gravar no disco escolhido

journal.window.export.err.erased.body = itens foram apagados permanentemente da lixeira, então a cópia preparada anterior foi removida. prepare uma nova cópia quando quiser.

journal.window.export.err.erased.title = cópia preparada removida depois que itens foram apagados da lixeira

journal.window.export.err.expired.action = preparar uma nova cópia

journal.window.export.err.expired.body = esta cópia ficou 24 horas sem uso e foi removida para liberar espaço. prepare uma nova cópia quando quiser.

journal.window.export.err.expired.title = a cópia preparada expirou

journal.window.export.err.generic.body = algo interrompeu a preparação, então nenhum ZIP parcial foi mantido. tente novamente e, se parar de novo, procure ajuda.

journal.window.export.err.generic.title = não foi possível preparar esta cópia

journal.window.export.err.no.space.action = escolher sem mídia processada

journal.window.export.err.no.space.macos = a cópia incompleta foi removida e o espaço foi liberado. tente uma cópia sem mídia processada ou exporte direto para um disco externo pelo terminal de administrador do app do diário no seu mac.

journal.window.export.err.no.space.macos.light = a cópia incompleta foi removida e o espaço foi liberado. libere espaço no { $drive } ou exporte direto para um disco externo pelo terminal de administrador do app do diário no seu mac.

journal.window.export.err.no.space.other = a cópia incompleta foi removida e o espaço foi liberado. tente uma cópia sem mídia processada ou exporte direto para um disco externo por um terminal no computador do seu diário.

journal.window.export.err.no.space.other.light = a cópia incompleta foi removida e o espaço foi liberado. libere espaço no { $drive } ou exporte direto para um disco externo por um terminal no computador do seu diário.

journal.window.export.err.no.space.title = o { $drive } ficou sem espaço

journal.window.export.err.revoked.body = seu diário parou de aceitar este dispositivo, então a transferência parou e a cópia preparada foi removida. pareie este dispositivo novamente e depois prepare uma nova cópia.

journal.window.export.err.revoked.title = este dispositivo não consegue conectar ao seu diário

journal.window.export.err.source.changed.action = preparar novamente

journal.window.export.err.source.changed.body = algo no seu diário mudou antes de a compactação terminar, então nenhum ZIP parcial foi mantido. tente preparar novamente.

journal.window.export.err.source.changed.title = seu diário mudou durante a compactação

journal.window.export.files.count =
    { $count ->
        [one] { $count } arquivo
        [many] { $count } de arquivos
       *[other] { $count } arquivos
    }

journal.window.export.files.formatted =
    { $quantity ->
        [one] { $count } arquivo
        [many] { $count } de arquivos
       *[other] { $count } arquivos
    }

journal.window.export.measuring.initial = contando seu diário. se for grande, pode levar um tempo.

journal.window.export.mode.full.label = cópia completa

journal.window.export.mode.full.restore = restaurar esta cópia traz de volta seu diário como ele está agora, incluindo a reprodução e o reprocessamento das gravações deste diário.

journal.window.export.mode.full.summary = tudo o que está neste diário agora: seus dias, resumos, entidades, facetas, transcrições, áudio e vídeo originais, fotos, importações, configurações e credenciais.

journal.window.export.mode.group.label = modo de cópia

journal.window.export.mode.light.label = sem mídia processada

journal.window.export.mode.light.restore = você não pode reproduzir nem reprocessar o que fica de fora, a menos que também esteja no seu backup.

journal.window.export.mode.light.summary = deixa de fora áudio e vídeo que seu diário já processou. todo o restante permanece, incluindo suas configurações e credenciais.

journal.window.export.mode.needs.space = precisa de mais espaço

journal.window.export.mode.savings = deixa de fora { $size } de áudio e vídeo processados

journal.window.export.move.step1 = salve ou baixe esta cópia e confirme que terminou (os apps solstone atualizados a verificam quando você usa salvar cópia; caso contrário, confira o checksum SHA-256).

journal.window.export.move.step2 = pare o diário antigo antes de iniciar o novo. não execute os dois ao mesmo tempo.

journal.window.export.move.step3 = extraia o ZIP no computador novo, escolha essa pasta ao configurar seu diário e verifique alguns dias recentes, além do estado da rede e do backup.

journal.window.export.move.step4 = quando o novo diário estiver funcionando sem problemas, exclua o ZIP temporário e aposente a cópia antiga.

journal.window.export.move.summary = vai levar seu diário para um computador novo?

journal.window.export.offload.degraded.body = algumas gravações mais antigas podem estar só no seu backup e não estar neste ZIP. mantenha seu backup e procure ajuda antes de aposentar este diário.

journal.window.export.offload.degraded.title = não foi possível ler todo o registro do que a liberação de espaço de mídia moveu

journal.window.export.offload.healthy.body = { $size } de gravações retiradas para liberar espaço não estão neste diário e não vão estar neste ZIP. suas configurações de backup e o registro da liberação de espaço estão incluídos, então um diário restaurado ainda pode trazer esses dias de volta se você tiver seu backup e sua chave de recuperação.

journal.window.export.offload.healthy.link = restaurar primeiro os dias do backup

journal.window.export.offload.healthy.title = há { $days } de gravações mais antigas só no seu backup

journal.window.export.offload.paused.body = { $size } de gravações retiradas para liberar espaço não estão neste diário e não vão estar neste ZIP. seu backup está em pausa agora, então retome ou verifique o backup antes de aposentar este diário.

journal.window.export.offload.paused.title = há { $days } de gravações mais antigas só no seu backup em pausa

journal.window.export.offload.unreachable.body = { $size } de gravações retiradas para liberar espaço não estão neste diário e não vão estar neste ZIP. como seu backup não está acessível agora, verifique o backup antes de aposentar este diário.

journal.window.export.offload.unreachable.title = há { $days } de gravações mais antigas só no seu backup inacessível

journal.window.export.open.backup = abrir backup

journal.window.export.preparing.background = seu diário prepara isso em segundo plano. você pode fechar esta janela ou sair desta página e voltar quando a cópia estiver pronta.

journal.window.export.preparing.cancel = cancelar preparação

journal.window.export.preparing.cancelling = cancelando e liberando espaço…

journal.window.export.preparing.full = preparando sua cópia completa

journal.window.export.preparing.light = preparando sua cópia sem mídia processada

journal.window.export.preparing.progress = { $done } de { $total } compactados · { $files_done } de { $files_total }

journal.window.export.preparing.scanning = verificando seu diário antes de compactar…

journal.window.export.preparing.verifying = verificando a cópia preparada…

journal.window.export.ready.changed.body = você ainda pode baixar esta cópia ou descartá-la para preparar uma nova.

journal.window.export.ready.changed.title = seu diário mudou desde que esta cópia foi preparada

journal.window.export.ready.checksum.copied = copiado

journal.window.export.ready.checksum.copy = copiar checksum

journal.window.export.ready.contents.full = incluídos: { $days }, { $files }, áudio e vídeo originais deste diário, fotos, importações guardadas, configurações e credenciais.

journal.window.export.ready.contents.light = incluídos: { $days }, { $files }, transcrições, resumos, fotos, importações guardadas, mídia não processada, configurações e credenciais. ficaram de fora: { $omitted_size } de áudio e vídeo processados ({ $omitted_files }).

journal.window.export.ready.contents.summary = verificar o que está nesta cópia

journal.window.export.ready.credentials = esta cópia inclui suas configurações e credenciais. trate o arquivo salvo como uma chave privada e descarte a cópia preparada depois de salvá-lo. uma cópia sem uso é removida automaticamente após 24 horas de inatividade.

journal.window.export.ready.discard = descartar cópia

journal.window.export.ready.discard.active = há um download em andamento. pare a transferência primeiro ou espere terminar antes de descartar.

journal.window.export.ready.discard.keep = manter

journal.window.export.ready.discard.prompt = descartar esta cópia preparada e liberar { $size } no { $drive }?

journal.window.export.ready.discarded.body = espaço liberado no { $drive }: { $size }.

journal.window.export.ready.discarded.title = cópia preparada descartada

journal.window.export.ready.download = baixar cópia

journal.window.export.ready.meta = { $mode } · { $size } · preparada às { $when }

journal.window.export.ready.save = salvar cópia…

journal.window.export.ready.title = cópia pronta

journal.window.export.space.both.macos = o { $drive } tem { $free } livres. preparar até a cópia menor exige cerca de { $light }. libere espaço no { $drive } ou exporte direto para um disco externo pelo terminal de administrador do app do diário no seu mac.

journal.window.export.space.both.other = o { $drive } tem { $free } livres. preparar até a cópia menor exige cerca de { $light }. libere espaço no { $drive } ou exporte direto para um disco externo por um terminal no computador do seu diário.

journal.window.export.space.both.title = não há espaço livre suficiente no { $drive }

journal.window.export.space.choose.another = escolher outro local

journal.window.export.space.cli.macos = no menu journal do app do diário, no mac onde seu diário é executado, escolha abrir o terminal de administrador e execute (isso grava direto no disco externo, sem preparar uma segunda cópia no computador do seu diário):

journal.window.export.space.cli.other = em um terminal no computador onde seu diário é executado, execute (isso grava direto no disco externo, sem preparar uma segunda cópia no computador do seu diário):

journal.window.export.space.cli.summary = exportar direto para um disco externo

journal.window.export.space.device.desktop.body = esta cópia tem { $needed } e esse disco tem { $free } livres. escolha outro disco ou prepare uma cópia sem mídia processada ({ $light }).

journal.window.export.space.device.desktop.body.light = esta cópia tem { $needed } e esse disco tem { $free } livres. escolha outro disco com mais espaço livre.

journal.window.export.space.device.desktop.title = não há espaço livre suficiente no disco escolhido

journal.window.export.space.device.mobile.body = esta cópia tem { $needed } e este dispositivo tem { $free } livres. escolha uma cópia sem mídia processada ({ $light }), salve em um disco externo ou baixe por um computador.

journal.window.export.space.device.mobile.body.light = esta cópia tem { $needed } e este dispositivo tem { $free } livres. libere espaço, salve em um disco externo ou baixe por um computador.

journal.window.export.space.device.mobile.title = não há espaço livre suficiente neste dispositivo

journal.window.export.space.ok = { $drive }: { $free } livres · preparar esta cópia exige cerca de { $needed }

journal.window.export.space.switch.light = mudar para sem mídia processada

journal.window.export.space.tight.macos = preparar uma cópia completa exige cerca de { $needed } no { $drive }, e há { $free } livres. você pode preparar aqui uma cópia sem mídia processada ({ $light }) ou gravar uma cópia completa direto em um disco externo pelo terminal de administrador do app do diário no seu mac.

journal.window.export.space.tight.other = preparar uma cópia completa exige cerca de { $needed } no { $drive }, e há { $free } livres. você pode preparar aqui uma cópia sem mídia processada ({ $light }) ou gravar uma cópia completa direto em um disco externo por um terminal no computador do seu diário.

journal.window.export.space.tight.title = não há espaço livre suficiente no { $drive } para uma cópia completa

journal.window.export.subtitle = prepare um ZIP portátil do seu diário para guardar ou levar para outro computador.

journal.window.export.title = exportação

journal.window.export.transfer.awake = mantendo este computador ativo enquanto salva.

journal.window.export.transfer.cancel = cancelar salvamento

journal.window.export.transfer.cleanup.body = sua cópia salva foi verificada. remover a cópia preparada libera espaço em disco e remove a cópia extra das suas credenciais.

journal.window.export.transfer.cleanup.discard = descartar cópia preparada

journal.window.export.transfer.cleanup.keep = manter por 24 horas

journal.window.export.transfer.cleanup.title = liberar { $size } no { $drive } agora?

journal.window.export.transfer.destination = destino: { $dest }

journal.window.export.transfer.handed.body = verifique no app Arquivos se o salvamento terminou e depois descarte a cópia preparada aqui para liberar espaço.

journal.window.export.transfer.handed.provider.body = verifique nesse local se o salvamento terminou e depois descarte a cópia preparada aqui para liberar espaço.

journal.window.export.transfer.handed.provider.title = cópia entregue ao local que você escolheu

journal.window.export.transfer.handed.title = cópia entregue ao app Arquivos

journal.window.export.transfer.mobile.keep.open = mantenha o app solstone aberto durante transferências grandes ou pause e retome depois.

journal.window.export.transfer.pause = pausar

journal.window.export.transfer.paused.body = { $done } de { $total } salvos até agora. seu progresso fica guardado neste dispositivo e vai continuar de onde parou.

journal.window.export.transfer.paused.disconnected = a conexão com seu diário foi perdida. quando ela voltar, escolha "retomar transferência".

journal.window.export.transfer.paused.relay = passou a usar o retransmissor. transferências grandes demoram mais fora da sua rede local.

journal.window.export.transfer.paused.title = transferência em pausa

journal.window.export.transfer.progress.lan = { $done } de { $total } · { $rate } · pela rede local

journal.window.export.transfer.progress.plain = { $done } de { $total }

journal.window.export.transfer.progress.relay = { $done } de { $total } · { $rate } · pelo retransmissor

journal.window.export.transfer.resume = retomar transferência

journal.window.export.transfer.reveal.explorer = mostrar no Explorador de Arquivos

journal.window.export.transfer.reveal.files = mostrar em Arquivos

journal.window.export.transfer.reveal.finder = mostrar no Finder

journal.window.export.transfer.rolling = esta cópia continua pronta enquanto sua transferência estiver ativa.

journal.window.export.transfer.saved.body = { $size } salvos e verificados com o checksum do seu diário.

journal.window.export.transfer.saved.title = cópia salva e verificada

journal.window.export.transfer.saving.computer = salvando neste computador

journal.window.export.transfer.saving.device = salvando neste dispositivo

journal.window.export.transfer.saving.mac = salvando neste mac

journal.window.export.transfer.verifying = verificando o arquivo salvo…

journal.window.health.accessible.label.active = ativo

journal.window.health.accessible.label.none = nenhum

journal.window.health.accessible.label.services.all.running = serviços: todos em execução

journal.window.health.accessible.label.services.need.attention = serviços: precisam de atenção

journal.window.health.accessible.label.services.status.unavailable = serviços: estado indisponível

journal.window.health.accessible.label.services.warning = serviços: aviso

journal.window.health.accessible.label.stale = desatualizado

journal.window.health.accessible.label.stale.not.responding = desatualizado, sem resposta

journal.window.health.accessible.name.health.loading = estado do sistema: carregando

journal.window.health.accessible.name.health.summary.metrics = métricas resumidas do estado do sistema

journal.window.health.accessible.name.queues.loading = filas: carregando

journal.window.health.accessible.name.schedules.loading = programações: carregando

journal.window.health.accessible.name.services.loading = serviços: carregando

journal.window.health.accessible.name.set.aside.work.pages = páginas de trabalhos separados

journal.window.health.accessible.name.status.loading = estado: carregando

journal.window.health.accessible.name.status.summary.metrics = métricas resumidas de estado

journal.window.health.accessible.name.tasks.loading = tarefas: carregando

journal.window.health.accessible.name.thinking.loading = pensamento: carregando

journal.window.health.action.a.required.field.is.missing = falta um campo obrigatório.

journal.window.health.action.import.retry.from.stage.stage.will.be.available.in = A nova tentativa de importação a partir da etapa{ $slot1 }{ $stage }{ $slot2 }estará disponível em uma atualização futura

journal.window.health.action.import.retry.will.be.available.in.a.future.update = A nova tentativa de importação estará disponível em uma atualização futura

journal.window.health.action.missing.day = Falta { $slot1 }

journal.window.health.action.missing.import.id = Falta { $slot1 }

journal.window.health.action.missing.unit = Falta { $slot1 }

journal.window.health.action.no.model.is.chosen.yet.choose.one.in.thinking = nenhum modelo foi escolhido ainda. escolha um em pensamento e tente novamente.

journal.window.health.action.one.of.those.values.couldn.t.be.used = não foi possível usar um desses valores.

journal.window.health.action.pause.backfill.save.failed = não foi possível salvar essa configuração agora.

journal.window.health.action.reprocess.failed.cause = falha ao reprocessar:{ $slot1 }{ $cause }

journal.window.health.action.retry.identity.invalid = identidade de nova tentativa inválida

journal.window.health.action.retry.record.unrecognized = registro de nova tentativa não reconhecido

journal.window.health.action.saved.request.could.not.be.read = não foi possível ler a solicitação salva

journal.window.health.action.that.day.couldn.t.be.used = não foi possível usar esse dia.

journal.window.health.action.that.work.has.changed.since.this.list.was.checked = esse trabalho mudou desde que esta lista foi verificada. atualizando o estado dele.

journal.window.health.action.that.work.is.no.longer.set.aside = esse trabalho não está mais separado

journal.window.health.action.the.background.service.could.not.be.reached.the.safety = não foi possível conectar ao serviço em segundo plano. a suspensão de segurança continua em vigor.

journal.window.health.action.the.retry.could.not.be.checked = não foi possível verificar a nova tentativa.

journal.window.health.action.the.safety.hold.is.still.in.place.checking.the = a suspensão de segurança continua em vigor. verificando o estado do diário de novo.

journal.window.health.action.the.source.still.cannot.be.read.as.usable.media = ainda não é possível ler o arquivo de origem como mídia utilizável. substitua-o antes de tentar novamente

journal.window.health.action.this.work.is.still.held.after.checking.its.source = este trabalho continua retido depois da verificação da origem

journal.window.health.action.unknown.reprocess.flavor = Tipo de reprocessamento desconhecido

journal.window.health.action.you.can.only.reprocess.past.days.today.and.future = você só pode reprocessar dias passados. hoje e os próximos dias ainda não estão prontos.

journal.window.health.action.your.request.is.saved.it.will.run.when.your = sua solicitação foi salva. ela será executada quando o serviço em segundo plano do seu diário iniciar.

journal.window.health.action.your.retry.request.is.saved.the.journal.will.check = sua solicitação de nova tentativa foi salva. o diário vai verificar este trabalho antes de tentar novamente.

journal.window.health.agent.errors.many = erros hoje

journal.window.health.agent.errors.one = erro hoje

journal.window.health.backlog.action.process.now = priorizar dia

journal.window.health.backlog.action.redo.scratch = refazer textos gerados

journal.window.health.backlog.bucket.description = alguns dias têm nova tentativa automática; outros precisam da sua ajuda. cada dia mostra o estado atual.

journal.window.health.backlog.bucket.heading = dias que precisam de ajuda

journal.window.health.backlog.catching.up.day = { $day } ainda está sendo posto em dia →

journal.window.health.backlog.confirm.redo.scratch = refazer este dia inteiro do zero? isso refaz as partes já concluídas, então vai demorar mais.

journal.window.health.backlog.day.badge = travado

journal.window.health.backlog.media.error = não foi possível verificar a mídia que aguarda agora.

journal.window.health.backlog.media.segments =
    { $quantity ->
        [one] { $count } segmento aguardando o processamento de mídia
        [many] { $count } de segmentos aguardando o processamento de mídia
       *[other] { $count } segmentos aguardando o processamento de mídia
    }

journal.window.health.backlog.queued.feedback = solicitação salva; o trabalho de hoje vem primeiro

journal.window.health.backlog.scope = dias recentes

journal.window.health.backlog.search.edges.failed = não foi possível concluir as atualizações de vínculos para a busca após várias tentativas.

journal.window.health.backlog.search.prune.guarded =
    { $quantity ->
        [one] fora do seu diário agora: { $gone } de { $indexed } dia indexado. a busca ainda mantém as entradas desse dia.
        [many] fora do seu diário agora: { $gone } de { $indexed } de dias indexados. a busca ainda mantém as entradas desses dias.
       *[other] fora do seu diário agora: { $gone } de { $indexed } dias indexados. a busca ainda mantém as entradas desses dias.
    }

journal.window.health.backlog.search.prune.guarded.generic = a busca ainda mantém entradas de dias que não estão no seu diário agora.

journal.window.health.backlog.search.review.integrity = revisar em integridade do diário

journal.window.health.backlog.verdict.scoped = { $scope }: { $verdict }

journal.window.health.backlog.verdict.with.waiting.link = { $verdict } { $waiting_link_start }ver o que está aguardando →{ $waiting_link_end }

journal.window.health.brain.brain.record.unavailable = registro do cérebro indisponível

journal.window.health.brain.check.again = verificar de novo

journal.window.health.brain.thinking.status.unavailable = estado do pensamento indisponível

journal.window.health.brain.unknown = desconhecido

journal.window.health.button.label.allow.older.work = permitir trabalho mais antigo

journal.window.health.button.label.back.to.dashboard = ← voltar ao painel

journal.window.health.button.label.check.again = verificar de novo

journal.window.health.button.label.clear = limpar

journal.window.health.button.label.export = exportar

journal.window.health.button.label.follow = acompanhar

journal.window.health.button.label.next = avançar

journal.window.health.button.label.previous = anterior

journal.window.health.button.label.try.again = tentar novamente

journal.window.health.capture.audio.sounds =
    { $quantity ->
        [one] { $count } som detectado
        [many] { $count } de sons detectados
       *[other] { $count } sons detectados
    }

journal.window.health.capture.audio.sounds.saving =
    { $quantity ->
        [one] { $count } som detectado · salvando
        [many] { $count } de sons detectados · salvando
       *[other] { $count } sons detectados · salvando
    }

journal.window.health.capture.screen.displays =
    { $quantity ->
        [one] recebendo { $count } tela, ~{ $minute_quantity ->
            [one] { $minutes } min
            [many] { $minutes } min
           *[other] { $minutes } min
        }
        [many] recebendo { $count } de telas, ~{ $minute_quantity ->
            [one] { $minutes } min
            [many] { $minutes } min
           *[other] { $minutes } min
        }
       *[other] recebendo { $count } telas, ~{ $minute_quantity ->
            [one] { $minutes } min
            [many] { $minutes } min
           *[other] { $minutes } min
        }
    }

journal.window.health.capture.terminal.snapshots =
    { $quantity ->
        [one] adicionando { $count } instantâneo, ~{ $minute_quantity ->
            [one] { $minutes } min
            [many] { $minutes } min
           *[other] { $minutes } min
        }
        [many] adicionando { $count } de instantâneos, ~{ $minute_quantity ->
            [one] { $minutes } min
            [many] { $minutes } min
           *[other] { $minutes } min
        }
       *[other] adicionando { $count } instantâneos, ~{ $minute_quantity ->
            [one] { $minutes } min
            [many] { $minutes } min
           *[other] { $minutes } min
        }
    }

journal.window.health.device.activity.last.added = última adição { $age }

journal.window.health.device.activity.last.reported = último estado informado { $age }

journal.window.health.device.activity.paired = pareado { $age }

journal.window.health.device.capture.idle =
    { $seconds_quantity ->
        [one] inativo: { $seconds } s
        [many] inativo: { $seconds } s
       *[other] inativo: { $seconds } s
    }

journal.window.health.device.delivery.last.known = último estado conhecido: { $status }

journal.window.health.device.delivery.unavailable = não foi possível verificar o estado da entrega.

journal.window.health.device.delivery.unavailable.checked = não foi possível verificar o estado da entrega. última verificação bem-sucedida: { $checked_at }.

journal.window.health.device.delivery.unavailable.checked.rows = não foi possível verificar o estado da entrega. última verificação bem-sucedida: { $checked_at }. as linhas abaixo mostram essa última verificação.

journal.window.health.device.delivery.unavailable.rows = não foi possível verificar o estado da entrega. as linhas abaixo mostram essa última verificação.

journal.window.health.device.processing.queued =
    { $queue_quantity ->
        [one] na fila: { $queued }
        [many] na fila: { $queued }
       *[other] na fila: { $queued }
    }

journal.window.health.device.processing.running.and.queued =
    { $running_quantity ->
        [one] em execução ({ $running }, +{ $queue_quantity ->
            [one] { $queued } na fila
            [many] { $queued } na fila
           *[other] { $queued } na fila
        })
        [many] em execução ({ $running }, +{ $queue_quantity ->
            [one] { $queued } na fila
            [many] { $queued } na fila
           *[other] { $queued } na fila
        })
       *[other] em execução ({ $running }, +{ $queue_quantity ->
            [one] { $queued } na fila
            [many] { $queued } na fila
           *[other] { $queued } na fila
        })
    }

journal.window.health.device.processing.running.count =
    { $running_quantity ->
        [one] em execução ({ $running })
        [many] em execução ({ $running })
       *[other] em execução ({ $running })
    }

journal.window.health.device.processing.running.with.queue =
    { $queue_quantity ->
        [one] em execução (+{ $queued } na fila)
        [many] em execução (+{ $queued } na fila)
       *[other] em execução (+{ $queued } na fila)
    }

journal.window.health.device.source.technical.details = detalhes técnicos: { $source }

journal.window.health.device.upload.count =
    { $quantity ->
        [one] { $count } envio recusado
        [many] { $count } de envios recusados
       *[other] { $count } envios recusados
    }

journal.window.health.device.upload.count.since =
    { $quantity ->
        [one] { $count } envio recusado desde { $day }
        [many] { $count } de envios recusados desde { $day }
       *[other] { $count } envios recusados desde { $day }
    }

journal.window.health.device.upload.count.source =
    { $quantity ->
        [one] { $source }: { $count } envio recusado
        [many] { $source }: { $count } de envios recusados
       *[other] { $source }: { $count } envios recusados
    }

journal.window.health.device.upload.count.source.since =
    { $quantity ->
        [one] { $source }: { $count } envio recusado desde { $day }
        [many] { $source }: { $count } de envios recusados desde { $day }
       *[other] { $source }: { $count } envios recusados desde { $day }
    }

journal.window.health.device.upload.reason.code = código do motivo: { $code }

journal.window.health.device.upload.unknown = um envio foi recusado

journal.window.health.device.upload.unknown.since = um envio foi recusado desde { $day }

journal.window.health.device.upload.unknown.source = { $source }: um envio foi recusado

journal.window.health.device.upload.unknown.source.since = { $source }: um envio foi recusado desde { $day }

journal.window.health.devices.recently.quiet = sem atividade recente

journal.window.health.disclosure.label.inspection.details = detalhes do exame

journal.window.health.errors.advice.import = a importação falhou. verifique o arquivo de origem e tente novamente ou { $log_link_start }veja os registros do importador de arquivos{ $log_link_end }.

journal.window.health.errors.advice.import.stage = a importação falhou na etapa { $stage }. verifique o arquivo de origem e tente novamente ou { $log_link_start }veja os registros do importador de arquivos{ $log_link_end }.

journal.window.health.errors.advice.service = erro de serviço detectado. { $log_link_start }veja os registros do gerenciador do sistema{ $log_link_end } para mais detalhes.

journal.window.health.errors.advice.thinking = erros de pensamento costumam se resolver na próxima execução. { $log_link_start }veja os registros do ambiente de execução do modelo{ $log_link_end } para mais detalhes.

journal.window.health.errors.filter.day = mostrando os erros de { $day }

journal.window.health.errors.filter.day.talent = mostrando os erros de { $day } em { $talent }

journal.window.health.errors.filter.today = mostrando os erros de hoje

journal.window.health.errors.filter.today.talent = mostrando os erros de hoje em { $talent }

journal.window.health.glance.catching.up =
    { $quantity ->
        [one] pondo em dia { $count } tarefa em segundo plano. última atualização { $age }.
        [many] pondo em dia { $count } de tarefas em segundo plano. última atualização { $age }.
       *[other] pondo em dia { $count } tarefas em segundo plano. última atualização { $age }.
    }

journal.window.health.glance.checkin.stale = uma execução do diário em { $run } parou de fazer contato com o seu diário.

journal.window.health.glance.checkins.stale =
    { $quantity ->
        [one] { $count } execução do diário em { $runs } parou de fazer contato com o seu diário.
        [many] { $count } de execuções do diário pararam de fazer contato com o seu diário: { $runs }.
       *[other] { $count } execuções do diário pararam de fazer contato com o seu diário: { $runs }.
    }

journal.window.health.glance.device.failing = seu diário não conseguiu aceitar os envios de { $device }.

journal.window.health.glance.device.security = o app solstone em { $device } precisa de uma atualização de segurança.

journal.window.health.glance.device.silent = { $device } não adiciona nada ao seu diário há { $age }.

journal.window.health.glance.device.silent.no.age = { $device } não adicionou nada ao seu diário recentemente.

journal.window.health.glance.devices.count.many =
    { $quantity ->
        [one] { $count } dispositivo está adicionando ao seu diário.
        [many] { $count } de dispositivos estão adicionando ao seu diário.
       *[other] { $count } dispositivos estão adicionando ao seu diário.
    }

journal.window.health.glance.devices.empty.no.devices.are.paired.yet = nenhum dispositivo está pareado ainda.

journal.window.health.glance.devices.failing =
    { $quantity ->
        [one] seu diário não conseguiu aceitar os envios de { $count } dispositivo: { $devices }.
        [many] seu diário não conseguiu aceitar os envios de { $count } de dispositivos: { $devices }.
       *[other] seu diário não conseguiu aceitar os envios de { $count } dispositivos: { $devices }.
    }

journal.window.health.glance.devices.inspect = examinar dispositivo

journal.window.health.glance.devices.manage.manage.in.network = gerenciar na rede →

journal.window.health.glance.devices.not.adding.recently = precisa de atenção

journal.window.health.glance.devices.pair.pair.a.device = parear um dispositivo →

journal.window.health.glance.devices.security =
    { $quantity ->
        [one] o app solstone em { $count } dispositivo precisa de uma atualização de segurança: { $devices }.
        [many] o app solstone em { $count } de dispositivos precisa de uma atualização de segurança: { $devices }.
       *[other] o app solstone em { $count } dispositivos precisa de uma atualização de segurança: { $devices }.
    }

journal.window.health.glance.devices.see.see.your.devices.in.network = ver seus dispositivos na rede →

journal.window.health.glance.devices.silent =
    { $quantity ->
        [one] { $count } dispositivo não adicionou nada ao seu diário recentemente: { $devices }.
        [many] { $count } de dispositivos não adicionaram nada ao seu diário recentemente: { $devices }.
       *[other] { $count } dispositivos não adicionaram nada ao seu diário recentemente: { $devices }.
    }

journal.window.health.glance.glance.checking.checking.where.your.journal.stands = verificando a situação do seu diário…

journal.window.health.glance.glance.client.one.of.your.devices.hasn.t = um dos seus dispositivos não se conectou ao seu diário recentemente.

journal.window.health.glance.glance.devices.delivery.from.some.of.your.devices = a entrega de alguns dos seus dispositivos não é conhecida agora.

journal.window.health.glance.glance.devices.your.devices.delivery.status.is.unavailable = o estado da entrega dos seus dispositivos está indisponível agora.

journal.window.health.glance.glance.services.the.journal.s.services.couldn.t = não foi possível conectar aos serviços do diário. verifique se seu diário está em execução.

journal.window.health.glance.glance.work.queued.work.status.is.unavailable.right = o estado do trabalho na fila está indisponível agora.

journal.window.health.glance.glance.work.some.queued.work.is.on.hold = parte do trabalho na fila está em espera para uma verificação de segurança.

journal.window.health.glance.integrity.action = revisar integridade

journal.window.health.glance.integrity.attention =
    { $quantity ->
        [one] { $count } problema de integridade do diário precisa de atenção.
        [many] { $count } de problemas de integridade do diário precisam de atenção.
       *[other] { $count } problemas de integridade do diário precisam de atenção.
    }

journal.window.health.glance.integrity.incomplete = a última verificação de integridade do diário não foi concluída.

journal.window.health.glance.integrity.unavailable = não foi possível ler a última verificação de integridade do diário.

journal.window.health.glance.observe.local.your.journal.s.computer.isn.t = o computador do seu diário ainda não está informando dados.

journal.window.health.glance.observe.unknown.can.t.identify.your.journal.s = ainda não é possível identificar o computador do seu diário.

journal.window.health.glance.service.attention = 1 serviço precisa de atenção: { $services }.

journal.window.health.glance.services.attention =
    { $quantity ->
        [one] { $count } serviço precisa de atenção: { $services }.
        [many] { $count } de serviços precisam de atenção: { $services }.
       *[other] { $count } serviços precisam de atenção: { $services }.
    }

journal.window.health.glance.work.retry =
    { $quantity ->
        [one] { $count } item separado pode ter uma nova tentativa.
        [many] { $count } de itens separados podem ter uma nova tentativa.
       *[other] { $count } itens separados podem ter uma nova tentativa.
    }

journal.window.health.heading.checking.device.activity = verificando a atividade dos dispositivos…

journal.window.health.heading.device.activity.is.unavailable.right.now = a atividade dos dispositivos está indisponível agora.

journal.window.health.heading.health.state.couldn.t.be.loaded = não foi possível carregar o estado do sistema

journal.window.health.heading.no.device.is.reporting.live.activity = nenhum dispositivo está informando atividade ao vivo agora.

journal.window.health.heading.no.devices.are.linked.to.your = nenhum dispositivo está vinculado ao seu diário ainda.

journal.window.health.heading.status.state.couldn.t.be.loaded = não foi possível carregar o estado

journal.window.health.history.caught.up.since = histórico processado a partir de { $day }

journal.window.health.history.cost.consent = concluir { $recordings } segmentos mais antigos, { $day_outputs } resultados diários e { $activities } atividades usa o modelo que você escolheu e pode gerar cobranças do seu provedor. o trabalho de hoje vem primeiro.

journal.window.health.history.rate.hourly = cerca de { $rate } por hora

journal.window.health.importer.open.import = abrir importação

journal.window.health.integrity.action.check.from.start = verificar desde o início

journal.window.health.integrity.action.check.now = verificar agora

journal.window.health.integrity.action.checking = verificando…

journal.window.health.integrity.action.failed = não foi possível concluir essa ação agora. tente novamente.

journal.window.health.integrity.action.finish.check = concluir verificação

journal.window.health.integrity.action.run.check.now = executar verificação agora

journal.window.health.integrity.action.verify.originals = verificar arquivos originais

journal.window.health.integrity.action.verifying.originals = verificando arquivos originais…

journal.window.health.integrity.action.working = em andamento…

journal.window.health.integrity.badge.incomplete = incompleta

journal.window.health.integrity.badge.maintenance = manutenção

journal.window.health.integrity.badge.needs.attention = precisa de atenção

journal.window.health.integrity.badge.not.checked = ainda não verificada

journal.window.health.integrity.badge.ok = ok

journal.window.health.integrity.badge.unavailable = indisponível

journal.window.health.integrity.check.failed = não foi possível executar a verificação de integridade agora. tente novamente.

journal.window.health.integrity.coverage.body = verifica as configurações, os registros aposentados de entidades e facetas, as definições de facetas, os arquivos de transcrição e de registro salvos, linha por linha, o estado do índice de busca, os arquivos de entrada separados, o espaço em disco e se os arquivos originais esperados estão presentes e não estão vazios. execute "verificar arquivos originais" para conferir os checksums salvos no disco.

journal.window.health.integrity.coverage.trigger = o que esta verificação abrange

journal.window.health.integrity.details.trigger = detalhes

journal.window.health.integrity.facets.body = adicionar uma faceta a traz de volta às suas visualizações. mover uma faceta para a lixeira leva junto tudo o que está salvo nela, e você pode recuperá-la de lá até a data em que será apagada.

journal.window.health.integrity.facets.files =
    { $quantity ->
        [one] { $count } arquivo
        [many] { $count } de arquivos
       *[other] { $count } arquivos
    }

journal.window.health.integrity.facets.newest = mais recente: { $day }

journal.window.health.integrity.facets.title =
    { $quantity ->
        [one] { $count } faceta no seu diário não está nas suas configurações
        [many] { $count } de facetas no seu diário não estão nas suas configurações
       *[other] { $count } facetas no seu diário não estão nas suas configurações
    }

journal.window.health.integrity.finding.checksum.mismatch.body.import = este arquivo de importação preservado não corresponde mais ao checksum salvo quando ele chegou. restaure uma cópia a partir do backup ou importe o arquivo de origem novamente.

journal.window.health.integrity.finding.checksum.mismatch.body.segment = este arquivo original não corresponde mais ao checksum salvo quando ele chegou. restaure uma cópia a partir do backup, se você tiver uma, ou mova o arquivo alterado para a lixeira, mantendo intactos a transcrição ou o texto salvo.

journal.window.health.integrity.finding.checksum.mismatch.title = arquivo original alterado no disco

journal.window.health.integrity.finding.damaged.core.body.config = não foi possível ler corretamente o arquivo principal de configurações do seu diário. restaure-o a partir de um backup, se você tiver um.

journal.window.health.integrity.finding.damaged.core.body.entities.retired = não foi possível ler corretamente o registro das entidades mescladas e excluídas. restaure-o a partir de um backup, se você tiver um.

journal.window.health.integrity.finding.damaged.core.body.facet = não foi possível ler corretamente um arquivo de definição de faceta. restaure-o a partir de um backup ou revise as facetas nas configurações.

journal.window.health.integrity.finding.damaged.core.body.facets.retired = não foi possível ler corretamente o registro das facetas mescladas e renomeadas. restaure-o a partir de um backup, se você tiver um.

journal.window.health.integrity.finding.damaged.core.body.other = não foi possível ler corretamente um item do diário. restaure-o a partir de um backup, se você tiver um.

journal.window.health.integrity.finding.damaged.core.title = não foi possível ler o arquivo de um item do diário

journal.window.health.integrity.finding.damaged.transcript.action =
    { $quantity ->
        [one] separar linha danificada
        [many] separar linhas danificadas
       *[other] separar linhas danificadas
    }

journal.window.health.integrity.finding.damaged.transcript.body.kept =
    { $valid_quantity ->
        [one] { $valid } linha legível continua intacta.
        [many] { $valid } de linhas legíveis continuam intactas.
       *[other] { $valid } linhas legíveis continuam intactas.
    }

journal.window.health.integrity.finding.damaged.transcript.body.kept.tail =
    { $valid_quantity ->
        [one] danificado no fim do arquivo. { $valid } linha legível continua intacta.
        [many] danificado no fim do arquivo. { $valid } de linhas legíveis continuam intactas.
       *[other] danificado no fim do arquivo. { $valid } linhas legíveis continuam intactas.
    }

journal.window.health.integrity.finding.damaged.transcript.body.none = nenhuma linha legível foi encontrada neste arquivo.

journal.window.health.integrity.finding.damaged.transcript.confirm.action = separar

journal.window.health.integrity.finding.damaged.transcript.confirm.body =
    { $quantity ->
        [one] seu diário vai mover a linha danificada para um arquivo ao lado, na mesma pasta, e manter todas as linhas válidas. nada é excluído.
        [many] seu diário vai mover as linhas danificadas para um arquivo ao lado, na mesma pasta, e manter todas as linhas válidas. nada é excluído.
       *[other] seu diário vai mover as linhas danificadas para um arquivo ao lado, na mesma pasta, e manter todas as linhas válidas. nada é excluído.
    }

journal.window.health.integrity.finding.damaged.transcript.confirm.title =
    { $quantity ->
        [one] separar { $count } linha danificada?
        [many] separar { $count } de linhas danificadas?
       *[other] separar { $count } linhas danificadas?
    }

journal.window.health.integrity.finding.damaged.transcript.detail = { $path } · danificadas: { $damaged } · válidas: { $valid }

journal.window.health.integrity.finding.damaged.transcript.done =
    { $quantity ->
        [one] linha danificada movida para um arquivo ao lado.
        [many] linhas danificadas movidas para um arquivo ao lado.
       *[other] linhas danificadas movidas para um arquivo ao lado.
    }

journal.window.health.integrity.finding.damaged.transcript.title =
    { $quantity ->
        [one] { $count } linha danificada em um arquivo salvo de transcrição ou de registro
        [many] { $count } de linhas danificadas em um arquivo salvo de transcrição ou de registro
       *[other] { $count } linhas danificadas em um arquivo salvo de transcrição ou de registro
    }

journal.window.health.integrity.finding.heal.recurrence.body = reparos repetidos podem indicar que o disco onde seu diário fica está com defeito ou que outro programa está sincronizando a mesma pasta. verifique se o disco tem erros e confirme que a pasta do seu diário não está dentro de uma pasta sincronizada com a nuvem.

journal.window.health.integrity.finding.heal.recurrence.title = seu diário precisou se reparar mais de uma vez nesta semana

journal.window.health.integrity.finding.low.disk.body = { $free } livres ({ $used }% ocupado). novas gravações e atualizações da busca podem parar se o disco encher.

journal.window.health.integrity.finding.low.disk.body.short = novas gravações e atualizações da busca podem parar se o disco encher.

journal.window.health.integrity.finding.low.disk.title = o espaço onde seu diário fica está acabando

journal.window.health.integrity.finding.missing.original.action = registrar como ausente

journal.window.health.integrity.finding.missing.original.body = este arquivo original não está no disco e nenhuma remoção foi registrada. a transcrição ou o texto salvo continua intacto.

journal.window.health.integrity.finding.missing.original.confirm.action = registrar como ausente

journal.window.health.integrity.finding.missing.original.confirm.body = isso remove o alerta desta entrada e registra que o arquivo original está ausente no disco. a transcrição ou o texto salvo continua intacto, e o armazenamento ainda o conta como ausente, sem registro de exclusão.

journal.window.health.integrity.finding.missing.original.confirm.title = registrar este arquivo original como ausente?

journal.window.health.integrity.finding.missing.original.done = arquivo original registrado como ausente.

journal.window.health.integrity.finding.missing.original.title = arquivo original ausente sem registro de exclusão

journal.window.health.integrity.finding.quarantined.ingest.body = seu diário separou este arquivo de entrada porque não foi possível colocá-lo no lugar automaticamente. baixe uma cópia para examiná-lo ou mova-o para a lixeira.

journal.window.health.integrity.finding.quarantined.ingest.confirm.body = isso move { $file } para a lixeira, de onde você pode recuperá-lo até a data em que será apagado.

journal.window.health.integrity.finding.quarantined.ingest.confirm.title = mover o arquivo separado para a lixeira?

journal.window.health.integrity.finding.quarantined.ingest.done = arquivo separado movido para a lixeira.

journal.window.health.integrity.finding.quarantined.ingest.download = baixar cópia

journal.window.health.integrity.finding.quarantined.ingest.title = arquivo de entrada separado

journal.window.health.integrity.finding.quarantined.ingest.trash = mover para a lixeira

journal.window.health.integrity.finding.search.action.clear.removed = limpar entradas de dias removidos

journal.window.health.integrity.finding.search.action.rebuild = reconstruir a busca

journal.window.health.integrity.finding.search.action.update = atualizar a busca agora

journal.window.health.integrity.finding.search.body.check.overdue = execute uma atualização da busca para que as alterações e remoções recentes fiquem em dia.

journal.window.health.integrity.finding.search.body.edges.failed = a busca de texto completo ainda funciona, mas as atualizações de vínculos falharam várias vezes.

journal.window.health.integrity.finding.search.body.newer.generation = atualize seu diário para que a busca possa continuar atualizando este índice.

journal.window.health.integrity.finding.search.body.prune.guarded = muitos dias desapareceram de uma vez, então a busca manteve as entradas deles caso algum disco não estivesse conectado. limpe-as quando tiver certeza de que esses dias foram removidos de propósito.

journal.window.health.integrity.finding.search.body.rebuild = reconstrói a busca em segundo plano a partir do seu diário. a busca fica incompleta até terminar, e nada no seu diário muda.

journal.window.health.integrity.finding.search.body.repeated.rebuild = reconstruções repetidas podem indicar que o disco onde seu diário fica está com defeito ou que outro programa está sincronizando a mesma pasta. verifique se o disco tem erros e confirme que a pasta do seu diário não está dentro de uma pasta sincronizada com a nuvem.

journal.window.health.integrity.finding.search.queued = a atualização da busca está na fila em segundo plano. você pode sair desta tela.

journal.window.health.integrity.finding.search.running = uma atualização da busca já está em execução.

journal.window.health.integrity.finding.search.title.check.overdue = a verificação diária da busca não foi concluída recentemente

journal.window.health.integrity.finding.search.title.edges.failed = não foi possível concluir as atualizações de vínculos para a busca

journal.window.health.integrity.finding.search.title.newer.generation = o índice de busca foi gravado por uma versão mais nova do diário

journal.window.health.integrity.finding.search.title.prune.guarded = a busca ainda mantém entradas de dias removidos

journal.window.health.integrity.finding.search.title.rebuild = não foi possível terminar de atualizar a busca

journal.window.health.integrity.finding.search.title.repeated.rebuild = a busca precisou ser reconstruída mais de uma vez nesta semana

journal.window.health.integrity.finding.trash.original.action = mover o arquivo original para a lixeira

journal.window.health.integrity.finding.trash.original.confirm.action = mover para a lixeira

journal.window.health.integrity.finding.trash.original.confirm.body = isso move { $file } para a lixeira, de onde você pode recuperá-lo até a data em que será apagado. a transcrição ou o texto salvo continua intacto.

journal.window.health.integrity.finding.trash.original.confirm.title = mover o arquivo original para a lixeira?

journal.window.health.integrity.finding.trash.original.done = arquivo original movido para a lixeira.

journal.window.health.integrity.finding.trash.original.not.damaged = nada foi movido. seu diário verificou { $file } de novo e não conseguiu confirmar que o arquivo está danificado.

journal.window.health.integrity.finding.trash.original.not.damaged.unlisted = nada foi movido. seu diário verificou { $file } de novo e não conseguiu confirmar que o arquivo está danificado, então ele não está mais nesta lista.

journal.window.health.integrity.finding.undeclared.facet.action.add = adicionar às configurações

journal.window.health.integrity.finding.undeclared.facet.action.trash = mover para a lixeira

journal.window.health.integrity.finding.undeclared.facet.added = "{ $facet }" foi adicionada às configurações.

journal.window.health.integrity.finding.undeclared.facet.confirm.body = isso move a faceta "{ $facet }" e tudo o que está salvo nela para a lixeira. suas transcrições diárias e os arquivos originais continuam intactos, e você pode recuperá-la da lixeira até a data em que será apagada.

journal.window.health.integrity.finding.undeclared.facet.confirm.title = mover "{ $facet }" para a lixeira?

journal.window.health.integrity.finding.undeclared.facet.trashed = "{ $facet }" foi movida para a lixeira.

journal.window.health.integrity.finding.zero.byte.body = este arquivo original tem 0 bytes no disco, então não há nada nele para abrir. restaure uma cópia a partir do backup, se você tiver uma, ou mova o arquivo para a lixeira. a transcrição ou o texto salvo continua intacto.

journal.window.health.integrity.finding.zero.byte.body.stays = este arquivo tem 0 bytes no disco, então não há nada nele para abrir. ele não é um dos originais que seu diário guarda para este segmento, então não pode ser movido para a lixeira daqui. restaure uma cópia a partir do backup, se você tiver uma.

journal.window.health.integrity.finding.zero.byte.title = arquivo vazio

journal.window.health.integrity.heading = integridade do diário

journal.window.health.integrity.headline.incomplete = a verificação de integridade não foi concluída.

journal.window.health.integrity.headline.maintenance =
    { $quantity ->
        [one] { $count } item de manutenção para revisar.
        [many] { $count } de itens de manutenção para revisar.
       *[other] { $count } itens de manutenção para revisar.
    }

journal.window.health.integrity.headline.needs.attention =
    { $quantity ->
        [one] { $count } problema de integridade precisa da sua atenção.
        [many] { $count } de problemas de integridade precisam da sua atenção.
       *[other] { $count } problemas de integridade precisam da sua atenção.
    }

journal.window.health.integrity.headline.needs.attention.incomplete =
    { $quantity ->
        [one] { $count } problema de integridade encontrado até agora. { $total_quantity ->
            [one] a verificação parou em { $checked } de { $total } dia.
            [many] a verificação parou em { $checked } de { $total } de dias.
           *[other] a verificação parou em { $checked } de { $total } dias.
        }
        [many] { $count } de problemas de integridade encontrados até agora. { $total_quantity ->
            [one] a verificação parou em { $checked } de { $total } dia.
            [many] a verificação parou em { $checked } de { $total } de dias.
           *[other] a verificação parou em { $checked } de { $total } dias.
        }
       *[other] { $count } problemas de integridade encontrados até agora. { $total_quantity ->
            [one] a verificação parou em { $checked } de { $total } dia.
            [many] a verificação parou em { $checked } de { $total } de dias.
           *[other] a verificação parou em { $checked } de { $total } dias.
        }
    }

journal.window.health.integrity.headline.needs.attention.unreadable =
    { $quantity ->
        [one] { $count } problema de integridade encontrado, e { $unreadable_quantity ->
            [one] não foi possível ler { $unreadable } dia.
            [many] não foi possível ler { $unreadable } de dias.
           *[other] não foi possível ler { $unreadable } dias.
        }
        [many] { $count } de problemas de integridade encontrados, e { $unreadable_quantity ->
            [one] não foi possível ler { $unreadable } dia.
            [many] não foi possível ler { $unreadable } de dias.
           *[other] não foi possível ler { $unreadable } dias.
        }
       *[other] { $count } problemas de integridade encontrados, e { $unreadable_quantity ->
            [one] não foi possível ler { $unreadable } dia.
            [many] não foi possível ler { $unreadable } de dias.
           *[other] não foi possível ler { $unreadable } dias.
        }
    }

journal.window.health.integrity.headline.not.checked = nenhuma verificação de integridade foi executada ainda.

journal.window.health.integrity.headline.ok.checksums.full = os itens do seu diário parecem intactos, e os arquivos originais verificados correspondem.

journal.window.health.integrity.headline.ok.checksums.partial = os itens do seu diário parecem intactos, e os arquivos originais verificados correspondem.

journal.window.health.integrity.headline.ok.routine = os itens do seu diário parecem intactos.

journal.window.health.integrity.headline.unavailable = não foi possível ler a última verificação de integridade.

journal.window.health.integrity.link.open.backup = abrir o estado do backup

journal.window.health.integrity.link.open.day = abrir { $day }

journal.window.health.integrity.link.open.facets = abrir configurações de facetas

journal.window.health.integrity.link.open.import = abrir importação

journal.window.health.integrity.link.open.storage = abrir as configurações de armazenamento

journal.window.health.integrity.loading = verificando a integridade do diário…

journal.window.health.integrity.maintenance.heading = manutenção

journal.window.health.integrity.maintenance.show.more =
    { $quantity ->
        [one] mostrar mais { $count } item de manutenção
        [many] mostrar mais { $count } de itens de manutenção
       *[other] mostrar mais { $count } itens de manutenção
    }

journal.window.health.integrity.meta.checked.days =
    { $quantity ->
        [one] { $checked } de { $total } dia verificado · { $when }.
        [many] { $checked } de { $total } de dias verificados · { $when }.
       *[other] { $checked } de { $total } dias verificados · { $when }.
    }

journal.window.health.integrity.meta.checked.none = nenhum dia para verificar ainda · { $when }.

journal.window.health.integrity.meta.disk.live = a verificação do disco em tempo real indicou pouco espaço; ainda não há resultado de uma verificação de integridade.

journal.window.health.integrity.meta.incomplete.both =
    { $total_quantity ->
        [one] { $checked } de { $total } dia verificado antes de parar, e { $quantity ->
            [one] não foi possível ler { $unreadable } dia por causa de um erro de disco ou de permissão.
            [many] não foi possível ler { $unreadable } de dias por causa de um erro de disco ou de permissão.
           *[other] não foi possível ler { $unreadable } dias por causa de um erro de disco ou de permissão.
        }
        [many] { $checked } de { $total } de dias verificados antes de parar, e { $quantity ->
            [one] não foi possível ler { $unreadable } dia por causa de um erro de disco ou de permissão.
            [many] não foi possível ler { $unreadable } de dias por causa de um erro de disco ou de permissão.
           *[other] não foi possível ler { $unreadable } dias por causa de um erro de disco ou de permissão.
        }
       *[other] { $checked } de { $total } dias verificados antes de parar, e { $quantity ->
            [one] não foi possível ler { $unreadable } dia por causa de um erro de disco ou de permissão.
            [many] não foi possível ler { $unreadable } de dias por causa de um erro de disco ou de permissão.
           *[other] não foi possível ler { $unreadable } dias por causa de um erro de disco ou de permissão.
        }
    }

journal.window.health.integrity.meta.incomplete.budget =
    { $total_quantity ->
        [one] { $checked } de { $total } dia verificado antes de atingir o limite de tempo. { $quantity ->
            [one] { $remaining } dia ainda não foi verificado.
            [many] { $remaining } de dias ainda não foram verificados.
           *[other] { $remaining } dias ainda não foram verificados.
        }
        [many] { $checked } de { $total } de dias verificados antes de atingir o limite de tempo. { $quantity ->
            [one] { $remaining } dia ainda não foi verificado.
            [many] { $remaining } de dias ainda não foram verificados.
           *[other] { $remaining } dias ainda não foram verificados.
        }
       *[other] { $checked } de { $total } dias verificados antes de atingir o limite de tempo. { $quantity ->
            [one] { $remaining } dia ainda não foi verificado.
            [many] { $remaining } de dias ainda não foram verificados.
           *[other] { $remaining } dias ainda não foram verificados.
        }
    }

journal.window.health.integrity.meta.incomplete.unreadable =
    { $total_quantity ->
        [one] { $checked } de { $total } dia verificado. { $quantity ->
            [one] não foi possível ler { $unreadable } dia por causa de um erro de disco ou de permissão.
            [many] não foi possível ler { $unreadable } de dias por causa de um erro de disco ou de permissão.
           *[other] não foi possível ler { $unreadable } dias por causa de um erro de disco ou de permissão.
        }
        [many] { $checked } de { $total } de dias verificados. { $quantity ->
            [one] não foi possível ler { $unreadable } dia por causa de um erro de disco ou de permissão.
            [many] não foi possível ler { $unreadable } de dias por causa de um erro de disco ou de permissão.
           *[other] não foi possível ler { $unreadable } dias por causa de um erro de disco ou de permissão.
        }
       *[other] { $checked } de { $total } dias verificados. { $quantity ->
            [one] não foi possível ler { $unreadable } dia por causa de um erro de disco ou de permissão.
            [many] não foi possível ler { $unreadable } de dias por causa de um erro de disco ou de permissão.
           *[other] não foi possível ler { $unreadable } dias por causa de um erro de disco ou de permissão.
        }
    }

journal.window.health.integrity.older.missing.bulk.action = registrar todos como ausentes

journal.window.health.integrity.older.missing.bulk.confirm.body = isso registra esses arquivos originais ausentes mais antigos para que não apareçam mais nesta lista. as transcrições ou os textos salvos continuam intactos, e o armazenamento ainda os conta como ausentes, sem registro de exclusão.

journal.window.health.integrity.older.missing.bulk.confirm.title =
    { $quantity ->
        [one] registrar { $count } arquivo original mais antigo como ausente?
        [many] registrar todos os { $count } de arquivos originais mais antigos como ausentes?
       *[other] registrar todos os { $count } arquivos originais mais antigos como ausentes?
    }

journal.window.health.integrity.older.missing.bulk.done = arquivos originais ausentes mais antigos registrados.

journal.window.health.integrity.older.missing.one.confirm.body = isso registra este arquivo original ausente mais antigo para que não apareça mais nesta lista. a transcrição ou o texto salvo continua intacto, e o armazenamento ainda o conta como ausente, sem registro de exclusão.

journal.window.health.integrity.older.missing.summary =
    { $quantity ->
        [one] { $count } entrada mais antiga está sem o arquivo original, de antes de os registros de exclusão serem guardados.
        [many] { $count } de entradas mais antigas estão sem os arquivos originais, de antes de os registros de exclusão serem guardados.
       *[other] { $count } entradas mais antigas estão sem os arquivos originais, de antes de os registros de exclusão serem guardados.
    }

journal.window.health.integrity.older.missing.trigger = revisar a lista dos mais antigos

journal.window.health.integrity.scope.checksums.full =
    { $quantity ->
        [one] checksum salvo verificado em { $verified } arquivo original guardado · { $when }.
        [many] checksums salvos verificados em { $verified } de arquivos originais guardados · { $when }.
       *[other] checksums salvos verificados em { $verified } arquivos originais guardados · { $when }.
    }

journal.window.health.integrity.scope.checksums.incomplete =
    { $total_quantity ->
        [one] { $verified } de { $total } arquivo original guardado verificado antes de parar · { $when }. não foi possível terminar de verificar todos os arquivos originais guardados de uma só vez.
        [many] { $verified } de { $total } de arquivos originais guardados verificados antes de parar · { $when }. não foi possível terminar de verificar todos os arquivos originais guardados de uma só vez.
       *[other] { $verified } de { $total } arquivos originais guardados verificados antes de parar · { $when }. não foi possível terminar de verificar todos os arquivos originais guardados de uma só vez.
    }

journal.window.health.integrity.scope.checksums.mismatches =
    { $total_quantity ->
        [one] { $verified } de { $total } arquivo original guardado corresponde ao checksum salvo · { $when }.
        [many] { $verified } de { $total } de arquivos originais guardados correspondem aos checksums salvos · { $when }.
       *[other] { $verified } de { $total } arquivos originais guardados correspondem aos checksums salvos · { $when }.
    }

journal.window.health.integrity.scope.checksums.none = nenhum arquivo original guardado para verificar · { $when }.

journal.window.health.integrity.scope.checksums.partial =
    { $total_quantity ->
        [one] { $verified } de { $total } arquivo original guardado verificado · { $when }. { $quantity ->
            [one] { $older } arquivo mais antigo não tem checksum salvo e não foi verificado.
            [many] { $older } de arquivos mais antigos não têm checksums salvos e não foram verificados.
           *[other] { $older } arquivos mais antigos não têm checksums salvos e não foram verificados.
        }
        [many] { $verified } de { $total } de arquivos originais guardados verificados · { $when }. { $quantity ->
            [one] { $older } arquivo mais antigo não tem checksum salvo e não foi verificado.
            [many] { $older } de arquivos mais antigos não têm checksums salvos e não foram verificados.
           *[other] { $older } arquivos mais antigos não têm checksums salvos e não foram verificados.
        }
       *[other] { $verified } de { $total } arquivos originais guardados verificados · { $when }. { $quantity ->
            [one] { $older } arquivo mais antigo não tem checksum salvo e não foi verificado.
            [many] { $older } de arquivos mais antigos não têm checksums salvos e não foram verificados.
           *[other] { $older } arquivos mais antigos não têm checksums salvos e não foram verificados.
        }
    }

journal.window.health.integrity.scope.not.checked = seu diário verifica os itens dele uma vez por dia por conta própria, ou você pode executar uma verificação agora.

journal.window.health.integrity.scope.routine = esta verificação lê a estrutura dos itens, as referências e se os arquivos originais esperados estão presentes e não estão vazios. ela não verifica de novo o conteúdo dos arquivos originais.

journal.window.health.integrity.scope.unavailable = não foi possível abrir o registro da verificação salva, então seu diário não consegue confirmar agora se os itens dele estão intactos.

journal.window.health.integrity.scope.unreadable.guidance = verifique as permissões da pasta onde seu diário fica e execute a verificação novamente.

journal.window.health.integrity.verify.failed = não foi possível verificar os arquivos originais agora. tente novamente.

journal.window.health.label.review.folder.privacy = revisar privacidade da pasta

journal.window.health.label.view.backup.details = ver detalhes do backup

journal.window.health.label.view.devices = ver dispositivos

journal.window.health.label.view.queued.work = ver trabalho na fila

journal.window.health.label.view.set.aside = ver itens separados

journal.window.health.link.label.get.help = obter ajuda →

journal.window.health.link.label.manage.backup = gerenciar backup →

journal.window.health.link.label.view.devices = ver dispositivos →

journal.window.health.local.program.requests =
    { $quantity ->
        [one] { $program } · { $count } solicitação · { $last_seen }
        [many] { $program } · { $count } de solicitações · { $last_seen }
       *[other] { $program } · { $count } solicitações · { $last_seen }
    }

journal.window.health.logs.a.required.field.is.missing = falta um campo obrigatório.

journal.window.health.logs.errors.count =
    { $quantity ->
        [one] { $count } erro
        [many] { $count } de erros
       *[other] { $count } erros
    }

journal.window.health.logs.failed.to.read.log.file = Falha ao ler o arquivo de registro

journal.window.health.logs.invalid.path = Caminho inválido

journal.window.health.logs.labels.logs.level.filter.level = nível

journal.window.health.logs.labels.logs.level.option.all.levels = todos os níveis

journal.window.health.logs.labels.logs.level.option.errors.only = somente erros

journal.window.health.logs.labels.logs.level.option.info.above = info e acima

journal.window.health.logs.labels.logs.level.option.warnings.errors = avisos e erros

journal.window.health.logs.labels.logs.service.filter.service = serviço

journal.window.health.logs.labels.logs.stream.filter.stream = fluxo

journal.window.health.logs.lines.count =
    { $quantity ->
        [one] { $count } linha
        [many] { $count } de linhas
       *[other] { $count } linhas
    }

journal.window.health.logs.log.file.not.found = Arquivo de registro não encontrado

journal.window.health.logs.missing.path.parameter = Falta o parâmetro { $slot1 }

journal.window.health.logs.service.collapsed =
    { $line_quantity ->
        [one] ── { $service } ── ({ $lines } linha, ★ { $error_quantity ->
            [one] { $errors } erro
            [many] { $errors } de erros
           *[other] { $errors } erros
        })
        [many] ── { $service } ── ({ $lines } de linhas, ★ { $error_quantity ->
            [one] { $errors } erro
            [many] { $errors } de erros
           *[other] { $errors } erros
        })
       *[other] ── { $service } ── ({ $lines } linhas, ★ { $error_quantity ->
            [one] { $errors } erro
            [many] { $errors } de erros
           *[other] { $errors } erros
        })
    }

journal.window.health.logs.that.file.couldn.t.be.read = não foi possível ler esse arquivo.

journal.window.health.logs.that.file.isn.t.available = esse arquivo não está disponível.

journal.window.health.logs.that.path.couldn.t.be.used = não foi possível usar esse caminho.

journal.window.health.observe.local.reporting = o computador do seu diário ainda não está informando dados. mostrando { $stream }.

journal.window.health.observe.unknown.reporting = ainda não é possível identificar o computador do seu diário. mostrando { $stream }.

journal.window.health.ocr.packs.explanation.failed = abra as configurações do perfil para tentar novamente.

journal.window.health.ocr.packs.explanation.low.disk = o computador do seu diário precisa de cerca de { $required } livres ({ $free } livres agora). libere espaço nele e tente novamente nas configurações do perfil.

journal.window.health.ocr.packs.explanation.low.disk.unknown.free = não foi possível verificar o espaço livre no computador do seu diário; são necessários cerca de { $required } livres. verifique o espaço livre nele e tente novamente nas configurações do perfil.

journal.window.health.ocr.packs.explanation.offline = o computador do seu diário não conseguiu conectar a updates.solstone.app. { $saved } salvos até agora; ele vai tentar novamente automaticamente.

journal.window.health.ocr.packs.explanation.offline.manual = { $saved } salvos até agora. abra as configurações do perfil para tentar novamente quando o computador do seu diário voltar a ficar online.

journal.window.health.ocr.packs.explanation.offline.manual.zero.saved = abra as configurações do perfil para tentar novamente quando o computador do seu diário voltar a ficar online.

journal.window.health.ocr.packs.explanation.offline.zero.saved = o computador do seu diário não conseguiu conectar a updates.solstone.app. ele vai tentar novamente automaticamente.

journal.window.health.ocr.packs.explanation.unknown = não foi possível ler o estado local de { $language } agora.

journal.window.health.ocr.packs.explanation.waiting.metered = os downloads automáticos ficam em pausa quando o computador do seu diário está em uma conexão limitada. conecte-o a uma rede sem limite de dados e inicie o download nas configurações do perfil, ou escolha baixar mesmo assim lá.

journal.window.health.ocr.packs.open.settings = abrir configurações do perfil

journal.window.health.ocr.packs.row.title = arquivos de texto de telas e PDFs em { $language }

journal.window.health.ocr.packs.state.downloading = baixando arquivos de texto de telas e PDFs em { $language }

journal.window.health.ocr.packs.state.downloading.received.only = baixando arquivos de texto de telas e PDFs em { $language } ({ $received } baixados)

journal.window.health.ocr.packs.state.failed = não foi possível concluir o download de texto de telas e PDFs em { $language }

journal.window.health.ocr.packs.state.low.disk = não há espaço livre suficiente para os arquivos de texto de telas e PDFs em { $language }

journal.window.health.ocr.packs.state.offline = aguardando para tentar novamente o download de texto em { $language }

journal.window.health.ocr.packs.state.offline.manual = não foi possível conectar a updates.solstone.app para os arquivos de texto em { $language }

journal.window.health.ocr.packs.state.unknown = não foi possível verificar os arquivos de texto de telas e PDFs em { $language }

journal.window.health.ocr.packs.state.verifying = verificando os arquivos de texto de telas e PDFs em { $language }

journal.window.health.ocr.packs.state.waiting.metered = download de texto em { $language } em pausa na conexão limitada

journal.window.health.option.label.all.services = todos os serviços

journal.window.health.option.label.all.streams = todos os fluxos

journal.window.health.option.label.log = log

journal.window.health.option.label.stderr = stderr

journal.window.health.option.label.stdout = stdout

journal.window.health.report.failed = Falha no relatório de estado do sistema

journal.window.health.report.invalid = Valor de solicitação inválido

journal.window.health.report.missing = Falta um campo obrigatório

journal.window.health.report.unavailable = relatório de estado do sistema indisponível

journal.window.health.schedule.names.brain.processing.check = verificação do processamento

journal.window.health.schedule.names.cadence.processing.schedule = programação do processamento

journal.window.health.schedule.names.facet.candidates.facet.suggestions = sugestões de facetas

journal.window.health.schedule.names.heartbeat.journal.review = revisão do diário

journal.window.health.schedule.names.maintenance.backup.offload.original.media.cleanup = limpeza de mídia original

journal.window.health.schedule.names.maintenance.backup.prune.backup.cleanup = limpeza do backup

journal.window.health.schedule.names.maintenance.backup.run.backup = backup

journal.window.health.schedule.names.maintenance.backup.verify.backup.check = verificação por amostra do backup

journal.window.health.schedule.names.maintenance.health.mark.raw.original.media.review = revisão de mídia original

journal.window.health.schedule.names.maintenance.health.prune.logs.log.cleanup = limpeza de registros

journal.window.health.schedule.names.maintenance.retention.owner.voice.audio.deletion.catch.up = exclusão de áudio: pôr em dia

journal.window.health.schedule.names.maintenance.speakers.backfill.labels.speaker.naming.catch.up = nomes de quem falou: pôr em dia

journal.window.health.schedule.names.maintenance.speakers.backfill.pool.voice.list.catch.up = lista de vozes: pôr em dia

journal.window.health.schedule.names.maintenance.speakers.candidate.pair.speaker.suggestions = sugestões de quem falou

journal.window.health.schedule.names.maintenance.speakers.consolidate.pool.speaker.cleanup = limpeza de quem falou

journal.window.health.schedule.names.maintenance.speakers.discover.voices.voice.discovery = descoberta de vozes

journal.window.health.schedule.names.maintenance.speakers.name.variants.speaker.name.suggestions = sugestões de nomes de quem falou

journal.window.health.schedule.names.maintenance.trash.erase.trash.erase = apagamento do que expirou na lixeira

journal.window.health.schedule.next.duration = em { $duration }

journal.window.health.schedule.next.named = a seguir: { $name } { $when }

journal.window.health.schedule.next.unnamed = próxima execução programada { $when }

journal.window.health.schedule.summary.due =
    { $due_quantity ->
        [one] { $scheduled_quantity ->
            [one] { $count } programada
            [many] { $count } programadas
           *[other] { $count } programadas
        } · { $due } para agora
        [many] { $scheduled_quantity ->
            [one] { $count } programada
            [many] { $count } programadas
           *[other] { $count } programadas
        } · { $due } para agora
       *[other] { $scheduled_quantity ->
            [one] { $count } programada
            [many] { $count } programadas
           *[other] { $count } programadas
        } · { $due } para agora
    }

journal.window.health.schedule.summary.idle =
    { $quantity ->
        [one] { $count } programada
        [many] { $count } programadas
       *[other] { $count } programadas
    }

journal.window.health.schedule.summary.next =
    { $quantity ->
        [one] { $count } programada · próxima { $when }
        [many] { $count } programadas · próxima { $when }
       *[other] { $count } programadas · próxima { $when }
    }

journal.window.health.search.queued =
    { $quantity ->
        [one] { $count } atualização na fila
        [many] { $count } de atualizações na fila
       *[other] { $count } atualizações na fila
    }

journal.window.health.search.removals =
    { $quantity ->
        [one] { $count } remoção ainda aguardando
        [many] { $count } de remoções ainda aguardando
       *[other] { $count } remoções ainda aguardando
    }

journal.window.health.search.summary.details = { $status } { $details }.

journal.window.health.section.heading.backup = backup

journal.window.health.section.heading.checking.device.activity = verificando a atividade dos dispositivos…

journal.window.health.section.heading.journal.status.details = detalhes do estado do diário

journal.window.health.section.heading.processing = processamento

journal.window.health.section.heading.programs.using.the.older.local.connection = programas que usam a conexão local antiga

journal.window.health.section.heading.right.now = agora

journal.window.health.section.heading.set.aside.work = trabalho separado

journal.window.health.section.heading.work.in.your.journal = trabalho no seu diário

journal.window.health.service.names.convey.web.interface = interface web

journal.window.health.service.names.cortex.model.runtime = ambiente de execução do modelo

journal.window.health.service.names.importer.file.importer = importador de arquivos

journal.window.health.service.names.mcp = retransmissor solstone.me

journal.window.health.service.names.mcp.local.door = conexões diretas de agentes

journal.window.health.service.names.observe.screen.audio = tela e áudio

journal.window.health.service.names.parakeet.transcription = transcrição

journal.window.health.service.names.schedule.task.scheduler = agendador de tarefas

journal.window.health.service.names.sense.media.processor = processador de mídia

journal.window.health.service.names.spl.private.network = rede privada

journal.window.health.service.names.supervisor.system.manager = gerenciador do sistema

journal.window.health.service.names.think.background.analysis = análise em segundo plano

journal.window.health.speech.packs.explanation.failed = abra as configurações de transcrição para tentar novamente.

journal.window.health.speech.packs.explanation.hosted.unavailable.can.local = o áudio que aguarda fica no seu diário e não é enviado para fora. mude a transcrição de áudio para o computador do seu diário em pensamento para experimentar o piloto local em { $language }.

journal.window.health.speech.packs.explanation.hosted.unavailable.no.local = o áudio que aguarda fica no seu diário e não é enviado para fora.

journal.window.health.speech.packs.explanation.low.disk = precisa de cerca de { $required } livres no computador do seu diário ({ $free } livres agora). libere espaço nele e tente novamente nas configurações de transcrição.

journal.window.health.speech.packs.explanation.manual = os downloads automáticos de pacotes de fala estão desativados para este diário. instale { $language } nas configurações de transcrição.

journal.window.health.speech.packs.explanation.metered = os downloads automáticos ficam em pausa em uma conexão limitada. o computador do seu diário vai baixar os arquivos de fala em { $language } em uma rede sem limite de dados para as gravações que aguardam ou as novas definidas como { $language }, ou você pode iniciar o download nas configurações de transcrição.

journal.window.health.speech.packs.explanation.offline = o computador do seu diário não conseguiu conectar a updates.solstone.app. { $saved } salvos até agora; ele vai tentar novamente automaticamente.

journal.window.health.speech.packs.explanation.offline.zero.saved = o computador do seu diário não conseguiu conectar a updates.solstone.app. ele vai tentar novamente automaticamente.

journal.window.health.speech.packs.explanation.suppressed = { $language } foi removido ou cancelado para este diário. instale-o nas configurações de transcrição ou mude o idioma das gravações que aguardam na página de lembranças.

journal.window.health.speech.packs.explanation.unknown = não foi possível ler o estado local de { $language } agora.

journal.window.health.speech.packs.explanation.unknown.generic = não foi possível ler o estado dos arquivos de fala locais agora.

journal.window.health.speech.packs.explanation.unsupported.language = a transcrição em { $language } não está disponível nesta versão. as gravações que aguardam ficam no seu diário.

journal.window.health.speech.packs.explanation.update.failed = os arquivos de fala em { $language } instalados continuam transcrevendo normalmente. abra as configurações de transcrição para tentar a atualização novamente.

journal.window.health.speech.packs.explanation.update.metered = os arquivos de fala em { $language } instalados continuam transcrevendo normalmente. abra as configurações de transcrição para baixar a atualização na conexão limitada ou aguarde uma rede sem limite de dados.

journal.window.health.speech.packs.open.settings = abrir configurações de transcrição

journal.window.health.speech.packs.open.thinking = abrir pensamento

journal.window.health.speech.packs.open.transcripts = ver em lembranças

journal.window.health.speech.packs.row.title = arquivos de fala em { $language }

journal.window.health.speech.packs.state.downloading = baixando arquivos de fala em { $language }

journal.window.health.speech.packs.state.downloading.received.only = baixando arquivos de fala em { $language } ({ $received } baixados)

journal.window.health.speech.packs.state.failed = não foi possível concluir a configuração de fala em { $language }

journal.window.health.speech.packs.state.hosted.unavailable = o processamento confidencial não transcreve { $language }

journal.window.health.speech.packs.state.low.disk = não há espaço em disco suficiente para os arquivos de fala em { $language }

journal.window.health.speech.packs.state.manual = arquivos de fala em { $language } não instalados

journal.window.health.speech.packs.state.metered = download de { $language } em pausa na conexão limitada

journal.window.health.speech.packs.state.offline = aguardando para tentar novamente o download de { $language }

journal.window.health.speech.packs.state.suppressed = arquivos de fala em { $language } desativados para este diário

journal.window.health.speech.packs.state.target.unsupported = o computador do seu diário não consegue executar a transcrição local em { $language }

journal.window.health.speech.packs.state.unknown = não foi possível verificar os arquivos de fala em { $language }

journal.window.health.speech.packs.state.unknown.generic = não foi possível verificar os arquivos de fala

journal.window.health.speech.packs.state.unsupported.language = a transcrição em { $language } não está disponível

journal.window.health.speech.packs.state.update.failed = os arquivos de fala em { $language } estão funcionando (não foi possível concluir a atualização)

journal.window.health.speech.packs.state.update.metered = os arquivos de fala em { $language } estão funcionando (atualização em pausa na conexão limitada)

journal.window.health.speech.packs.state.verifying = verificando os arquivos de fala em { $language }

journal.window.health.speech.packs.waiting =
    { $count ->
        [one] { $count } gravação aguardando
        [many] { $count } de gravações aguardando
       *[other] { $count } gravações aguardando
    }

journal.window.health.speech.setup.copy.explanation.automatic.setup.is.waiting.to.try = a configuração automática aguarda uma nova tentativa.

journal.window.health.speech.setup.copy.explanation.local.speech.recognition.isn.t.ready = o reconhecimento de fala local não está pronto.

journal.window.health.speech.setup.copy.explanation.setup.hasn.t.started.yet = a configuração ainda não começou.

journal.window.health.speech.setup.copy.explanation.setup.was.cancelled = a configuração foi cancelada.

journal.window.health.speech.setup.copy.explanation.speech.recognition.setup.couldn.t.be = não foi possível verificar a configuração do reconhecimento de fala.

journal.window.health.speech.setup.copy.state.checking.the.download = verificando o download

journal.window.health.speech.setup.copy.state.downloading = baixando

journal.window.health.speech.setup.copy.state.installing = instalando

journal.window.health.speech.setup.copy.state.setup.couldn.t.finish = a configuração não foi concluída

journal.window.health.speech.setup.copy.state.setup.needs.attention = a configuração precisa de atenção

journal.window.health.speech.setup.copy.state.setup.paused = configuração em pausa

journal.window.health.speech.setup.copy.state.status.unavailable = estado indisponível

journal.window.health.speech.setup.copy.state.waiting.for.setup = aguardando configuração

journal.window.health.speech.setup.copy.summary.setup.details = detalhes da configuração

journal.window.health.speech.setup.copy.summary.show.recovery.steps = mostrar passos de recuperação

journal.window.health.speech.setup.download.bytes = { $received } de { $total }

journal.window.health.status.active = ativo

journal.window.health.status.activity.processing = processamento de atividades

journal.window.health.status.adding = adicionando

journal.window.health.status.all.queued.work = todo o trabalho na fila

journal.window.health.status.an.unnamed.device = um dispositivo sem nome

journal.window.health.status.audio.muted = som desligado

journal.window.health.status.checking = verificando

journal.window.health.status.crashed = parou de repente

journal.window.health.status.daily.processing = processamento diário

journal.window.health.status.day = dia

journal.window.health.status.default = padrão

journal.window.health.status.delivery.unknown = entrega desconhecida

journal.window.health.status.didn.t.finish = não terminou

journal.window.health.status.didn.t.finish.importing = a importação não terminou

journal.window.health.status.due.now = para agora

journal.window.health.status.facet = faceta

journal.window.health.status.finishing.activities = concluindo atividades

journal.window.health.status.finishing.older.days = concluindo dias antigos

journal.window.health.status.idle = inativo

journal.window.health.status.import = importação

journal.window.health.status.imports = importações

journal.window.health.status.just.now = agora há pouco

journal.window.health.status.loading = carregando

journal.window.health.status.loading.variant2 = carregando…

journal.window.health.status.mode = modo

journal.window.health.status.never.reported = nunca informou

journal.window.health.status.no.devices = nenhum dispositivo

journal.window.health.status.no.recorded.days = nenhum dia ainda

journal.window.health.status.not.adding = não está adicionando

journal.window.health.status.ok = ok

journal.window.health.status.organizing.segments = organizando segmentos…

journal.window.health.status.power.saving = economia de energia

journal.window.health.status.processing = processando…

journal.window.health.status.queued.processing = processamento na fila

journal.window.health.status.quiet = sem atividade

journal.window.health.status.recent.days = dias recentes

journal.window.health.status.retrying = tentando novamente

journal.window.health.status.running.variant2 = em execução…

journal.window.health.status.screen.locked = tela bloqueada

journal.window.health.status.search.updates = atualizações da busca

journal.window.health.status.segment = segmento

journal.window.health.status.segment.processing = processamento de segmentos

journal.window.health.status.setup.details = detalhes da configuração

journal.window.health.status.starting = iniciando…

journal.window.health.status.today = hoje

journal.window.health.status.transcribing.audio = transcrevendo áudio…

journal.window.health.status.unavailable = indisponível

journal.window.health.status.under.a.minute = menos de um minuto

journal.window.health.status.unknown = desconhecido

journal.window.health.status.unnamed = sem nome

journal.window.health.status.updating.older.days = atualizando dias antigos

journal.window.health.status.uploads.rejected = envios recusados

journal.window.health.status.warning.services.retrying = aviso, serviços tentando novamente

journal.window.health.status.weekly.reflection = reflexão da semana

journal.window.health.status.working = em andamento…

journal.window.health.storage.privacy.accept = manter neste disco

journal.window.health.storage.privacy.accepted = você escolheu manter seu diário neste disco, onde outras contas no computador do seu diário podem conseguir lê-lo.

journal.window.health.storage.privacy.changed = o armazenamento do seu diário mudou. recarregue esta página, por favor, antes de escolher.

journal.window.health.storage.privacy.heading = privacidade da pasta do diário

journal.window.health.storage.privacy.private = a pasta do seu diário é privada para a sua conta no computador dele.

journal.window.health.storage.privacy.save.failed = não foi possível salvar sua escolha. tente novamente, por favor.

journal.window.health.storage.privacy.unavailable = não foi possível verificar a privacidade da pasta do seu diário.

journal.window.health.storage.privacy.warning = outras contas no computador do seu diário podem conseguir ler seu diário. não foi possível tornar a pasta dele privada neste disco. você pode mantê-lo neste disco ou movê-lo para um disco que mantenha as pastas privadas.

journal.window.health.talent.names.entities.detection.entity.detection = detecção de entidades

journal.window.health.talent.names.entities.entity.observer.entity.facts = fatos sobre entidades

journal.window.health.talent.names.entities.possible.names.possible.names = nomes possíveis

journal.window.health.talent.names.screen.screen.descriptions = descrições de tela

journal.window.health.text.checking.backup.status = verificando o estado do backup…

journal.window.health.thinking.brain.checked = { $lane }, última verificação { $age }

journal.window.health.thinking.brain.reason = { $lane }: { $reason }

journal.window.health.thinking.check.progress.runs = execuções: { $completed } / { $total }

journal.window.health.thinking.check.progress.segments = segmentos: { $completed } / { $total }

journal.window.health.thinking.check.running = em execução: { $agents }

journal.window.health.thinking.last.run.finished = última execução terminou { $age }

journal.window.health.thinking.recent.errors =
    { $quantity ->
        [one] { $count } erro recente
        [many] { $count } de erros recentes
       *[other] { $count } erros recentes
    }

journal.window.health.thinking.tokens.today =
    { $quantity ->
        [one] { $count } token usado hoje
        [many] { $count } de tokens usados hoje
       *[other] { $count } tokens usados hoje
    }

journal.window.health.visible.text.active.imports = importações ativas

journal.window.health.visible.text.active.runs = execuções ativas

journal.window.health.visible.text.all.services.running = todos os serviços em execução

journal.window.health.visible.text.audio = áudio

journal.window.health.visible.text.audio.transcription = transcrição de áudio

journal.window.health.visible.text.background.analysis = análise em segundo plano

journal.window.health.visible.text.check.again = verificar de novo

journal.window.health.visible.text.checking.backup.status = verificando o estado do backup…

journal.window.health.visible.text.checking.journal.backlog = verificando o trabalho pendente do diário…

journal.window.health.visible.text.checking.processing = verificando o processamento…

journal.window.health.visible.text.checking.this.work = verificando este trabalho…

journal.window.health.visible.text.checking.what.is.left = verificando o que resta…

journal.window.health.visible.text.clear = limpar

journal.window.health.visible.text.clock.skew = relógio fora de hora

journal.window.health.visible.text.couldn.t.check.thinking.errors.today = não foi possível verificar os erros de pensamento de hoje.

journal.window.health.visible.text.default = padrão

journal.window.health.visible.text.dismiss = dispensar

journal.window.health.visible.text.error = erro

journal.window.health.visible.text.error.today = erro hoje

journal.window.health.visible.text.errors.today = erros hoje

journal.window.health.visible.text.everything.is.idle = tudo está inativo

journal.window.health.visible.text.finishing.older.recordings.and.day.updates = concluir segmentos mais antigos e atualizações dos dias usa o modelo que você escolheu e pode gerar cobranças do seu provedor. o trabalho de hoje vem primeiro.

journal.window.health.visible.text.health = estado do sistema

journal.window.health.visible.text.hide = ▼ ocultar

journal.window.health.visible.text.idle = inativo

journal.window.health.visible.text.journal.source = fonte do diário

journal.window.health.visible.text.local.speech.recognition = reconhecimento de fala local

journal.window.health.visible.text.log.file = arquivo de registro

journal.window.health.visible.text.log.updates.may.be.delayed = as atualizações dos registros podem atrasar

journal.window.health.visible.text.no.matching.recent.errors.yet = ainda não há erros recentes correspondentes.

journal.window.health.visible.text.no.recent.errors = nenhum erro recente

journal.window.health.visible.text.no.recent.errors.variant2 = nenhum erro recente.

journal.window.health.visible.text.none.since.this.journal.started = nenhum desde que este diário foi iniciado.

journal.window.health.visible.text.ok = ok

journal.window.health.visible.text.older.work.is.allowed.to.use = o trabalho mais antigo tem permissão para usar o modelo que você escolheu, o que pode gerar cobranças do seu provedor. o trabalho de hoje vem primeiro.

journal.window.health.visible.text.on.the.computer.running.your.journal = no computador que executa seu diário:

journal.window.health.visible.text.processing.details = detalhes do processamento

journal.window.health.visible.text.processing.status.unavailable = estado do processamento indisponível.

journal.window.health.visible.text.programs.that.reach.your.journal.without = programas que se conectam ao seu diário sem um navegador, desde que seu diário foi iniciado. esta lista fica no computador do seu diário.

journal.window.health.visible.text.queued.work.status.is.unavailable = o estado do trabalho na fila está indisponível.

journal.window.health.visible.text.queues = filas

journal.window.health.visible.text.recent.errors = Erros recentes

journal.window.health.visible.text.retry = tentar novamente

journal.window.health.visible.text.retry.failed = a nova tentativa falhou

journal.window.health.visible.text.retry.sent = nova tentativa enviada

journal.window.health.visible.text.retrying = tentando novamente…

journal.window.health.visible.text.run.id = id da execução

journal.window.health.visible.text.running = em execução

journal.window.health.visible.text.saving.your.choice = salvando sua escolha…

journal.window.health.visible.text.scene.analysis = análise de cena

journal.window.health.visible.text.schedules = programações

journal.window.health.visible.text.screen = tela

journal.window.health.visible.text.service.logs = registros dos serviços

journal.window.health.visible.text.service.status.unavailable = estado dos serviços indisponível

journal.window.health.visible.text.services = serviços

journal.window.health.visible.text.services.need.attention = há serviços que precisam de atenção

journal.window.health.visible.text.services.retrying = serviços tentando novamente

journal.window.health.visible.text.show = ▶ mostrar

journal.window.health.visible.text.some.services.slow.to.respond = alguns serviços demoram a responder

journal.window.health.visible.text.sources.adding.to.your.journal = fontes que adicionam ao seu diário

journal.window.health.visible.text.stale = desatualizado

journal.window.health.visible.text.status = estado

journal.window.health.visible.text.system.activity = atividade do sistema

journal.window.health.visible.text.system.vitals = sinais vitais do sistema

journal.window.health.visible.text.taking.in.your.screen = recebendo sua tela

journal.window.health.visible.text.tasks.variant2 = tarefas

journal.window.health.visible.text.technical.details = detalhes técnicos

journal.window.health.visible.text.terminal.sessions = sessões de terminal

journal.window.health.visible.text.the.journal.has.not.finished.checking = o diário ainda não terminou de verificar o trabalho. mantenha-o em execução para ver o progresso aqui.

journal.window.health.visible.text.the.retry.could.not.be.saved = não foi possível salvar a nova tentativa. tente novamente.

journal.window.health.visible.text.thinking = pensamento

journal.window.health.visible.text.this.list.could.not.be.read = não foi possível ler esta lista. tente novamente em instantes.

journal.window.health.visible.text.this.work.could.not.be.retried = não foi possível tentar este trabalho novamente.

journal.window.health.visible.text.try.again = tentar novamente

journal.window.health.visible.text.unavailable = indisponível

journal.window.health.visible.text.unknown = desconhecido

journal.window.health.visible.text.unnamed.device = dispositivo sem nome

journal.window.health.visible.text.updates.are.slow = as atualizações estão lentas

journal.window.health.visible.text.view.logs = ver registros

journal.window.health.visible.text.waiting = aguardando…

journal.window.health.visible.text.waiting.for.live.updates = aguardando atualizações ao vivo

journal.window.health.visible.text.warning = aviso

journal.window.health.visible.text.what.s.going.into.your.journal = o que está entrando no seu diário

journal.window.health.visible.text.your.choice.could.not.be.saved = não foi possível salvar sua escolha. tente novamente.

journal.window.health.visible.text.your.choice.could.not.be.saved.variant2 = não foi possível salvar sua escolha. tente novamente, por favor.

journal.window.health.visible.text.your.devices = seus dispositivos

journal.window.health.visible.text.your.request.is.saved = sua solicitação foi salva.

journal.window.health.vitals.connection.quiet.since = sem atualizações há { $duration }

journal.window.health.vitals.connection.updated = atualizado { $age }

journal.window.health.vitals.health.accessible = estado do sistema: { $status }

journal.window.health.vitals.heartbeat.stopped =
    { $quantity ->
        [one] { $warning_start }{ $count } execução do diário parou de fazer contato:{ $warning_end }{ $runs_start } { $run_names }{ $runs_end }
        [many] { $warning_start }{ $count } de execuções do diário pararam de fazer contato:{ $warning_end }{ $runs_start } { $run_names }{ $runs_end }
       *[other] { $warning_start }{ $count } execuções do diário pararam de fazer contato:{ $warning_end }{ $runs_start } { $run_names }{ $runs_end }
    }

journal.window.health.vitals.heartbeat.warning =
    { $quantity ->
        [one] aviso, { $count } execução do diário parou de fazer contato
        [many] aviso, { $count } de execuções do diário pararam de fazer contato
       *[other] aviso, { $count } execuções do diário pararam de fazer contato
    }

journal.window.health.vitals.queues.accessible = filas: { $status }

journal.window.health.vitals.schedules.accessible = programações: { $status }

journal.window.health.vitals.schedules.count =
    { $quantity ->
        [one] { $count } programada
        [many] { $count } programadas
       *[other] { $count } programadas
    }

journal.window.health.vitals.service.active = { $service }: ativo

journal.window.health.vitals.service.crashed = { $service }: parou de repente

journal.window.health.vitals.service.retrying = { $service }: tentando novamente (tentando novamente)

journal.window.health.vitals.service.retrying.label = { $service } (tentando novamente)

journal.window.health.vitals.services.accessible = serviços: { $status }

journal.window.health.vitals.services.active =
    { $quantity ->
        [one] { $count } ativo
        [many] { $count } ativos
       *[other] { $count } ativos
    }

journal.window.health.vitals.services.attention =
    { $quantity ->
        [one] { $count } precisa de atenção
        [many] { $count } precisam de atenção
       *[other] { $count } precisam de atenção
    }

journal.window.health.vitals.services.retrying =
    { $quantity ->
        [one] { $count } tentando novamente
        [many] { $count } tentando novamente
       *[other] { $count } tentando novamente
    }

journal.window.health.vitals.status.accessible = estado: { $status }

journal.window.health.vitals.tasks.accessible = tarefas: { $status }

journal.window.health.vitals.tasks.active =
    { $quantity ->
        [one] { $count } ativa
        [many] { $count } ativas
       *[other] { $count } ativas
    }

journal.window.health.vitals.thinking.accessible = pensamento: { $status }

journal.window.health.vitals.thinking.running =
    { $quantity ->
        [one] { $count } em execução
        [many] { $count } em execução
       *[other] { $count } em execução
    }

journal.window.health.window.explanation.analysis.has.failed.repeatedly = a análise falhou várias vezes.

journal.window.health.window.explanation.choose.a.model.in.thinking.before = escolha um modelo em pensamento para que este trabalho possa ser executado.

journal.window.health.window.explanation.error.services.need.attention = erro, há serviços que precisam de atenção

journal.window.health.window.explanation.in.under.a.minute = em menos de um minuto

journal.window.health.window.explanation.last.added.from.future = última adição no futuro

journal.window.health.window.explanation.last.seen.from.future = visto pela última vez no futuro

journal.window.health.window.explanation.network.error.loading.log.file = erro de rede ao carregar o arquivo de registro

journal.window.health.window.explanation.no.older.history.to.check = nenhum histórico mais antigo para verificar

journal.window.health.window.explanation.older.history.is.still.catching.up = o histórico mais antigo ainda está sendo posto em dia

journal.window.health.window.explanation.ran.into.a.problem = encontrou um problema

journal.window.health.window.explanation.reload.to.try.again = recarregue para tentar novamente.

journal.window.health.window.explanation.the.model.repeatedly.returned.an.unusable = o modelo retornou várias vezes um resultado que não pode ser usado.

journal.window.health.window.explanation.the.recording.could.not.be.read = não foi possível ler a gravação. substitua o arquivo de origem antes de tentar novamente.

journal.window.health.window.explanation.the.recording.has.no.audio.stream = a gravação não tem fluxo de áudio.

journal.window.health.window.explanation.this.processing.step.has.been.set = esta etapa de processamento foi separada.

journal.window.health.window.explanation.this.recording.exceeds.the.audio.processing = esta gravação ultrapassa o limite de processamento de áudio neste dispositivo. o arquivo original é mantido. use uma gravação mais curta, reduza as faixas de áudio dela ou processe-a em um computador.

journal.window.health.window.explanation.this.recording.is.larger.than.the = esta gravação é maior que o limite de 16 mib neste dispositivo. o arquivo original é mantido. use uma gravação menor ou processe-a em um computador.

journal.window.health.window.explanation.waiting.before.another.attempt = aguardando antes de outra tentativa.

journal.window.health.window.explanation.waiting.for.permission.to.process.older = aguardando permissão para processar o trabalho mais antigo.

journal.window.health.window.explanation.waiting.for.the.recordings.on.this = aguardando os segmentos deste dia.

journal.window.health.window.explanation.your.requests.and.yesterday = suas solicitações e ontem

journal.window.health.work.allow.confirm.body.counted =
    { $recording_quantity ->
        [one] processa { $recordings } segmento mais antigo e { $output_quantity ->
            [one] { $day_outputs } texto gerado diário usando o modelo que você escolheu, o que pode gerar cobranças do seu provedor. o trabalho de hoje vem primeiro. não vamos perguntar de novo.
            [many] { $day_outputs } de textos gerados diários usando o modelo que você escolheu, o que pode gerar cobranças do seu provedor. o trabalho de hoje vem primeiro. não vamos perguntar de novo.
           *[other] { $day_outputs } textos gerados diários usando o modelo que você escolheu, o que pode gerar cobranças do seu provedor. o trabalho de hoje vem primeiro. não vamos perguntar de novo.
        }
        [many] processa { $recordings } de segmentos mais antigos e { $output_quantity ->
            [one] { $day_outputs } texto gerado diário usando o modelo que você escolheu, o que pode gerar cobranças do seu provedor. o trabalho de hoje vem primeiro. não vamos perguntar de novo.
            [many] { $day_outputs } de textos gerados diários usando o modelo que você escolheu, o que pode gerar cobranças do seu provedor. o trabalho de hoje vem primeiro. não vamos perguntar de novo.
           *[other] { $day_outputs } textos gerados diários usando o modelo que você escolheu, o que pode gerar cobranças do seu provedor. o trabalho de hoje vem primeiro. não vamos perguntar de novo.
        }
       *[other] processa { $recordings } segmentos mais antigos e { $output_quantity ->
            [one] { $day_outputs } texto gerado diário usando o modelo que você escolheu, o que pode gerar cobranças do seu provedor. o trabalho de hoje vem primeiro. não vamos perguntar de novo.
            [many] { $day_outputs } de textos gerados diários usando o modelo que você escolheu, o que pode gerar cobranças do seu provedor. o trabalho de hoje vem primeiro. não vamos perguntar de novo.
           *[other] { $day_outputs } textos gerados diários usando o modelo que você escolheu, o que pode gerar cobranças do seu provedor. o trabalho de hoje vem primeiro. não vamos perguntar de novo.
        }
    }

journal.window.health.work.allow.confirm.body.generic = processa segmentos mais antigos e textos gerados diários usando o modelo que você escolheu, o que pode gerar cobranças do seu provedor. o trabalho de hoje vem primeiro. não vamos perguntar de novo.

journal.window.health.work.allow.confirm.cancel = continuar esperando

journal.window.health.work.allow.confirm.title = permitir que o modelo que você escolheu processe o trabalho mais antigo?

journal.window.health.work.backfill.heading = importações e histórico mais antigo

journal.window.health.work.backfill.pause = pausar

journal.window.health.work.backfill.paused =
    { $quantity ->
        [one] em pausa em { $done } de { $total } item. os dias recentes continuam.
        [many] em pausa em { $done } de { $total } de itens. os dias recentes continuam.
       *[other] em pausa em { $done } de { $total } itens. os dias recentes continuam.
    }

journal.window.health.work.backfill.paused.empty = em pausa. os dias recentes continuam.

journal.window.health.work.backfill.progress =
    { $quantity ->
        [one] { $done } de { $total } item concluído. os dias recentes vêm primeiro.
        [many] { $done } de { $total } de itens concluídos. os dias recentes vêm primeiro.
       *[other] { $done } de { $total } itens concluídos. os dias recentes vêm primeiro.
    }

journal.window.health.work.backfill.resume = retomar

journal.window.health.work.backfill.wait.battery = o computador que executa seu diário está usando a bateria, então o processamento está em pausa.

journal.window.health.work.backfill.wait.daily = alguns itens estão aguardando o texto gerado do dia deles.

journal.window.health.work.backfill.wait.email = seu diário verifica os arquivos em trocas de e-mail mais antigas quando o e-mail sincroniza.

journal.window.health.work.backfill.wait.emailaction = abra a fonte de e-mail para ver o que precisa da sua atenção.

journal.window.health.work.backfill.wait.model = escolha um modelo em pensamento para continuar o processamento.

journal.window.health.work.backfill.wait.offhours = itens mais antigos estão aguardando o processamento fora do horário.

journal.window.health.work.backfill.wait.restore = o processamento está aguardando seu diário terminar a restauração.

journal.window.health.work.backfill.wait.retry = seu diário vai tentar alguns itens novamente depois de uma breve espera.

journal.window.health.work.backfill.wait.schedule = escolha quando seu diário pode processar itens mais antigos.

journal.window.health.work.backfill.wait.sleep = o processamento está aguardando o computador que executa seu diário sair do repouso.

journal.window.health.work.backfill.wait.unreadable = seu diário não conseguiu ler as configurações de processamento dele.

journal.window.health.work.band.activities =
    { $quantity ->
        [one] falta { $count } atividade
        [many] faltam { $count } de atividades
       *[other] faltam { $count } atividades
    }

journal.window.health.work.band.owner.requests =
    { $quantity ->
        [one] { $count } solicitação para refazer um dia
        [many] { $count } de solicitações para refazer um dia
       *[other] { $count } solicitações para refazer um dia
    }

journal.window.health.work.band.paused = em pausa

journal.window.health.work.band.permission =
    { $quantity ->
        [one] { $count } aguardando permissão
        [many] { $count } aguardando permissão
       *[other] { $count } aguardando permissão
    }

journal.window.health.work.band.progress =
    { $recordings_ready_quantity ->
        [one] { $band }: segmentos prontos: { $recordings_ready }, { $recordings_left_quantity ->
            [one] falta { $recordings_left }
            [many] faltam { $recordings_left }
           *[other] faltam { $recordings_left }
        }; { $outputs_ready_quantity ->
            [one] { $outputs_ready } resultado diário pronto
            [many] { $outputs_ready } de resultados diários prontos
           *[other] { $outputs_ready } resultados diários prontos
        }, { $outputs_left_quantity ->
            [one] falta { $outputs_left }
            [many] faltam { $outputs_left }
           *[other] faltam { $outputs_left }
        }.
        [many] { $band }: segmentos prontos: { $recordings_ready }, { $recordings_left_quantity ->
            [one] falta { $recordings_left }
            [many] faltam { $recordings_left }
           *[other] faltam { $recordings_left }
        }; { $outputs_ready_quantity ->
            [one] { $outputs_ready } resultado diário pronto
            [many] { $outputs_ready } de resultados diários prontos
           *[other] { $outputs_ready } resultados diários prontos
        }, { $outputs_left_quantity ->
            [one] falta { $outputs_left }
            [many] faltam { $outputs_left }
           *[other] faltam { $outputs_left }
        }.
       *[other] { $band }: segmentos prontos: { $recordings_ready }, { $recordings_left_quantity ->
            [one] falta { $recordings_left }
            [many] faltam { $recordings_left }
           *[other] faltam { $recordings_left }
        }; { $outputs_ready_quantity ->
            [one] { $outputs_ready } resultado diário pronto
            [many] { $outputs_ready } de resultados diários prontos
           *[other] { $outputs_ready } resultados diários prontos
        }, { $outputs_left_quantity ->
            [one] falta { $outputs_left }
            [many] faltam { $outputs_left }
           *[other] faltam { $outputs_left }
        }.
    }

journal.window.health.work.band.progress.details =
    { $recordings_ready_quantity ->
        [one] { $band }: segmentos prontos: { $recordings_ready }, { $recordings_left_quantity ->
            [one] falta { $recordings_left }
            [many] faltam { $recordings_left }
           *[other] faltam { $recordings_left }
        }; { $outputs_ready_quantity ->
            [one] { $outputs_ready } resultado diário pronto
            [many] { $outputs_ready } de resultados diários prontos
           *[other] { $outputs_ready } resultados diários prontos
        }, { $outputs_left_quantity ->
            [one] falta { $outputs_left }
            [many] faltam { $outputs_left }
           *[other] faltam { $outputs_left }
        }; { $details }.
        [many] { $band }: segmentos prontos: { $recordings_ready }, { $recordings_left_quantity ->
            [one] falta { $recordings_left }
            [many] faltam { $recordings_left }
           *[other] faltam { $recordings_left }
        }; { $outputs_ready_quantity ->
            [one] { $outputs_ready } resultado diário pronto
            [many] { $outputs_ready } de resultados diários prontos
           *[other] { $outputs_ready } resultados diários prontos
        }, { $outputs_left_quantity ->
            [one] falta { $outputs_left }
            [many] faltam { $outputs_left }
           *[other] faltam { $outputs_left }
        }; { $details }.
       *[other] { $band }: segmentos prontos: { $recordings_ready }, { $recordings_left_quantity ->
            [one] falta { $recordings_left }
            [many] faltam { $recordings_left }
           *[other] faltam { $recordings_left }
        }; { $outputs_ready_quantity ->
            [one] { $outputs_ready } resultado diário pronto
            [many] { $outputs_ready } de resultados diários prontos
           *[other] { $outputs_ready } resultados diários prontos
        }, { $outputs_left_quantity ->
            [one] falta { $outputs_left }
            [many] faltam { $outputs_left }
           *[other] faltam { $outputs_left }
        }; { $details }.
    }

journal.window.health.work.band.recordings =
    { $quantity ->
        [one] { $count } aguardando segmentos
        [many] { $count } aguardando segmentos
       *[other] { $count } aguardando segmentos
    }

journal.window.health.work.done = seu diário está em dia com tudo o que há desde { $day }.

journal.window.health.work.done.aside = seu diário está em dia com tudo o que há desde { $day }, exceto pelos itens separados abaixo.

journal.window.health.work.hold.allow.older.work = permitir trabalho mais antigo →

journal.window.health.work.hold.backfill.consolidation.failed = algumas atualizações não foram concluídas.

journal.window.health.work.hold.backfill.consolidation.label = entidades do histórico mais antigo

journal.window.health.work.hold.backfill.consolidation.unreadable = não foi possível ler o estado das atualizações.

journal.window.health.work.hold.day.count =
    { $quantity ->
        [one] { $day }: { $count } etapa não terminou.
        [many] { $day }: { $count } de etapas não terminaram.
       *[other] { $day }: { $count } etapas não terminaram.
    }

journal.window.health.work.hold.day.steps =
    { $quantity ->
        [one] { $day }: { $count } etapa não terminou ({ $steps }).
        [many] { $day }: { $count } de etapas não terminaram ({ $steps }).
       *[other] { $day }: { $count } etapas não terminaram ({ $steps }).
    }

journal.window.health.work.hold.open.transcripts = abrir em lembranças

journal.window.health.work.hold.page = página { $page } de { $pages }

journal.window.health.work.hold.reason = { $item }: { $reason }

journal.window.health.work.hold.reason.count =
    { $quantity ->
        [one] { $item } · { $count } item: { $reason }
        [many] { $item } · { $count } de itens: { $reason }
       *[other] { $item } · { $count } itens: { $reason }
    }

journal.window.health.work.hold.retry.all.body =
    { $quantity ->
        [one] { $count } item separado terá uma nova tentativa. se ainda não puder ser executado, continua separado.
        [many] { $count } de itens separados terão uma nova tentativa. os que ainda não puderem ser executados continuam separados.
       *[other] { $count } itens separados terão uma nova tentativa. os que ainda não puderem ser executados continuam separados.
    }

journal.window.health.work.hold.retry.all.cancel = manter separados

journal.window.health.work.hold.retry.all.charge = seu provedor pode cobrar por cada um que for executado.

journal.window.health.work.hold.retry.all.confirm =
    { $quantity ->
        [one] tentar { $count } novamente
        [many] tentar { $count } novamente
       *[other] tentar { $count } novamente
    }

journal.window.health.work.hold.retry.all.open =
    { $quantity ->
        [one] tentar { $count } novamente
        [many] tentar todos os { $count } novamente
       *[other] tentar todos os { $count } novamente
    }

journal.window.health.work.hold.retry.all.progress =
    { $quantity ->
        [one] verificando { $done } de { $total }…
        [many] verificando { $done } de { $total }…
       *[other] verificando { $done } de { $total }…
    }

journal.window.health.work.hold.retry.all.result =
    { $total_quantity ->
        [one] { $saved_quantity ->
            [one] { $saved } de { $total } salvo para tentar novamente.
            [many] { $saved } de { $total } salvos para tentar novamente.
           *[other] { $saved } de { $total } salvos para tentar novamente.
        }
        [many] { $saved_quantity ->
            [one] { $saved } de { $total } salvo para tentar novamente.
            [many] { $saved } de { $total } salvos para tentar novamente.
           *[other] { $saved } de { $total } salvos para tentar novamente.
        }
       *[other] { $saved_quantity ->
            [one] { $saved } de { $total } salvo para tentar novamente.
            [many] { $saved } de { $total } salvos para tentar novamente.
           *[other] { $saved } de { $total } salvos para tentar novamente.
        }
    }

journal.window.health.work.hold.see.what.went.wrong = ver o que deu errado →

journal.window.health.work.hold.silent.files =
    { $quantity ->
        [one] { $day }: { $count } arquivo não tem faixa de áudio, então tentar novamente não vai adiantar.
        [many] { $day }: { $count } de arquivos não têm faixa de áudio, então tentar novamente não vai adiantar.
       *[other] { $day }: { $count } arquivos não têm faixa de áudio, então tentar novamente não vai adiantar.
    }

journal.window.health.work.hold.stale = última verificação do trabalho separado: { $checked_at }. verificando o estado dele de novo.

journal.window.health.work.hold.summary.all =
    { $quantity ->
        [one] { $total } item em espera em todo o seu diário.
        [many] { $total } de itens em espera em todo o seu diário.
       *[other] { $total } itens em espera em todo o seu diário.
    }

journal.window.health.work.hold.tasks.current =
    { $quantity ->
        [one] { $scope }: { $count } tarefa em espera para uma verificação de segurança.
        [many] { $scope }: { $count } de tarefas em espera para uma verificação de segurança.
       *[other] { $scope }: { $count } tarefas em espera para uma verificação de segurança.
    }

journal.window.health.work.hold.tasks.last.check =
    { $quantity ->
        [one] { $scope }: { $count } tarefa em espera na última verificação.
        [many] { $scope }: { $count } de tarefas em espera na última verificação.
       *[other] { $scope }: { $count } tarefas em espera na última verificação.
    }

journal.window.health.work.hold.unavailable = o estado do trabalho na fila está indisponível. último estado conhecido (verificação: { $checked_at }).

journal.window.health.work.hold.unreadable.files =
    { $quantity ->
        [one] { $day }: não foi possível ler { $count } arquivo, e tentar novamente não vai adiantar.
        [many] { $day }: não foi possível ler { $count } de arquivos, e tentar novamente não vai adiantar.
       *[other] { $day }: não foi possível ler { $count } arquivos, e tentar novamente não vai adiantar.
    }

journal.window.health.work.inspection.complete =
    { $quantity ->
        [one] { $checked_quantity ->
            [one] { $checked }
            [many] { $checked }
           *[other] { $checked }
        } de { $total } dia verificado ({ $range }). o exame abrange o diário inteiro.
        [many] { $checked_quantity ->
            [one] { $checked }
            [many] { $checked }
           *[other] { $checked }
        } de { $total } de dias verificados ({ $range }). o exame abrange o diário inteiro.
       *[other] { $checked_quantity ->
            [one] { $checked }
            [many] { $checked }
           *[other] { $checked }
        } de { $total } dias verificados ({ $range }). o exame abrange o diário inteiro.
    }

journal.window.health.work.inspection.incomplete =
    { $quantity ->
        [one] { $checked_quantity ->
            [one] { $checked }
            [many] { $checked }
           *[other] { $checked }
        } de { $total } dia verificado ({ $range }). o exame está incompleto.
        [many] { $checked_quantity ->
            [one] { $checked }
            [many] { $checked }
           *[other] { $checked }
        } de { $total } de dias verificados ({ $range }). o exame está incompleto.
       *[other] { $checked_quantity ->
            [one] { $checked }
            [many] { $checked }
           *[other] { $checked }
        } de { $total } dias verificados ({ $range }). o exame está incompleto.
    }

journal.window.health.work.inspection.incomplete.days =
    { $quantity ->
        [one] { $checked } de { $total } dia verificado ({ $range }).
        [many] { $checked } de { $total } de dias verificados ({ $range }).
       *[other] { $checked } de { $total } dias verificados ({ $range }).
    }

journal.window.health.work.inspection.stale =
    { $quantity ->
        [one] { $checked_quantity ->
            [one] { $checked }
            [many] { $checked }
           *[other] { $checked }
        } de { $total } dia verificado ({ $range }). último progresso conhecido (verificação: { $checked_at }).
        [many] { $checked_quantity ->
            [one] { $checked }
            [many] { $checked }
           *[other] { $checked }
        } de { $total } de dias verificados ({ $range }). último progresso conhecido (verificação: { $checked_at }).
       *[other] { $checked_quantity ->
            [one] { $checked }
            [many] { $checked }
           *[other] { $checked }
        } de { $total } dias verificados ({ $range }). último progresso conhecido (verificação: { $checked_at }).
    }

journal.window.health.work.inspection.unreadable =
    { $quantity ->
        [one] { $checked } de { $total } dia verificado ({ $range }). { $unreadable_quantity ->
            [one] não foi possível ler { $unreadable } item.
            [many] não foi possível ler { $unreadable } de itens.
           *[other] não foi possível ler { $unreadable } itens.
        }
        [many] { $checked } de { $total } de dias verificados ({ $range }). { $unreadable_quantity ->
            [one] não foi possível ler { $unreadable } item.
            [many] não foi possível ler { $unreadable } de itens.
           *[other] não foi possível ler { $unreadable } itens.
        }
       *[other] { $checked } de { $total } dias verificados ({ $range }). { $unreadable_quantity ->
            [one] não foi possível ler { $unreadable } item.
            [many] não foi possível ler { $unreadable } de itens.
           *[other] não foi possível ler { $unreadable } itens.
        }
    }

journal.window.health.work.retry.wait = o pensamento falhou várias vezes. seu diário está aguardando alguns minutos antes de tentar novamente.

journal.window.health.work.unchecked.days = não foi possível verificar { $days }.

journal.window.health.work.unchecked.more =
    { $quantity ->
        [one] não foi possível verificar { $days } e mais { $count } dia.
        [many] não foi possível verificar { $days } e mais { $count } de dias.
       *[other] não foi possível verificar { $days } e mais { $count } dias.
    }

journal.window.home.accessible.name.days.of.the.week = dias da semana

journal.window.home.accessible.name.originals.pages = páginas de arquivos originais

journal.window.home.accessible.name.which.day = qual dia

journal.window.home.account.tab.today = hoje

journal.window.home.account.tab.yesterday = ontem

journal.window.home.action.all.of.todays.activities = todas as atividades de hoje →

journal.window.home.action.all.of.yesterdays.activities = todas as atividades de ontem

journal.window.home.action.check.status = verificar o estado

journal.window.home.action.copy = copiar

journal.window.home.action.how.this.was.written = como este texto foi gerado →

journal.window.home.action.open.experiences = abrir vivências

journal.window.home.action.open.it = abrir →

journal.window.home.action.open.your.week = abrir sua semana →

journal.window.home.action.see.health = ver estado do sistema →

journal.window.home.action.see.status = ver estado →

journal.window.home.action.see.the.run = ver a execução →

journal.window.home.action.undo = desfazer

journal.window.home.action.what.it.fixes = o que isso corrige ↗

journal.window.home.activity.source.browser = do seu navegador

journal.window.home.activity.source.browser.named = do seu navegador ({ $device })

journal.window.home.activity.source.computer = do seu computador

journal.window.home.activity.source.computer.named = do seu computador ({ $device })

journal.window.home.activity.source.ipad = do seu ipad

journal.window.home.activity.source.ipad.named = do seu ipad ({ $device })

journal.window.home.activity.source.iphone = do seu iphone

journal.window.home.activity.source.iphone.named = do seu iphone ({ $device })

journal.window.home.activity.source.mac = do seu mac

journal.window.home.activity.source.mac.named = do seu mac ({ $device })

journal.window.home.activity.source.phone = do seu celular

journal.window.home.activity.source.phone.named = do seu celular ({ $device })

journal.window.home.activity.source.phrase = do seu{ $slot1 }{ $kind }

journal.window.home.activity.source.phrase.named = do seu{ $slot1 }{ $kind }{ $slot2 }({ $device })

journal.window.home.activity.source.tablet = do seu tablet

journal.window.home.activity.source.tablet.named = do seu tablet ({ $device })

journal.window.home.activity.source.terminal = do seu terminal

journal.window.home.activity.source.terminal.named = do seu terminal ({ $device })

journal.window.home.activity.source.watch = do seu relógio

journal.window.home.activity.source.watch.named = do seu relógio ({ $device })

journal.window.home.activity.title.fallback = atividade sem título

journal.window.home.attention.agent.errors.count =
    { $quantity ->
        [one] { $count } erro de agente hoje. pergunte o que aconteceu
        [many] { $count } de erros de agentes hoje. pergunte o que aconteceu
       *[other] { $count } erros de agentes hoje. pergunte o que aconteceu
    }

journal.window.home.attention.heading = aguardando você

journal.window.home.attention.import.complete = importação concluída.

journal.window.home.body.account.mindfulness = atenção plena

journal.window.home.body.account.sleep = sono

journal.window.home.body.activity.line =
    { $arrangement ->
       *[untimed-no-distance-no-source-intact] { $activity }.
        [untimed-no-distance-no-source-part-removed] { $activity }, com parte removida.
        [untimed-no-distance-logged-intact] { $activity }, que você registrou.
        [untimed-no-distance-logged-part-removed] { $activity }, que você registrou, com parte removida.
        [untimed-no-distance-recorded-intact] { $activity }, via { $source_names }.
        [untimed-no-distance-recorded-part-removed] { $activity }, via { $source_names }, com parte removida.
        [untimed-distance-no-source-intact] { $activity }, { $distance }.
        [untimed-distance-no-source-part-removed] { $activity }, { $distance }, com parte removida.
        [untimed-distance-logged-intact] { $activity }, { $distance }, que você registrou.
        [untimed-distance-logged-part-removed] { $activity }, { $distance }, que você registrou, com parte removida.
        [untimed-distance-recorded-intact] { $activity }, { $distance }, via { $source_names }.
        [untimed-distance-recorded-part-removed] { $activity }, { $distance }, via { $source_names }, com parte removida.
        [start-no-distance-no-source-intact] { $activity }, desde { $started_at }.
        [start-no-distance-no-source-part-removed] { $activity }, desde { $started_at }, com parte removida.
        [start-no-distance-logged-intact] { $activity }, desde { $started_at }, que você registrou.
        [start-no-distance-logged-part-removed] { $activity }, desde { $started_at }, que você registrou, com parte removida.
        [start-no-distance-recorded-intact] { $activity }, desde { $started_at }, via { $source_names }.
        [start-no-distance-recorded-part-removed] { $activity }, desde { $started_at }, via { $source_names }, com parte removida.
        [start-distance-no-source-intact] { $activity }, desde { $started_at }, { $distance }.
        [start-distance-no-source-part-removed] { $activity }, desde { $started_at }, { $distance }, com parte removida.
        [start-distance-logged-intact] { $activity }, desde { $started_at }, { $distance }, que você registrou.
        [start-distance-logged-part-removed] { $activity }, desde { $started_at }, { $distance }, que você registrou, com parte removida.
        [start-distance-recorded-intact] { $activity }, desde { $started_at }, { $distance }, via { $source_names }.
        [start-distance-recorded-part-removed] { $activity }, desde { $started_at }, { $distance }, via { $source_names }, com parte removida.
        [range-no-distance-no-source-intact] { $activity }, de { $started_at } a { $ended_at }.
        [range-no-distance-no-source-part-removed] { $activity }, de { $started_at } a { $ended_at }, com parte removida.
        [range-no-distance-logged-intact] { $activity }, de { $started_at } a { $ended_at }, que você registrou.
        [range-no-distance-logged-part-removed] { $activity }, de { $started_at } a { $ended_at }, que você registrou, com parte removida.
        [range-no-distance-recorded-intact] { $activity }, de { $started_at } a { $ended_at }, via { $source_names }.
        [range-no-distance-recorded-part-removed] { $activity }, de { $started_at } a { $ended_at }, via { $source_names }, com parte removida.
        [range-distance-no-source-intact] { $activity }, de { $started_at } a { $ended_at }, { $distance }.
        [range-distance-no-source-part-removed] { $activity }, de { $started_at } a { $ended_at }, { $distance }, com parte removida.
        [range-distance-logged-intact] { $activity }, de { $started_at } a { $ended_at }, { $distance }, que você registrou.
        [range-distance-logged-part-removed] { $activity }, de { $started_at } a { $ended_at }, { $distance }, que você registrou, com parte removida.
        [range-distance-recorded-intact] { $activity }, de { $started_at } a { $ended_at }, { $distance }, via { $source_names }.
        [range-distance-recorded-part-removed] { $activity }, de { $started_at } a { $ended_at }, { $distance }, via { $source_names }, com parte removida.
    }

journal.window.home.body.time.with.day = { $time }{ $slot1 }em{ $slot2 }{ $day }

journal.window.home.briefing.expected.time = o texto gerado de ontem costuma ficar pronto até as 10:00.

journal.window.home.briefing.late.hour.count =
    { $quantity ->
        [one] está com { $hours } h de atraso.
        [many] está com { $hours } h de atraso.
       *[other] está com { $hours } h de atraso.
    }

journal.window.home.briefing.written.timestamp = gerado às { $written_at }

journal.window.home.button.label.show.all = mostrar tudo →

journal.window.home.button.label.try.again = Tentar novamente

journal.window.home.connections.events.count =
    { $quantity ->
        [one] { $count } evento
        [many] { $count } de eventos
       *[other] { $count } eventos
    }

journal.window.home.connections.evidence.transcription = transcrito como "{ $label }"

journal.window.home.connections.horizon.day = os vínculos por tempo passado no mesmo lugar só vão até { $day }.

journal.window.home.connections.horizon.earlier.days =
    { $quantity ->
        [one] { $earlier_days } dia anterior ainda está no seu diário; esses vínculos ainda não foram criados.
        [many] os { $earlier_days } de dias anteriores ainda estão no seu diário; esses vínculos ainda não foram criados.
       *[other] os { $earlier_days } dias anteriores ainda estão no seu diário; esses vínculos ainda não foram criados.
    }

journal.window.home.connections.mentions.count =
    { $quantity ->
        [one] { $count } nome mencionado no seu diário
        [many] { $count } de nomes mencionados no seu diário
       *[other] { $count } nomes mencionados no seu diário
    }

journal.window.home.connections.moments.count =
    { $quantity ->
        [one] { $count } momento
        [many] { $count } de momentos
       *[other] { $count } momentos
    }

journal.window.home.connections.moments.recent.count =
    { $quantity ->
        [one] { $count } momento · mais recente: { $day }
        [many] { $count } de momentos · mais recente: { $day }
       *[other] { $count } momentos · mais recente: { $day }
    }

journal.window.home.device.last.added.day =
    { $quantity ->
        [one] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } dia.
        [many] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } de dias.
       *[other] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } dias.
    }

journal.window.home.device.last.added.hour =
    { $quantity ->
        [one] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } hora.
        [many] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } de horas.
       *[other] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } horas.
    }

journal.window.home.device.last.added.minute =
    { $quantity ->
        [one] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } minuto.
        [many] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } de minutos.
       *[other] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } minutos.
    }

journal.window.home.device.last.added.month =
    { $quantity ->
        [one] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } mês.
        [many] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } de meses.
       *[other] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } meses.
    }

journal.window.home.device.last.added.second =
    { $quantity ->
        [one] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } segundo.
        [many] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } de segundos.
       *[other] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } segundos.
    }

journal.window.home.device.last.added.week =
    { $quantity ->
        [one] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } semana.
        [many] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } de semanas.
       *[other] o app solstone em { $name } adicionou ao seu diário pela última vez há { $count } semanas.
    }

journal.window.home.device.paired = o app solstone em{ $slot1 }{ $name }{ $slot2 }está pareado.

journal.window.home.device.paired.awaiting = o app solstone em{ $slot1 }{ $name }{ $slot2 }está pareado. o que você compartilha com ele chega ao seu diário mais ou menos a cada 5 minutos.

journal.window.home.disclosure.label.what.this.summary.covers = o que este resumo abrange

journal.window.home.download.speech.progress = baixando o modelo de fala · { $downloaded_gb } GB de { $total_gb } GB

journal.window.home.download.thinking.progress = baixando o modelo local · { $downloaded_gb } GB de { $total_gb } GB

journal.window.home.first.segment.arrived = seu primeiro segmento, de{ $slot1 }{ $time }, chegou.

journal.window.home.first.segment.pending = seu primeiro segmento, de{ $slot1 }{ $time }, chegou. o pensamento ainda não chegou até ele.

journal.window.home.first.segment.read = seu primeiro segmento, de{ $slot1 }{ $time }, chegou, e o pensamento já o leu.

journal.window.home.health.age.just.now = agora há pouco

journal.window.home.health.attention.count =
    { $quantity ->
        [one] { $count } coisa precisa da sua atenção
        [many] { $count } de coisas precisam da sua atenção
       *[other] { $count } coisas precisam da sua atenção
    }

journal.window.home.health.awaiting.first.headline = o app solstone em um dos seus dispositivos ainda não adicionou nada ao seu diário.

journal.window.home.health.backlog.day.needs.help = um dia do diário precisa de ajuda.

journal.window.home.health.device.age = { $device } ({ $age })

journal.window.home.health.device.setup = configurar um →

journal.window.home.health.device.sources = { $device } ({ $sources })

journal.window.home.health.devices.view = ver dispositivos →

journal.window.home.health.empty.registry.headline = nenhum dispositivo está executando o app solstone ainda. configure um para começar seu diário.

journal.window.home.health.no.eligible.headline = nenhum dos seus dispositivos tem o app solstone configurado para adicionar ao seu diário agora.

journal.window.home.health.not.yet.active.headline = o app solstone está adicionando ao seu diário.

journal.window.home.health.quiet.devices =
    { $quantity ->
        [one] { $count } dispositivo não adicionou nada ao seu diário recentemente: { $devices }.
        [many] { $count } de dispositivos não adicionaram nada ao seu diário recentemente: { $devices }.
       *[other] { $count } dispositivos não adicionaram nada ao seu diário recentemente: { $devices }.
    }

journal.window.home.health.quiet.elapsed.day =
    { $quantity ->
        [one] { $device } não adiciona nada ao seu diário há { $count } dia.
        [many] { $device } não adiciona nada ao seu diário há { $count } de dias.
       *[other] { $device } não adiciona nada ao seu diário há { $count } dias.
    }

journal.window.home.health.quiet.elapsed.hour =
    { $quantity ->
        [one] { $device } não adiciona nada ao seu diário há { $count } hora.
        [many] { $device } não adiciona nada ao seu diário há { $count } de horas.
       *[other] { $device } não adiciona nada ao seu diário há { $count } horas.
    }

journal.window.home.health.quiet.elapsed.just.now = { $device } adicionou ao seu diário pela última vez agora há pouco.

journal.window.home.health.quiet.elapsed.minute =
    { $quantity ->
        [one] { $device } não adiciona nada ao seu diário há { $count } minuto.
        [many] { $device } não adiciona nada ao seu diário há { $count } de minutos.
       *[other] { $device } não adiciona nada ao seu diário há { $count } minutos.
    }

journal.window.home.health.quiet.elapsed.month =
    { $quantity ->
        [one] { $device } não adiciona nada ao seu diário há { $count } mês.
        [many] { $device } não adiciona nada ao seu diário há { $count } de meses.
       *[other] { $device } não adiciona nada ao seu diário há { $count } meses.
    }

journal.window.home.health.quiet.elapsed.second =
    { $quantity ->
        [one] { $device } não adiciona nada ao seu diário há { $count } segundo.
        [many] { $device } não adiciona nada ao seu diário há { $count } de segundos.
       *[other] { $device } não adiciona nada ao seu diário há { $count } segundos.
    }

journal.window.home.health.quiet.elapsed.week =
    { $quantity ->
        [one] { $device } não adiciona nada ao seu diário há { $count } semana.
        [many] { $device } não adiciona nada ao seu diário há { $count } de semanas.
       *[other] { $device } não adiciona nada ao seu diário há { $count } semanas.
    }

journal.window.home.health.quiet.one.unknown = { $device }{ $slot1 }não adicionou nada ao seu diário recentemente.

journal.window.home.health.ready = tudo está funcionando

journal.window.home.health.residue.headline = nada precisa da sua atenção agora.

journal.window.home.health.unavailable.headline = o estado dos seus dispositivos não está claro agora.

journal.window.home.health.unnamed.idle.issue = o app solstone em um dos seus dispositivos não adicionou nada ao seu diário recentemente.

journal.window.home.health.upload.devices =
    { $quantity ->
        [one] seu diário não conseguiu aceitar os envios de { $count } dispositivo: { $devices }.
        [many] seu diário não conseguiu aceitar os envios de { $count } de dispositivos: { $devices }.
       *[other] seu diário não conseguiu aceitar os envios de { $count } dispositivos: { $devices }.
    }

journal.window.home.held.activity.safety.check = o processamento de atividades está em espera para uma verificação de segurança.

journal.window.home.held.all.safety.check = todo o trabalho na fila está em espera para uma verificação de segurança.

journal.window.home.held.daily.safety.check = o processamento diário está em espera para uma verificação de segurança.

journal.window.home.held.flush.safety.check = a conclusão das atividades está em espera para uma verificação de segurança.

journal.window.home.held.queued.safety.check = o processamento na fila está em espera para uma verificação de segurança.

journal.window.home.held.search.safety.check = as atualizações da busca estão em espera para uma verificação de segurança.

journal.window.home.held.segment.safety.check = o processamento de segmentos está em espera para uma verificação de segurança.

journal.window.home.held.weekly.safety.check = a reflexão da semana está em espera para uma verificação de segurança.

journal.window.home.integrity.incomplete.days =
    { $quantity ->
        [one] a verificação de integridade parou em { $checked } de { $total } dia.
        [many] a verificação de integridade parou em { $checked } de { $total } de dias.
       *[other] a verificação de integridade parou em { $checked } de { $total } dias.
    }

journal.window.home.integrity.incomplete.unreadable =
    { $quantity ->
        [one] não foi possível ler { $count } dia durante a verificação de integridade.
        [many] não foi possível ler { $count } de dias durante a verificação de integridade.
       *[other] não foi possível ler { $count } dias durante a verificação de integridade.
    }

journal.window.home.integrity.issue.checksum.mismatch =
    { $quantity ->
        [one] { $count } arquivo original mudou no disco.
        [many] { $count } de arquivos originais mudaram no disco.
       *[other] { $count } arquivos originais mudaram no disco.
    }

journal.window.home.integrity.issue.damaged.core =
    { $quantity ->
        [one] não foi possível ler { $count } arquivo de item do diário.
        [many] não foi possível ler { $count } de arquivos de itens do diário.
       *[other] não foi possível ler { $count } arquivos de itens do diário.
    }

journal.window.home.integrity.issue.damaged.transcript =
    { $quantity ->
        [one] { $count } arquivo salvo de transcrição ou de registro tem linhas danificadas.
        [many] { $count } de arquivos salvos de transcrição ou de registro têm linhas danificadas.
       *[other] { $count } arquivos salvos de transcrição ou de registro têm linhas danificadas.
    }

journal.window.home.integrity.issue.heal.recurrence = seu diário precisou se reparar mais de uma vez nesta semana.

journal.window.home.integrity.issue.low.disk = o espaço onde seu diário fica está acabando.

journal.window.home.integrity.issue.missing.original =
    { $quantity ->
        [one] { $count } segmento está sem um arquivo original, sem registro de exclusão.
        [many] { $count } de segmentos estão sem arquivos originais, sem registro de exclusão.
       *[other] { $count } segmentos estão sem arquivos originais, sem registro de exclusão.
    }

journal.window.home.integrity.issue.quarantined.ingest =
    { $quantity ->
        [one] { $count } arquivo de entrada foi separado.
        [many] { $count } de arquivos de entrada foram separados.
       *[other] { $count } arquivos de entrada foram separados.
    }

journal.window.home.integrity.issue.search = não foi possível terminar de atualizar a busca.

journal.window.home.integrity.issue.search.check.overdue = a verificação diária da busca não foi concluída recentemente.

journal.window.home.integrity.issue.search.edges.failed = não foi possível concluir as atualizações de vínculos para a busca.

journal.window.home.integrity.issue.search.newer.generation = a busca precisa de uma versão mais nova do diário para atualizar.

journal.window.home.integrity.issue.search.prune.guarded = a busca ainda mantém entradas de dias removidos.

journal.window.home.integrity.issue.search.repeated.rebuild = a busca precisou se reconstruir mais de uma vez nesta semana.

journal.window.home.integrity.issue.zero.byte =
    { $quantity ->
        [one] { $count } arquivo original está vazio no disco.
        [many] { $count } de arquivos originais estão vazios no disco.
       *[other] { $count } arquivos originais estão vazios no disco.
    }

journal.window.home.integrity.not.checked.yet = nenhuma verificação de integridade foi executada ainda.

journal.window.home.integrity.unavailable = não foi possível ler a última verificação de integridade.

journal.window.home.languages.pilot.hosted.unavailable.action = abrir pensamento

journal.window.home.languages.pilot.hosted.unavailable.body = há um piloto local em { $language } disponível no computador do seu diário. o áudio definido como { $language } fica aguardando no seu diário e não é enviado para fora. mude a transcrição de áudio para o computador do seu diário em pensamento para experimentar o piloto local.

journal.window.home.languages.pilot.hosted.unavailable.heading = a fala em { $language } não está no processamento confidencial

journal.window.home.languages.pilot.hosted.unavailable.tell = queremos saber o que funciona para você e o que não funciona. conte para a gente quando quiser com "fazer um relato" em suporte.

journal.window.home.languages.pilot.local.action = abrir configurações de transcrição

journal.window.home.languages.pilot.local.body.model.only = agora você pode experimentar a transcrição de fala em { $language } como piloto local no computador do seu diário. se ele ainda não estiver instalado e os downloads automáticos forem permitidos, o computador do seu diário baixa cerca de { $model_size } em arquivos de modelo de fala, além do auxiliar de fala local, para gravações em espera ou novas definidas como { $language }. o processamento confidencial não transcreve { $language }.

journal.window.home.languages.pilot.local.body.no.estimate = agora você pode experimentar a transcrição de fala em { $language } como piloto local no computador do seu diário. veja nas configurações de transcrição se o computador do seu diário precisa baixar arquivos de fala. o processamento confidencial não transcreve { $language }.

journal.window.home.languages.pilot.local.body.total = agora você pode experimentar a transcrição de fala em { $language } como piloto local no computador do seu diário. se ele ainda não estiver instalado e os downloads automáticos forem permitidos, o computador do seu diário baixa cerca de { $total_size } em arquivos de fala para gravações em espera ou novas definidas como { $language }. o processamento confidencial não transcreve { $language }.

journal.window.home.languages.pilot.local.body.zero.extra = agora você pode experimentar a transcrição de fala em { $language } como piloto local no computador do seu diário. { $language } usa arquivos de fala que já estão lá, sem download extra. o processamento confidencial não transcreve { $language }.

journal.window.home.languages.pilot.local.heading = a fala em { $language } está pronta para experimentar no computador do seu diário

journal.window.home.languages.pilot.local.tell = queremos saber o que funciona para você e o que não funciona. conte para a gente quando quiser com "fazer um relato" em suporte.

journal.window.home.languages.unsupported.body = nós nos importamos com { $language } e estamos trabalhando para oferecer suporte completo. os botões e menus aqui não mudam com a configuração de idioma do seu diário; eles seguem o idioma do seu computador quando você abre esta tela pelo app do diário ou, no linux, ao executar "solstone journal open". transformar fala em { $language } em texto ainda não está pronto, então as transcrições não vão ficar legíveis.

journal.window.home.languages.unsupported.heading = o solstone é novidade em { $language }

journal.window.home.languages.unsupported.tell = queremos saber o que está funcionando para você e o que não está. conte para a gente quando quiser com "fazer um relato" em suporte.

journal.window.home.link.label.all.connections = todos os vínculos →

journal.window.home.link.label.cancel.on.the.thinking.page = cancelar na página de pensamento →

journal.window.home.link.label.check.journal.status = verificar o estado do diário →

journal.window.home.link.label.check.system.health = verificar o estado do sistema →

journal.window.home.link.label.health = estado →

journal.window.home.link.label.name.voices.in.speakers = nomear vozes em quem falou →

journal.window.home.link.label.other.agents.and.pairing.codes = outros agentes e códigos de pareamento →

journal.window.home.link.label.pair.a.device = parear um dispositivo →

journal.window.home.link.label.try.again.on.the.thinking.page = tentar novamente na página de pensamento →

journal.window.home.narrative.coverage.batch.counts =
    { $segment_quantity ->
        [one] abrange { $processed_segments } de { $batch_segments } entrada e { $processed_activities } de { $batch_activities } { $activity_quantity ->
            [one] atividade
            [many] de atividades
           *[other] atividades
        } desta atualização.
        [many] abrange { $processed_segments } de { $batch_segments } de entradas e { $processed_activities } de { $batch_activities } { $activity_quantity ->
            [one] atividade
            [many] de atividades
           *[other] atividades
        } desta atualização.
       *[other] abrange { $processed_segments } de { $batch_segments } entradas e { $processed_activities } de { $batch_activities } { $activity_quantity ->
            [one] atividade
            [many] de atividades
           *[other] atividades
        } desta atualização.
    }

journal.window.home.narrative.coverage.clock = é quando seu diário as processou, não quando aconteceram.

journal.window.home.narrative.coverage.day = { $activity_quantity ->
        [one] escrito a partir de { $count } atividade de hoje.
        [many] escrito a partir de { $count } de atividades de hoje.
       *[other] escrito a partir de { $count } atividades de hoje.
    }

journal.window.home.narrative.coverage.day.since = { $activity_quantity ->
        [one] escrito a partir de { $count } atividade de hoje e do que o seu diário processou desde { $start_time }.
        [many] escrito a partir de { $count } de atividades de hoje e do que o seu diário processou desde { $start_time }.
       *[other] escrito a partir de { $count } atividades de hoje e do que o seu diário processou desde { $start_time }.
    }

journal.window.home.narrative.coverage.overlap = as entradas podem se sobrepor; este não é um resumo do dia inteiro.

journal.window.home.narrative.coverage.started = inclui as entradas processadas desde { $start_time }.

journal.window.home.narrative.updated.timestamp = atualizado em { $updated_at }

journal.window.home.needs.device.one = { $name }{ $slot1 }não está conseguindo conectar ao seu diário.

journal.window.home.needs.devices.named =
    { $quantity ->
        [one] { $count } dispositivo não está conseguindo conectar ao seu diário: { $names }.
        [many] { $count } de dispositivos não estão conseguindo conectar ao seu diário: { $names }.
       *[other] { $count } dispositivos não estão conseguindo conectar ao seu diário: { $names }.
    }

journal.window.home.needs.devices.unnamed =
    { $quantity ->
        [one] { $count } dispositivo não está conseguindo conectar ao seu diário.
        [many] { $count } de dispositivos não estão conseguindo conectar ao seu diário.
       *[other] { $count } dispositivos não estão conseguindo conectar ao seu diário.
    }

journal.window.home.needs.devices.unnamed.count =
    { $quantity ->
        [one] { $count } dispositivo sem nome
        [many] { $count } de dispositivos sem nome
       *[other] { $count } dispositivos sem nome
    }

journal.window.home.needs.sources.failing = o app solstone em um dos seus dispositivos está com problemas para adicionar{ $slot1 }{ $sources }{ $slot2 }ao seu diário.

journal.window.home.needs.voice.candidate.ready = seu diário pode ter encontrado sua voz. ouça algumas amostras e diga se é você.

journal.window.home.needs.voice.damaged = não é possível ler sua voz salva. remova-a na página de quem falou e ensine-a de novo.

journal.window.home.needs.voice.declined.template = sua voz ainda não está configurada. seu diário vai procurar de novo depois de{ $slot1 }{ $date }, ou você pode ensiná-la agora.

journal.window.home.needs.voice.needs.more.audio = sua voz ainda não está configurada. seu diário a procura todos os dias, ou você pode ensiná-la agora.

journal.window.home.needs.voice.next.look.date = { $weekday },{ $slot1 }{ $day }{ $slot2 }de { $month }

journal.window.home.needs.voice.too.short.or.mixed = sua voz ainda não está configurada. até agora suas falas são em sua maioria curtas ou misturadas com outras vozes, então ensiná-la é o que mais ajuda.

journal.window.home.needs.voice.unusable = não é possível configurar sua voz a partir do que há lá. ensine-a na página de quem falou.

journal.window.home.night.briefing.not.written = o texto de ontem não foi gerado.

journal.window.home.night.gap.additional =
    { $quantity ->
        [one] …e mais { $count } não terminou.
        [many] …e mais { $count } não terminaram.
       *[other] …e mais { $count } não terminaram.
    }

journal.window.home.night.gap.runs.failed =
    { $quantity ->
        [one] { $count } execução de { $label } não terminou.
        [many] { $count } de execuções de { $label } não terminaram.
       *[other] { $count } execuções de { $label } não terminaram.
    }

journal.window.home.night.gap.runs.failed.briefing =
    { $quantity ->
        [one] { $count } execução do resumo diário não terminou.
        [many] { $count } de execuções do resumo diário não terminaram.
       *[other] { $count } execuções do resumo diário não terminaram.
    }

journal.window.home.night.gap.runs.failed.documents =
    { $quantity ->
        [one] { $count } execução de documentos não terminou.
        [many] { $count } de execuções de documentos não terminaram.
       *[other] { $count } execuções de documentos não terminaram.
    }

journal.window.home.night.gap.runs.lost =
    { $quantity ->
        [one] { $count } execução de { $label } não pôde começar.
        [many] { $count } de execuções de { $label } não puderam começar.
       *[other] { $count } execuções de { $label } não puderam começar.
    }

journal.window.home.night.gap.runs.lost.briefing =
    { $quantity ->
        [one] { $count } execução do resumo diário não pôde começar.
        [many] { $count } de execuções do resumo diário não puderam começar.
       *[other] { $count } execuções do resumo diário não puderam começar.
    }

journal.window.home.night.gap.runs.lost.documents =
    { $quantity ->
        [one] { $count } execução de documentos não pôde começar.
        [many] { $count } de execuções de documentos não puderam começar.
       *[other] { $count } execuções de documentos não puderam começar.
    }

journal.window.home.night.notes.not.written = nem todas as notas de ontem foram escritas.

journal.window.home.night.processing.did.not.finish = parte do processamento da noite não terminou.

journal.window.home.night.review.did.not.finish = a revisão da noite não terminou.

journal.window.home.night.status.unavailable = o estado do processamento de ontem está indisponível.

journal.window.home.night.work.did.not.finish = parte do trabalho da noite não terminou.

journal.window.home.originals.back.today = voltar para hoje

journal.window.home.originals.bulk.limit = escolha no máximo { $selection_limit } itens por vez. nada foi excluído.

journal.window.home.originals.bulk.selection.count =
    { $quantity ->
        [one] { $selected_count } selecionado
        [many] { $selected_count } selecionados
       *[other] { $selected_count } selecionados
    }

journal.window.home.originals.bulk.selection.over.cap = selecionados: { $selected_count }. uma ação abrange no máximo { $selection_limit }.

journal.window.home.originals.card.items.total =
    { $quantity ->
        [one] { $total_count } item aguardando
        [many] { $total_count } de itens aguardando
       *[other] { $total_count } itens aguardando
    }

journal.window.home.originals.card.page.total =
    { $quantity ->
        [one] nesta página: { $original_count } arquivo original · { $size }
        [many] nesta página: { $original_count } de arquivos originais · { $size }
       *[other] nesta página: { $original_count } arquivos originais · { $size }
    }

journal.window.home.originals.confirm.bulk.delete.first = isso exclui { $original_count } arquivos originais.

journal.window.home.originals.confirm.bulk.delete.third = nada mais vai junto com eles.

journal.window.home.originals.confirm.bulk.trash.third = eles ficam aguardando na lixeira, depois a lixeira os apaga e o espaço deles é liberado.

journal.window.home.originals.confirm.bulk.trash.until.erase.first = isso move { $original_count } arquivos originais para a lixeira.

journal.window.home.originals.confirm.bulk.trash.until.erase.fourth = você pode recuperá-los até lá.

journal.window.home.originals.confirm.bulk.trash.until.erase.third =
    { $days_quantity ->
        [one] a lixeira os apaga depois de { $retention_days } dia, e o espaço deles é liberado então.
        [many] a lixeira os apaga depois de { $retention_days } de dias, e o espaço deles é liberado então.
       *[other] a lixeira os apaga depois de { $retention_days } dias, e o espaço deles é liberado então.
    }

journal.window.home.originals.confirm.delete.action =
    { $quantity ->
        [one] excluí-lo
        [many] excluí-los
       *[other] excluí-los
    }

journal.window.home.originals.confirm.delete.default.stream.first =
    { $quantity ->
        [one] isso exclui { $original_count } arquivo original de { $date_and_time }.
        [many] isso exclui { $original_count } de arquivos originais de { $date_and_time }.
       *[other] isso exclui { $original_count } arquivos originais de { $date_and_time }.
    }

journal.window.home.originals.confirm.delete.heading =
    { $quantity ->
        [one] excluir este arquivo original?
        [many] excluir estes arquivos originais?
       *[other] excluir estes arquivos originais?
    }

journal.window.home.originals.confirm.delete.named.stream.first =
    { $quantity ->
        [one] isso exclui { $original_count } arquivo original de { $date_and_time } · { $stream_name }.
        [many] isso exclui { $original_count } de arquivos originais de { $date_and_time } · { $stream_name }.
       *[other] isso exclui { $original_count } arquivos originais de { $date_and_time } · { $stream_name }.
    }

journal.window.home.originals.confirm.delete.named.stream.fourth = não é possível desfazer.

journal.window.home.originals.confirm.delete.named.stream.second = seu backup tem uma cópia que não dá para verificar daqui.

journal.window.home.originals.confirm.delete.named.stream.third =
    { $quantity ->
        [one] nada mais vai junto com ele.
        [many] nada mais vai junto com eles.
       *[other] nada mais vai junto com eles.
    }

journal.window.home.originals.confirm.mixed.delete.first =
    { $quantity ->
        [one] o que é excluído foi copiado para fora do seu dispositivo pelo seu backup.
        [many] os que são excluídos foram copiados para fora do seu dispositivo pelo seu backup.
       *[other] os que são excluídos foram copiados para fora do seu dispositivo pelo seu backup.
    }

journal.window.home.originals.confirm.mixed.delete.third =
    { $quantity ->
        [one] não é possível desfazer a exclusão dele.
        [many] não é possível desfazer a exclusão deles.
       *[other] não é possível desfazer a exclusão deles.
    }

journal.window.home.originals.confirm.mixed.summary = isso exclui { $deleted_count } destes arquivos originais e move { $trashed_count } para a lixeira. nada mais vai junto com eles.

journal.window.home.originals.confirm.mixed.trash.first =
    { $quantity ->
        [one] o que vai para a lixeira fica lá esperando, depois a lixeira o apaga e o espaço dele é liberado.
        [many] os que vão para a lixeira ficam lá esperando, depois a lixeira os apaga e o espaço deles é liberado.
       *[other] os que vão para a lixeira ficam lá esperando, depois a lixeira os apaga e o espaço deles é liberado.
    }

journal.window.home.originals.confirm.mixed.trash.until.erase.first =
    { $quantity ->
        [one] o que vai para a lixeira é apagado depois de { $days_quantity ->
            [one] { $retention_days } dia
            [many] { $retention_days } de dias
           *[other] { $retention_days } dias
        }, e o espaço dele é liberado então.
        [many] os que vão para a lixeira são apagados depois de { $days_quantity ->
            [one] { $retention_days } dia
            [many] { $retention_days } de dias
           *[other] { $retention_days } dias
        }, e o espaço deles é liberado então.
       *[other] os que vão para a lixeira são apagados depois de { $days_quantity ->
            [one] { $retention_days } dia
            [many] { $retention_days } de dias
           *[other] { $retention_days } dias
        }, e o espaço deles é liberado então.
    }

journal.window.home.originals.confirm.trash.named.stream.third =
    { $quantity ->
        [one] ele fica aguardando na lixeira, depois a lixeira o apaga e o espaço dele é liberado.
        [many] eles ficam aguardando na lixeira, depois a lixeira os apaga e o espaço deles é liberado.
       *[other] eles ficam aguardando na lixeira, depois a lixeira os apaga e o espaço deles é liberado.
    }

journal.window.home.originals.confirm.trash.until.erase.default.stream.first =
    { $quantity ->
        [one] isso move { $original_count } arquivo original de { $date_and_time } para a lixeira.
        [many] isso move { $original_count } de arquivos originais de { $date_and_time } para a lixeira.
       *[other] isso move { $original_count } arquivos originais de { $date_and_time } para a lixeira.
    }

journal.window.home.originals.confirm.trash.until.erase.named.stream.first =
    { $quantity ->
        [one] isso move { $original_count } arquivo original de { $date_and_time } · { $stream_name } para a lixeira.
        [many] isso move { $original_count } de arquivos originais de { $date_and_time } · { $stream_name } para a lixeira.
       *[other] isso move { $original_count } arquivos originais de { $date_and_time } · { $stream_name } para a lixeira.
    }

journal.window.home.originals.confirm.trash.until.erase.named.stream.fourth =
    { $quantity ->
        [one] você pode recuperá-lo até lá.
        [many] você pode recuperá-los até lá.
       *[other] você pode recuperá-los até lá.
    }

journal.window.home.originals.confirm.trash.until.erase.named.stream.third =
    { $quantity ->
        [one] a lixeira o apaga depois de { $days_quantity ->
            [one] { $retention_days } dia
            [many] { $retention_days } de dias
           *[other] { $retention_days } dias
        }, e o espaço dele é liberado então.
        [many] a lixeira os apaga depois de { $days_quantity ->
            [one] { $retention_days } dia
            [many] { $retention_days } de dias
           *[other] { $retention_days } dias
        }, e o espaço deles é liberado então.
       *[other] a lixeira os apaga depois de { $days_quantity ->
            [one] { $retention_days } dia
            [many] { $retention_days } de dias
           *[other] { $retention_days } dias
        }, e o espaço deles é liberado então.
    }

journal.window.home.originals.copy.bulk.clear = limpar seleção

journal.window.home.originals.copy.bulk.delete = excluir selecionados

journal.window.home.originals.copy.bulk.keep = manter selecionados

journal.window.home.originals.copy.bulk.select.all = selecionar esta página

journal.window.home.originals.copy.card.empty = nada está esperando por você.

journal.window.home.originals.copy.card.loading = carregando arquivos originais…

journal.window.home.originals.copy.card.subhead = áudios e vídeos originais marcados para exclusão, além de tudo o que uma exclusão deixou incompleto. nada marcado aqui é excluído até você mandar.

journal.window.home.originals.copy.card.support = pedir ajuda ao suporte

journal.window.home.originals.copy.card.too.large = os detalhes da exclusão deste item são grandes demais para revisar aqui.

journal.window.home.originals.copy.card.unavailable = não foi possível carregar a lista.

journal.window.home.originals.copy.confirm.cancel = cancelar

journal.window.home.originals.copy.confirm.go.trash = mover para a lixeira

journal.window.home.originals.copy.confirm.recover.body = isso conclui todas as exclusões que pararam no meio. os arquivos originais que ainda não tinham sido excluídos voltam para o segmento deles. o restante continua excluído, e os que suas configurações de retenção marcaram estão na lixeira.

journal.window.home.originals.copy.confirm.recover.go = concluí-las

journal.window.home.originals.copy.confirm.recover.heading = concluir as exclusões que pararam?

journal.window.home.originals.copy.done.clause.halted = parou aí.

journal.window.home.originals.copy.done.clause.nothing.deleted = nada foi excluído.

journal.window.home.originals.copy.done.declined.failed = não foi possível tirá-lo da lista, então ele continua nela. nada foi excluído.

journal.window.home.originals.copy.done.declined.unknown = nada foi excluído. não está claro se ele ainda está na lista.

journal.window.home.originals.copy.done.kept.offload = mantido por enquanto. ele volta depois do seu próximo backup.

journal.window.home.originals.copy.done.kept.policy = mantido por enquanto. ele volta na próxima vez que esta parte da lista for reconstruída.

journal.window.home.originals.copy.done.open.trash = abrir a lixeira

journal.window.home.originals.copy.done.recover.failed = não foi possível concluí-las. o que restou continua lá.

journal.window.home.originals.copy.done.recover.unknown = a conclusão parou antes que fosse possível confirmar o que aconteceu. não está claro o que foi concluído.

journal.window.home.originals.copy.done.recovered = as exclusões que tinham parado foram concluídas.

journal.window.home.originals.copy.done.recovered.leftover = algumas foram concluídas. pelo menos uma exclusão que parou ainda está aguardando.

journal.window.home.originals.copy.done.recovered.none = não restava nada para concluir.

journal.window.home.originals.copy.done.unknown = a exclusão parou antes que fosse possível confirmar o que aconteceu. não está claro o que foi excluído e o que não foi.

journal.window.home.originals.copy.failed.badge = não terminou

journal.window.home.originals.copy.failed.body = uma exclusão que você iniciou parou no meio. ao concluí-la, os arquivos originais que ainda não tinham sido excluídos voltam, e o restante continua excluído.

journal.window.home.originals.copy.failed.finish = concluir a exclusão

journal.window.home.originals.copy.operation.completed = exclusão concluída.

journal.window.home.originals.copy.operation.held = a exclusão ainda não terminou por completo.

journal.window.home.originals.copy.operation.record.unavailable = o registro da exclusão não está disponível.

journal.window.home.originals.copy.operation.refused = a exclusão não começou.

journal.window.home.originals.copy.operation.running = a exclusão está em andamento.

journal.window.home.originals.copy.operation.stop = parar exclusão

journal.window.home.originals.copy.operation.stop.pending = pedindo a parada.

journal.window.home.originals.copy.operation.stopping = parada solicitada. aguardando o trabalho terminar.

journal.window.home.originals.copy.operation.submitting = enviando sua solicitação de exclusão.

journal.window.home.originals.copy.operation.unavailable = não foi possível verificar o resultado atual.

journal.window.home.originals.copy.operation.unknown = não está claro o que foi excluído e o que não foi.

journal.window.home.originals.copy.page.selection = a seleção vale para esta página e é limpa quando você muda de página.

journal.window.home.originals.copy.row.delete = excluir arquivos originais

journal.window.home.originals.copy.row.keep = manter por enquanto

journal.window.home.originals.group.delete.heading = excluir os arquivos originais de { $group_name }?

journal.window.home.originals.group.delete.permanent = { $quantity ->
        [one] { $original_count } arquivo original ({ $size }) é excluído agora, sem passar pela lixeira.
        [many] { $original_count } de arquivos originais ({ $size }) são excluídos agora, sem passar pela lixeira.
       *[other] { $original_count } arquivos originais ({ $size }) são excluídos agora, sem passar pela lixeira.
    }

journal.window.home.originals.group.delete.rest = o texto, as notas e todo o resto permanecem.

journal.window.home.originals.group.delete.trash = { $quantity ->
        [one] { $original_count } arquivo original ({ $size }) vai para a lixeira.
        [many] { $original_count } de arquivos originais ({ $size }) vão para a lixeira.
       *[other] { $original_count } arquivos originais ({ $size }) vão para a lixeira.
    }

journal.window.home.originals.group.heading = por mês e dispositivo

journal.window.home.originals.group.keep.backup = os que o seu backup copiou voltam para esta lista depois do seu próximo backup.

journal.window.home.originals.group.keep.count = { $quantity ->
        [one] { $original_count } arquivo original ({ $size }) permanece onde está.
        [many] { $original_count } de arquivos originais ({ $size }) permanecem onde estão.
       *[other] { $original_count } arquivos originais ({ $size }) permanecem onde estão.
    }

journal.window.home.originals.group.keep.heading = manter por enquanto os arquivos originais de { $group_name }?

journal.window.home.originals.group.keep.retention = os que as suas configurações de retenção marcaram voltam para esta lista na próxima vez que ela for reconstruída, o que acontece todos os dias.

journal.window.home.originals.group.left.count = { $quantity ->
        [one] falta decidir sobre { $original_count } arquivo original.
        [many] falta decidir sobre { $original_count } de arquivos originais.
       *[other] falta decidir sobre { $original_count } arquivos originais.
    }

journal.window.home.originals.group.left.none = não falta decidir nada aqui.

journal.window.home.originals.group.left.out = { $quantity ->
        [one] { $recording_count } gravação não faz parte disto. revise-a separadamente.
        [many] { $recording_count } de gravações não fazem parte disto. revise-as uma por uma.
       *[other] { $recording_count } gravações não fazem parte disto. revise-as uma por uma.
    }

journal.window.home.originals.group.nothing.done = nada foi excluído nem tirado da lista.

journal.window.home.originals.group.one.by.one = um por um

journal.window.home.originals.group.open = mostrar só estes

journal.window.home.originals.group.progress.delete = { $quantity ->
        [one] excluindo: { $done_count } de { $original_count } arquivo original até agora.
        [many] excluindo: { $done_count } de { $original_count } de arquivos originais até agora.
       *[other] excluindo: { $done_count } de { $original_count } arquivos originais até agora.
    }

journal.window.home.originals.group.progress.keep = { $quantity ->
        [one] mantendo: { $done_count } de { $original_count } arquivo original até agora.
        [many] mantendo: { $done_count } de { $original_count } de arquivos originais até agora.
       *[other] mantendo: { $done_count } de { $original_count } arquivos originais até agora.
    }

journal.window.home.originals.group.show.all = mostrar todos os arquivos originais

journal.window.home.originals.group.show.more = mostrar mais { $group_count }

journal.window.home.originals.group.stay.open = mantenha esta página à vista até terminar. se você sair dela ou trocar de tela, o processo para.

journal.window.home.originals.group.stop = parar

journal.window.home.originals.group.stopped.changed = parou porque um destes mudou desde que você respondeu.

journal.window.home.originals.group.stopped.days = parou porque o número de dias que os arquivos originais ficam na lixeira mudou desde que você respondeu.

journal.window.home.originals.group.stopped.hidden = parou porque esta página saiu de vista.

journal.window.home.originals.group.stopped.left = { $group_name }: parou quando você saiu desta página. pode ter terminado os arquivos originais em que já estava trabalhando. o que aparece na lista é o que ainda falta.

journal.window.home.originals.group.stopped.look = revise este separadamente:

journal.window.home.originals.group.stopped.notkept = parou porque não foi possível tirar alguns destes da lista.

journal.window.home.originals.group.stopped.owner = você mandou parar.

journal.window.home.originals.group.stopped.partial = parou porque um destes não saiu como o planejado.

journal.window.home.originals.group.stopped.refused = não foi possível iniciar o próximo conjunto de originais. outra coisa pode estar usando estes arquivos originais, como um backup ou o seu diário aberto em outra janela.

journal.window.home.originals.group.stopped.unknown = parou porque não está claro o que aconteceu com os últimos.

journal.window.home.originals.group.stopped.unread = parou porque não foi possível ler os próximos.

journal.window.home.originals.group.stopping = parando. aguardando terminar os que já estão em andamento.

journal.window.home.originals.group.unfinished = { $quantity ->
        [one] a exclusão de { $recording_count } gravação não terminou. você pode concluí-la pela lista abaixo.
        [many] a exclusão de { $recording_count } de gravações não terminou. você pode concluí-la pela lista abaixo.
       *[other] a exclusão de { $recording_count } gravações não terminou. você pode concluí-la pela lista abaixo.
    }

journal.window.home.originals.group.unread = não foi possível ler estes arquivos originais. nada foi excluído.

journal.window.home.originals.group.wait = há uma exclusão em andamento. você pode excluir ou manter mais quando ela terminar.

journal.window.home.originals.heading.count =
    { $quantity ->
        [one] arquivos originais · { $count } item
        [many] arquivos originais · { $count } de itens
       *[other] arquivos originais · { $count } itens
    }

journal.window.home.originals.page.item.range = itens { $first_item }–{ $last_item } de { $total_items }

journal.window.home.originals.page.title = arquivos originais para revisar

journal.window.home.originals.receipt.deleted =
    { $quantity ->
        [one] { $original_count } arquivo original excluído.
        [many] { $original_count } de arquivos originais excluídos.
       *[other] { $original_count } arquivos originais excluídos.
    }

journal.window.home.originals.receipt.kept =
    { $quantity ->
        [one] { $original_count } mantido por enquanto.
        [many] { $original_count } mantidos por enquanto.
       *[other] { $original_count } mantidos por enquanto.
    }

journal.window.home.originals.receipt.moved.to.trash =
    { $quantity ->
        [one] { $original_count } arquivo original movido para a lixeira.
        [many] { $original_count } de arquivos originais movidos para a lixeira.
       *[other] { $original_count } arquivos originais movidos para a lixeira.
    }

journal.window.home.originals.receipt.none.deleted =
    { $quantity ->
        [one] não foi possível excluí-lo. nada foi excluído.
        [many] não foi possível excluí-los. nada foi excluído.
       *[other] não foi possível excluí-los. nada foi excluído.
    }

journal.window.home.originals.receipt.not.kept =
    { $quantity ->
        [one] não foi possível tirar mais { $remaining_count } da lista, e o que não saiu continua nela.
        [many] não foi possível tirar mais { $remaining_count } da lista, e o que não saiu continua nela.
       *[other] não foi possível tirar mais { $remaining_count } da lista, e o que não saiu continua nela.
    }

journal.window.home.originals.receipt.not.removed =
    { $quantity ->
        [one] não foi possível excluir mais { $remaining_count }.
        [many] não foi possível excluir mais { $remaining_count }.
       *[other] não foi possível excluir mais { $remaining_count }.
    }

journal.window.home.originals.receipt.placed.unknown = { $quantity ->
        [one] { $original_count } arquivo original foi excluído ou movido para a lixeira. não foi possível ler a lixeira, então não está claro qual dos dois aconteceu.
        [many] { $original_count } de arquivos originais foram excluídos ou movidos para a lixeira. não foi possível ler a lixeira, então não está claro qual dos dois aconteceu.
       *[other] { $original_count } arquivos originais foram excluídos ou movidos para a lixeira. não foi possível ler a lixeira, então não está claro qual dos dois aconteceu.
    }

journal.window.home.originals.receipt.refused.named = { $original_name }: { $reason }

journal.window.home.originals.receipt.refused.reason = { $reason }

journal.window.home.originals.receipt.space.after.erase =
    { $quantity ->
        [one] data em que será apagado: { $erase_day }; o espaço dele é liberado então. você pode apagá-lo antes pela lixeira.
        [many] data em que serão apagados: { $erase_day }; o espaço deles é liberado então. você pode apagá-los antes pela lixeira.
       *[other] data em que serão apagados: { $erase_day }; o espaço deles é liberado então. você pode apagá-los antes pela lixeira.
    }

journal.window.home.originals.receipt.space.without.erase.day =
    { $quantity ->
        [one] o espaço dele é liberado quando ele for apagado da lixeira.
        [many] o espaço deles é liberado quando forem apagados da lixeira.
       *[other] o espaço deles é liberado quando forem apagados da lixeira.
    }

journal.window.home.originals.row.contents.count =
    { $quantity ->
        [one] { $original_count } arquivo original · { $size }
        [many] { $original_count } de arquivos originais · { $size }
       *[other] { $original_count } arquivos originais · { $size }
    }

journal.window.home.originals.row.copied.by.backup =
    { $quantity ->
        [one] { $original_count } arquivo original copiado para fora do seu dispositivo pelo seu backup.
        [many] { $original_count } de arquivos originais copiados para fora do seu dispositivo pelo seu backup.
       *[other] { $original_count } arquivos originais copiados para fora do seu dispositivo pelo seu backup.
    }

journal.window.home.originals.row.copied.by.backup.detail =
    { $quantity ->
        [one] não há como verificar se ele ainda está lá.
        [many] não há como verificar se eles ainda estão lá.
       *[other] não há como verificar se eles ainda estão lá.
    }

journal.window.home.originals.row.identity.stream = { $date_and_time } · { $stream_name }

journal.window.home.originals.row.marked.by.retention =
    { $quantity ->
        [one] { $original_count } arquivo original marcado pelas suas configurações de retenção.
        [many] { $original_count } de arquivos originais marcados pelas suas configurações de retenção.
       *[other] { $original_count } arquivos originais marcados pelas suas configurações de retenção.
    }

journal.window.home.originals.row.marked.by.retention.detail = esta parte da lista é reconstruída todos os dias.

journal.window.home.originals.row.nothing.else.goes =
    { $quantity ->
        [one] nada mais vai junto com ele.
        [many] nada mais vai junto com eles.
       *[other] nada mais vai junto com eles.
    }

journal.window.home.originals.row.says.described = descrição: { $words }

journal.window.home.originals.row.says.heard = no áudio: "{ $words }"

journal.window.home.originals.row.says.not.read = ainda sem leitura, então não há palavras para mostrar.

journal.window.home.originals.row.says.nothing.heard = nenhuma fala encontrada.

journal.window.home.originals.row.says.nothing.shown = nenhuma palavra encontrada na tela.

journal.window.home.originals.row.says.private = você escolheu deixar isto de fora, então não há palavras para mostrar.

journal.window.home.originals.row.says.shown = na tela: "{ $words }"

journal.window.home.originals.row.says.unreadable = não foi possível ler as palavras.

journal.window.home.originals.selection.label = { $checkbox } selecionar este item

journal.window.home.response.briefing.invalid = Resposta do resumo malformada

journal.window.home.response.pulse.failed = Não foi possível carregar o pulso

journal.window.home.response.pulse.invalid = Resposta do pulso malformada

journal.window.home.response.yesterday.failed = não foi possível carregar o dia de ontem.

journal.window.home.section.heading.connections = vínculos

journal.window.home.section.heading.getting.started = primeiros passos

journal.window.home.section.heading.next = a seguir

journal.window.home.section.heading.your.week = sua semana

journal.window.home.security.device = o app solstone em{ $slot1 }{ $device }{ $slot2 }está sem uma correção de segurança. atualize-o para a versão{ $slot3 }{ $version }{ $slot4 }ou posterior.

journal.window.home.security.journal = seu diário está sem uma correção de segurança. atualize-o para a versão{ $slot1 }{ $version }{ $slot2 }ou posterior.

journal.window.home.security.unnamed.device = o app solstone em um dos seus dispositivos está sem uma correção de segurança. atualize-o para a versão { $version } ou posterior.

journal.window.home.setup.action.choose = escolher →

journal.window.home.setup.action.finish = concluir →

journal.window.home.setup.agent.choose.connector = em{ $slot1 }{ $agent }, escolha

journal.window.home.setup.agent.description = deixe{ $slot1 }{ $agent }{ $slot2 }ou outro agente ler seu diário.

journal.window.home.setup.phone.download = baixe o solstone no seu celular em{ $slot1 }{ $site } e depois pareie-o com seu diário.

journal.window.home.setup.speech.package.repair = repare ou reinstale o app do diário e depois reinicie seu diário.

journal.window.home.shape.duplicates.count =
    { $quantity ->
        [one] { $count } possível duplicata
        [many] { $count } de possíveis duplicatas
       *[other] { $count } possíveis duplicatas
    }

journal.window.home.shape.heading = pronto para organizar

journal.window.home.shape.originals.count =
    { $quantity ->
        [one] { $count } arquivo original para revisar
        [many] { $count } de arquivos originais para revisar
       *[other] { $count } arquivos originais para revisar
    }

journal.window.home.shape.suggestions.count =
    { $quantity ->
        [one] { $count } sugestão para revisar
        [many] { $count } de sugestões para revisar
       *[other] { $count } sugestões para revisar
    }

journal.window.home.shape.voice.candidate = verificar se esta voz é sua

journal.window.home.shape.voice.teach = ensinar o diário a reconhecer a sua voz

journal.window.home.status.backup.attention = o backup criptografado precisa de atenção.

journal.window.home.status.backup.auth.failed = a chave de backup não conseguiu abrir o destino do seu backup. verifique o backup em estado.

journal.window.home.status.device.active = { $device } · { $relative }

journal.window.home.status.device.awaiting = { $device } · nada adicionado ainda

journal.window.home.status.device.quiet = { $device } · sem atividade há { $age }

journal.window.home.status.device.turned.away = { $device } · envios recusados

journal.window.home.status.devices.awaiting.count =
    { $quantity ->
        [one] { $count } dispositivo ainda sem nada adicionado
        [many] { $count } de dispositivos ainda sem nada adicionado
       *[other] { $count } dispositivos ainda sem nada adicionado
    }

journal.window.home.status.devices.none = nenhum dispositivo está pareado ainda.

journal.window.home.status.devices.pair = parear um dispositivo

journal.window.home.status.headline.quiet = tudo tranquilo por enquanto

journal.window.home.status.headline.ready.empty = seu diário está pronto

journal.window.home.status.headline.uncertain = não é possível confirmar tudo agora

journal.window.home.status.import.action = revisar e confirmar

journal.window.home.status.import.more.count =
    { $quantity ->
        [one] mais { $count }
        [many] mais { $count }
       *[other] mais { $count }
    }

journal.window.home.status.import.ready = { $source } · pronto para revisar

journal.window.home.status.import.swept.note = seu diário remove a cópia que aguarda uma hora depois que ela chega.

journal.window.home.status.import.waiting.note = pronto para revisar antes de começar.

journal.window.home.status.search.attention = a busca precisa de atenção.

journal.window.home.status.service.restarting = { $service } continua parando e reiniciando.

journal.window.home.status.service.stopped = { $service } parou e não reiniciou por conta própria.

journal.window.home.status.transcripts.today = ver hoje em lembranças

journal.window.home.text.backup.status.is.unavailable = o estado do backup está indisponível.

journal.window.home.text.no.time.measured = nenhum tempo medido

journal.window.home.text.originals.the.list.couldn.t.be = arquivos originais · não foi possível carregar a lista.

journal.window.home.text.queued.work.status.is.unavailable = o estado do trabalho na fila está indisponível.

journal.window.home.text.service.status.is.unavailable = o estado dos serviços está indisponível.

journal.window.home.text.the.backup.key.couldn.t.open = a chave de backup não conseguiu abrir o destino do seu backup. verifique o backup em estado do sistema.

journal.window.home.time.ago.day =
    { $quantity ->
        [one] há { $count } dia
        [many] há { $count } de dias
       *[other] há { $count } dias
    }

journal.window.home.time.ago.hour =
    { $quantity ->
        [one] há { $count } hora
        [many] há { $count } de horas
       *[other] há { $count } horas
    }

journal.window.home.time.ago.minute =
    { $quantity ->
        [one] há { $count } minuto
        [many] há { $count } de minutos
       *[other] há { $count } minutos
    }

journal.window.home.time.ago.month =
    { $quantity ->
        [one] há { $count } mês
        [many] há { $count } de meses
       *[other] há { $count } meses
    }

journal.window.home.time.ago.second =
    { $quantity ->
        [one] há { $count } segundo
        [many] há { $count } de segundos
       *[other] há { $count } segundos
    }

journal.window.home.time.ago.week =
    { $quantity ->
        [one] há { $count } semana
        [many] há { $count } de semanas
       *[other] há { $count } semanas
    }

journal.window.home.today.activity.count =
    { $quantity ->
        [one] { $activity_count } atividade
        [many] { $activity_count } de atividades
       *[other] { $activity_count } atividades
    }

journal.window.home.today.activity.preview.count =
    { $quantity ->
        [one] { $preview_count } de { $activity_count } atividade
        [many] { $preview_count } de { $activity_count } de atividades
       *[other] { $preview_count } de { $activity_count } atividades
    }

journal.window.home.today.duration.hour.and.minute.count =
    { $quantity ->
        [one] { $hours } h { $minute_quantity ->
            [one] { $minutes } min
            [many] { $minutes } min
           *[other] { $minutes } min
        }
        [many] { $hours } h { $minute_quantity ->
            [one] { $minutes } min
            [many] { $minutes } min
           *[other] { $minutes } min
        }
       *[other] { $hours } h { $minute_quantity ->
            [one] { $minutes } min
            [many] { $minutes } min
           *[other] { $minutes } min
        }
    }

journal.window.home.today.duration.hour.count =
    { $quantity ->
        [one] { $hours } h
        [many] { $hours } h
       *[other] { $hours } h
    }

journal.window.home.today.duration.minute.count =
    { $quantity ->
        [one] { $minutes } min
        [many] { $minutes } min
       *[other] { $minutes } min
    }

journal.window.home.today.experiences.note = as vivências de hoje são agrupadas depois que o dia termina.

journal.window.home.today.facets.measured.count =
    { $quantity ->
        [one] tempo em cada faceta · medido em { $measured_count } de { $activity_count } atividade
        [many] tempo em cada faceta · medido em { $measured_count } de { $activity_count } de atividades
       *[other] tempo em cada faceta · medido em { $measured_count } de { $activity_count } atividades
    }

journal.window.home.visible.text.add.your.phone = adicionar seu celular

journal.window.home.visible.text.and.authenticate = e autentique.

journal.window.home.visible.text.choose.another.way.when.you.re = escolha outra forma quando quiser. seu diário guarda tudo até lá.

journal.window.home.visible.text.connect.an.agent = conectar um agente

journal.window.home.visible.text.connections.are.unavailable.right.now = os vínculos estão indisponíveis agora.

journal.window.home.visible.text.connections.found.in.your.journal = vínculos encontrados no seu diário

journal.window.home.visible.text.couldn.t.be.written.out = não foi possível transcrever.

journal.window.home.visible.text.downloading.the.local.model = baixando o modelo local

journal.window.home.visible.text.downloading.the.speech.model = baixando o modelo de fala

journal.window.home.visible.text.from = de

journal.window.home.visible.text.from.your.devices.and.apps = dos seus dispositivos e apps

journal.window.home.visible.text.hasn.t.been.written.out.yet = ainda não foi transcrito.

journal.window.home.visible.text.it.appears.here.as.text = ela aparece aqui como texto.

journal.window.home.visible.text.leave.out.of.this.week = deixar de fora desta semana

journal.window.home.visible.text.left.out.of.this.week = de fora desta semana ·

journal.window.home.visible.text.loading.your.week = carregando sua semana…

journal.window.home.visible.text.next = avançar

journal.window.home.visible.text.no.direct.connections.yet = ainda não há vínculos diretos.

journal.window.home.visible.text.no.named.connections.yet = ainda não há vínculos com nome.

journal.window.home.visible.text.no.speech.was.found.in.the = não foi encontrada fala no segmento de

journal.window.home.visible.text.nothing.from.yesterday.to.write.up = não há nada de ontem para gerar um texto.

journal.window.home.visible.text.nothing.from.yesterday.was.written.up = nenhum texto de ontem foi gerado.

journal.window.home.visible.text.nothing.with.sound.has.reached.your = nada com som chegou ao seu diário ainda. ative o microfone no app solstone para experimentar isto.

journal.window.home.visible.text.often.around.events.only = presença frequente, só em eventos

journal.window.home.visible.text.on.your.calendar.only = só no seu calendário

journal.window.home.visible.text.on.your.journal.s.computer.run = no computador do seu diário, execute:

journal.window.home.visible.text.only.this.week.changes.the.memory = só esta semana muda. a lembrança continua no seu diário.

journal.window.home.visible.text.opens.where.it.came.from.so = abre o lugar de onde veio, para você poder verificar.

journal.window.home.visible.text.previous = anterior

journal.window.home.visible.text.say.a.sentence.out.loud = diga uma frase em voz alta

journal.window.home.visible.text.say.something.next = . diga algo, e isso aparece no próximo.

journal.window.home.visible.text.some.source.material.was.unavailable = parte do material de origem estava indisponível:

journal.window.home.visible.text.speech.from = a fala de

journal.window.home.visible.text.the.local.model.didn.t.finish = o download do modelo local não terminou.

journal.window.home.visible.text.the.segment.from = o segmento de

journal.window.home.visible.text.the.speech.model.didn.t.finish = o download do modelo de fala não terminou.

journal.window.home.visible.text.then.type = depois digite

journal.window.home.visible.text.this.isn.t.right = isto não está certo

journal.window.home.visible.text.try.again = tentar novamente

journal.window.home.visible.text.waiting.for.the.next.segment.this = aguardando o próximo segmento. isso pode levar alguns minutos.

journal.window.home.visible.text.was.written.out = foi transcrita.

journal.window.home.visible.text.what.this.summary.covers.wasn.t = o que este resumo abrange não foi salvo junto com ele.

journal.window.home.visible.text.yesterday.is.being.written.up = o texto de ontem está sendo gerado…

journal.window.home.visible.text.your.journal.keeps.everything.until.you = seu diário guarda tudo até você escolher.

journal.window.home.vitals.last.check.timestamp = última verificação: { $checked_at }.

journal.window.home.vitals.last.known = último estado conhecido:{ $slot1 }{ $issue }

journal.window.home.vitals.last.reached.timestamp = última conexão com seu diário: { $last_reached_at }

journal.window.home.week.card.empty = nada desta semana está aparecendo.

journal.window.home.week.card.first.choose = sua primeira semana chega quando você escolher onde o pensamento acontece.

journal.window.home.week.card.first.due.friday = sua primeira semana chega na sexta-feira.

journal.window.home.week.card.first.due.monday = sua primeira semana chega na segunda-feira.

journal.window.home.week.card.first.due.saturday = sua primeira semana chega no sábado.

journal.window.home.week.card.first.due.sunday = sua primeira semana chega no domingo.

journal.window.home.week.card.first.due.thursday = sua primeira semana chega na quinta-feira.

journal.window.home.week.card.first.due.tuesday = sua primeira semana chega na terça-feira.

journal.window.home.week.card.first.due.wednesday = sua primeira semana chega na quarta-feira.

journal.window.home.week.card.next.choose = sua próxima semana chega quando você escolher onde o pensamento acontece.

journal.window.home.week.card.next.due.friday = sua próxima semana chega na sexta-feira.

journal.window.home.week.card.next.due.monday = sua próxima semana chega na segunda-feira.

journal.window.home.week.card.next.due.saturday = sua próxima semana chega no sábado.

journal.window.home.week.card.next.due.sunday = sua próxima semana chega no domingo.

journal.window.home.week.card.next.due.thursday = sua próxima semana chega na quinta-feira.

journal.window.home.week.card.next.due.tuesday = sua próxima semana chega na terça-feira.

journal.window.home.week.card.next.due.wednesday = sua próxima semana chega na quarta-feira.

journal.window.home.week.card.unchecked = não foi possível verificar sua semana.

journal.window.home.week.cell.accessible.left.out = { $weekday } { $day }, no seu diário, sem lembrança nesta página

journal.window.home.week.cell.accessible.memory = { $weekday } { $day }, uma lembrança deste dia

journal.window.home.week.cell.accessible.not.ready = { $weekday } { $day }, não ficou pronto a tempo

journal.window.home.week.cell.accessible.nothing.shared = { $weekday } { $day }, nada no seu diário

journal.window.home.week.cell.accessible.unknown = { $weekday } { $day },{ $legacy_space }

journal.window.home.week.cell.accessible.unreadable = { $weekday } { $day }, não foi possível ler

journal.window.home.week.day.activities.summary =
    { $quantity ->
        [one] atividades neste dia ({ $count })
        [many] atividades neste dia ({ $count })
       *[other] atividades neste dia ({ $count })
    }

journal.window.home.week.day.long.friday = sexta-feira

journal.window.home.week.day.long.monday = segunda-feira

journal.window.home.week.day.long.saturday = sábado

journal.window.home.week.day.long.sunday = domingo

journal.window.home.week.day.long.thursday = quinta-feira

journal.window.home.week.day.long.tuesday = terça-feira

journal.window.home.week.day.long.wednesday = quarta-feira

journal.window.home.week.day.open.activities = abrir em atividades

journal.window.home.week.day.short.fri = sex

journal.window.home.week.day.short.mon = seg

journal.window.home.week.day.short.sat = sáb

journal.window.home.week.day.short.sun = dom

journal.window.home.week.day.short.thu = qui

journal.window.home.week.day.short.tue = ter

journal.window.home.week.day.short.wed = qua

journal.window.home.week.day.short.with.number = { $weekday }{ $slot1 }{ $day }

journal.window.home.week.days.heading = dia a dia

journal.window.home.week.days.unreadable = algo de{ $slot1 }{ $days }{ $slot2 }não pôde ser lido.

journal.window.home.week.days.unready =
    { $quantity ->
        [one] não ficou pronto a tempo: { $days }.
        [many] não ficaram prontos a tempo: { $days }.
       *[other] não ficaram prontos a tempo: { $days }.
    }

journal.window.home.week.end = essa é a semana.

journal.window.home.week.intro.empty = nada desta semana está nesta página.

journal.window.home.week.intro.memories =
    { $quantity ->
        [one] sua semana, uma lembrança de { $count } dia.
        [many] sua semana, uma lembrança de cada um de { $count } de dias.
       *[other] sua semana, uma lembrança de cada um de { $count } dias.
    }

journal.window.home.week.leave.out.apply.failed = não foi possível deixar isto de fora. nada mudou.

journal.window.home.week.leave.out.undo.failed = não foi possível trazer isto de volta. nada mudou.

journal.window.home.week.left.out.unreadable = não foi possível verificar as lembranças que você deixou de fora, então tudo está aparecendo.

journal.window.home.week.load.failed = não foi possível carregar esta semana. recarregue para tentar novamente.

journal.window.home.week.menu.accessible.name = mais opções para{ $slot1 }{ $day }

journal.window.home.week.month.april = abril

journal.window.home.week.month.august = agosto

journal.window.home.week.month.december = dezembro

journal.window.home.week.month.february = fevereiro

journal.window.home.week.month.january = janeiro

journal.window.home.week.month.july = julho

journal.window.home.week.month.june = junho

journal.window.home.week.month.march = março

journal.window.home.week.month.may = maio

journal.window.home.week.month.november = novembro

journal.window.home.week.month.october = outubro

journal.window.home.week.month.september = setembro

journal.window.home.week.navigation.next = { $week } →

journal.window.home.week.navigation.previous = ← { $week }

journal.window.home.week.navigation.today = hoje

journal.window.home.week.peek.briefing = do resumo diário de{ $slot1 }{ $day }

journal.window.home.week.peek.moment = abrir esse momento →

journal.window.home.week.peek.thinking = abrir em pensamento →

journal.window.home.week.said.heading = dito por você

journal.window.home.week.said.leave.out.scope = só esta semana muda. o que você disse continua no seu diário.

journal.window.home.week.said.open = abrir onde você disse isso →

journal.window.home.week.said.unreadable = não foi possível ler a lista "dito por você".

journal.window.home.week.source.link = fonte

journal.window.home.week.title.current = semana de{ $slot1 }{ $day }{ $slot2 }de { $month }

journal.window.home.week.title.with.year = semana de{ $slot1 }{ $day }{ $slot2 }de { $month } de{ $slot3 }{ $year }

journal.window.home.week.unreadable.current = não foi possível ler a semana de{ $slot1 }{ $day }{ $slot2 }de { $month }.{ $slot3 }

journal.window.home.week.unreadable.with.year = não foi possível ler a semana de{ $slot1 }{ $day }{ $slot2 }de { $month } de{ $slot3 }{ $year }.

journal.window.home.welcome.first.week.framing = a maior parte do que seu diário guarda fica útil depois de mais ou menos uma semana, quando o diário já tem dias seus o bastante para mostrar padrões. por enquanto, veja o que já está acontecendo:

journal.window.home.window.explanation.backup.status.is.unavailable.right.now = o estado do backup está indisponível agora.

journal.window.home.window.explanation.choose.where.the.thinking.happens = escolha onde o pensamento acontece

journal.window.home.window.explanation.couldn.t.bring.this.back.nothing = não foi possível trazer isto de volta. nada mudou.

journal.window.home.window.explanation.couldn.t.leave.this.out.nothing = não foi possível deixar isto de fora. nada mudou.

journal.window.home.window.explanation.couldn.t.refresh.narrative.showing.last = não foi possível atualizar o relato. mostrando o último estado conhecido.

journal.window.home.window.explanation.couldn.t.refresh.service.status.showing = não foi possível atualizar o estado dos serviços. mostrando o último estado conhecido.

journal.window.home.window.explanation.finish.setting.up.confidential.processing = conclua a configuração do processamento confidencial

journal.window.home.window.explanation.finish.setting.up.local.thinking = conclua a configuração do pensamento local

journal.window.home.window.explanation.finish.setting.up.your.own.model = conclua a configuração do seu próprio modelo

journal.window.home.window.explanation.queued.work.status.is.unavailable.right = o estado do trabalho na fila está indisponível agora.

journal.window.home.window.explanation.reload.to.try.again = recarregue para tentar novamente.

journal.window.home.window.explanation.service.status.is.unavailable.right.now = o estado dos serviços está indisponível agora.

journal.window.home.window.explanation.this.is.where.your.day.comes = é aqui que seu dia toma forma: o que aconteceu, em texto gerado, e as pessoas e coisas envolvidas. as seções aparecem aqui conforme o que você compartilha com o app solstone entra no seu diário.

journal.window.home.window.explanation.time.in.each.facet = tempo em cada faceta

journal.window.home.window.explanation.yesterday.shows.here.once.confidential.processing = o dia de ontem aparece aqui quando o processamento confidencial estiver configurado.

journal.window.home.window.explanation.yesterday.shows.here.once.local.thinking = o dia de ontem aparece aqui quando o pensamento local estiver configurado.

journal.window.home.window.explanation.yesterday.shows.here.once.you.choose = o dia de ontem aparece aqui quando você escolher onde o pensamento acontece.

journal.window.home.window.explanation.yesterday.shows.here.once.your.own = o dia de ontem aparece aqui quando seu próprio modelo estiver configurado.

journal.window.home.window.explanation.yesterday.shows.here.the.morning.after = o dia de ontem aparece aqui na manhã seguinte à entrada de algo no seu diário.

journal.window.home.window.explanation.your.first.day.shows.here.by = seu primeiro dia aparece aqui até as 10:00, depois da primeira noite do seu diário.

journal.window.home.window.explanation.your.journal.s.computer.can.t = o computador do seu diário não consegue executar o pensamento local

journal.window.home.yesterday.activities.heading = atividades

journal.window.home.yesterday.experiences.heading = vivências

journal.window.sol.link.capability.runtime.unavailable = o app do diário não oferece este ambiente de execução local

journal.window.sol.link.fit.blocked.gpu.absent = este computador não tem uma GPU compatível para o pensamento local, então seu próprio modelo já vem selecionado aqui.

journal.window.sol.link.fit.blocked.gpu.memory = este computador tem { $gb } GB de memória de GPU. o pensamento local precisa de uma GPU com pelo menos 6 GB, então seu próprio modelo já vem selecionado aqui.

journal.window.sol.link.fit.blocked.mac.memory = este mac tem { $gb } GB de memória. o pensamento local precisa de pelo menos 16 GB, então seu próprio modelo já vem selecionado aqui.

journal.window.sol.link.fit.blocked.platform = o pensamento local não está disponível neste computador, então seu próprio modelo já vem selecionado aqui.

journal.window.sol.link.fit.tight.cpu.transcription = o pensamento local funciona aqui, mas a transcrição de fala vai ser executada na sua CPU junto com ele. seu próprio modelo já vem selecionado para não pesar neste computador, ou você pode escolher o pensamento local e programar o processamento para fora do horário em pensamento.

journal.window.sol.link.fit.tight.gpu.vram = este computador tem { $gb } GB de memória de GPU. o pensamento local funciona aqui, mas usa vários GB de memória enquanto está ativo. seu próprio modelo já vem selecionado para não pesar neste computador, ou você pode escolher o pensamento local e programar o processamento para fora do horário em pensamento.

journal.window.sol.link.fit.tight.low.ram = este computador tem { $gb } GB de memória. o pensamento local usa vários GB de memória enquanto está ativo. seu próprio modelo já vem selecionado para não pesar neste computador, ou você pode escolher o pensamento local e programar o processamento para fora do horário em pensamento.

journal.window.sol.link.fit.tight.mac.available = este mac tem { $gb } GB de memória livre agora. o pensamento local usa vários GB de memória enquanto está ativo. seu próprio modelo já vem selecionado para não pesar neste computador, ou você pode escolher o pensamento local e programar o processamento para fora do horário em pensamento.

journal.window.sol.link.fit.tight.mac.gb = este mac tem { $gb } GB de memória. o pensamento local funciona aqui, mas usa vários GB de memória enquanto está ativo. seu próprio modelo já vem selecionado para não pesar neste computador, ou você pode escolher o pensamento local e programar o processamento para fora do horário em pensamento.

journal.window.support.report.automatic.disclosure = o diário não envia um relato nem registra você no suporte por conta própria.

journal.window.support.report.open = fazer um relato

journal.window.support.report.open.failed = não foi possível abrir o relato. tente novamente.

journal.window.support.report.review.disclosure = faça um relato aqui. você vai revisar tudo antes de o diário abrir o site de suporte.

journal.window.support.requests.link = acompanhar solicitações

journal.window.view.activities.date.count =
    { $quantity ->
        [one] { $count } atividade
        [many] { $count } de atividades
       *[other] { $count } atividades
    }

journal.window.view.activities.date.none = nenhuma atividade

journal.window.view.activities.date.one = atividade

journal.window.view.activities.date.other = atividades

journal.window.view.activities.description = o que você fez em cada dia, em ordem

journal.window.view.activities.label = atividades

journal.window.view.activities.source = texto gerado pelo seu diário a partir do que você compartilhou

journal.window.view.agents.description = conecte um agente para ler seu diário e buscar nele, dentro do que você escolher

journal.window.view.agents.label = agentes

journal.window.view.agents.source = agentes que você conecta

journal.window.view.atmosphere.description = torne seu diário seu servidor de dados pessoais Atmosphere ou conecte uma conta que você já tem.

journal.window.view.atmosphere.label = Atmosphere

journal.window.view.atmosphere.source = seu diário e os diretórios públicos Atmosphere

journal.window.view.backup.description = uma cópia criptografada do seu diário que só você pode ler

journal.window.view.backup.label = backup

journal.window.view.backup.source = seu próprio armazenamento ou um armazenamento que { $slot1 } opera

journal.window.view.body.date.count =
    { $quantity ->
        [one] { $count } leitura
        [many] { $count } de leituras
       *[other] { $count } leituras
    }

journal.window.view.body.date.none = nenhuma leitura

journal.window.view.body.date.one = leitura

journal.window.view.body.date.other = leituras

journal.window.view.body.description = sono, treinos e leituras cardíacas

journal.window.view.body.label = corpo

journal.window.view.body.source = das suas fontes conectadas e importações

journal.window.view.curation.description = mudanças que seu diário sugere, para você aceitar ou pular

journal.window.view.curation.label = sugestões

journal.window.view.curation.source = sugeridas pelo seu diário enquanto ele trabalha

journal.window.view.entities.description = as pessoas, organizações, projetos, ferramentas e lugares que seu diário guarda, para editar, mesclar ou ocultar

journal.window.view.entities.label = entidades

journal.window.view.entities.source = nomes que seu diário encontrou no que guarda

journal.window.view.experiences.date.count =
    { $quantity ->
        [one] { $count } vivência
        [many] { $count } de vivências
       *[other] { $count } vivências
    }

journal.window.view.experiences.description = episódios e momentos marcantes agrupados a partir das suas atividades

journal.window.view.experiences.label = vivências

journal.window.view.experiences.source = agrupadas pelo seu diário a partir das suas atividades ou iniciadas por você

journal.window.view.export.description = prepare um ZIP portátil do seu diário para guardar ou mover para outro computador

journal.window.view.export.label = exportação

journal.window.view.export.source = tudo o que está neste diário atualmente

journal.window.view.health.description = se o seu diário está dando conta: processamento, dispositivos, erros

journal.window.view.health.label = estado

journal.window.view.health.source = as verificações do próprio diário

journal.window.view.home.description = hoje e ontem, em texto gerado, e tudo o que seu diário precisa de você

journal.window.view.home.label = hoje

journal.window.view.home.source = escrito pelo seu diário a partir de tudo o que há nele

journal.window.view.import.description = importe conversas, calendários, notas, áudio e treinos

journal.window.view.import.label = importação

journal.window.view.import.source = arquivos que você importa

journal.window.view.items.description = documentos, notas, transcrições, fotos e capturas de tela em todo o seu diário

journal.window.view.items.label = itens

journal.window.view.items.source = das suas pastas, importações e dispositivos

journal.window.view.map.date.count =
    { $quantity ->
        [one] { $count } item
        [many] { $count } de itens
       *[other] { $count } itens
    }

journal.window.view.map.date.none = sem localização

journal.window.view.map.date.one = item

journal.window.view.map.date.other = itens

journal.window.view.map.description = onde você esteve, dia a dia, e os lugares que você nomeia

journal.window.view.map.label = mapa

journal.window.view.map.source = do app solstone no seu celular, depois que a localização estiver ativada nele

journal.window.view.memories.description = fotos, conversas e lugares de um dia no seu diário

journal.window.view.memories.label = lembranças

journal.window.view.memories.source = dos seus dispositivos e importações

journal.window.view.more.label = mais

journal.window.view.network.description = pareie um celular ou computador e veja como seus dispositivos se conectam ao seu diário

journal.window.view.network.label = rede

journal.window.view.network.source = seus dispositivos

journal.window.view.notifications.description = leia reflexões da semana, avisos de acesso e alertas salvos no seu diário.

journal.window.view.notifications.label = notificações

journal.window.view.notifications.source = do seu diário, inclusive quando os alertas estão desativados

journal.window.view.search.description = encontre palavras e frases em qualquer lugar do seu diário

journal.window.view.search.label = busca

journal.window.view.search.source = tudo o que seu diário guarda

journal.window.view.settings.description = seu perfil, chaves, transcrição, armazenamento e facetas

journal.window.view.settings.label = configurações

journal.window.view.sources.description = quando seus dispositivos adicionaram algo ao seu diário pela última vez.

journal.window.view.sources.label = fontes

journal.window.view.sources.source = seus dispositivos pareados

journal.window.view.speakers.date.count =
    { $quantity ->
        [one] { $count } segmento
        [many] { $count } de segmentos
       *[other] { $count } segmentos
    }

journal.window.view.speakers.date.none = nenhum segmento

journal.window.view.speakers.date.one = segmento

journal.window.view.speakers.date.other = segmentos

journal.window.view.speakers.description = as vozes no seu áudio: ensine a sua, dê nome às outras, corrija quem disse o quê

journal.window.view.speakers.label = quem falou

journal.window.view.speakers.source = vozes no áudio que você compartilhou

journal.window.view.stats.description = quanto seu diário guarda e quanto processamento ele já fez

journal.window.view.stats.label = estatísticas

journal.window.view.stats.source = as contagens do próprio diário

journal.window.view.status.label = estado

journal.window.view.support.description = faça um relato ou acompanhe um que você fez

journal.window.view.support.label = suporte

journal.window.view.thinking.description = onde o pensamento acontece, e cada execução

journal.window.view.thinking.label = pensamento

journal.window.view.thinking.source = no computador do seu diário, no processamento confidencial operado por { $slot1 } ou com seu próprio modelo

journal.window.view.tiles.description = veja, adicione e gerencie os tiles do seu diário

journal.window.view.tiles.label = tiles

journal.window.view.tiles.source = feito com Web Tiles, um padrão aberto

journal.window.view.transcripts.date.count =
    { $quantity ->
        [one] { $count } segmento
        [many] { $count } de segmentos
       *[other] { $count } segmentos
    }

journal.window.view.transcripts.date.none = nenhum segmento

journal.window.view.transcripts.date.one = segmento

journal.window.view.transcripts.date.other = segmentos

journal.window.view.transcripts.description = o que foi dito e o que estava na tela, momento a momento, com o áudio

journal.window.view.transcripts.label = transcrições

journal.window.view.transcripts.source = do seu microfone e da sua tela pelo app solstone, e de importações

journal.window.view.year.description = um ano inteiro de uma vez: cada dia, e cada lugar e nome por semana

journal.window.view.year.label = ano

journal.window.view.year.source = contado a partir do que seu diário guarda

journal.window.home.week.days.no.memory = sem lembrança aqui de { $days }.

journal.window.home.week.days.nothing.shared = nada no seu diário de { $days }.

journal.window.export.offload.unconfirmed.body = { $size } de gravações retiradas para liberar espaço não estão neste diário e não vão estar neste ZIP. seu diário não consegue confirmar que seu backup consegue restaurá-las. antes de aposentar este diário, abra o backup e tente restaurá-las.

journal.window.export.offload.unconfirmed.title = não foi possível confirmar se dá para restaurar { $days } de gravações mais antigas

journal.window.export.ready.meta.dated = { $mode } · { $size } · preparada em { $day } às { $time }

journal.window.export.sized.counting.again = contagem em { $measured_at } · { $days } · { $files }. contando de novo agora.

journal.window.export.sized.on.date = contagem em { $measured_at } · { $days } · { $files }

journal.window.health.device.capture.offline.adding = { $device } está adicionando ao seu diário.

journal.window.health.device.capture.offline.last.added = { $device } adicionou ao seu diário pela última vez { $age }.

journal.window.health.disclosure.label.review.items.on.hold = revisar itens separados

journal.window.health.history.left.excluded = estas contagens deixam de fora importações, itens separados e a última semana.

journal.window.health.history.left.outputs = { $quantity ->
    [one] falta { $count } resultado diário
    [many] faltam { $count } de resultados diários
   *[other] faltam { $count } resultados diários
    }

journal.window.health.history.left.segments = { $quantity ->
    [one] falta { $count } segmento
    [many] faltam { $count } de segmentos
   *[other] faltam { $count } segmentos
    }

journal.window.health.history.summary.current = dias até { $through_day }: { $metrics }.

journal.window.health.history.summary.stale = na última verificação, dias até { $through_day }: { $metrics }.

journal.window.health.integrity.facets.activities = { $quantity ->
    [one] { $count } atividade
    [many] { $count } de atividades
   *[other] { $count } atividades
    }

journal.window.health.integrity.facets.leftover.body = { $quantity ->
    [one] seu diário criou esta pasta quando não conseguiu classificar uma atividade em uma das suas facetas. você pode deixá-la como está. movê-la para a lixeira leva junto tudo o que há nela, e você pode recuperá-la lá até a data em que será apagada.
    [many] seu diário criou estas pastas quando não conseguiu classificar uma atividade em uma das suas facetas. você pode deixá-las como estão. mover uma para a lixeira leva junto tudo o que há nela, e você pode recuperá-la lá até a data em que será apagada.
   *[other] seu diário criou estas pastas quando não conseguiu classificar uma atividade em uma das suas facetas. você pode deixá-las como estão. mover uma para a lixeira leva junto tudo o que há nela, e você pode recuperá-la lá até a data em que será apagada.
    }

journal.window.health.integrity.facets.leftover.confirm.body = isto move a pasta "{ $facet }" e tudo o que há nela para a lixeira. suas transcrições diárias e arquivos originais permanecem intactos, e você pode recuperar a pasta até a data em que será apagada.

journal.window.health.integrity.facets.leftover.move.all = { $quantity ->
    [one] todas ({ $count } atividade)
    [many] todas ({ $count } de atividades)
   *[other] todas ({ $count } atividades)
    }

journal.window.health.integrity.facets.leftover.move.changed = "{ $facet }" foi alterada ou colocada em pausa, então nada foi movido. escolha uma faceta de novo.

journal.window.health.integrity.facets.leftover.move.confirm.action = mover para "{ $facet }"

journal.window.health.integrity.facets.leftover.move.confirm.body = a pasta e os outros arquivos dela ficam onde estão. qualquer agente com permissão para ler "{ $facet }" vai poder ler o que você mover para lá. os agentes não ganham nenhum acesso novo às suas transcrições. não é possível mover estas atividades para outra faceta depois.

journal.window.health.integrity.facets.leftover.move.confirm.cancel = deixar como está

journal.window.health.integrity.facets.leftover.move.confirm.title = { $quantity ->
    [one] mover { $count } atividade para "{ $facet }"?
    [many] mover { $count } de atividades para "{ $facet }"?
   *[other] mover { $count } atividades para "{ $facet }"?
    }

journal.window.health.integrity.facets.leftover.move.conflicts = { $quantity ->
    [one] { $count } atividade ficou na pasta, normalmente porque "{ $facet }" já tem uma do mesmo tipo no mesmo horário. você pode deixá-la lá.
    [many] { $count } de atividades ficaram na pasta, normalmente porque "{ $facet }" já tem atividades do mesmo tipo nos mesmos horários. você pode deixá-las lá.
   *[other] { $count } atividades ficaram na pasta, normalmente porque "{ $facet }" já tem atividades do mesmo tipo nos mesmos horários. você pode deixá-las lá.
    }

journal.window.health.integrity.facets.leftover.move.done = { $quantity ->
    [one] { $count } atividade movida para "{ $facet }". a pasta e os outros arquivos dela continuam aqui.
    [many] { $count } de atividades movidas para "{ $facet }". a pasta e os outros arquivos dela continuam aqui.
   *[other] { $count } atividades movidas para "{ $facet }". a pasta e os outros arquivos dela continuam aqui.
    }

journal.window.health.integrity.facets.leftover.move.facet.choose = escolher uma faceta

journal.window.health.integrity.facets.leftover.move.facet.label = mover para

journal.window.health.integrity.facets.leftover.move.facet.missing = escolha uma faceta primeiro.

journal.window.health.integrity.facets.leftover.move.facet.none = nenhuma das suas facetas pode receber atividades. adicione ou reative uma nas configurações.

journal.window.health.integrity.facets.leftover.move.gone = esta pasta mudou depois da última verificação. verifique de novo para ver o que há nela agora.

journal.window.health.integrity.facets.leftover.move.hidden = { $day } · oculta

journal.window.health.integrity.facets.leftover.move.load.failed = não foi possível listar as atividades nesta pasta. tente novamente e, se continuar acontecendo, procure ajuda.

journal.window.health.integrity.facets.leftover.move.none.chosen = escolha pelo menos uma atividade primeiro.

journal.window.health.integrity.facets.leftover.move.none.left = não restam atividades nesta pasta.

journal.window.health.integrity.facets.leftover.move.open = mover atividades para uma faceta

journal.window.health.integrity.facets.leftover.move.submit = mover atividades

journal.window.health.integrity.facets.leftover.move.unfinished = não foi possível concluir a movimentação, e algumas atividades podem estar nos dois lugares. mova o que restou para "{ $facet }" de novo. se continuar acontecendo, procure ajuda.

journal.window.health.integrity.facets.leftover.move.unread = { $quantity ->
    [one] { $count } dia nesta pasta tem um registro danificado, então as atividades dele não podem ser movidas.
    [many] { $count } de dias nesta pasta têm um registro danificado, então as atividades deles não podem ser movidas.
   *[other] { $count } dias nesta pasta têm um registro danificado, então as atividades deles não podem ser movidas.
    }

journal.window.health.integrity.facets.leftover.name = pasta "{ $folder }"

journal.window.health.integrity.facets.leftover.title = { $quantity ->
        [one] { $count } pasta que seu diário criou
        [many] { $count } de pastas que seu diário criou
       *[other] { $count } pastas que seu diário criou
    }

journal.window.health.search.checked.elapsed = { $quantity ->
    [one] última verificação há { $count } hora
    [many] última verificação há { $count } de horas
   *[other] última verificação há { $count } horas
    }

journal.window.health.search.checked.recent = última verificação há menos de uma hora

journal.window.health.search.checked.removed = { $quantity ->
    [one] { $count } entrada removida da busca
    [many] { $count } de entradas removidas da busca
   *[other] { $count } entradas removidas da busca
    }

journal.window.health.search.checked.updated = { $quantity ->
    [one] { $count } entrada atualizada na busca
    [many] { $count } de entradas atualizadas na busca
   *[other] { $count } entradas atualizadas na busca
    }

journal.window.health.work.hold.files.aside = { $quantity ->
        [one] { $count } arquivo não pode ser processado, e tentar novamente não vai ajudar.
        [many] { $days_quantity ->
            [one] { $count } de arquivos de { $days } dia não podem ser processados, e tentar novamente não vai ajudar.
            [many] { $count } de arquivos ao longo de { $days } de dias não podem ser processados, e tentar novamente não vai ajudar.
           *[other] { $count } de arquivos ao longo de { $days } dias não podem ser processados, e tentar novamente não vai ajudar.
        }
       *[other] { $days_quantity ->
            [one] { $count } arquivos de { $days } dia não podem ser processados, e tentar novamente não vai ajudar.
            [many] { $count } arquivos ao longo de { $days } de dias não podem ser processados, e tentar novamente não vai ajudar.
           *[other] { $count } arquivos ao longo de { $days } dias não podem ser processados, e tentar novamente não vai ajudar.
        }
    }

journal.window.health.work.hold.summary.aside = { $quantity ->
    [one] { $total } item separado no seu diário.
    [many] { $total } de itens separados no seu diário.
   *[other] { $total } itens separados no seu diário.
    }

journal.window.health.work.hold.summary.retryable = { $total_quantity ->
    [one] { $total } item separado no seu diário · dá para tentar { $retryable } de novo.
    [many] { $total } de itens separados no seu diário · dá para tentar { $retryable } de novo.
   *[other] { $total } itens separados no seu diário · dá para tentar { $retryable } de novo.
    }

journal.window.export.err.busy.body = outra cópia já está sendo preparada ou baixada. tente novamente quando ela terminar.

journal.window.export.err.busy.title = outra cópia está em andamento

journal.window.export.err.download.body = o ZIP preparado sumiu ou não pode ser lido. prepare uma nova cópia e, se acontecer de novo, procure ajuda.

journal.window.export.err.download.title = não foi possível baixar esta cópia

journal.window.health.integrity.facets.fold = { $quantity ->
        [one] { $count } pasta de faceta que sobrou
        [many] { $count } de pastas de faceta que sobraram
       *[other] { $count } pastas de faceta que sobraram
    }

journal.window.health.integrity.facets.leftover.move.like = mover atividades para "{ $facet }"

journal.window.health.integrity.facets.like = com nome parecido ao da sua faceta "{ $facet }"

journal.window.health.integrity.facets.like.muted = com nome parecido ao da sua faceta em pausa "{ $facet }"

journal.window.home.originals.copy.done.declined.gone = o que você escolheu não está mais na lista. ele pode já ter sido excluído ou mantido.

journal.window.home.originals.copy.done.declined.gone.some = alguns dos que você escolheu não estão mais na lista, então nada foi alterado. escolha novamente entre os que restam.

journal.window.view.activities.keywords = atividades, dia, calendário, facetas, fiz, reuniões

journal.window.view.agents.keywords = agentes, claude, chatgpt, mcp, conectar, solstone.me, ia, ai, assistente, acesso, privacidade

journal.window.view.atmosphere.keywords = Atmosphere, Bluesky, PDS, AT Protocol, handle, nome de usuário, solstone.me, Spaces, espaços

journal.window.view.backup.keywords = backup, restaurar, chave, criptografado, cópia, recuperação, nuvem

journal.window.view.body.keywords = corpo, saúde, sono, treino, strava, oura, apple, coração, frequência cardíaca, passos, peso, fitness, atividade física

journal.window.view.curation.keywords = sugestões, revisão, revisar, duplicatas, mesclar, organizar

journal.window.view.entities.keywords = entidades, pessoas, nomes, organizações, empresas, projetos, ferramentas, contatos, lugares

journal.window.view.experiences.keywords = vivências, momentos, histórias, destaques, dias, atividades

journal.window.view.export.keywords = exportação, exportar, zip, baixar, download, mover, portátil, cópia

journal.window.view.health.keywords = estado, saúde, erros, processamento, funcionando, problema, quebrado, lento, atualização, versão

journal.window.view.home.keywords = hoje, início, ontem, resumo, semana

journal.window.view.import.keywords = importação, importar, enviar, upload, chatgpt, claude, gemini, calendário, notas, strava, arquivo, adicionar

journal.window.view.items.keywords = itens, documentos, notas, pdf, fotos, capturas de tela, transcrições, pastas, importações, arquivos, imagens

journal.window.view.map.keywords = mapa, localização, lugares, onde, gps, viagens, deslocamentos, visitas, estadias

journal.window.view.memories.date.holds = tem entradas

journal.window.view.memories.keywords = lembranças, transcrições, dia, linha do tempo, fotos, conversas, lugares, áudio, tela, gravação, disse, falou, ouviu, escutar

journal.window.view.network.keywords = rede, dispositivos, parear, celular, computador, privado, link, qr, wifi, wi-fi, internet, conexão, tablet

journal.window.view.notifications.keywords = notificações, avisos, alertas, histórico

journal.window.view.search.keywords = busca, buscar, encontrar, procurar

journal.window.view.settings.keywords = configurações, perfil, facetas, chaves, armazenamento, retenção, transcrição, senha, entrar, idioma, fuso horário, privacidade, excluir, lixeira, registros

journal.window.view.sources.keywords = fontes, dispositivos, áudio, tela, adicionado, microfone, câmera, e-mail, navegador, celular, privacidade

journal.window.view.speakers.keywords = quem falou, voz, vozes, quem, disse, falante

journal.window.view.stats.keywords = estatísticas, uso, tokens, disco, horas, números, armazenamento

journal.window.view.support.keywords = suporte, ajuda, relatar, problema, erro, bug, contato, dúvida

journal.window.view.thinking.keywords = pensamento, modelo, ia, ai, processamento, local, claude, gemini, gpt, execuções, chatgpt, chave de api, privacidade

journal.window.view.tiles.keywords = tiles, web tiles, visualizações, apps, dasl

journal.window.view.year.keywords = ano, anos, calendário, lugares, pessoas, nomes, semanas

journal.window.health.capture.audio.quiet = sem atividade

journal.window.home.today.nothing.written.yet = nenhum texto gerado de hoje ainda. seu diário vai acrescentando a isso conforme o dia avança.

journal.window.home.today.summary.not.written.yet = o resumo de hoje ainda não foi escrito.

journal.window.body.label.night = noite

journal.window.body.label.nap = cochilo

journal.window.body.label.session = sessão

journal.window.body.label.long.sleep = sono longo

journal.window.body.label.late.nap = cochilo tardio

journal.window.body.label.workout = treino

journal.window.body.stage.asleep.core = sono essencial

journal.window.body.stage.asleep.deep = sono profundo

journal.window.body.stage.asleep.light = sono leve

journal.window.body.stage.asleep.rem = sono REM

journal.window.body.stage.asleep.unspecified = sono não especificado

journal.window.body.stage.asleep = dormindo

journal.window.body.stage.awake = acordado

journal.window.body.stage.in.bed = na cama

journal.window.body.metric.heart.rate = frequência cardíaca

journal.window.body.metric.resting.heart.rate = frequência cardíaca em repouso

journal.window.body.metric.walking.heart.rate.average = média de frequência cardíaca ao caminhar

journal.window.body.metric.hrv.sdnn = variabilidade da frequência cardíaca SDNN

journal.window.body.metric.hrv = VFC

journal.window.body.metric.overnight.hrv = VFC noturna

journal.window.body.metric.blood.glucose = glicemia

journal.window.body.metric.oxygen.saturation = saturação de oxigênio

journal.window.body.metric.spo2 = SpO2

journal.window.body.metric.daily.spo2 = SpO2 diária

journal.window.body.metric.respiratory.rate = frequência respiratória

journal.window.body.metric.blood.pressure.systolic = pressão arterial sistólica

journal.window.body.metric.blood.pressure.diastolic = pressão arterial diastólica

journal.window.body.metric.body.temperature = temperatura corporal

journal.window.body.metric.basal.body.temperature = temperatura corporal basal

journal.window.body.metric.body.mass = massa corporal

journal.window.body.metric.weight = peso

journal.window.body.metric.body.fat.percentage = percentual de gordura corporal

journal.window.body.metric.vo2.max = VO2 máx

journal.window.body.metric.step.count = contagem de passos

journal.window.body.metric.distance.walking.running = distância caminhando e correndo

journal.window.body.metric.distance.cycling = distância pedalando

journal.window.body.metric.distance.swimming = distância nadando

journal.window.body.metric.flights.climbed = andares subidos

journal.window.body.metric.headache = dor de cabeça

journal.window.body.metric.dietary.water = ingestão de água

journal.window.body.metric.dietary.caffeine = ingestão de cafeína

journal.window.body.metric.dietary.energy.consumed = energia alimentar consumida

journal.window.body.metric.daily.readiness = prontidão diária

journal.window.body.metric.daily.sleep = sono diário

journal.window.body.metric.daily.movement = movimento diário

journal.window.body.metric.daily.stress = estresse diário

journal.window.body.metric.daily.resilience = resiliência diária

journal.window.body.metric.cardiovascular.age = idade cardiovascular

journal.window.body.metric.daily.summary = resumo diário

journal.window.body.metric.sleep.scores = pontuações de sono

journal.window.body.metric.hydration = hidratação

journal.window.body.metric.fitness.age = idade de condicionamento físico

journal.window.body.metric.menstrual.cycle.summary = resumo do ciclo menstrual

journal.window.body.metric.menstrual.cycle.day = dia do ciclo menstrual

journal.window.body.metric.nutrition = nutrição

journal.window.day.speech.waits =
    { $count ->
    [one] { $count } entrada tem uma gravação de áudio aguardando transcrição em { $language }. o que foi dito nela é adicionado ao dia assim que ela for transcrita.
    [many] { $count } de entradas têm gravações de áudio aguardando transcrição em { $language }. o que foi dito nelas é adicionado ao dia assim que forem transcritas.
   *[other] { $count } entradas têm gravações de áudio aguardando transcrição em { $language }. o que foi dito nelas é adicionado ao dia assim que forem transcritas.
}

journal.window.health.speech.packs.explanation.not.offered.yet = seu diário mantém as gravações de áudio e as transcreve automaticamente assim que a transcrição em { $language } estiver pronta para o seu diário.

journal.window.home.languages.waits.body = nós nos importamos com { $language } e estamos trabalhando para oferecer suporte completo. os botões e menus aqui não mudam com a configuração de idioma do seu diário; eles seguem o idioma do seu computador quando você abre esta tela pelo app do diário ou, no linux, ao executar "solstone journal open". transformar fala em { $language } em texto ainda não está pronto, então as novas gravações de áudio ficam aguardando no seu diário. elas são transcritas automaticamente assim que isso estiver pronto para o seu diário.

journal.window.home.originals.row.preview = ver este momento
