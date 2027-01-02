journal.setup.journal.aborted = configuração interrompida

journal.setup.journal.existing = { $setup }: não é possível continuar no modo não interativo - { $path } já contém dados de diário.{ $line }A configuração inicial não assume um diário existente automaticamente.{ $paragraph }Tente novamente com uma destas opções:{ $indent }{ $accept }{ $indent }{ $new }{ $paragraph }Saída interativa:{ $indent }{ $verb }{ $paragraph }Execute { $explain } para ver a lista completa de etapas.

journal.setup.journal.existing.installer = { $setup }: não é possível continuar no modo não interativo - { $path } já contém dados de diário.{ $line }A configuração inicial não assume um diário existente automaticamente.{ $paragraph }Tente novamente com uma destas opções:{ $indent }{ $accept }{ $indent }{ $new }{ $paragraph }Saída interativa:{ $indent }{ $verb }{ $paragraph }Depois de qualquer uma delas, execute o mesmo comando { $installer } de novo para concluir a instalação.{ $paragraph }Execute { $explain } para ver a lista completa de etapas.

journal.setup.journal.path.file = esperava um diretório em { $path }; encontrou um arquivo comum. Execute de novo com { $option }.

journal.setup.login.help = iniciar automaticamente depois que você entrar no computador do seu diário.

journal.setup.login.label = iniciar seu diário quando você entrar

journal.setup.restore.application.key.id = id da chave do aplicativo

journal.setup.restore.back = começar um novo diário em vez disso

journal.setup.restore.choose = escolha um backup

journal.setup.restore.door = restaurar de um backup

journal.setup.restore.explanation = seu diário começa como o backup que você escolher.

journal.setup.restore.find = procurar backups

journal.setup.restore.finding = procurando seus backups...

journal.setup.restore.heading = restaurar seu diário

journal.setup.restore.latest = · mais recente

journal.setup.restore.none = não há backup de nenhum diário nesse destino.

journal.setup.restore.older = mostrar backups mais antigos

journal.setup.restore.reason.integrity.failed = o backup não passou na verificação de integridade e pode estar danificado, então seu diário não está pronto para uso. comece um novo diário em vez disso, ou peça ajuda em { $support }.

journal.setup.restore.reason.integrity.unverified = seu diário foi copiado, mas a verificação logo depois não conseguiu confirmar que o backup está íntegro, então seu diário ainda não está pronto para uso. tente novamente ou comece um novo diário.

journal.setup.restore.reason.space = não há espaço livre suficiente para esta restauração, então nada mudou. libere espaço e tente novamente.

journal.setup.restore.reason.stopped = a restauração parou no meio, então seu diário não está pronto para uso. tente novamente ou comece um novo diário em vez disso.

journal.setup.restore.start = restaurar seu diário

journal.setup.restore.starting = iniciando a restauração...

journal.setup.wrapper.legacy = o serviço ainda é iniciado por { $path }

journal.setup.wrapper.legacy.retry = a configuração inicial remove esse iniciador depois que o serviço é iniciado por { $path }.

journal.setup.wrapper.provision = não foi possível criar o iniciador { $command } em { $path } ({ $kind }: { $error })

journal.setup.wrapper.provision.remedy = corrija as permissões de ~/.local/bin e execute `solstone journal setup` de novo, ou invoque o solstone diretamente a partir do ambiente de execução

journal.setup.wrapper.retire.failed = não foi possível remover as ferramentas de linha de comando da versão anterior: { $error }

journal.setup.wrapper.retry = a configuração inicial tenta de novo na próxima vez que for executada.

journal.window.agents.access.disconnect = desconectar

journal.window.agents.access.revoke = revogar

journal.window.agents.access.this.device = agentes no mesmo dispositivo do seu diário

journal.window.agents.access.your.network = agentes na sua rede

journal.window.agents.accessible.name.can.suggest.corrections = pode sugerir correções

journal.window.agents.accessible.name.connect.an.agent = conectar um agente

journal.window.agents.accessible.name.how.your.agents.reach.your.journal = como seus agentes se conectam ao seu diário

journal.window.agents.accessible.name.one.request = uma solicitação

journal.window.agents.accessible.name.turn.off.agents.on.your.network = desativar os agentes na sua rede

journal.window.agents.accessible.name.what.kinds.of.material = que tipos de material

journal.window.agents.accessible.name.where.is.this.agent = onde está este agente

journal.window.agents.accessible.name.which.agent = qual agente

journal.window.agents.activity.asked.nothing = ele não informou palavras de busca nem datas.

journal.window.agents.activity.asked.query = "{ $query }"

journal.window.agents.activity.asked.range = { $day_from } a { $day_to }

journal.window.agents.activity.asked.since = a partir de { $day_from }

journal.window.agents.activity.asked.through = até { $day_to }

journal.window.agents.activity.counts.none = nenhuma solicitação nesta lista.

journal.window.agents.activity.entry.paused = { $agent_name } tentou usar { $tool_name } enquanto estava em pausa

journal.window.agents.activity.entry.paused.with.key = { $agent_name }{ $agent_key } tentou usar { $tool_name } enquanto estava em pausa

journal.window.agents.activity.entry.used = { $agent_name } usou { $tool_name }

journal.window.agents.activity.entry.used.with.key = { $agent_name }{ $agent_key } usou { $tool_name }

journal.window.agents.activity.item.entity = entidade: { $name }

journal.window.agents.activity.item.facet = faceta: { $name }

journal.window.agents.activity.item.memory = lembrança salva

journal.window.agents.activity.item.other = um item no seu diário

journal.window.agents.activity.item.page = página da web

journal.window.agents.activity.item.photo = foto

journal.window.agents.activity.item.record = item do diário

journal.window.agents.activity.item.screen = texto da tela

journal.window.agents.activity.item.summary = resumo

journal.window.agents.activity.item.transcript = transcrição

journal.window.agents.activity.item.week = semana de { $day }

journal.window.agents.activity.outcome.refused = recusada

journal.window.agents.activity.outcome.served = entregue

journal.window.agents.activity.outcome.stored = armazenada

journal.window.agents.activity.reason.audit.unavailable = não foi possível gravar o registro de auditoria

journal.window.agents.activity.reason.cursor.unavailable = a inicialização do cursor de lembranças está indisponível

journal.window.agents.activity.reason.different.bytes = o identificador da operação está vinculado a bytes diferentes

journal.window.agents.activity.reason.empty.index = o índice de busca está vazio

journal.window.agents.activity.reason.file.unreadable = não foi possível ler um arquivo do diário

journal.window.agents.activity.reason.index.absent = o índice de busca não existe

journal.window.agents.activity.reason.index.locked = o índice de busca estava bloqueado

journal.window.agents.activity.reason.index.unreadable = não foi possível ler o índice de busca

journal.window.agents.activity.reason.invalid.arguments = ele pediu de um jeito que seu diário não conseguiu seguir.

journal.window.agents.activity.reason.missing.activity.source = esta conexão não tem a categoria lançamentos, transcrições, redes sociais, mensagens, glows, texto da tela, corpo, notas, documentos ou fotos

journal.window.agents.activity.reason.missing.entities = esta conexão não tem a categoria entidades

journal.window.agents.activity.reason.missing.facets = esta conexão não tem a categoria resumos

journal.window.agents.activity.reason.missing.search = esta conexão não tem a categoria lembranças compartilhadas, transcrições, redes sociais, mensagens, glows, lançamentos, casa, texto da tela, corpo, resumos, notas, documentos, calendário, lugares ou fotos

journal.window.agents.activity.reason.missing.segment = esta conexão não tem a categoria capturas de tela, transcrições, redes sociais, mensagens, glows, lançamentos, casa, corpo, notas, documentos, calendário ou fotos

journal.window.agents.activity.reason.missing.suggestion = esta conexão não tem a categoria resumos, entidades, transcrições ou corpo

journal.window.agents.activity.reason.missing.transcripts = esta conexão não tem a categoria transcrições

journal.window.agents.activity.reason.missing.week = esta conexão não tem a categoria transcrições e resumos

journal.window.agents.activity.reason.no.read = esta conexão não tem permissão de leitura

journal.window.agents.activity.reason.not.indexed = o material solicitado não está indexado

journal.window.agents.activity.reason.operation.conflict = uma operação com este id já foi processada com argumentos diferentes

journal.window.agents.activity.reason.original.encoding = o original da lembrança não é UTF-8 válido

journal.window.agents.activity.reason.original.unconfirmed = não foi possível reconfirmar os originais das lembranças antes da entrega

journal.window.agents.activity.reason.outside.permission = a solicitação estava fora da permissão desta conexão

journal.window.agents.activity.reason.outside.scope = a solicitação citou uma categoria ou faceta fora da permissão desta conexão

journal.window.agents.activity.reason.paused = estava em pausa, então nada foi lido nem salvo.

journal.window.agents.activity.reason.permission.changed = a permissão desta conexão mudou enquanto a resposta era preparada

journal.window.agents.activity.reason.person.or.activity = filtrar por pessoa ou atividade requer a permissão de resumos

journal.window.agents.activity.reason.read.audio.media = esta conexão precisa de permissão para incluir áudio

journal.window.agents.activity.reason.read.body = esta conexão não tem permissão para ler dados do corpo

journal.window.agents.activity.reason.read.calendar = esta conexão não tem permissão para ler o calendário

journal.window.agents.activity.reason.read.documents = esta conexão não tem permissão para ler documentos

journal.window.agents.activity.reason.read.entities = esta conexão não tem permissão para ler entidades

journal.window.agents.activity.reason.read.facets = esta conexão não tem permissão para ler resumos

journal.window.agents.activity.reason.read.home = esta conexão não consegue ler momentos da casa.

journal.window.agents.activity.reason.read.messages = esta conexão não tem permissão para ler mensagens

journal.window.agents.activity.reason.read.notes = esta conexão não tem permissão para ler notas

journal.window.agents.activity.reason.read.photos = esta conexão não tem permissão para ler fotos

journal.window.agents.activity.reason.read.places = esta conexão não tem permissão para ler lugares

journal.window.agents.activity.reason.read.profile.pics = esta conexão não tem permissão para ler fotos de perfil

journal.window.agents.activity.reason.read.screen.text = esta conexão não tem permissão para ler o texto da tela

journal.window.agents.activity.reason.read.screenshots = esta conexão precisa de permissão para incluir capturas de tela

journal.window.agents.activity.reason.read.shared = esta conexão não tem permissão para ler lembranças compartilhadas

journal.window.agents.activity.reason.read.social = esta conexão não tem permissão para ler redes sociais

journal.window.agents.activity.reason.read.transcripts = esta conexão não tem permissão para ler transcrições

journal.window.agents.activity.reason.read.womens.health = esta conexão não tem permissão para ler ciclo e gravidez

journal.window.agents.activity.reason.receipt.unconfirmed = não foi possível confirmar a preparação do comprovante da lembrança; tente a mesma operação novamente

journal.window.agents.activity.reason.record.read = não foi possível ler o registro da lembrança

journal.window.agents.activity.reason.record.validation = a validação do registro da lembrança falhou

journal.window.agents.activity.reason.reference.missing = ele pediu algo que seu diário não conseguiu encontrar ou que este agente não tem permissão para ler.

journal.window.agents.activity.reason.reservation.publication = não foi possível publicar a reserva da lembrança

journal.window.agents.activity.reason.response.preparation = não foi possível preparar a resposta da lembrança

journal.window.agents.activity.reason.response.serialization = não foi possível serializar a resposta da lembrança

journal.window.agents.activity.reason.unenforceable = este build não conseguiu aplicar a permissão armazenada desta conexão

journal.window.agents.activity.reason.week.whole = esta conexão só pode ler uma semana ou um intervalo de datas com acesso a todo o diário.

journal.window.agents.activity.reason.whole.place = filtrar por lugar requer acesso a todo o diário

journal.window.agents.activity.released.count = { $quantity ->
        [one] { $count } item entregue
        [many] { $count } de itens entregues
       *[other] { $count } itens entregues
    }

journal.window.agents.activity.released.more = { $quantity ->
        [one] mostrar mais { $count }
        [many] mostrar mais { $count }
       *[other] mostrar mais { $count }
    }

journal.window.agents.activity.released.partial = esta lista foi encurtada, então foi entregue mais do que ela mostra.

journal.window.agents.activity.summary.count.partial = { $quantity ->
        [one] pelo menos { $count }
        [many] pelo menos { $count }
       *[other] pelo menos { $count }
    }

journal.window.agents.activity.technical.note = a solicitação e o resultado como seu diário os registrou.

journal.window.agents.activity.tool.edit.tile = sugestão de tile

journal.window.agents.activity.tool.fetch = leitura de item do diário

journal.window.agents.activity.tool.get.activity.sources = leitura das fontes de atividades

journal.window.agents.activity.tool.get.entity = leitura de pessoa ou assunto

journal.window.agents.activity.tool.get.transcript = leitura de transcrição

journal.window.agents.activity.tool.get.week = visão geral da semana

journal.window.agents.activity.tool.list.activities = lista de atividades

journal.window.agents.activity.tool.list.entities = lista de pessoas e assuntos

journal.window.agents.activity.tool.list.facets = lista de facetas

journal.window.agents.activity.tool.list.transcripts = lista de transcrições

journal.window.agents.activity.tool.read.resource = leitura de mídia

journal.window.agents.activity.tool.read.tiles = leitura de arquivos de tiles

journal.window.agents.activity.tool.recall.memory = busca de nota do agente

journal.window.agents.activity.tool.save.memory = salvamento de nota do agente

journal.window.agents.activity.tool.search = busca no diário

journal.window.agents.activity.tool.suggest.correction = sugestão de correção

journal.window.agents.button.label.apply = aplicar

journal.window.agents.button.label.bring.my.address.back = trazer meu endereço de volta

journal.window.agents.button.label.change.permissions = alterar permissões

journal.window.agents.button.label.change.what.it.may.see = alterar o que ele pode ver

journal.window.agents.button.label.check = verificar

journal.window.agents.button.label.check.again = verificar de novo

journal.window.agents.button.label.close = fechar

journal.window.agents.button.label.connect.an.agent = conectar um agente

journal.window.agents.button.label.copy = copiar

journal.window.agents.button.label.delete = excluir

journal.window.agents.button.label.dismiss = dispensar

journal.window.agents.button.label.done = concluído

journal.window.agents.button.label.keep.it.on = manter ativado

journal.window.agents.button.label.make.a.new.code = criar um novo código

journal.window.agents.button.label.make.a.pairing.code = criar um código de pareamento

journal.window.agents.button.label.next = avançar

journal.window.agents.button.label.not.now = agora não

journal.window.agents.button.label.remove = remover

journal.window.agents.button.label.rename = renomear

journal.window.agents.button.label.replace.certificate.registration = substituir registro do certificado

journal.window.agents.button.label.save = salvar

journal.window.agents.button.label.see.all = ver tudo

journal.window.agents.button.label.see.all.its.activity = ver toda a atividade dele

journal.window.agents.button.label.see.recent.requests = ver solicitações recentes

journal.window.agents.button.label.set.it.up = configurar

journal.window.agents.button.label.set.up.solstone.me = configurar o solstone.me →

journal.window.agents.button.label.show.all = mostrar tudo

journal.window.agents.button.label.show.older = mostrar mais antigos

journal.window.agents.button.label.trust.it.again = confiar de novo

journal.window.agents.button.label.try.again = tentar novamente

journal.window.agents.button.label.turn.it.on = ativar

journal.window.agents.button.label.turn.off = desativar

journal.window.agents.button.label.turn.off.solstone.me = desativar o solstone.me

journal.window.agents.byo.dns.address.mismatch.detail = este nome aponta para{ $slot1 }{ $resolved_addresses }. ele deve ter um único registro A, para o seu servidor em{ $slot2 }{ $relay_address }, e nenhum outro registro A ou AAAA. se o seu provedor de DNS oferecer um proxy ou CDN para este nome, desative essa opção.

journal.window.agents.byo.dns.address.nonpublic.also = este nome também aponta para { $addresses }, que não está na internet. remova esse registro. o Claude não se conecta a um nome que tenha um registro assim.

journal.window.agents.byo.dns.address.nonpublic.also.unknown = este nome também aponta para um endereço que não está na internet. remova esse registro. o Claude não se conecta a um nome que tenha um registro assim.

journal.window.agents.byo.dns.address.nonpublic.only = este nome aponta para { $addresses }, que não está na internet. remova esse registro. o Claude não se conecta a um nome que tenha um registro assim.

journal.window.agents.byo.dns.address.nonpublic.only.unknown = este nome aponta para um endereço que não está na internet. remova esse registro. o Claude não se conecta a um nome que tenha um registro assim.

journal.window.agents.byo.dns.caa.applies.to.domain = o registro CAA que vale para{ $slot1 }{ $domain }{ $slot2 }não corresponde ao mostrado aqui. adicione o registro mostrado aqui no próprio{ $slot3 }{ $domain }{ $slot4 }e não no domínio acima dele, e remova qualquer outro registro CAA em{ $slot5 }{ $domain }. se ele já estiver lá, copie-o novamente.

journal.window.agents.byo.dns.copy.caa.missing.caa.record.not.found.yet.dns = registro CAA ainda não encontrado. alterações de DNS podem levar alguns minutos.

journal.window.agents.byo.dns.copy.cname.this.name.is.a.cname.replace = este nome é um CNAME. substitua-o por um registro A para o seu servidor.

journal.window.agents.byo.dns.copy.lookup.error.your.journal.couldn.t.check.dns = seu diário não conseguiu verificar o DNS agora há pouco. ele vai tentar de novo.

journal.window.agents.byo.dns.copy.lookup.timeout.the.dns.check.took.too.long = a verificação de DNS demorou demais. ela tenta de novo.

journal.window.agents.byo.dns.copy.no.address.no.a.record.found.yet.dns = nenhum registro A encontrado ainda. alterações de DNS podem levar alguns minutos.

journal.window.agents.byo.dns.copy.unchecked.not.checked.yet = ainda não verificado

journal.window.agents.byo.host.agent.address = agentes em qualquer lugar podem se conectar ao seu diário em { $agent_endpoint }.

journal.window.agents.byo.host.enabling = ativando { $domain }

journal.window.agents.byo.host.ready = { $domain } está pronto.

journal.window.agents.byo.off.action = desativar domínio

journal.window.agents.byo.off.receipt = seu domínio está desativado. os pareamentos e as configurações dos agentes são mantidos.

journal.window.agents.byo.off.receipt.undo = ativar de novo

journal.window.agents.byo.off.scope.note = desativar interrompe os agentes no seu domínio até você ativá-lo de novo. os pareamentos deles, as configurações do seu domínio e as lembranças salvas pelos agentes são mantidos.

journal.window.agents.byo.outside.copy.outside.not.ready.your.journal.doesn.t.have.its = seu diário ainda não tem o próprio certificado.

journal.window.agents.byo.outside.copy.outside.ok.your.address.reaches.your.journal.through = seu endereço se conecta ao seu diário pelo seu servidor. esta verificação é feita a partir do computador do seu diário; se um agente ainda não conseguir se conectar, verifique o firewall do seu servidor.

journal.window.agents.byo.outside.copy.outside.unreachable.your.address.doesn.t.reach.your = seu endereço ainda não se conecta ao seu diário. verifique se a porta 443 está aberta no seu servidor e no firewall do seu provedor.

journal.window.agents.byo.outside.copy.outside.wrong.certificate.something.else.answered.at.your.address = no seu endereço, quem respondeu foi outra coisa, não o seu diário. verifique se o registro A aponta para o seu servidor e se não há um proxy ou CDN na frente dele.

journal.window.agents.byo.relay.copy.relay.auth.refused.your.server.didn.t.accept.your = seu servidor não deixou seu diário entrar. cole o comando nele de novo.

journal.window.agents.byo.relay.copy.relay.connecting.connecting.to.your.server = conectando ao seu servidor…

journal.window.agents.byo.relay.copy.relay.forward.refused.your.server.didn.t.let.your = seu servidor não deixou seu diário usar a porta 443. outra coisa nele pode estar usando essa porta, ou o comando não terminou.

journal.window.agents.byo.relay.copy.relay.host.key.your.server.s.identity.changed.since = a identidade do seu servidor mudou desde a última conexão do seu diário. se você o reconstruiu, escolha "confiar de novo". caso contrário, verifique se o endereço ainda é o do seu servidor.

journal.window.agents.byo.relay.copy.relay.not.configured.save.your.server.s.address.first = primeiro salve o endereço do seu servidor.

journal.window.agents.byo.relay.copy.relay.ok.connected.to.your.server = conectado ao seu servidor.

journal.window.agents.byo.relay.unreachable.address = seu diário não consegue se conectar ao seu servidor em { $server_address }. verifique o endereço e se o servidor aceita SSH.

journal.window.agents.byo.relay.unreachable.unknown = seu diário não consegue se conectar ao seu servidor nesse endereço. verifique o endereço e se o servidor aceita SSH.

journal.window.agents.byo.unconnected = um agente não lê nada até você conectá-lo e escolher o que ele pode ver.

journal.window.agents.column.heading.type = tipo

journal.window.agents.column.heading.value = valor

journal.window.agents.connection.activity.detail.complete = { $quantity ->
        [one] { $count } solicitação nesta semana.
        [many] { $count } de solicitações nesta semana.
       *[other] { $count } solicitações nesta semana.
    }

journal.window.agents.connection.activity.detail.complete.last = { $quantity ->
        [one] { $count } solicitação nesta semana; última: { $last_request }.
        [many] { $count } de solicitações nesta semana; última: { $last_request }.
       *[other] { $count } solicitações nesta semana; última: { $last_request }.
    }

journal.window.agents.connection.activity.detail.partial = { $quantity ->
        [one] pelo menos { $count } solicitação nesta semana.
        [many] pelo menos { $count } de solicitações nesta semana.
       *[other] pelo menos { $count } solicitações nesta semana.
    }

journal.window.agents.connection.activity.detail.partial.last = { $quantity ->
        [one] pelo menos { $count } solicitação nesta semana; a mais recente encontrada: { $last_request }.
        [many] pelo menos { $count } de solicitações nesta semana; a mais recente encontrada: { $last_request }.
       *[other] pelo menos { $count } solicitações nesta semana; a mais recente encontrada: { $last_request }.
    }

journal.window.agents.connection.activity.key.complete = { $quantity ->
        [one] uma chave criada por você · { $count } solicitação nesta semana
        [many] uma chave criada por você · { $count } de solicitações nesta semana
       *[other] uma chave criada por você · { $count } solicitações nesta semana
    }

journal.window.agents.connection.activity.key.complete.last = { $quantity ->
        [one] uma chave criada por você · { $count } solicitação nesta semana · última: { $last_request }
        [many] uma chave criada por você · { $count } de solicitações nesta semana · última: { $last_request }
       *[other] uma chave criada por você · { $count } solicitações nesta semana · última: { $last_request }
    }

journal.window.agents.connection.activity.key.partial = { $quantity ->
        [one] uma chave criada por você · pelo menos { $count } solicitação nesta semana
        [many] uma chave criada por você · pelo menos { $count } de solicitações nesta semana
       *[other] uma chave criada por você · pelo menos { $count } solicitações nesta semana
    }

journal.window.agents.connection.activity.key.partial.last = { $quantity ->
        [one] uma chave criada por você · pelo menos { $count } solicitação nesta semana · a mais recente encontrada: { $last_request }
        [many] uma chave criada por você · pelo menos { $count } de solicitações nesta semana · a mais recente encontrada: { $last_request }
       *[other] uma chave criada por você · pelo menos { $count } solicitações nesta semana · a mais recente encontrada: { $last_request }
    }

journal.window.agents.connection.activity.row.complete = { $quantity ->
        [one] { $count } solicitação nesta semana
        [many] { $count } de solicitações nesta semana
       *[other] { $count } solicitações nesta semana
    }

journal.window.agents.connection.activity.row.complete.last = { $quantity ->
        [one] { $count } solicitação nesta semana · última: { $last_request }
        [many] { $count } de solicitações nesta semana · última: { $last_request }
       *[other] { $count } solicitações nesta semana · última: { $last_request }
    }

journal.window.agents.connection.activity.row.partial = { $quantity ->
        [one] pelo menos { $count } solicitação nesta semana
        [many] pelo menos { $count } de solicitações nesta semana
       *[other] pelo menos { $count } solicitações nesta semana
    }

journal.window.agents.connection.activity.row.partial.last = { $quantity ->
        [one] pelo menos { $count } solicitação nesta semana · a mais recente encontrada: { $last_request }
        [many] pelo menos { $count } de solicitações nesta semana · a mais recente encontrada: { $last_request }
       *[other] pelo menos { $count } solicitações nesta semana · a mais recente encontrada: { $last_request }
    }

journal.window.agents.connection.again.action = conectar { $agent_name } de novo

journal.window.agents.connection.again.instructions = configurou { $agent_name } de novo ou o moveu para outro dispositivo? conecte-o novamente por aqui, e ele continua sendo este agente, com as lembranças dele e o que ele pode ver. o que está conectado agora para de funcionar assim que o novo se conectar.

journal.window.agents.connection.agents.on.this.device.and.through = os agentes no computador do seu diário, e pelo solstone.me, continuam funcionando.

journal.window.agents.connection.agents.on.this.device.keep.working = os agentes no computador do seu diário continuam funcionando.

journal.window.agents.connection.agents.through.solstone.me.keep.working = os agentes pelo solstone.me continuam funcionando.

journal.window.agents.connection.disconnect.agent.confirmation = desconectar este agente? o que ele já leu continua com ele. a atividade e as lembranças dele continuam no seu diário.

journal.window.agents.connection.domain = seu domínio

journal.window.agents.connection.former.heading = { $agent_name } foi desconectado.

journal.window.agents.connection.journals.computer = o computador do seu diário

journal.window.agents.connection.label.unnamed = agente conectado

journal.window.agents.connection.memory.again.instructions = conecte { $agent_name } de novo por aqui, e ele poderá encontrar estas lembranças de novo. escolha o que ele pode ver ao conectar.

journal.window.agents.connection.network = sua rede

journal.window.agents.connection.pause.attempts.detail = { $quantity ->
        [one] desde então, ele tentou { $count } vez, a mais recente: { $attempted_at }.
        [many] desde então, ele tentou { $count } de vezes, a mais recente: { $attempted_at }.
       *[other] desde então, ele tentou { $count } vezes, a mais recente: { $attempted_at }.
    }

journal.window.agents.connection.pause.attempts.summary = { $quantity ->
        [one] tentou { $count } vez desde então, a mais recente: { $attempted_at }
        [many] tentou { $count } de vezes desde então, a mais recente: { $attempted_at }
       *[other] tentou { $count } vezes desde então, a mais recente: { $attempted_at }
    }

journal.window.agents.connection.pause.description = { $agent_name } continua conectado, com as lembranças dele e o que ele pode ver, mas não consegue ler seu diário nem usar as lembranças dele até você retomar.

journal.window.agents.connection.pause.named = pausar { $agent_name }

journal.window.agents.connection.paused.disconnect.instead = se você não tem usado { $agent_name }, desconecte-o em vez de retomar.

journal.window.agents.connection.permissions.heading = o que { $agent_name } pode ver

journal.window.agents.connection.permissions.heading.all = permissões de { $agent_name }

journal.window.agents.connection.permissions.revoked = { $agent_name } perde o acesso na próxima solicitação. o que ele já leu continua com ele. a atividade e as lembranças dele continuam no seu diário.

journal.window.agents.connection.request.more.count = { $quantity ->
        [one] e mais { $count }.
        [many] e mais { $count }.
       *[other] e mais { $count }.
    }

journal.window.agents.connection.request.tool = usou { $tool_name }

journal.window.agents.connection.request.waiting = nada ainda. peça a { $agent_name } algo que ele possa encontrar no seu diário, e cada solicitação aparece aqui quando chegar.

journal.window.agents.connection.resume.named = retomar { $agent_name }

journal.window.agents.connection.revoke.key.confirmation = revogar esta chave? o que ele já leu continua com ele. a atividade e as lembranças dele continuam no seu diário.

journal.window.agents.connection.route = { $route ->
        [local] ele se conecta no dispositivo que executa o seu diário.
        [lan] ele se conecta na sua rede.
        [relay] ele se conecta pelo solstone.me.
        [byo] ele se conecta pelo seu próprio domínio.
       *[other] ele se conecta.
    }

journal.window.agents.connection.solstone.me.address.returned = seu endereço solstone.me { $address } voltou para este diário ({ $returned_at }). se não foi você, avise o suporte no portal de serviços. se um agente não conseguir se conectar ao seu diário, conecte-o de novo com um novo código de pareamento.

journal.window.agents.connection.status.accessible.name = { $agent_name } está conectado

journal.window.agents.connection.status.again.heading = { $agent_name } está conectado de novo.

journal.window.agents.connection.status.again.heading.with.key = { $agent_name }{ $agent_key } está conectado de novo.

journal.window.agents.connection.status.heading = { $agent_name } está conectado.

journal.window.agents.connection.the.ones.you.connected.this.way = os que você conectou dessa forma são mantidos, com o que cada um pode ver, para quando você reativar isso.

journal.window.agents.connection.this.device = este dispositivo

journal.window.agents.connection.to.bring.it.back.with.its = para trazê-lo de volta com as lembranças dele, conecte-o de novo a partir dos agentes anteriores.

journal.window.agents.connection.unreadable.support = seu diário não consegue ler as configurações de agentes, então nenhum agente pode usar seu diário até que consiga. seus agentes conectados e o que cada um pode ver não mudam. tente novamente daqui a pouco e, se continuar acontecendo, { $support_link }.

journal.window.agents.disclosure.label.about.these.addresses = sobre estes endereços

journal.window.agents.disclosure.label.about.this.address = sobre este endereço

journal.window.agents.disclosure.label.certificate.fingerprint = impressão digital do certificado

journal.window.agents.disclosure.label.forward.port.yourself.instead = encaminhar a porta 443 por conta própria

journal.window.agents.disclosure.label.how.this.is.protected = como isso é protegido

journal.window.agents.disclosure.label.let.an.agent.on.your.network = permitir que um agente na sua rede verifique estes endereços

journal.window.agents.disclosure.label.your.server.and.dns.records = seu servidor e registros DNS

journal.window.agents.disclosure.label.your.server.uses.another.ssh.port = seu servidor usa outra porta SSH

journal.window.agents.error.local.network.closed = seu diário está fechado para dispositivos na sua rede. abra o acesso pela rede local no computador que executa seu diário antes de ativar agentes na sua rede.

journal.window.agents.field.label.agent = agente

journal.window.agents.field.label.from = de

journal.window.agents.field.label.how.it.ended = como terminou

journal.window.agents.field.label.ssh.port = porta SSH

journal.window.agents.field.label.to = até

journal.window.agents.field.label.what.it.did = o que ele fez

journal.window.agents.field.label.which.part.of.your.journal = qual parte do seu diário

journal.window.agents.field.label.your.journal.s.address = o endereço do seu diário

journal.window.agents.field.label.your.server.s.ipv4.address = endereço IPv4 do seu servidor

journal.window.agents.ideas.heading = ideias do que perguntar a { $agent_name }

journal.window.agents.ideas.lead = com base no que seu diário guarda e no que { $agent_name } pode ver.

journal.window.agents.ideas.prompt.chapter = transforme a semana passada do meu diário em um capítulo curto, com citações e links para cada dia.

journal.window.agents.ideas.prompt.entities = quem são as pessoas e quais são os projetos no meu diário, e o que ele anotou sobre cada um?

journal.window.agents.ideas.prompt.people.circles = faça um mapa das pessoas com quem passei mais tempo este ano, agrupadas por círculos, com os dias que compartilhamos.

journal.window.agents.ideas.prompt.photos = transforme as fotos deste ano em uma folha de contatos dia a dia, com uma linha curta para cada foto.

journal.window.agents.ideas.prompt.places.list = liste os lugares e as viagens do meu ano.

journal.window.agents.ideas.prompt.places.map = faça um mapa de onde passei o ano, com as viagens que fiz.

journal.window.agents.ideas.prompt.today = sobre o que eu falei recentemente, e quais pessoas ou assuntos apareceram?

journal.window.agents.ideas.uses.entities = usa entidades

journal.window.agents.ideas.uses.entities.summaries.transcripts = usa entidades, resumos, transcrições

journal.window.agents.ideas.uses.photos = usa fotos

journal.window.agents.ideas.uses.places = usa lugares

journal.window.agents.ideas.uses.transcripts = usa transcrições

journal.window.agents.ideas.uses.transcripts.summaries = usa transcrições, resumos

journal.window.agents.label.full.url = URL completa

journal.window.agents.label.short.address = endereço solstone.me

journal.window.agents.lan.invalid.paired.closed = o arquivo de configurações do seu diário tem um valor para isto que ele não entende, então ele mantém isto desativado. abra o acesso pela rede local no computador que executa seu diário e depois ative isto, ou ative isto por lá, para substituir esse valor.

journal.window.agents.lan.off.paired.closed = para permitir que agentes em outros dispositivos no seu Wi-Fi ou VPN se conectem ao seu diário, primeiro abra o acesso pela rede local no computador que executa seu diário.

journal.window.agents.lan.on.confirm.action = abrir no meu Wi-Fi ou VPN

journal.window.agents.lan.on.confirm.body = ativar isto também abre o acesso pela rede local nas configurações de rede, para que seus dispositivos pareados possam se conectar por Wi-Fi ou VPN. os agentes ainda precisam de um código de pareamento para se conectar.

journal.window.agents.lan.on.confirm.cancel = manter desativado

journal.window.agents.lan.on.confirm.title = permitir que agentes se conectem no seu Wi-Fi ou VPN?

journal.window.agents.lane.byo = seu próprio domínio

journal.window.agents.lane.local.addresses.closed = os endereços do seu diário na sua rede não estão abertos no momento.

journal.window.agents.lane.local.also.reachable = os agentes na sua rede também podem se conectar ao seu diário.

journal.window.agents.lane.local.reaches.directly = os agentes no computador do seu diário se conectam diretamente ao seu diário.

journal.window.agents.lane.local.reaches.directly.default = o padrão.

journal.window.agents.lane.own = o seu

journal.window.agents.link.label.continue.to.approve = continuar para aprovar →

journal.window.agents.link.label.download.the.public.ca.certificate = baixar o certificado público da CA →

journal.window.agents.link.label.manage.solstone.me.in.the.services = gerenciar o solstone.me no portal de serviços →

journal.window.agents.link.label.open.the.services.portal = abrir o portal de serviços

journal.window.agents.link.label.recent.activity = atividade recente →

journal.window.agents.link.label.see.what.it.tried = ver o que ele tentou

journal.window.agents.link.label.tell.support = avisar o suporte ↗

journal.window.agents.local.address.taken = ativado, mas outra coisa está usando o endereço

journal.window.agents.local.addresses.one.taken = ativado, mas outra coisa está usando um dos endereços do seu diário

journal.window.agents.local.taken.address.warning = outra coisa no computador do seu diário está usando { $address }. um agente que usar esse endereço se conecta ao que estiver ali, não ao seu diário. pode ser um diário em outra conta nesse computador ou um programa se passando pelo seu diário. até isso ser resolvido, não digite um código de pareamento em uma página aberta por { $address }, e feche qualquer uma que esteja aberta.

journal.window.agents.local.taken.addresses.warning = { $quantity ->
        [one] outra coisa no computador do seu diário está usando este endereço. um agente que usar esse endereço se conecta ao que estiver ali, não ao seu diário. pode ser um diário em outra conta nesse computador ou um programa se passando pelo seu diário. até isso ser resolvido, não digite um código de pareamento em uma página aberta por { $addresses }. se houver uma aberta, feche-a.
        [many] outra coisa no computador do seu diário está usando estes endereços. um agente que usar um deles se conecta ao que estiver ali, não ao seu diário. pode ser um diário em outra conta nesse computador ou um programa se passando pelo seu diário. até isso ser resolvido, não digite um código de pareamento em uma página aberta por { $addresses }. se houver uma aberta, feche-a.
       *[other] outra coisa no computador do seu diário está usando estes endereços. um agente que usar um deles se conecta ao que estiver ali, não ao seu diário. pode ser um diário em outra conta nesse computador ou um programa se passando pelo seu diário. até isso ser resolvido, não digite um código de pareamento em uma página aberta por { $addresses }. se houver uma aberta, feche-a.
    }

journal.window.agents.me.off.confirm.action = desativar o solstone.me

journal.window.agents.me.off.confirm.body = os agentes no computador do seu diário, no seu Wi-Fi ou VPN, ou no seu próprio domínio, continuam funcionando. os agentes que se conectam ao seu diário pelo solstone.me deixam de se conectar, e seu diário permanece intacto. desativar isto aqui não altera nada no portal de serviços.

journal.window.agents.me.off.receipt = o solstone.me está desativado. seu endereço e os pareamentos dos agentes são mantidos.

journal.window.agents.me.pairing.cue = para conectar um novo agente, primeiro é preciso um código de pareamento de uso único em conectar um agente.

journal.window.agents.memories.agent.heading = lembranças de { $agent_name }

journal.window.agents.memories.empty.key = não há lembranças desta chave no seu diário.

journal.window.agents.memories.empty.pairing = não há lembranças deste pareamento no seu diário.

journal.window.agents.memory.agent.disconnected.lead = { $agent_name } não está mais conectado. as lembranças dele continuam no seu diário até você excluí-las. seu diário não as verifica.

journal.window.agents.memory.agent.disconnected.lead.marked = { $agent_name }{ $agent_key } não está mais conectado. as lembranças dele continuam no seu diário até você excluí-las. seu diário não as verifica.

journal.window.agents.memory.agent.saved.lead = o que { $agent_name } salvou, nas próprias palavras dele. seu diário guarda tudo como foi escrito e não verifica.

journal.window.agents.memory.disconnected.count = { $quantity ->
        [one] não está mais conectado · { $count } lembrança
        [many] não está mais conectado · { $count } de lembranças
       *[other] não está mais conectado · { $count } lembranças
    }

journal.window.agents.memory.disconnected.count.latest = { $quantity ->
        [one] não está mais conectado · { $count } lembrança · a mais recente: { $day }
        [many] não está mais conectado · { $count } de lembranças · a mais recente: { $day }
       *[other] não está mais conectado · { $count } lembranças · a mais recente: { $day }
    }

journal.window.agents.memory.label.count = { $quantity ->
        [one] { $count } lembrança
        [many] { $count } de lembranças
       *[other] { $count } lembranças
    }

journal.window.agents.memory.recall.count = { $quantity ->
        [one] ele pode encontrar de novo { $count } lembrança dele.
        [many] ele pode encontrar de novo { $count } de lembranças dele.
       *[other] ele pode encontrar de novo { $count } lembranças dele.
    }

journal.window.agents.memory.receipt.erase.failed = não foi possível apagar essa lembrança

journal.window.agents.memory.receipt.erased = lembrança apagada do seu diário

journal.window.agents.memory.receipt.recovered = lembrança recuperada

journal.window.agents.memory.receipt.recovery.failed = não foi possível recuperar essa lembrança

journal.window.agents.memory.see.all.count = { $quantity ->
        [one] ver tudo ({ $count })
        [many] ver tudo ({ $count })
       *[other] ver tudo ({ $count })
    }

journal.window.agents.message.changing.your.journal.s.address.disconnects = alterar o endereço do seu diário desconecta os agentes pareados no endereço antigo. continuar?

journal.window.agents.message.it.may.already.be.back.in = talvez já tenha voltado para o seu diário. recarregue para verificar.

journal.window.agents.message.it.may.already.be.erased.reload = talvez já tenha sido apagada. recarregue para verificar.

journal.window.agents.message.it.may.already.be.in.the = talvez já esteja na lixeira. recarregue para verificar.

journal.window.agents.message.it.s.back.in.your.journal = voltou para o seu diário.

journal.window.agents.message.it.s.in.the.trash.you = está na lixeira. de lá você pode tentar novamente.

journal.window.agents.message.it.s.still.in.the.trash = continua na lixeira. de lá você pode tentar novamente.

journal.window.agents.message.it.s.still.in.your.journal = continua no seu diário.

journal.window.agents.message.name.this.key = dê um nome a esta chave

journal.window.agents.message.remove.your.journal.s.address.agents = remover o endereço do seu diário? os agentes pareados por ele perdem o acesso, mesmo que você adicione o mesmo endereço de novo.

journal.window.agents.message.replace.this.journal.s.certificate.registration = substituir o registro do certificado deste diário? a rota pública será desativada e você precisa publicar um novo registro CAA antes de ativá-la de novo.

journal.window.agents.move.byo.connect.named = conectar { $agent_name } no seu domínio

journal.window.agents.move.byo.detail = conecte cada um no seu domínio e remova o conector antigo, depois desative o solstone.me. enquanto ele estiver ativado, { $slot1 } e a Cloudflare, que hoje controlam o nome solstone.me, poderiam em princípio se passar pelo seu diário nesse endereço. { $slot2 } não faz isso.

journal.window.agents.move.byo.relay.agents.count = { $quantity ->
        [one] você também está com o solstone.me ativado. { $agents } agente se conecta por ele: { $agent_names }.
        [many] você também está com o solstone.me ativado. { $agents } de agentes se conectam por ele: { $agent_names }.
       *[other] você também está com o solstone.me ativado. { $agents } agentes se conectam por ele: { $agent_names }.
    }

journal.window.agents.name.tiles.run = Tiles (tiles.run)

journal.window.agents.network.certificate.agent.variables = ao iniciar o Claude Code, aponte { $claude_variable } para esse arquivo. no Codex CLI, aponte { $codex_variable } para ele. mantenha a verificação TLS ativada. use estas configurações só para o agente que precisa deste endereço: ele vai confiar em qualquer certificado assinado pela CA do seu diário. estas configurações não fazem seu navegador confiar na CA. se o endereço de rede do computador do seu diário mudar, use o novo endereço; a mesma CA assina o novo certificado dele.

journal.window.agents.notice.connected.body = se você o conectou, não há nada a fazer. se não, desconecte-o na página de agentes.

journal.window.agents.notice.connected.named.title = "{ $agent_name }" agora pode se conectar ao seu diário

journal.window.agents.notice.connected.unnamed.title = um novo agente agora pode se conectar ao seu diário

journal.window.agents.offered.busy = já há uma solicitação aberta para ativar o solstone.me. conclua-a ou espere que ela termine e tente novamente.

journal.window.agents.operation.busy = operação já em execução

journal.window.agents.option.label.all.agents = todos os agentes

journal.window.agents.option.label.any.tool = qualquer ferramenta

journal.window.agents.option.label.any.way = qualquer forma

journal.window.agents.option.label.only.facets.you.choose = somente as facetas que você escolher

journal.window.agents.option.label.your.whole.journal = todo o seu diário

journal.window.agents.own.minimized.note = agentes locais podem se conectar diretamente quando estão no mesmo computador.

journal.window.agents.page.heading.agents = agentes

journal.window.agents.pair.again.check.agent = digite o código nessa página, confira se ela mostra o nome { $agent_name } e conecte.

journal.window.agents.pair.again.check.agent.mark = digite o código nessa página, confira se ela mostra o nome { $agent_name }{ $agent_key } e conecte.

journal.window.agents.pair.again.heading = conectar { $agent_name } de novo

journal.window.agents.pair.again.heading.marked = conectar { $agent_name }{ $agent_key } de novo

journal.window.agents.pair.again.keeps.memories = ele mantém as lembranças dele.

journal.window.agents.pair.again.replaces.current = ele mantém as lembranças dele e o que pode ver. o que está conectado agora para de funcionar assim que este se conectar.

journal.window.agents.pair.browser.check.prefix = seu navegador abre a página do seu diário. antes de continuar, verifique se o endereço começa com { $address }.

journal.window.agents.pair.chatgpt.add.server = em chatgpt.com, abra { $plugins_start }Plugins{ $plugins_end }, escolha { $add_start }Add{ $add_end } › { $custom_server_start }Add custom MCP server{ $custom_server_end }, cole o endereço, escolha { $authorization_start }OAuth{ $authorization_end } e depois { $create_plugin_start }Create as a plugin{ $create_plugin_end }.

journal.window.agents.pair.chatgpt.availability = um servidor MCP adicionado nas configurações do app de desktop do ChatGPT funciona somente no Codex.

journal.window.agents.pair.chatgpt.plugin.setup = em chatgpt.com, abra { $plugins_start }Plugins{ $plugins_end }, encontre { $solstone_start }solstone{ $solstone_end } e escolha { $setup_start }Set up solstone{ $setup_end }. informe qualquer nome e descrição (os dois são obrigatórios). quando pedir uma URL de servidor, cole seu endereço solstone.me no campo { $address_start }address{ $address_end }, continue e conecte.

journal.window.agents.pair.chatgpt.short.address.label = seu endereço solstone.me (para o plugin solstone no ChatGPT)

journal.window.agents.pair.claude.code.configure = execute { $command } { $copy_button } e depois, no Claude Code, digite { $menu_command }, escolha { $server } e autentique-se.

journal.window.agents.pair.code.copy.label = copiar código de pareamento

journal.window.agents.pair.code.expiry.clock = funciona uma vez. expira às { $expiry_time }.

journal.window.agents.pair.code.expiry.expired = este código expirou.

journal.window.agents.pair.code.expiry.minutes = { $quantity ->
        [one] funciona uma única vez · expira em { $count } min.
        [many] funciona uma única vez · expira em { $count } min.
       *[other] funciona uma única vez · expira em { $count } min.
    }

journal.window.agents.pair.code.expiry.under.minute = funciona uma única vez · expira em menos de um minuto.

journal.window.agents.pair.code.making = criando um código de pareamento…

journal.window.agents.pair.code.scope.private.link = este código funciona somente pelo solstone.me.

journal.window.agents.pair.code.scope.this.device = este código funciona somente para um agente no dispositivo que executa seu diário.

journal.window.agents.pair.code.scope.your.domain = este código funciona somente no seu próprio domínio.

journal.window.agents.pair.code.scope.your.network = este código funciona somente para um agente na sua rede.

journal.window.agents.pair.codex.configure = execute { $command } { $copy_button } e depois { $login_command } { $copy_login_button }

journal.window.agents.pair.gemini.cli.configure = execute { $command } { $copy_button } e depois, no Gemini CLI, digite { $login_command }.

journal.window.agents.pair.grok.build.configure = execute { $command } { $copy_button } e depois, no Grok Build, digite { $menu_command }, escolha { $server } e pressione { $login_key } para se autenticar.

journal.window.agents.pair.needs.local = o Tiles (tiles.run) se conecta no computador que executa seu diário. primeiro ative os agentes no mesmo dispositivo do seu diário.

journal.window.agents.pair.needs.relay = { $agent_name } se conecta pela web, então ative primeiro o solstone.me (ou seu próprio domínio).

journal.window.agents.pair.open.code.for.route = { $route ->
        [local] o código aberto é para o dispositivo que executa seu diário. crie um novo para este agente. ele substitui o que está aberto.
        [relay] o código aberto é para o solstone.me. crie um novo para este agente. ele substitui o que está aberto.
        [lan] o código aberto é para a sua rede. crie um novo para este agente. ele substitui o que está aberto.
        [byo] o código aberto é para o seu domínio. crie um novo para este agente. ele substitui o que está aberto.
       *[other] o código aberto é para outro endereço. crie um novo para este agente. ele substitui o que está aberto.
    }

journal.window.agents.pair.pick.agent.first = escolha um agente acima para ver o código de pareamento e as etapas de configuração dele.

journal.window.agents.pair.relay.turning.on = o solstone.me ainda está sendo ativado. volte aqui quando ele estiver pronto.

journal.window.agents.pair.route.label = rota de conexão

journal.window.agents.pair.tiles.authenticate = com o plugin solstone instalado, o Tiles já tem o endereço. na conversa do Tiles, digite { $command } { $copy_button }

journal.window.agents.pair.tiles.authenticate.disambiguated = com o plugin solstone instalado, o Tiles (tiles.run) já tem o endereço. no chat do Tiles (tiles.run), digite { $command } { $copy_button }

journal.window.agents.pair.tiles.helper = assistente de IA local em tiles.run, separado dos tiles no seu diário.

journal.window.agents.pair.which.agent = qual agente você está conectando?

journal.window.agents.paused.by.idle.details = { $agent_name }{ $slot1 }entrou em pausa em{ $slot2 }{ $pause_day }{ $slot3 }porque passou 30 dias sem usar seu diário.

journal.window.agents.paused.by.owner.details = você pausou{ $slot1 }{ $agent_name }{ $slot2 }em{ $slot3 }{ $pause_day }.

journal.window.agents.permission.facet.many = { $categories }{ $slot1 }em{ $slot2 }{ $count }{ $slot3 }facetas escolhidas

journal.window.agents.permission.facet.one = { $categories }{ $slot1 }em{ $slot2 }{ $count }{ $slot3 }faceta escolhida

journal.window.agents.permission.facets.choose = escolha quais facetas este agente pode ver

journal.window.agents.permission.kind.audio.media.description = este agente pode pedir trechos de áudio das suas transcrições, se seu diário ainda tiver a gravação. requer transcrições.

journal.window.agents.permission.kind.audio.media.label = incluir áudio

journal.window.agents.permission.kind.body.description = leituras, sono, treinos, sessões de atenção plena e o que você registrou, como alimentação ou sintomas, importados de apps e dispositivos como o app Saúde, o Oura ou o Strava, com os respectivos valores e as anotações que você fez neles.

journal.window.agents.permission.kind.body.label = corpo

journal.window.agents.permission.kind.calendar.description = eventos de calendários que você conectou ou importou.

journal.window.agents.permission.kind.calendar.label = calendário

journal.window.agents.permission.kind.documents.description = texto de documentos importados, como PDFs e arquivos do Word.

journal.window.agents.permission.kind.documents.label = documentos

journal.window.agents.permission.kind.entities.description = pessoas, lugares e projetos no seu diário, e o que ele anotou sobre eles.

journal.window.agents.permission.kind.entities.label = entidades

journal.window.agents.permission.kind.facets.description = descrições de facetas, atividades, eventos de facetas e resumos feitos a partir de outros tipos no seu diário. para ler os detalhes originais, são necessárias as permissões próprias deles.

journal.window.agents.permission.kind.facets.label = resumos

journal.window.agents.permission.kind.glows.description = palavras ditas em voz alta, pensamentos digitados e descrições de imagens da câmera dos seus glows. o áudio original e as imagens da câmera não estão incluídos. os resumos e as entidades que usam seus glows seguem as próprias permissões, mesmo quando os glows estão desativados.

journal.window.agents.permission.kind.glows.label = glows

journal.window.agents.permission.kind.home.description = chegadas, saídas, zonas com nome, portas, fechaduras, campainhas, alarmes e alterações de energia do Home Assistant.

journal.window.agents.permission.kind.home.label = casa

journal.window.agents.permission.kind.messages.description = palavras escritas e enviadas em conversas importadas e conversas com IA, e e-mails que você escolheu guardar, além de detalhes extraídos dessas palavras. os anexos de e-mail só são citados pelo nome aqui; o conteúdo deles não está incluído. um agente precisa tanto das transcrições quanto das mensagens para ler uma conversa quando seu diário não consegue saber se ela foi falada ou escrita.

journal.window.agents.permission.kind.messages.label = mensagens

journal.window.agents.permission.kind.notes.description = notas que você importa, destaques e notas salvas por outros agentes.

journal.window.agents.permission.kind.notes.label = notas

journal.window.agents.permission.kind.photos.description = fotos que você importa, tanto as imagens quanto o que seu diário descreveu nelas.

journal.window.agents.permission.kind.photos.label = fotos

journal.window.agents.permission.kind.places.description = lugares e horários do histórico de localização do seu diário, no nível de detalhe que você escolher. os lugares que você ocultou ficam de fora.

journal.window.agents.permission.kind.places.label = lugares

journal.window.agents.permission.kind.profile.pics.description = a imagem que seu diário mostra para uma pessoa. requer entidades.

journal.window.agents.permission.kind.profile.pics.label = fotos de perfil

journal.window.agents.permission.kind.screen.text.description = texto e resumos das suas telas e do terminal, com horários quando disponíveis. o texto visível pode incluir senhas ou outros segredos. o que você deixa de fora das descrições de tela não é removido desse texto.

journal.window.agents.permission.kind.screen.text.label = texto da tela

journal.window.agents.permission.kind.screenshots.description = este agente pode ver suas capturas de tela e pedir uma imagem do que estava na sua tela em um momento específico, se seu diário ainda tiver a gravação.

journal.window.agents.permission.kind.screenshots.label = incluir capturas de tela

journal.window.agents.permission.kind.shared.description = vivências que outras pessoas compartilharam com você em qualquer espaço, mesmo que este agente possa ler apenas certas facetas.

journal.window.agents.permission.kind.shared.label = lembranças compartilhadas

journal.window.agents.permission.kind.social.description = posts, artigos, imagens, anexos, comentários, reações, suas conexões, dados de perfil e outras atividades das redes sociais que você adicionou, como Bluesky, Facebook ou LinkedIn. isso inclui o que não era público e qualquer rede social que você adicionar depois. a permissão de mensagens cobre as conversas e a de calendário, os eventos.

journal.window.agents.permission.kind.social.label = redes sociais

journal.window.agents.permission.kind.transaction.rows.description = inclui valores e moedas. as coordenadas dos estabelecimentos seguem sua configuração de lugares.

journal.window.agents.permission.kind.transaction.rows.label = linhas brutas dos lançamentos

journal.window.agents.permission.kind.transactions.description = resumos dos seus lançamentos, sem valores.

journal.window.agents.permission.kind.transactions.label = lançamentos

journal.window.agents.permission.kind.transcripts.description = palavras ditas em voz alta, detalhes extraídos dessas palavras e as notas que um app de reunião guarda com elas.

journal.window.agents.permission.kind.transcripts.label = transcrições

journal.window.agents.permission.kind.womens.health.description = ciclo menstrual, fertilidade, gravidez e registros relacionados das suas fontes de dados do corpo. requer corpo.

journal.window.agents.permission.kind.womens.health.label = ciclo e gravidez

journal.window.agents.permission.places.precision.approx.description = nomes de lugares, horários e células de grade de cerca de 1 km em vez de coordenadas exatas.

journal.window.agents.permission.places.precision.approx.label = áreas de ~1 km

journal.window.agents.permission.places.precision.full.description = nomes de lugares, horários e coordenadas exatas dos seus lugares, visitas e leituras de localização.

journal.window.agents.permission.places.precision.full.label = localizações exatas

journal.window.agents.permission.places.precision.heading = nível de detalhe da localização com lugares ativado

journal.window.agents.permission.places.precision.names.description = nomes de lugares, nomes de áreas e horários, sem coordenadas nem células de grade.

journal.window.agents.permission.places.precision.names.label = somente nomes

journal.window.agents.permission.places.summary = { $label } ({ $precision })

journal.window.agents.permission.presets.label = predefinições rápidas

journal.window.agents.permission.summary.audio = áudio

journal.window.agents.permission.summary.screen.with.screenshots = { $label } (com capturas de tela)

journal.window.agents.permission.summary.screenshots = capturas de tela

journal.window.agents.permission.summary.transcripts.with.audio = { $label } (com áudio)

journal.window.agents.permission.summary.with.tiles = { $read } · { $tiles }

journal.window.agents.permission.whole.journal.categories = { $categories }{ $slot1 }em todo o seu diário

journal.window.agents.section.heading.connect.an.agent = conectar um agente

journal.window.agents.section.heading.connect.it.again = conectar de novo

journal.window.agents.section.heading.earlier.agents = agentes anteriores

journal.window.agents.section.heading.its.activity = a atividade dele

journal.window.agents.section.heading.its.memories = as lembranças dele

journal.window.agents.section.heading.no.agents.connected.yet = nenhum agente conectado ainda

journal.window.agents.section.heading.nothing.matches.these.filters = nada corresponde a esses filtros.

journal.window.agents.section.heading.pause = pausar

journal.window.agents.section.heading.paused = em pausa

journal.window.agents.section.heading.suggestions = sugestões

journal.window.agents.section.heading.turn.off.agents.on.this.device = desativar os agentes no computador do seu diário?

journal.window.agents.section.heading.turn.off.agents.on.your.network = desativar os agentes na sua rede?

journal.window.agents.section.heading.turn.off.solstone.me = desativar o solstone.me?

journal.window.agents.section.heading.what = o quê

journal.window.agents.section.heading.what.happened = o que aconteceu

journal.window.agents.section.heading.what.it.asked = o que ele pediu

journal.window.agents.section.heading.what.it.has.asked.for = o que ele já pediu

journal.window.agents.section.heading.what.was.released = o que foi entregue

journal.window.agents.section.heading.your.agents = seus agentes

journal.window.agents.service.account.changed = o { $slot1 } vincula seu endereço a outra cópia deste diário, então o endereço continua desativado aqui. isso acontece quando um diário é restaurado ou configurado de novo. traga-o de volta para cá, e a outra cópia deixa de usá-lo.

journal.window.agents.service.address.not.ready = seu endereço { $slot1 } ainda não está pronto. seu diário continua tentando por conta própria.

journal.window.agents.service.address.refused = o { $slot1 } não conseguiu entender a solicitação deste diário. atualizar seu diário pode ajudar. seu diário continua tentando por conta própria.

journal.window.agents.service.bootstrap.failed = seu diário não conseguiu configurar o endereço { $slot1 } dele a partir do que guarda no computador dele. isso normalmente precisa de uma correção, não de mais tempo. o registro do seu diário indica a etapa que falhou: execute { $slot2 }.

journal.window.agents.service.certificate.wait = a cota atual da autoridade certificadora acabou. seu diário está na fila e vai tentar de novo por conta própria. nenhuma ação é necessária; você verá aqui quando estiver pronto.

journal.window.agents.service.not.accepted = o { $slot1 } não aceitou a solicitação deste diário. se você ainda não permitiu o { $slot1 } para este diário, desative o { $slot1 } e ative de novo para fazer isso. seu diário continua tentando por conta própria.

journal.window.agents.service.not.accepted.address.kept = o { $slot1 } não aceitou a solicitação deste diário. se você ainda não permitiu o { $slot1 } para este diário, desative o { $slot1 } e ative de novo para fazer isso. seu endereço é mantido, e seu diário continua tentando por conta própria.

journal.window.agents.service.offline = seu diário está offline no momento. seus agentes vão conseguir se conectar a ele quando voltar

journal.window.agents.service.retrying = o diário continua tentando por conta própria

journal.window.agents.service.services.unavailable = o computador do seu diário não conseguiu se conectar a { $slot1 }; ele vai tentar de novo quando o serviço reiniciar

journal.window.agents.service.subscription = o { $slot1 } ainda não está ativado. seu diário continua tentando por conta própria. conclua a ativação no portal de serviços.

journal.window.agents.service.subscription.address.kept = o { $slot1 } ainda não está ativado. seu endereço é mantido, e seu diário continua tentando por conta própria. conclua a ativação no portal de serviços.

journal.window.agents.service.update.required = o { $slot1 } precisa de uma versão mais recente do seu diário. atualize seu diário no computador em que ele é executado, e seu endereço será ativado sozinho.

journal.window.agents.status.coming.later = disponível mais tarde

journal.window.agents.status.couldnt.open = não foi possível abrir

journal.window.agents.status.needs.attention = precisa de atenção

journal.window.agents.status.needs.setup = precisa de configuração

journal.window.agents.status.next.check.at = próxima verificação: { $check_time }.

journal.window.agents.status.not.available = indisponível

journal.window.agents.status.not.on = ainda não ativado

journal.window.agents.status.not.on.variant2 = não ativado

journal.window.agents.status.not.running = não está em execução

journal.window.agents.status.not.set.up = não configurado

journal.window.agents.status.off = desativado

journal.window.agents.status.offline = offline

journal.window.agents.status.on = ativado

journal.window.agents.status.opening = abrindo

journal.window.agents.status.ready.here = pronto aqui

journal.window.agents.status.remote.lan.port = outra coisa no computador do seu diário está usando um dos endereços de rede dele.

journal.window.agents.status.remote.local.and.me = agentes no computador do seu diário, e em qualquer lugar pelo solstone.me, podem se conectar ao seu diário.

journal.window.agents.status.remote.local.down = agentes no computador do seu diário não conseguem se conectar ao seu diário no momento.

journal.window.agents.status.remote.local.me.offline = agentes no computador do seu diário podem se conectar ao seu diário. o solstone.me não está conseguindo se conectar a ele no momento.

journal.window.agents.status.remote.local.me.stopped = agentes no computador do seu diário podem se conectar ao seu diário. o solstone.me não está funcionando nele.

journal.window.agents.status.remote.local.only = agentes no computador do seu diário podem se conectar ao seu diário.

journal.window.agents.status.remote.local.port = outra coisa no computador do seu diário está usando o endereço dele para agentes.

journal.window.agents.status.reopening = reabrindo

journal.window.agents.status.setting.up = configurando

journal.window.agents.status.text.activity = atividade

journal.window.agents.status.text.activity.could.not.be.read = não foi possível ler a atividade

journal.window.agents.status.text.agents.could.not.open = não foi possível abrir os agentes.

journal.window.agents.status.text.an.earlier.agent = um agente anterior

journal.window.agents.status.text.checking = verificando…

journal.window.agents.status.text.couldn.t.finish.turning.on.solstone = não foi possível concluir a ativação do solstone.me. tente novamente.

journal.window.agents.status.text.couldn.t.start.turning.on.solstone = não foi possível iniciar a ativação do solstone.me. tente novamente.

journal.window.agents.status.text.enter.your.journal.s.address.first = primeiro informe o endereço do seu diário

journal.window.agents.status.text.nothing.was.released.the.request.was = nada foi entregue. a solicitação foi permitida, e nada no escopo correspondeu a ela.

journal.window.agents.status.text.off = desativado

journal.window.agents.status.text.off.until.your.journal.s.settings = desativado até as configurações do seu diário serem corrigidas

journal.window.agents.status.text.on = ativado

journal.window.agents.status.text.on.but.it.isn.t.working = ativado, mas não está funcionando

journal.window.agents.status.text.on.but.solstone.me.didn.t = ativado, mas o solstone.me não aceitou este diário

journal.window.agents.status.text.on.but.something.else.has.the = ativado, mas outra coisa está usando o endereço

journal.window.agents.status.text.on.but.this.device.isn.t = ativado, mas o computador do seu diário não está em uma rede que seu diário possa usar

journal.window.agents.status.text.on.but.your.journal.can.t = ativado, mas seu diário não consegue ler os endereços do computador dele

journal.window.agents.status.text.on.but.your.journal.couldn.t = ativado, mas seu diário não conseguiu abrir os endereços dele

journal.window.agents.status.text.on.but.your.journal.s.certificate = ativado, mas o certificado do seu diário não está pronto

journal.window.agents.status.text.on.certificate.renewal.overdue = ativado, renovação do certificado atrasada

journal.window.agents.status.text.on.here.but.solstone.me.isn = ativado aqui, mas o solstone.me não está ativado

journal.window.agents.status.text.on.not.reachable.right.now = ativado, não está acessível no momento

journal.window.agents.status.text.on.not.reaching.it.right.now = ativado, sem conexão com ele no momento

journal.window.agents.status.text.on.not.running.right.now = ativado, não está em execução no momento

journal.window.agents.status.text.on.reachable.from.anywhere = ativado, acessível de qualquer lugar

journal.window.agents.status.text.on.reopening.your.journal.s.addresses = ativado, reabrindo os endereços do seu diário

journal.window.agents.status.text.setting.up = configurando

journal.window.agents.status.text.solstone.me.isn.t.on.yet = o solstone.me ainda não está ativado. conclua a ativação no portal de serviços e depois ative-o aqui de novo.

journal.window.agents.status.text.solstone.me.isn.t.reachable.right = o solstone.me não está acessível no momento. seu diário continua tentando por conta própria.

journal.window.agents.status.text.solstone.me.isn.t.working.on = o solstone.me não está funcionando neste diário.

journal.window.agents.status.text.solstone.me.ties.your.address.to = o solstone.me vincula seu endereço a outra cópia deste diário, então o endereço continua desativado aqui.

journal.window.agents.status.text.that.change.did.not.finish = essa alteração não foi concluída

journal.window.agents.status.text.the.journal.did.not.return.its = o diário não retornou o estado dos agentes.

journal.window.agents.status.text.the.request.was.recorded.but.its = a solicitação foi registrada, mas o resultado não foi confirmado.

journal.window.agents.status.text.the.request.was.recorded.but.its.variant2 = a solicitação foi registrada, mas o resultado não foi confirmado. uma lembrança salva pode já estar armazenada.

journal.window.agents.status.text.turning.on = ativando

journal.window.agents.status.text.what.your.agents.asked.and.how = o que seus agentes pediram e como cada solicitação terminou. registrado no seu diário. o conteúdo entregue não é copiado para cá; cada entrada aponta para ele.

journal.window.agents.status.text.your.journal.can.t.read.its = seu diário não consegue ler as próprias configurações

journal.window.agents.status.turning.on = ativando

journal.window.agents.suggestions.agent.disabled = { $agent_name }{ $slot1 }é avisado de que as sugestões estão desativadas. as que já estão aguardando continuam aqui para você revisar.

journal.window.agents.suggestions.agent.enabled = { $agent_name }{ $slot1 }pode sugerir uma correção quando algo no seu diário estiver errado. nada muda até você aceitar.

journal.window.agents.suggestions.waiting.count = { $quantity ->
        [one] { $count } sugestão de { $agent_name } está aguardando
        [many] { $count } de sugestões de { $agent_name } estão aguardando
       *[other] { $count } sugestões de { $agent_name } estão aguardando
    }

journal.window.agents.tiles.disabled = { $agent_name } não consegue ler arquivos de tiles nem sugerir tiles por esta conexão. as sugestões anteriores continuam na página de tiles.

journal.window.agents.tiles.enabled = até você desativar isto, { $agent_name } pode ler os arquivos de qualquer tile, mas não consegue ler o que o tile salva. ele pode sugerir novos tiles, alterações nos próprios tiles e cópias de outros. só você pode adicionar, atualizar ou abrir tiles.

journal.window.agents.tiles.heading = tiles sugeridos

journal.window.agents.tiles.open.link = abrir tiles

journal.window.agents.tiles.permission.description = ler os arquivos de qualquer tile e sugerir novos tiles ou atualizações para você revisar na página de tiles. não consegue ler o que um tile salva, e só você pode adicionar ou atualizar tiles.

journal.window.agents.tiles.permission.heading = tiles

journal.window.agents.tiles.permission.label = ler e sugerir tiles

journal.window.agents.tiles.permission.summary = ler e sugerir tiles

journal.window.agents.tiles.permission.unreadable = não foi possível ler a permissão de tiles no momento. o acesso aos tiles fica desativado até seu diário conseguir lê-la de novo.

journal.window.agents.tiles.toggle.label = permitir sugestões de tiles

journal.window.agents.tiles.waiting.count = { $quantity ->
        [one] { $agent_name } sugeriu { $count } tile
        [many] { $agent_name } sugeriu { $count } de tiles
       *[other] { $agent_name } sugeriu { $count } tiles
    }

journal.window.agents.title.couldn.t.move.that.to.the = não foi possível mover isso para a lixeira

journal.window.agents.title.delete.this.memory = excluir esta lembrança?

journal.window.agents.title.erase.this.memory.now = apagar esta lembrança agora?

journal.window.agents.title.moved.to.the.trash = movida para a lixeira

journal.window.agents.title.your.journal.didn.t.answer = seu diário não respondeu

journal.window.agents.trash.copy.agent.read.anything.an.agent.already.read.stays = tudo o que um agente já leu continua com ele.

journal.window.agents.trash.copy.back.back = voltar

journal.window.agents.trash.copy.cancel.cancel = cancelar

journal.window.agents.trash.copy.erase.now.erase.now = apagar agora

journal.window.agents.trash.copy.move.to.trash.move.to.trash = mover para a lixeira

journal.window.agents.trash.copy.open.trash.open.trash = abrir a lixeira

journal.window.agents.trash.copy.reach.it.leaves.your.journal.now.and = ela sai do seu diário agora e não pode ser recuperada.

journal.window.agents.trash.copy.reach.it.leaves.your.journal.now.and.variant2 = ela sai do seu diário agora e fica na lixeira; depois é apagada. você pode recuperá-la até lá.

journal.window.agents.trash.copy.recover.recover = recuperar

journal.window.agents.trash.copy.stays.summaries.made.from.it.elsewhere.in = os resumos criados a partir dela em outras partes do seu diário não são apagados e ainda podem mencioná-la.

journal.window.agents.trash.copy.stays.summaries.made.from.it.elsewhere.in.variant2 = os resumos feitos a partir dela em outras partes do seu diário continuam onde estão e ainda podem mencioná-la.

journal.window.agents.visible.text.a.code.is.already.open.but = já há um código aberto, mas os códigos são mostrados uma única vez. crie um novo e depois conecte de novo a partir do seu agente.

journal.window.agents.visible.text.a.domain.or.subdomain.whose.dns = um domínio ou subdomínio cujo DNS permita adicionar um registro A e um registro CAA

journal.window.agents.visible.text.a.key.you.created.doesn.t = uma chave criada por você não funciona nesses endereços, então não dê uma a um agente na sua rede.

journal.window.agents.visible.text.a.linux.server.on.the.internet = um servidor Linux na internet com um endereço IPv4 público, uma conta SSH com permissões de administrador e a porta 443 aberta. qualquer provedor serve.

journal.window.agents.visible.text.a.record.points.at.your.server = o registro A aponta para o seu servidor

journal.window.agents.visible.text.a.tunnel.that.ends.https.can = um túnel que encerra o HTTPS pode ler o tráfego do seu agente e reutilizar a credencial dele para se conectar ao seu diário.

journal.window.agents.visible.text.access = acesso

journal.window.agents.visible.text.add = Adicionar

journal.window.agents.visible.text.add.these.two.records.for = adicione estes dois registros para

journal.window.agents.visible.text.address = endereço

journal.window.agents.visible.text.agents.connected.through.solstone.me.can = os agentes conectados pelo solstone.me não conseguem se conectar ao seu diário enquanto ele está desativado. o endereço e seus agentes são mantidos: reativar usa o mesmo endereço, sem um novo certificado enquanto o atual ainda for válido.

journal.window.agents.visible.text.agents.connected.through.solstone.me.stop = os agentes conectados pelo solstone.me deixam de se conectar ao seu diário na próxima solicitação deles.

journal.window.agents.visible.text.agents.on.other.devices.on.your = agentes em outros dispositivos no seu Wi-Fi ou VPN podem usar estes endereços. use o que estiver na mesma rede desse dispositivo. um agente não lê nada até você conectá-lo com um código de pareamento e escolher o que ele pode ver.

journal.window.agents.visible.text.agents.on.the.same.device.as = agentes no mesmo dispositivo do seu diário

journal.window.agents.visible.text.agents.on.this.device.can.t = os agentes no computador do seu diário não conseguem se conectar ao seu diário. os que você conectou são mantidos, com o que cada um pode ver, para quando você reativar isso.

journal.window.agents.visible.text.agents.on.this.device.stop.reaching = os agentes no computador do seu diário deixam de se conectar ao seu diário em poucos segundos.

journal.window.agents.visible.text.agents.on.your.network = agentes na sua rede

journal.window.agents.visible.text.agents.you.connected.on.your.network = os agentes que você conectou na sua rede deixam de se conectar ao seu diário em poucos segundos.

journal.window.agents.visible.text.an.agent.anywhere.test.this.route = um agente em qualquer lugar · teste esta rota a partir da rede do agente

journal.window.agents.visible.text.an.agent.anywhere.through.solstone.me = um agente em qualquer lugar, pelo solstone.me

journal.window.agents.visible.text.an.agent.on.another.device.on = um agente em outro dispositivo no seu Wi-Fi ou VPN · use o endereço na mesma rede desse dispositivo

journal.window.agents.visible.text.an.agent.that.uses.it.reaches = um agente que o usar vai se conectar ao que estiver lá, não ao seu diário. pode ser um diário em outra conta no computador do seu diário, ou um programa se passando pelo seu diário.

journal.window.agents.visible.text.and = e

journal.window.agents.visible.text.any.device.on.a.network.this = qualquer dispositivo na mesma rede do computador do seu diário pode se conectar a eles, inclusive outras pessoas no Wi-Fi de um café ou hotel, ou outros clientes de um serviço de VPN, mas não a internet em geral.

journal.window.agents.visible.text.both.records.found = os dois registros encontrados

journal.window.agents.visible.text.can.suggest.corrections = pode sugerir correções

journal.window.agents.visible.text.certificates.are.rationed.each.week.and = os certificados são limitados a cada semana, e os desta semana acabaram. seu diário tenta de novo por conta própria.

journal.window.agents.visible.text.check.the.address.starts.with = verifique se o endereço começa com

journal.window.agents.visible.text.connect.one.to.let.it.search = conecte um para que ele pesquise e leia seu diário, dentro do que você escolher.

journal.window.agents.visible.text.copied = copiado

journal.window.agents.visible.text.didn.t.expect.that.page.close = não esperava essa página? feche-a. nada se conecta até você informar o código.

journal.window.agents.visible.text.download.your.journal.s.public.lan = baixe aqui o certificado público da CA de LAN do seu diário e depois mova esse arquivo para o computador que executa seu agente. antes de confiar nele lá, compare a impressão digital SHA-256 dele com esta:

journal.window.agents.visible.text.eight.random.characters.with.nothing.of = oito caracteres aleatórios, sem nada seu neles. como o endereço recebe um certificado de verdade, ele é gravado em logs públicos de certificados. esse registro é permanente: continua lá mesmo que você desative o solstone.me, e mostra que um endereço existiu, não de quem era.

journal.window.agents.visible.text.every.connected.agent.can.save.and = todo agente pode salvar e encontrar de novo as próprias notas, seja qual for a sua escolha aqui.

journal.window.agents.visible.text.facets = facetas

journal.window.agents.visible.text.finish.turning.it.on.in.the = conclua a ativação no portal de serviços, e seu diário percebe por conta própria.

journal.window.agents.visible.text.from.the.device.running.your.journal = a partir do dispositivo que executa seu diário

journal.window.agents.visible.text.how.your.agents.reach.your.journal = como seus agentes se conectam ao seu diário

journal.window.agents.visible.text.if.another.device.can.t.reach = se outro dispositivo não conseguir se conectar a eles, verifique se o firewall no computador do seu diário está bloqueando conexões de entrada.

journal.window.agents.visible.text.if.the.device.running.your.journal = se o dispositivo que executa seu diário puder executar o OpenSSH junto com ele, encaminhe a porta TCP 443 de um servidor público que você controla para este endereço, mantendo intactos os bytes criptografados.

journal.window.agents.visible.text.if.you.haven.t.allowed.solstone = se você ainda não permitiu o solstone.me para este diário, desative e ative de novo para fazer isso. seu diário continua tentando por conta própria, mais ou menos a cada cinco minutos.

journal.window.agents.visible.text.if.your.dns.host.s.form = se o formulário do seu provedor de DNS tiver campos separados, use flags 0, tag issue e, como valor, o texto entre as aspas. se ele oferecer proxy ou CDN para este nome, desative. o registro CAA permite que somente seu diário obtenha um certificado para este nome exato, mas quem puder alterar o DNS do seu domínio ainda pode obter um que o cubra.

journal.window.agents.visible.text.in.your.agent.add.your.journal = no seu agente, adicione o endereço do seu diário e comece a conectar.

journal.window.agents.visible.text.it.can.t.read.your.journal = ele não consegue mais ler seu diário. a atividade dele continua no seu diário.

journal.window.agents.visible.text.it.hasn.t.tried.to.reach = ele não tentou mais se conectar ao seu diário desde então.

journal.window.agents.visible.text.it.may.see = ele pode ver

journal.window.agents.visible.text.it.prints.ready.when.it.s = ele mostra "ready" quando termina.

journal.window.agents.visible.text.it.stays.connected.with.its.memories = ele continua conectado, com as lembranças dele e o que pode ver, mas não consegue ler seu diário nem usar as lembranças dele até você retomá-lo.

journal.window.agents.visible.text.it.works.once.and.expires.after = funciona uma única vez e expira depois de 10 minutos.

journal.window.agents.visible.text.loading.agents = carregando agentes…

journal.window.agents.visible.text.local.address = endereço local

journal.window.agents.visible.text.local.socket = socket local

journal.window.agents.visible.text.make.a.pairing.code.first.your = crie um código de pareamento primeiro. seu diário só deixa um agente começar a se conectar enquanto houver um código aberto.

journal.window.agents.visible.text.none.of.the.ways.an.agent = nenhum dos caminhos para um agente se conectar ao seu diário está pronto no momento.

journal.window.agents.visible.text.on.a.public.server.you.control = em um servidor público que você controla, encaminhe a porta TCP 443 pelo OpenSSH para este socket no dispositivo que executa seu diário, mantendo intactos os bytes criptografados. o processo SSH precisa ser executado com a mesma conta do seu diário.

journal.window.agents.visible.text.on.your.server.paste.this.as = no seu servidor, cole isto como administrador para desfazer a configuração:

journal.window.agents.visible.text.on.your.server.paste.this.as.variant2 = no seu servidor, cole isto como administrador. isto adiciona uma conta que só pode repassar as conexões do seu diário e permite que programas no servidor usem a porta 443 e acima sem permissões de administrador.

journal.window.agents.visible.text.only.an.agent.on.the.device = somente um agente no dispositivo que executa seu diário pode usar este endereço. ele não lê nada até você conectá-lo com um código de pareamento e escolher o que ele pode ver.

journal.window.agents.visible.text.only.on.the.device.running.your = somente no dispositivo que executa seu diário

journal.window.agents.visible.text.paused = em pausa

journal.window.agents.visible.text.pick.where.the.agent.is.first = primeiro escolha onde está o agente. o código de pareamento só funciona para o local que você escolher.

journal.window.agents.visible.text.ready = pronto

journal.window.agents.visible.text.socket = socket

journal.window.agents.visible.text.something.else.is.using.this.address = outra coisa está usando este endereço.

journal.window.agents.visible.text.that.memory.isn.t.in.your = essa lembrança não está mais no seu diário.

journal.window.agents.visible.text.the.address.and.your.agents.are = o endereço e seus agentes são mantidos: reativar usa o mesmo endereço, sem um novo certificado enquanto o atual ainda for válido. o registro público do certificado continua existindo de qualquer forma.

journal.window.agents.visible.text.the.address.is.eight.random.characters = o endereço são oito caracteres aleatórios, sem nada seu neles. como ele recebe um certificado de verdade, é gravado em logs públicos de certificados. esse registro é permanente, e mostra que um endereço existiu, não de quem era.

journal.window.agents.visible.text.the.address.s.certificate.is.past = o certificado do endereço passou da janela de renovação, e a renovação ainda não foi concluída. seu diário continua tentando por conta própria. se o certificado expirar antes, os agentes vão ver um aviso do lado deles.

journal.window.agents.visible.text.the.browser.on.that.device.opens = o navegador desse dispositivo abre a página do seu diário. ele pode mostrar um aviso sobre o certificado, a menos que você já confie na CA de LAN do seu diário nele.

journal.window.agents.visible.text.the.device.running.your.journal.on = seu diário em execução e online quando seus agentes se conectarem

journal.window.agents.visible.text.the.last.code.was.entered.wrong = o último código foi digitado errado vezes demais, então não funciona mais.

journal.window.agents.visible.text.the.ones.you.connected.are.kept = os que você conectou são mantidos, com o que cada um pode ver, para quando você reativar isso. a atividade deles continua no seu diário.

journal.window.agents.visible.text.the.open.code.no.longer.works = o código aberto não funciona mais. crie um novo para este agente.

journal.window.agents.visible.text.the.part.of.your.journal.that = a parte do seu diário que atende os agentes não está em execução, então estes endereços estão fechados.

journal.window.agents.visible.text.the.part.of.your.journal.that.variant2 = a parte do seu diário que atende os agentes não está em execução, então os agentes no computador do seu diário não conseguem se conectar a ele.

journal.window.agents.visible.text.the.relay.sol.pbc.runs.sees = o retransmissor operado por { $slot1 } vê os endereços de rede de cada ponta, quando eles se conectam e quanto passa. uma regra publicada para o seu endereço permite que somente seu diário obtenha o certificado dele, não o retransmissor. quem controlar o nome solstone.me (hoje, { $slot2 } e Cloudflare) poderia alterar essa regra, obter um certificado próprio e ler o que seus agentes leem. { $slot3 } não faz isso. um certificado novo normalmente apareceria nos logs públicos de certificados. uma credencial vista dessa forma permitiria que alguém se conectasse ao seu diário até você desconectar o agente; no caso de uma chave criada por você, até você revogá-la.

journal.window.agents.visible.text.the.server.s.openssh.must.let = o OpenSSH do servidor precisa permitir que este encaminhamento escute publicamente na porta 443: defina GatewayPorts como yes e use uma conta que possa escutar nessa porta.

journal.window.agents.visible.text.these.addresses.can.change.when.this = estes endereços podem mudar quando o computador do seu diário entrar em uma rede de novo. se um mudar, informe o novo ao seu agente. talvez seja preciso conectá-lo de novo com um novo código de pareamento.

journal.window.agents.visible.text.this.address.goes.into.public.certificate = este endereço entra para sempre nos logs públicos de certificados.

journal.window.agents.visible.text.this.code.is.no.longer.open = este código não está mais aberto. se você o informou, conclua na página do seu diário no navegador.

journal.window.agents.visible.text.this.device.has.no.local.network = o computador do seu diário não tem, no momento, um endereço de rede local ou VPN que seu diário possa usar. seu diário usa apenas endereços de rede local e de VPN, não endereços públicos nem um cabo ligado direto entre dois dispositivos. ele abre os endereços por conta própria quando esse computador entra em uma rede que possa usar.

journal.window.agents.visible.text.this.device.isn.t.reaching.solstone = o computador do seu diário não está conseguindo se conectar ao solstone.me no momento, então os agentes não conseguem se conectar ao seu diário por ele. seu diário continua tentando por conta própria.

journal.window.agents.visible.text.this.isn.t.available.in.this = isto ainda não está disponível nesta versão do seu diário.

journal.window.agents.visible.text.this.isn.t.available.on.windows = isto ainda não está disponível no windows.

journal.window.agents.visible.text.turn.it.on = ativar

journal.window.agents.visible.text.turn.this.on.for.agents.on = ative isto para agentes em outros dispositivos no seu Wi-Fi ou VPN, como o Tailscale. enquanto estiver ativado, qualquer dispositivo na mesma rede do computador do seu diário pode se conectar aos endereços dele, inclusive no Wi-Fi de um café ou hotel. um agente não lê nada até você conectá-lo com um código de pareamento e escolher o que ele pode ver.

journal.window.agents.visible.text.two.records.at.your.dns.host = dois registros no seu provedor de DNS

journal.window.agents.visible.text.until.it.can.these.addresses.stay = até conseguir, estes endereços continuam fechados. seus agentes conectados e o que cada um pode ver não mudam.

journal.window.agents.visible.text.until.it.can.this.stays.as = até conseguir, isto continua como estava, e no momento os agentes no computador do seu diário não conseguem se conectar ao seu diário. seus agentes conectados e o que cada um pode ver não mudam.

journal.window.agents.visible.text.until.this.clears.don.t.enter = até isso se resolver, não digite um código de pareamento em uma página aberta por este endereço e feche qualquer uma que esteja aberta.

journal.window.agents.visible.text.waiting.for.you.to.approve.solstone = aguardando você aprovar o solstone.me no portal de serviços. a solicitação fica aberta por cerca de quinze minutos.

journal.window.agents.visible.text.waiting.for.your.agent.this.updates = aguardando seu agente. isto é atualizado quando ele se conectar.

journal.window.agents.visible.text.what.you.need = o que você precisa

journal.window.agents.visible.text.what.your.agents.asked.and.what = o que seus agentes pediram e o que receberam. registrado no seu diário.

journal.window.agents.visible.text.when.it.s.on.agents.use = quando está ativado, os agentes usam um destes endereços:

journal.window.agents.visible.text.where.is.this.agent = onde está este agente?

journal.window.agents.visible.text.whichever.way.an.agent.uses.it = um agente lê apenas o que você permite que ele veja.

journal.window.agents.visible.text.you.approve.it.in.the.services = você aprova no portal de serviços, e depois ele é ativado aqui.

journal.window.agents.visible.text.you.can.leave.this.page.while = você pode sair desta página enquanto seu diário continuar em execução. seu diário se reconecta ao seu servidor depois de uma alteração de rede.

journal.window.agents.visible.text.your.browser.opens.your.journal.s = seu navegador abre a página do seu diário.

journal.window.agents.visible.text.your.browser.shows.it.in.the = seu navegador a mostra nos detalhes do certificado.

journal.window.agents.visible.text.your.journal.can.t.read.or = seu diário não consegue ler nem criar o certificado destes endereços, então não os abriu. ele continua tentando por conta própria.

journal.window.agents.visible.text.your.journal.can.t.read.this = seu diário não consegue ler os endereços de rede do computador dele no momento, então não abriu nenhum. ele continua tentando por conta própria.

journal.window.agents.visible.text.your.journal.couldn.t.open.its = seu diário não conseguiu abrir os endereços dele na sua rede. ele continua tentando por conta própria.

journal.window.agents.visible.text.your.journal.couldn.t.read.its = seu diário não conseguiu ler as lembranças dele.

journal.window.agents.visible.text.your.journal.couldn.t.read.these = seu diário não conseguiu ler estas lembranças.

journal.window.agents.visible.text.your.journal.does.this.itself.you = seu diário faz isso sozinho. você pode sair desta página.

journal.window.agents.visible.text.your.journal.is.asking.solstone.me = seu diário está pedindo o seu endereço ao solstone.me agora.

journal.window.agents.visible.text.your.journal.is.reopening.its.addresses = seu diário está reabrindo os endereços dele na sua rede.

journal.window.agents.visible.text.your.journal.lost.its.certificate.registration = seu diário perdeu o registro do certificado. substitua-o e depois atualize o registro CAA com a nova linha abaixo.

journal.window.agents.visible.text.your.journal.records.each.request.you = seu diário registra cada solicitação. você pode alterar o que ele pode ver ou desconectá-lo quando quiser.

journal.window.agents.visible.text.your.journal.s.address = o endereço do seu diário

journal.window.agents.visible.text.your.journal.s.certificate.for.these = o certificado do seu diário para estes endereços tem esta impressão digital SHA-256:

journal.window.agents.visible.text.your.journal.s.settings.file.has = o arquivo de configurações do seu diário tem para isso um valor que ele não entende, então mantém isto desativado. ativar isto substitui esse valor.

journal.window.agents.visible.text.your.journal.s.settings.file.has.variant2 = o arquivo de configurações do seu diário tem para isso um valor que ele não entende, então não deixa os agentes no computador do seu diário entrarem. ativar isto substitui esse valor.

journal.window.agents.visible.text.your.server = seu servidor

journal.window.agents.visible.text.your.solstone.me.address.stays.yours = seu endereço solstone.me continua sendo seu de qualquer forma. desativá-lo aqui não altera nada no portal de serviços. gerencie-o lá e, se você voltar, o endereço é o mesmo.

journal.window.agents.visible.text.your.whole.journal.includes.everything.now = todo o seu diário inclui tudo o que existe agora e o que for adicionado depois, inclusive facetas que você criar depois. as facetas escolhidas crescem junto com o conteúdo delas; facetas que você criar depois não são incluídas.

journal.window.agents.window.explanation.a.key.you.created.anyone.holding = uma chave criada por você. quem a tiver pode ler o que ela pode ver até você pausá-la ou revogá-la.

journal.window.agents.window.explanation.a.newer.code.was.made.so = um código mais novo foi criado, então este não funciona mais. crie um novo aqui e depois conecte de novo a partir do seu agente.

journal.window.agents.window.explanation.add.the.address.where.your.agent = adicione o endereço onde seu agente pedir um servidor MCP e depois peça que ele se conecte. se ele já tiver o endereço, peça que se conecte de novo.

journal.window.agents.window.explanation.agents.anywhere.like.claude.on.the = agentes em qualquer lugar, como o ChatGPT e o Claude, se conectam ao seu diário no endereço próprio dele, por um retransmissor que { $slot1 } opera para você.

journal.window.agents.window.explanation.agents.anywhere.reach.your.journal.at = agentes em qualquer lugar se conectam ao seu diário em um endereço num domínio seu.

journal.window.agents.window.explanation.agents.can.reach.your.journal.through = os agentes podem se conectar ao seu diário pelo solstone.me.

journal.window.agents.window.explanation.agents.on.this.device.and.anywhere = agentes no computador do seu diário, e em qualquer lugar pelo solstone.me, podem se conectar ao seu diário.

journal.window.agents.window.explanation.agents.on.this.device.can.reach = agentes no computador do seu diário podem se conectar ao seu diário.

journal.window.agents.window.explanation.agents.on.this.device.can.reach.variant2 = agentes no computador do seu diário podem se conectar ao seu diário. o solstone.me não está funcionando nele.

journal.window.agents.window.explanation.agents.on.this.device.can.reach.variant3 = agentes no computador do seu diário podem se conectar ao seu diário. o solstone.me não está conseguindo se conectar a ele no momento.

journal.window.agents.window.explanation.agents.on.this.device.can.t = agentes no computador do seu diário não conseguem se conectar ao seu diário no momento.

journal.window.agents.window.explanation.agents.on.your.network.can.reach = agentes na sua rede podem se conectar ao seu diário.

journal.window.agents.window.explanation.anywhere.at.your.own.domain = em qualquer lugar, no seu próprio domínio

journal.window.agents.window.explanation.by.default.agents.on.this.device = por padrão, os agentes no computador do seu diário se conectam ao seu diário diretamente. agentes no seu Wi-Fi ou VPN também podem, depois que você ativar isso.

journal.window.agents.window.explanation.checking.your.address.from.the.outside = verificando seu endereço de fora

journal.window.agents.window.explanation.choose.what.the.agent.may.see = escolha o que o agente pode ver, informe o código nessa página e conecte.

journal.window.agents.window.explanation.clear.the.socket.problem = resolva o problema do socket

journal.window.agents.window.explanation.connect.an.agent.again = conectar um agente de novo

journal.window.agents.window.explanation.connected.to.your.server = conectado ao seu servidor

journal.window.agents.window.explanation.connecting.to.the.relay = conectando ao retransmissor

journal.window.agents.window.explanation.delete.the.a.record.at.your = exclua primeiro o registro A no seu provedor de DNS, depois o registro CAA, ou os dois juntos. não deixe o registro A apontando para um servidor que você não tem mais.

journal.window.agents.window.explanation.getting.a.certificate.for.it.its = obtendo um certificado para ele (menos de um minuto)

journal.window.agents.window.explanation.getting.the.certificate.its.key.never = obtendo o certificado

journal.window.agents.window.explanation.getting.your.journal.its.address = obtendo o endereço do seu diário

journal.window.agents.window.explanation.in.claude.add.the.address.as = no Claude, adicione o endereço como um conector personalizado e depois conecte-o.

journal.window.agents.window.explanation.in.claude.if.solstone.is.in = no Claude, escolha solstone no diretório de conectores e conecte. se não aparecer lá, adicione o endereço como um conector personalizado e depois conecte-o.

journal.window.agents.window.explanation.neither.way.is.on.right.now = nenhum dos dois caminhos está ativado no momento.

journal.window.agents.window.explanation.none.of.its.memories.are.left = nenhuma lembrança dele resta no seu diário.

journal.window.agents.window.explanation.nothing.until.you.choose = nada até você escolher

journal.window.agents.window.explanation.on.another.device.on.your.wifi = em outro dispositivo no seu Wi-Fi ou VPN

journal.window.agents.window.explanation.on.bringing.your.address.back = ativado, trazendo seu endereço de volta

journal.window.agents.window.explanation.on.the.device.running.your.journal = no dispositivo que executa seu diário

journal.window.agents.window.explanation.on.waiting.for.you = ativado, aguardando você

journal.window.agents.window.explanation.operated.by.sol.pbc = operado por { $slot1 }

journal.window.agents.window.explanation.paired.in.your.browser.it.can = pareado no seu navegador. ele pode ler o que pode ver até você pausá-lo ou desconectá-lo. se ficar 30 dias sem usar seu diário, ele entra em pausa até você retomá-lo.

journal.window.agents.window.explanation.paused.after.days.unused = em pausa após 30 dias sem uso

journal.window.agents.window.explanation.sol.pbc.is.never.in.the = { $slot1 } nunca está no caminho

journal.window.agents.window.explanation.something.else.is.using.it = outra coisa está usando

journal.window.agents.window.explanation.something.else.on.this.device.is = outra coisa no computador do seu diário está usando o endereço do seu diário para agentes.

journal.window.agents.window.explanation.something.else.on.this.device.is.variant2 = outra coisa no computador do seu diário está usando um dos endereços do seu diário para agentes na sua rede.

journal.window.agents.window.explanation.the.device.running.your.journal = o dispositivo que executa seu diário

journal.window.agents.window.explanation.the.local.address.is.in.use = o endereço local está em uso ou reservado. libere-o antes de tentar de novo.

journal.window.agents.window.explanation.this.code.expired.before.an.agent = este código expirou antes que um agente o usasse. crie um novo e depois conecte de novo a partir do seu agente.

journal.window.agents.window.explanation.this.code.was.entered.wrong.too = este código foi digitado errado vezes demais, então não funciona mais. crie um novo e depois conecte de novo a partir do seu agente.

journal.window.agents.window.explanation.this.isn.t.available.in.this = isto ainda não está disponível nesta versão do seu diário.

journal.window.agents.window.explanation.this.isn.t.available.on.windows = isto ainda não está disponível no windows.

journal.window.agents.window.explanation.this.memory.couldn.t.be.read = não foi possível ler esta lembrança.

journal.window.agents.window.explanation.turn.off.agents.on.this.device = desativar os agentes no computador do seu diário

journal.window.agents.window.explanation.use.this.address.only.for.an = use este endereço somente para um agente no dispositivo que executa seu diário. para um agente em outro dispositivo, ative os agentes na sua rede e use um endereço de rede.

journal.window.agents.window.explanation.your.journal.couldn.t.read.all = seu diário não conseguiu ler todas. as outras estão abaixo.

journal.window.agents.window.explanation.your.journal.couldn.t.read.these = seu diário não conseguiu ler estas lembranças.

journal.window.agents.window.explanation.your.journal.holds.its.own.private = seu diário guarda a própria chave privada. o retransmissor repassa bytes criptografados que não consegue ler. { $slot1 } vê que houve uma conexão criptografada.

journal.window.agents.window.explanation.your.journal.s.addresses.on.your = os endereços do seu diário na sua rede não estão abertos no momento.

journal.window.agents.window.explanation.your.server.s.public.ipv4.address = endereço IPv4 público do seu servidor

journal.window.agents.window.state.text.already.stored = já armazenada

journal.window.agents.window.state.text.an.earlier.agent = um agente anterior

journal.window.agents.window.state.text.another.address = outro endereço

journal.window.agents.window.state.text.another.agent = outro agente

journal.window.agents.window.state.text.anywhere.through.solstone.me = em qualquer lugar pelo solstone.me

journal.window.agents.window.state.text.both.records.found = os dois registros encontrados

journal.window.agents.window.state.text.change.address = alterar endereço

journal.window.agents.window.state.text.closed.here = fechado aqui

journal.window.agents.window.state.text.couldn.t.complete = não foi possível concluir

journal.window.agents.window.state.text.disconnect.agent = desconectar agente

journal.window.agents.window.state.text.listening.here = escutando aqui

journal.window.agents.window.state.text.no.address.yet = ainda sem endereço

journal.window.agents.window.state.text.not.checked.yet = ainda não verificado

journal.window.agents.window.state.text.not.ready.yet = ainda não está pronto

journal.window.agents.window.state.text.nothing.matched = nada correspondeu

journal.window.agents.window.state.text.original.deleted = original excluído

journal.window.agents.window.state.text.paused.by.you = você pausou

journal.window.agents.window.state.text.remove.address = remover endereço

journal.window.agents.window.state.text.replace.registration = substituir registro

journal.window.agents.window.state.text.revoke.key = revogar chave

journal.window.agents.window.state.text.save.name = salvar nome

journal.window.agents.window.state.text.unknown.ending = desfecho desconhecido

journal.window.agents.window.state.text.your.server = seu servidor

journal.window.backup.age.backup.failed.clock = a tentativa de backup falhou · { $recorded_at }

journal.window.backup.age.backup.failed.day = { $quantity ->
        [one] a tentativa de backup falhou há { $count } dia
        [many] a tentativa de backup falhou há { $count } de dias
       *[other] a tentativa de backup falhou há { $count } dias
    }

journal.window.backup.age.backup.failed.hour = { $quantity ->
        [one] a tentativa de backup falhou há { $count } hora
        [many] a tentativa de backup falhou há { $count } de horas
       *[other] a tentativa de backup falhou há { $count } horas
    }

journal.window.backup.age.backup.failed.minute = { $quantity ->
        [one] a tentativa de backup falhou há { $count } minuto
        [many] a tentativa de backup falhou há { $count } de minutos
       *[other] a tentativa de backup falhou há { $count } minutos
    }

journal.window.backup.age.backup.failed.month = { $quantity ->
        [one] a tentativa de backup falhou há { $count } mês
        [many] a tentativa de backup falhou há { $count } de meses
       *[other] a tentativa de backup falhou há { $count } meses
    }

journal.window.backup.age.backup.failed.second = { $quantity ->
        [one] a tentativa de backup falhou há { $count } segundo
        [many] a tentativa de backup falhou há { $count } de segundos
       *[other] a tentativa de backup falhou há { $count } segundos
    }

journal.window.backup.age.backup.failed.week = { $quantity ->
        [one] a tentativa de backup falhou há { $count } semana
        [many] a tentativa de backup falhou há { $count } de semanas
       *[other] a tentativa de backup falhou há { $count } semanas
    }

journal.window.backup.age.elapsed.clock = { $recorded_at }

journal.window.backup.age.elapsed.day = { $quantity ->
        [one] há { $count } dia
        [many] há { $count } de dias
       *[other] há { $count } dias
    }

journal.window.backup.age.elapsed.hour = { $quantity ->
        [one] há { $count } hora
        [many] há { $count } de horas
       *[other] há { $count } horas
    }

journal.window.backup.age.elapsed.minute = { $quantity ->
        [one] há { $count } minuto
        [many] há { $count } de minutos
       *[other] há { $count } minutos
    }

journal.window.backup.age.elapsed.month = { $quantity ->
        [one] há { $count } mês
        [many] há { $count } de meses
       *[other] há { $count } meses
    }

journal.window.backup.age.elapsed.second = { $quantity ->
        [one] há { $count } segundo
        [many] há { $count } de segundos
       *[other] há { $count } segundos
    }

journal.window.backup.age.elapsed.week = { $quantity ->
        [one] há { $count } semana
        [many] há { $count } de semanas
       *[other] há { $count } semanas
    }

journal.window.backup.capacity.gb = { $amount } { $unit }

journal.window.backup.capacity.gib = { $amount } { $unit }

journal.window.backup.capacity.mb = { $amount } { $unit }

journal.window.backup.capacity.mib = { $amount } { $unit }

journal.window.backup.consent.destination.backup.only.days = { $days_quantity ->
        [one] { $days } dia do seu diário ({ $backup_size }) existe somente nesse backup.
        [many] { $days } de dias do seu diário ({ $backup_size }) existem somente nesse backup.
       *[other] { $days } dias do seu diário ({ $backup_size }) existem somente nesse backup.
    }

journal.window.backup.consent.teardown.backup.only.days = { $days_quantity ->
        [one] seu backup guarda a única cópia de { $days } dia ({ $backup_size }) de originais mais antigos, então seu diário ainda não vai excluí-lo. restaure-os primeiro e depois volte para desativar e excluir seu backup.
        [many] seu backup guarda a única cópia de { $days } de dias ({ $backup_size }) de originais mais antigos, então seu diário ainda não vai excluí-lo. restaure-os primeiro e depois volte para desativar e excluir seu backup.
       *[other] seu backup guarda a única cópia de { $days } dias ({ $backup_size }) de originais mais antigos, então seu diário ainda não vai excluí-lo. restaure-os primeiro e depois volte para desativar e excluir seu backup.
    }

journal.window.backup.consent.teardown.hosted.backup.only.days = { $days_quantity ->
        [one] seu backup guarda a única cópia de { $days } dia ({ $backup_size }) de originais mais antigos, então seu diário ainda não vai excluí-lo. restaure-os primeiro e depois volte para desativar e excluir seu backup. excluir este backup aqui não altera nada no portal de serviços.
        [many] seu backup guarda a única cópia de { $days } de dias ({ $backup_size }) de originais mais antigos, então seu diário ainda não vai excluí-lo. restaure-os primeiro e depois volte para desativar e excluir seu backup. excluir este backup aqui não altera nada no portal de serviços.
       *[other] seu backup guarda a única cópia de { $days } dias ({ $backup_size }) de originais mais antigos, então seu diário ainda não vai excluí-lo. restaure-os primeiro e depois volte para desativar e excluir seu backup. excluir este backup aqui não altera nada no portal de serviços.
    }

journal.window.backup.copy.action.labels.backup.now = fazer backup agora

journal.window.backup.copy.action.labels.cancel = cancelar

journal.window.backup.copy.action.labels.change.destination = alterar destino

journal.window.backup.copy.action.labels.check.cleanup = verificar de novo

journal.window.backup.copy.action.labels.cleanup.blocked = não foi possível confirmar que uma tarefa do diário parou. essa tarefa precisa parar antes que as ações de backup possam continuar.

journal.window.backup.copy.action.labels.cleanup.checking = verificando a disponibilidade do backup

journal.window.backup.copy.action.labels.cleanup.contended = tente verificar de novo em instantes.

journal.window.backup.copy.action.labels.cleanup.waiting = as ações de backup estão aguardando

journal.window.backup.copy.action.labels.confirm.rotated.key = confirmar nova chave

journal.window.backup.copy.action.labels.enable = ativar o backup

journal.window.backup.copy.action.labels.finish.cleanup = concluir a parada do backup

journal.window.backup.copy.action.labels.finish.task = concluir a parada da tarefa

journal.window.backup.copy.action.labels.finishing.cleanup = parando o backup…

journal.window.backup.copy.action.labels.finishing.task = parando a tarefa…

journal.window.backup.copy.action.labels.pause = pausar backup

journal.window.backup.copy.action.labels.resume = retomar backup

journal.window.backup.copy.action.labels.rotate.key = substituir a chave de recuperação

journal.window.backup.copy.action.labels.save.destination = salvar destino

journal.window.backup.copy.action.labels.save.retention = salvar estes números

journal.window.backup.copy.action.labels.start = começar

journal.window.backup.copy.action.labels.teardown = desativar e excluir o backup

journal.window.backup.copy.action.labels.try.again = tentar novamente

journal.window.backup.copy.action.labels.understand = entendo

journal.window.backup.copy.action.labels.view.key = ver a chave de recuperação

journal.window.backup.copy.brand.lock = seu diário continua sempre privado, e só seu.

journal.window.backup.copy.confirm.escape = ver a chave de novo

journal.window.backup.copy.confirm.prompt = digite a chave de recuperação que você acabou de anotar.

journal.window.backup.copy.destination.edit.checking = verificando o destino…

journal.window.backup.copy.destination.edit.confirm.action = usar o novo destino

journal.window.backup.copy.destination.edit.confirm.days.unavailable = não é possível verificar agora quantos dias do seu diário existem somente nesse backup.

journal.window.backup.copy.destination.edit.confirm.lead = seu backup atual continua onde está, intocado. depois que você mudar, seu diário não vai fazer backup nele nem restaurar a partir dele.

journal.window.backup.copy.destination.edit.confirm.title = fazer backup em um novo lugar?

journal.window.backup.copy.destination.edit.keep.hint = deixe os dois vazios para manter as credenciais que você usa agora.

journal.window.backup.copy.destination.edit.lead = altere o repositório, as credenciais ou ambos. sua chave de recuperação continua a mesma.

journal.window.backup.copy.destination.edit.no.change = esse já é o seu destino.

journal.window.backup.copy.destination.edit.partial.credentials = preencha os dois, ou deixe os dois vazios para manter as credenciais que você usa agora.

journal.window.backup.copy.destination.edit.refusals.auth.failed = o destino recusou as credenciais, então nada foi salvo. verifique-as e tente novamente.

journal.window.backup.copy.destination.edit.refusals.bucket.not.found = estas credenciais não conseguem abrir um bucket com esse nome, então nada foi salvo. verifique o nome do bucket no repositório.

journal.window.backup.copy.destination.edit.refusals.destination.unchanged = esse já é o seu destino.

journal.window.backup.copy.destination.edit.refusals.locked = o backup que está lá está ocupado, então nada foi salvo. tente novamente em instantes.

journal.window.backup.copy.destination.edit.refusals.repository.key.refused = já existe lá um backup que sua chave de recuperação não consegue abrir, então nada foi salvo. escolha outro destino.

journal.window.backup.copy.destination.edit.refusals.timeout = o destino não respondeu a tempo, então nada foi salvo. verifique o repositório e as credenciais e tente novamente.

journal.window.backup.copy.destination.edit.refusals.unreachable = não foi possível abrir o destino, então nada foi salvo. verifique o repositório e as credenciais e tente novamente.

journal.window.backup.copy.destination.edit.saved.credentials = salvo. as novas credenciais abrem seu backup.

journal.window.backup.copy.destination.edit.saved.existing = salvo. seu diário consegue abrir o armazenamento de backup que já está lá, então ele vai usar esse. salvar não verifica se há uma cópia completa lá, então mantenha qualquer outra cópia que você tenha.

journal.window.backup.copy.destination.edit.saved.new = salvo. ainda não havia backup lá, então seu diário configurou um novo.

journal.window.backup.copy.destination.field.labels.access.key.id = id da chave de acesso

journal.window.backup.copy.destination.field.labels.b2.application.key = chave do aplicativo

journal.window.backup.copy.destination.field.labels.b2.key.id = id da chave

journal.window.backup.copy.destination.field.labels.backend = tipo de armazenamento

journal.window.backup.copy.destination.field.labels.repository = repositório

journal.window.backup.copy.destination.field.labels.secret.access.key = chave de acesso secreta

journal.window.backup.copy.destination.modes.byo.desc = seu bucket, suas credenciais. o padrão.

journal.window.backup.copy.destination.modes.byo.note = { $slot1 } nunca está no caminho.

journal.window.backup.copy.destination.modes.byo.title = o seu

journal.window.backup.copy.destination.modes.hosted.cta = configurar backup →

journal.window.backup.copy.destination.modes.hosted.desc = { $slot1 } cuida da parte fora do dispositivo para você.

journal.window.backup.copy.destination.modes.hosted.note = { $slot1 } só guarda uma cópia criptografada, que foi criptografada no seu dispositivo antes de sair.

journal.window.backup.copy.destination.modes.hosted.title = operado por { $slot1 }

journal.window.backup.copy.destination.object.lock.summary = observações sobre a configuração do bucket

journal.window.backup.copy.destination.object.lock.warning = não ative o Object Lock no modo Compliance no bucket. ele entra em conflito com a exclusão de backups antigos e a limpeza de bloqueios. se precisar de imutabilidade, use o modo Governance.

journal.window.backup.copy.destination.reason.labels.auth.failed = o destino recusou a chave ou as credenciais. verifique os dados do destino e tente novamente.

journal.window.backup.copy.destination.reason.labels.bucket.not.found = estas credenciais não conseguem abrir um bucket com esse nome. verifique se o repositório usa o nome do bucket, não o nome da sua chave de armazenamento. se o bucket ainda não existir, crie-o antes no seu provedor de armazenamento.

journal.window.backup.copy.destination.reason.labels.locked = o destino está ocupado. tente novamente em instantes.

journal.window.backup.copy.destination.reason.labels.repo.exists = o destino está acessível e já configurado.

journal.window.backup.copy.destination.reason.labels.repo.missing = o destino está acessível e precisa de configuração.

journal.window.backup.copy.destination.reason.labels.timeout = o destino demorou demais para responder. tente novamente em instantes.

journal.window.backup.copy.destination.reason.labels.unreachable = não foi possível se conectar ao destino. verifique o local do backup e tente novamente.

journal.window.backup.copy.destination.repository.hint = o repositório restic do seu bucket, por exemplo { $slot1 }

journal.window.backup.copy.educate.stakes = para restaurar são necessárias duas coisas: sua chave de recuperação e os dados do seu armazenamento ou um acesso ao portal de serviços. se você perder a chave de recuperação, ninguém pode restaurar seu backup. nem mesmo { $slot1 }.

journal.window.backup.copy.error.intro = não foi possível concluir isso. tente novamente e, se acontecer de novo, procure ajuda.

journal.window.backup.copy.hosted.location.detail.summary = local exato de armazenamento

journal.window.backup.copy.hosted.location.label = armazenamento operado por { $slot1 }

journal.window.backup.copy.hosted.manage.label = gerenciar seu backup no portal de serviços →

journal.window.backup.copy.hosted.open.portal = abrir o portal de serviços

journal.window.backup.copy.hosted.setup.hint = isto configura o backup criptografado, operado por { $slot1 }. conclua a ativação no portal de serviços que vai se abrir e depois volte aqui. seu diário fica no seu dispositivo; apenas a cópia criptografada vai para o armazenamento operado por { $slot2 }, e { $slot3 } nunca consegue lê-la.

journal.window.backup.copy.intro.bullets.item1 = criptografado no seu dispositivo antes de sair

journal.window.backup.copy.intro.bullets.item2 = opcional, sempre

journal.window.backup.copy.intro.bullets.item3 = excluir quando quiser

journal.window.backup.copy.intro.optional = seu diário fica no seu dispositivo; o backup é opcional.

journal.window.backup.copy.intro.steps = você vai salvar uma chave de recuperação e depois escolher onde fica seu backup criptografado. para restaurar, é preciso essa chave e mais uma coisa: os dados do seu armazenamento, ou um acesso ao portal de serviços se { $slot1 } operar seu armazenamento.

journal.window.backup.copy.intro.subtitle = faça uma cópia criptografada do seu diário em um lugar seguro. só você pode lê-la.

journal.window.backup.copy.intro.title = backup criptografado

journal.window.backup.copy.key.clipboard.caveat = copiar coloca sua chave de recuperação na área de transferência. limpe-a depois de salvar a chave.

journal.window.backup.copy.key.continue = continuar

journal.window.backup.copy.key.copy.failed = não foi possível copiar sua chave de recuperação. salve-a em um arquivo ou anote-a antes de continuar.

journal.window.backup.copy.key.copy.label = copiar

journal.window.backup.copy.key.pm.caution = guarde sua chave de recuperação apenas em um gerenciador de senhas em que você confie. { $slot1 } não recomenda nenhum específico.

journal.window.backup.copy.key.save.failed = não foi possível salvar sua chave de recuperação. copie-a ou anote-a antes de continuar.

journal.window.backup.copy.key.save.key = salvar chave de recuperação

journal.window.backup.copy.key.theft.honesty = quem tiver sua chave de recuperação pode ler tudo o que está no seu backup. guarde-a como uma senha mestra.

journal.window.backup.copy.management.destructive.action = desativar e excluir o backup

journal.window.backup.copy.management.destructive.caption = isto exclui seu backup criptografado e interrompe novos backups. seu diário permanece intacto.

journal.window.backup.copy.management.pause.caption = interrompe os backups, as verificações por amostra, a limpeza e a liberação de espaço de mídia até você retomar. seu backup, suas chaves e seu histórico continuam como estão.

journal.window.backup.copy.management.pause.title = pausar backup

journal.window.backup.copy.management.paused.body = nenhum backup é executado até você retomar. seu backup continua como estava.

journal.window.backup.copy.management.paused.hosted.note = pausar não desativa o backup criptografado no portal de serviços.

journal.window.backup.copy.management.paused.title = o backup está em pausa

journal.window.backup.copy.management.retention.hint = seu diário guarda a cópia mais recente de cada hora, dia, semana e mês, até estes números. a limpeza pode remover o restante.

journal.window.backup.copy.management.retention.labels.daily = diárias

journal.window.backup.copy.management.retention.labels.hourly = por hora

journal.window.backup.copy.management.retention.labels.monthly = mensais

journal.window.backup.copy.management.retention.labels.weekly = semanais

journal.window.backup.copy.management.rotate.confirm.action = substituir chave

journal.window.backup.copy.management.rotate.confirm.body = salve e confirme a nova chave na próxima tela antes de sair. depois que a chave antiga for substituída, nenhuma das duas chaves pode restaurar seu diário em um computador novo até que o próximo backup termine. se o backup estiver em pausa, retome-o para fazer um.

journal.window.backup.copy.management.rotate.confirm.cancel = manter chave atual

journal.window.backup.copy.management.rotate.confirm.title = substituir sua chave de recuperação?

journal.window.backup.copy.management.rotate.key.caption = depois que você substituir sua chave, a antiga para de restaurar seu backup. você não precisa dela para criar uma nova aqui. seu backup continua intacto, e o próximo só adiciona o que é novo. se você deixou um backup em um armazenamento anterior, guarde a chave que tinha na época.

journal.window.backup.copy.management.rotate.key.summary = substituir sua chave de recuperação

journal.window.backup.copy.management.status.labels.backup.attempt.unknown = a última tentativa de backup é desconhecida.

journal.window.backup.copy.management.status.labels.backup.history.note = este é um resultado anterior. ele não confirma o que está armazenado no seu destino de backup atual nem se isso foi verificado.

journal.window.backup.copy.management.status.labels.backup.history.unknown = o último backup bem-sucedido é desconhecido.

journal.window.backup.copy.management.status.labels.destination = onde fica seu backup

journal.window.backup.copy.management.status.labels.disabled = desativado

journal.window.backup.copy.management.status.labels.enabled = ativado

journal.window.backup.copy.management.status.labels.last.backup = última tentativa de backup

journal.window.backup.copy.management.status.labels.last.prune = última limpeza

journal.window.backup.copy.management.status.labels.last.successful.backup = último backup bem-sucedido

journal.window.backup.copy.management.status.labels.last.verification = última verificação por amostra

journal.window.backup.copy.management.status.labels.not.available = ainda não disponível

journal.window.backup.copy.management.status.labels.not.yet = ainda não

journal.window.backup.copy.management.status.labels.retention = quantas cópias manter

journal.window.backup.copy.management.status.labels.setup = configurar sua chave de recuperação

journal.window.backup.copy.management.teardown.cancel.action = manter o backup

journal.window.backup.copy.management.teardown.confirm.action = excluir o backup

journal.window.backup.copy.management.teardown.confirm.prompt = digite delete para confirmar

journal.window.backup.copy.management.teardown.gate.hosted.unavailable.lead = seu diário não conseguiu verificar se há originais mais antigos que existem somente neste backup. ele verifica de novo antes de excluir qualquer coisa. se encontrar algum original que possa estar só lá, ou se ainda não conseguir verificar, ele para. caso contrário, isto exclui de vez seu backup criptografado e interrompe novos backups. seu diário permanece intacto. excluir este backup aqui não altera nada no portal de serviços.

journal.window.backup.copy.management.teardown.gate.hosted.zero.lead = isto exclui de vez seu backup criptografado e interrompe novos backups. seu diário permanece intacto. excluir este backup aqui não altera nada no portal de serviços.

journal.window.backup.copy.management.teardown.gate.unavailable.lead = seu diário não conseguiu verificar se há originais mais antigos só neste backup. ele verifica de novo antes de excluir algo. se encontrar algum que possa estar só lá, ou se ainda não conseguir verificar, ele para. caso contrário, isto exclui seu backup criptografado e interrompe novos backups, embora versões mais antigas ou cópias bloqueadas possam continuar no seu provedor de armazenamento até você limpá-las lá. seu diário permanece intacto.

journal.window.backup.copy.management.teardown.gate.zero.lead = isto exclui seu backup criptografado e interrompe novos backups, embora versões mais antigas ou cópias bloqueadas possam continuar no seu provedor de armazenamento até você limpá-las lá. seu diário permanece intacto.

journal.window.backup.copy.management.teardown.hosted.done = o backup está desativado e excluído. gerencie o backup criptografado no portal de serviços.

journal.window.backup.copy.management.teardown.restore.first.action = restaurar os originais mais antigos primeiro

journal.window.backup.copy.offload.action.error = a liberação de espaço de mídia não conseguiu concluir isso. tente novamente e procure ajuda se acontecer de novo.

journal.window.backup.copy.offload.actions.check.preparation = verificar a preparação

journal.window.backup.copy.offload.actions.disable = desativar a liberação de espaço de mídia

journal.window.backup.copy.offload.actions.enable = ativar a liberação de espaço de mídia

journal.window.backup.copy.offload.actions.prepare = preparar cópias

journal.window.backup.copy.offload.actions.restore.day = restaurar este dia

journal.window.backup.copy.offload.actions.review.originals = revisar arquivos originais

journal.window.backup.copy.offload.actions.save = salvar limites

journal.window.backup.copy.offload.backup.only.label = guardado somente no backup

journal.window.backup.copy.offload.disable.note = deixa de listar os originais mais antigos para remoção. os originais mais antigos que já estão no backup continuam onde estão.

journal.window.backup.copy.offload.enable.hint = escolha quanta mídia mais antiga pode sair do computador do seu diário depois que uma verificação por amostra do backup passar.

journal.window.backup.copy.offload.help.budget.gb = espaço máximo no computador do seu diário para mídia original (áudio, vídeo e imagens da tela) antes que os originais mais antigos já salvos no backup sejam listados para remoção.

journal.window.backup.copy.offload.help.floor.gb = espaço livre mínimo a manter na unidade do seu diário.

journal.window.backup.copy.offload.invalid.limits = informe um número positivo em cada limite e salve de novo.

journal.window.backup.copy.offload.labels.budget.gb = limite de mídia original

journal.window.backup.copy.offload.labels.budget.short = limite

journal.window.backup.copy.offload.labels.days = dias liberados

journal.window.backup.copy.offload.labels.device.free = espaço livre

journal.window.backup.copy.offload.labels.device.total = espaço total

journal.window.backup.copy.offload.labels.floor.gb = piso de espaço livre

journal.window.backup.copy.offload.labels.floor.short = piso

journal.window.backup.copy.offload.labels.known = contado até agora

journal.window.backup.copy.offload.labels.last.completed = última conclusão

journal.window.backup.copy.offload.labels.last.offload = última liberação de espaço

journal.window.backup.copy.offload.labels.last.restore = última restauração

journal.window.backup.copy.offload.labels.last.verify = última verificação por amostra

journal.window.backup.copy.offload.labels.raw.media = mídia original no computador do seu diário

journal.window.backup.copy.offload.labels.under.one.mb = menos de 1 { $slot1 }

journal.window.backup.copy.offload.labels.under.one.mib = menos de 1 { $slot1 }

journal.window.backup.copy.offload.messages.degraded = não foi possível ler parte do registro do que há no seu backup. estes dias podem conter mais do que o mostrado.

journal.window.backup.copy.offload.messages.empty.days = nenhuma mídia liberada ainda.

journal.window.backup.copy.offload.messages.incomplete = alguns totais de mídia não estão disponíveis.

journal.window.backup.copy.offload.messages.saved = salvo

journal.window.backup.copy.offload.not.ready = ative o backup criptografado e confirme sua chave de recuperação antes de usar a liberação de espaço de mídia.

journal.window.backup.copy.offload.paused.enable.note = retome o backup para ativar a liberação de espaço de mídia.

journal.window.backup.copy.offload.paused.note = a liberação de espaço de mídia está em pausa junto com o backup. nenhuma mídia sai do computador do seu diário até você retomar.

journal.window.backup.copy.offload.preparation.checking = verificando a preparação…

journal.window.backup.copy.offload.preparation.failed = a preparação precisa de atenção. veja o resultado mais recente da liberação de espaço.

journal.window.backup.copy.offload.preparation.finished = veja o resultado mais recente da liberação de espaço e os originais propostos.

journal.window.backup.copy.offload.preparation.pending = o resultado final não está disponível. verifique de novo.

journal.window.backup.copy.offload.preparation.unavailable = não é possível confirmar a preparação no momento. verifique de novo antes de iniciar outra.

journal.window.backup.copy.offload.prepare.hint = prepare cópias criptografadas para revisão. escolha quais originais remover na página de originais.

journal.window.backup.copy.offload.reason.unavailable = o motivo não está disponível aqui.

journal.window.backup.copy.offload.restore.reason.labels.archive.unbound = seu diário não consegue identificar em qual backup alguns arquivos estão, então eles não foram restaurados.

journal.window.backup.copy.offload.restore.reason.labels.auth.failed = a chave que seu diário usa não conseguiu abrir seu backup.

journal.window.backup.copy.offload.restore.reason.labels.backup.not.ready = seu backup não está configurado, então não é possível restaurar nada dele.

journal.window.backup.copy.offload.restore.reason.labels.failed = a restauração da mídia parou antes de terminar.

journal.window.backup.copy.offload.restore.reason.labels.insufficient.free.space = o computador do seu diário precisa de mais espaço livre antes de restaurar a mídia.

journal.window.backup.copy.offload.restore.reason.labels.ledger.degraded = não foi possível ler parte do registro do que há no seu backup, então seu diário não consegue saber o que restaurar.

journal.window.backup.copy.offload.restore.reason.labels.legacy.read.failed = não foi possível ler a cópia de backup da mídia liberada por uma versão anterior do seu diário, então ela não foi restaurada.

journal.window.backup.copy.offload.restore.reason.labels.legacy.review.held = não foi possível conferir com o seu backup a mídia liberada por uma versão anterior do seu diário, então ela não foi restaurada.

journal.window.backup.copy.offload.restore.reason.labels.legacy.verification.failed = a cópia de backup da mídia liberada por uma versão anterior do seu diário não correspondeu ao registro dela, então não foi restaurada.

journal.window.backup.copy.offload.restore.reason.labels.locked = seu diário ou seu backup estava ocupado, então a restauração da mídia parou. tente novamente em alguns minutos e, se acontecer de novo, procure ajuda.

journal.window.backup.copy.offload.restore.reason.labels.missing.file.after.restore = a restauração da mídia terminou, mas um arquivo continuou faltando.

journal.window.backup.copy.offload.restore.reason.labels.nothing.to.restore = nada para restaurar nesse dia.

journal.window.backup.copy.offload.restore.reason.labels.repo.missing = seu diário não conseguiu encontrar seu backup no destino dele.

journal.window.backup.copy.offload.restore.reason.labels.restore.conflict = já há um arquivo diferente onde parte desta mídia deveria ficar, então o arquivo que já estava lá foi mantido e a cópia do backup não foi restaurada.

journal.window.backup.copy.offload.restore.reason.labels.restore.held = seu diário não conseguiu prosseguir com a restauração da mídia.

journal.window.backup.copy.offload.restore.reason.labels.restore.not.published = não foi possível colocar parte da mídia de volta no seu diário desta vez, e nada foi colocado no lugar, então tente novamente mais tarde.

journal.window.backup.copy.offload.restore.reason.labels.segment.missing = a gravação à qual alguns arquivos pertencem não está mais no seu diário, então eles não foram restaurados.

journal.window.backup.copy.offload.restore.reason.labels.timeout = seu backup demorou demais para responder, então a restauração da mídia parou.

journal.window.backup.copy.offload.restore.reason.labels.verification.failed = a mídia restaurada não correspondeu ao checksum do backup.

journal.window.backup.copy.offload.restore.report.dispositions.already.present = já está no seu diário

journal.window.backup.copy.offload.restore.report.dispositions.conflict = arquivo existente mantido

journal.window.backup.copy.offload.restore.report.dispositions.published = restaurado

journal.window.backup.copy.offload.restore.report.dispositions.unattempted = não tentado

journal.window.backup.copy.offload.restore.report.dispositions.unverified = resultado não confirmado

journal.window.backup.copy.offload.restore.report.files = resultados dos arquivos

journal.window.backup.copy.offload.restore.report.held = ainda precisa de atenção

journal.window.backup.copy.offload.result.labels.error = falha

journal.window.backup.copy.offload.result.labels.ok = concluído

journal.window.backup.copy.offload.result.labels.partial = parcialmente concluído

journal.window.backup.copy.offload.result.labels.skipped = não foi executado

journal.window.backup.copy.offload.result.labels.stalled = não foi possível concluir

journal.window.backup.copy.offload.result.labels.unknown = resultado indisponível

journal.window.backup.copy.offload.stakes = depois disso, seu backup guarda a única cópia dos seus dias mais antigos. se você perder a chave de recuperação, ninguém pode recuperá-los. nem mesmo { $slot1 }.

journal.window.backup.copy.offload.stakes.v2 = a liberação de espaço de mídia lista os originais mais antigos na página de originais. nada é removido do computador do seu diário até você aprovar lá. depois disso, seu backup criptografado guarda a única cópia, e somente sua chave de recuperação consegue abri-lo.

journal.window.backup.copy.offload.stall.reason.labels.archive.failed = a liberação de espaço de mídia não conseguiu adicionar originais mais antigos ao seu backup.

journal.window.backup.copy.offload.stall.reason.labels.backup.failing = o backup criptografado precisa de uma cópia recente bem-sucedida antes que a liberação de espaço de mídia possa ser executada.

journal.window.backup.copy.offload.stall.reason.labels.backup.not.ready = o backup criptografado precisa concluir a configuração antes que a liberação de espaço de mídia possa ser executada.

journal.window.backup.copy.offload.stall.reason.labels.confirm.failed = a liberação de espaço de mídia não conseguiu confirmar o que há no seu backup.

journal.window.backup.copy.offload.stall.reason.labels.confirm.tool.failed = a liberação de espaço de mídia não conseguiu ler seu backup.

journal.window.backup.copy.offload.stall.reason.labels.locked = a liberação de espaço de mídia está aguardando o fim da manutenção do backup.

journal.window.backup.copy.offload.stall.reason.labels.unexpected.error = algo inesperado interrompeu a liberação de espaço de mídia.

journal.window.backup.copy.offload.stall.reason.labels.verification.failed = a última verificação por amostra do backup falhou. a liberação de espaço de mídia vai aguardar uma que passe.

journal.window.backup.copy.offload.stall.reason.labels.verification.missing = uma verificação por amostra do backup precisa passar antes que a liberação de espaço de mídia possa começar.

journal.window.backup.copy.offload.stall.reason.labels.verification.overdue = uma verificação por amostra do backup está atrasada. a liberação de espaço de mídia vai aguardar uma nova.

journal.window.backup.copy.offload.stalled.lead = não foi possível concluir a liberação de espaço.

journal.window.backup.copy.offload.title = liberação de espaço de mídia

journal.window.backup.copy.offload.unavailable.lead = não é possível ler o estado da liberação de espaço no momento.

journal.window.backup.copy.offload.unsupported = a liberação de espaço de mídia não está disponível para este diário.

journal.window.backup.copy.offload.verification.integrity.failed = a cópia de backup não passou na verificação de integridade e pode estar danificada.

journal.window.backup.copy.operation.reason.labels.auth.failed = essa chave de recuperação não desbloqueou o backup. verifique primeiro a chave e depois os dados do destino.

journal.window.backup.copy.operation.reason.labels.backup.busy = outra tarefa de backup já está em execução. tente novamente daqui a pouco.

journal.window.backup.copy.operation.reason.labels.backup.not.confirmed = confirme sua chave de recuperação antes de ativar o backup.

journal.window.backup.copy.operation.reason.labels.backup.only.held = seu backup guarda a única cópia de parte da sua mídia, então nenhuma alteração no backup foi feita. restaure tudo primeiro e depois tente novamente.

journal.window.backup.copy.operation.reason.labels.backup.only.unplaced = seu backup guarda a única cópia de parte da mídia mais antiga que não pode ser associada a uma gravação no seu diário, então não é possível restaurá-la e nenhuma alteração no backup foi feita. se o seu diário foi movido ou copiado, traga de volta os dias que faltam e tente novamente.

journal.window.backup.copy.operation.reason.labels.backup.operation.failed = não foi possível concluir isso. tente novamente e, se acontecer de novo, procure ajuda.

journal.window.backup.copy.operation.reason.labels.backup.paused = o backup está em pausa. retome-o e tente novamente.

journal.window.backup.copy.operation.reason.labels.backup.unavailable = não foi possível se conectar ao serviço de backup. inicie-o e tente novamente.

journal.window.backup.copy.operation.reason.labels.body.rebuild.failed = seu diário foi restaurado, mas não foi possível reconstruir o histórico do seu corpo a partir dele. a restauração não foi finalizada.

journal.window.backup.copy.operation.reason.labels.broker.error = o backup criptografado não retornou configurações utilizáveis. tente novamente em instantes.

journal.window.backup.copy.operation.reason.labels.broker.unreachable = não foi possível se conectar ao backup criptografado. verifique sua conexão e tente novamente.

journal.window.backup.copy.operation.reason.labels.cleanup.pending = não foi possível confirmar que a tarefa de backup parou. outras ações de backup estão aguardando.

journal.window.backup.copy.operation.reason.labels.destination.unsupported = as configurações do seu backup estão incompletas, então seu diário não consegue se conectar a ele, e nenhuma alteração no backup foi feita. procure ajuda com este problema.

journal.window.backup.copy.operation.reason.labels.expired = a aprovação demorou demais. tente novamente.

journal.window.backup.copy.operation.reason.labels.failed = não foi possível concluir isso. tente novamente e, se acontecer de novo, procure ajuda.

journal.window.backup.copy.operation.reason.labels.hosted.entitlement.inactive = ative o backup criptografado no portal de serviços e tente novamente.

journal.window.backup.copy.operation.reason.labels.incomplete = a ação de backup não terminou. você pode tentar novamente.

journal.window.backup.copy.operation.reason.labels.integrity.failed = seu diário foi restaurado, mas a cópia de backup não passou na verificação de integridade e pode estar danificada.

journal.window.backup.copy.operation.reason.labels.integrity.unverified = seu diário foi restaurado, mas a verificação logo depois não conseguiu confirmar que o backup está íntegro.

journal.window.backup.copy.operation.reason.labels.invalid.config.value = use números inteiros não negativos e salve de novo.

journal.window.backup.copy.operation.reason.labels.invalid.key = essa chave de recuperação não desbloqueou o backup. digite novamente a chave a partir da sua cópia salva.

journal.window.backup.copy.operation.reason.labels.invalid.operation.for.state = conclua a etapa atual da configuração do backup e tente novamente.

journal.window.backup.copy.operation.reason.labels.invalid.request.value = verifique os dados do destino e tente novamente.

journal.window.backup.copy.operation.reason.labels.locked = o destino está ocupado. tente novamente em instantes.

journal.window.backup.copy.operation.reason.labels.malformed = não foi possível ler a resposta. atualize seu diário e tente novamente.

journal.window.backup.copy.operation.reason.labels.missing.required.field = preencha os campos obrigatórios e tente novamente.

journal.window.backup.copy.operation.reason.labels.network.error = não foi possível se conectar ao portal de serviços. verifique sua conexão e tente novamente.

journal.window.backup.copy.operation.reason.labels.offload.record.unavailable = o registro do que a liberação de espaço de mídia moveu para o seu backup está ausente ou não pode ser lido, então nenhuma alteração no backup foi feita. se o seu diário foi movido ou copiado, traga de volta a pasta health dele e tente novamente.

journal.window.backup.copy.operation.reason.labels.recovery.key.mismatch = isso não corresponde à sua chave de recuperação. digite novamente a chave a partir da sua cópia salva.

journal.window.backup.copy.operation.reason.labels.repo.missing = nenhum repositório de backup foi encontrado nesse destino.

journal.window.backup.copy.operation.reason.labels.repository.unsupported = o repositório precisa começar com { $slot1 } ou { $slot2 }, de acordo com o tipo de armazenamento que você escolheu (por exemplo { $slot3 } ou { $slot4 }).

journal.window.backup.copy.operation.reason.labels.restore.prepare.expired = a aprovação demorou demais. tente novamente.

journal.window.backup.copy.operation.reason.labels.snapshot.catalog.invalid = não foi possível ler a lista de backups, ou esse backup não está mais nela. tente novamente.

journal.window.backup.copy.operation.reason.labels.snapshot.selection.ambiguous = mais de um backup correspondeu, então nenhum foi restaurado. tente novamente.

journal.window.backup.copy.operation.reason.labels.storage.unreached = a desativação e a exclusão do seu backup pararam, e esta tentativa não excluiu nada. tente novamente e, se continuar parando, verifique sua conexão e o armazenamento do seu backup.

journal.window.backup.copy.operation.reason.labels.teardown.tool.unavailable = o programa de backup que vem com o seu diário não pode ser usado, então nenhuma alteração no backup foi feita. reinicie o computador do seu diário e tente novamente. se isso não ajudar, reinstale seu diário.

journal.window.backup.copy.operation.reason.labels.timeout = o destino demorou demais para responder. tente novamente em instantes.

journal.window.backup.copy.phase.labels.cleanup.pending = o backup precisa de atenção

journal.window.backup.copy.phase.labels.degraded = restaurado, mas não verificado

journal.window.backup.copy.phase.labels.done = concluído

journal.window.backup.copy.phase.labels.empty = ainda não configurado

journal.window.backup.copy.phase.labels.error = não foi possível concluir

journal.window.backup.copy.phase.labels.loading = carregando…

journal.window.backup.copy.phase.labels.refused = a restauração não estava disponível

journal.window.backup.copy.phase.labels.restoring = restaurando seu diário…

journal.window.backup.copy.phase.labels.rotating = criando uma nova chave de recuperação…

journal.window.backup.copy.phase.labels.setting.up = configurando seu backup…

journal.window.backup.copy.phase.labels.tearing.down = verificando primeiro, depois desativando…

journal.window.backup.copy.restore.expectation = uma restauração grande pode demorar um pouco. você pode deixar esta página aberta enquanto ela é executada.

journal.window.backup.copy.restore.hosted.byo.desc = armazenamento seu, acessado com credenciais que você fornece.

journal.window.backup.copy.restore.hosted.choose.lane = onde está a cópia criptografada que você vai restaurar?

journal.window.backup.copy.restore.hosted.errors.auth.failed = essa chave de recuperação não desbloqueou o backup. verifique a chave e tente entrar de novo.

journal.window.backup.copy.restore.hosted.errors.cancelled = restauração cancelada. você pode tentar novamente.

journal.window.backup.copy.restore.hosted.key.label = sua chave de recuperação

journal.window.backup.copy.restore.hosted.key.reassurance = este diário usa sua chave e nunca a envia para { $slot1 }.

journal.window.backup.copy.restore.hosted.operated.desc = armazenamento operado por { $slot1 }, acessado pelo portal de serviços.

journal.window.backup.copy.restore.hosted.popup.preflight.failed = a janela para entrar não abriu. tente novamente e verifique se o navegador a bloqueou.

journal.window.backup.copy.restore.hosted.primary = entrar para restaurar →

journal.window.backup.copy.restore.hosted.state.b = aguardando você aprovar a restauração no portal de serviços…

journal.window.backup.copy.restore.hosted.state.b.refused.hosted.backup.expired = { $slot1 } excluiu essa cópia depois que se passaram 30 dias desde que o backup criptografado parou.

journal.window.backup.copy.restore.hosted.state.b.refused.no.hosted.backup = { $slot1 } não guarda uma cópia criptografada para o acesso que você usou.

journal.window.backup.copy.restore.hosted.status.retryable = algo deu errado. você pode tentar novamente.

journal.window.backup.copy.service.name = backup criptografado

journal.window.backup.copy.status.last.backup.never.run = nenhum backup concluído registrado no computador do seu diário

journal.window.backup.detail.bin.directory = o executável atual não está em um diretório { $bin_directory }

journal.window.backup.detail.bin.parent = o executável atual não tem diretório pai

journal.window.backup.detail.package.root = diretório raiz do pacote não encontrado

journal.window.backup.detail.path.line.break = o caminho do diário contém uma quebra de linha

journal.window.backup.erasure.paused.count = { $things_quantity ->
        [one] { $things } item apagado aguarda ser removido dos seus backups até você retomar.
        [many] { $things } de itens apagados aguardam ser removidos dos seus backups até você retomar.
       *[other] { $things } itens apagados aguardam ser removidos dos seus backups até você retomar.
    }

journal.window.backup.erasure.running.count = { $things_quantity ->
        [one] removendo { $things } item apagado dos seus backups…
        [many] removendo { $things } de itens apagados dos seus backups…
       *[other] removendo { $things } itens apagados dos seus backups…
    }

journal.window.backup.history.details = sobre este backup

journal.window.backup.link.label.backup.details.in.health = detalhes do backup no estado do sistema →

journal.window.backup.link.label.backup.details.in.status = detalhes do backup em estado →

journal.window.backup.link.label.open.export = abrir a exportação

journal.window.backup.notice.failure.auth.failed = a chave do seu diário não conseguiu desbloquear o backup no seu destino de backup. abra a página de backup para verificar.

journal.window.backup.notice.failure.binding.invalid = o vínculo do seu diário com o backup criptografado foi recusado. abra a página de backup para ver os detalhes.

journal.window.backup.notice.failure.broker.unreachable = não foi possível se conectar ao backup criptografado. abra a página de backup para ver os detalhes.

journal.window.backup.notice.failure.hosted.entitlement.inactive = o backup criptografado não está ativado no portal de serviços. abra a página de backup para ver os detalhes.

journal.window.backup.notice.failure.locked = seu destino de backup estava ocupado com a manutenção do backup. abra a página de backup para ver os detalhes.

journal.window.backup.notice.failure.rclone.unavailable = falta ao backup criptografado uma parte de que ele precisa onde seu diário é executado. abra a página de backup para ver os detalhes.

journal.window.backup.notice.failure.repo.missing = nenhum backup foi encontrado no seu destino de backup. abra a página de backup para verificar.

journal.window.backup.notice.failure.repository.unsupported = o repositório nas configurações do seu backup não corresponde ao armazenamento dele. abra a página de backup para alterá-lo.

journal.window.backup.notice.failure.restic.unavailable = o backup criptografado não pode ser executado onde seu diário é executado. abra a página de backup para ver os detalhes.

journal.window.backup.notice.failure.timeout = o tempo da última tentativa acabou. abra a página de backup para ver os detalhes.

journal.window.backup.notice.failure.unknown = a última tentativa parou com um erro. abra a página de backup para ver os detalhes.

journal.window.backup.notice.recovery.complete = a última tentativa de backup terminou. abra a página de backup para ver os detalhes.

journal.window.backup.notice.recovery.incomplete = a última tentativa de backup terminou, mas não foi possível ler parte do seu diário. abra a página de backup para ver os detalhes.

journal.window.backup.notice.title.cleared = o backup voltou a funcionar

journal.window.backup.notice.title.raised = o backup vem falhando

journal.window.backup.offload.capacity.suggested = sugerido: { $suggested_size }

journal.window.backup.offload.days.show.all = { $days_quantity ->
        [one] mostrar { $days } dia
        [many] mostrar todos os { $days } de dias
       *[other] mostrar todos os { $days } dias
    }

journal.window.backup.offload.restore.capacity.expectation = restaurando { $restore_size } do seu backup. uma restauração grande pode demorar um pouco.

journal.window.backup.offload.restore.day.accessible.name = restaurar este dia: { $day }

journal.window.backup.offload.restore.effects = { $files_quantity ->
        [one] arquivos restaurados: { $files } · adicionado ao computador do seu diário: { $size }
        [many] arquivos restaurados: { $files } · adicionado ao computador do seu diário: { $size }
       *[other] arquivos restaurados: { $files } · adicionado ao computador do seu diário: { $size }
    }

journal.window.backup.response.backup.refusal.a.backup.can.t.start.because = não é possível iniciar um backup porque o serviço em segundo plano do seu diário não está em execução. reinicie o computador do seu diário e tente novamente. se isso continuar, procure ajuda.

journal.window.backup.response.backup.refusal.a.backup.couldn.t.be.set = não foi possível configurar um backup lá. nada foi salvo.

journal.window.backup.response.backup.refusal.a.required.field.is.missing = falta um campo obrigatório.

journal.window.backup.response.backup.refusal.backup.can.t.be.turned.on = não é possível ativar o backup até você confirmar sua chave de recuperação.

journal.window.backup.response.backup.refusal.detail.backup.is.disabled = o backup está desativado

journal.window.backup.response.backup.refusal.detail.backup.is.off = o backup está desativado

journal.window.backup.response.backup.refusal.detail.backup.is.paused = o backup está em pausa

journal.window.backup.response.backup.refusal.detail.backup.keys.are.missing = faltam as chaves do backup

journal.window.backup.response.backup.refusal.detail.configure.a.destination.first = configure um destino primeiro

journal.window.backup.response.backup.refusal.detail.hosted.backup.has.no.destination.to = o backup hospedado não tem um destino para alterar

journal.window.backup.response.backup.refusal.detail.invalid.region = região inválida

journal.window.backup.response.backup.refusal.detail.media.offload.is.not.available.on = a liberação de espaço de mídia não está disponível para este diário

journal.window.backup.response.backup.refusal.detail.no.recovery.key.yet = ainda não há chave de recuperação

journal.window.backup.response.backup.refusal.detail.nothing.was.saved = nada foi salvo

journal.window.backup.response.backup.refusal.detail.own.storage.backup.isn.t.on = o backup em armazenamento próprio não está ativado

journal.window.backup.response.backup.refusal.detail.repository.must.start.with.the.backend = o repositório precisa começar com o nome do tipo de armazenamento

journal.window.backup.response.backup.refusal.detail.unsupported.backend = tipo de armazenamento não aceito

journal.window.backup.response.backup.refusal.one.of.those.values.couldn.t = não foi possível usar um desses valores.

journal.window.backup.response.backup.refusal.restore.couldn.t.start = não foi possível iniciar a restauração.

journal.window.backup.response.backup.refusal.that.action.isn.t.available.in = essa ação não está disponível no estado atual.

journal.window.backup.response.backup.refusal.that.day.couldn.t.be.used = não foi possível usar esse dia.

journal.window.backup.response.backup.refusal.that.didn.t.match.your.recovery = isso não corresponde à sua chave de recuperação.

journal.window.backup.response.backup.refusal.that.request.didn.t.finish = essa solicitação não terminou.

journal.window.backup.response.backup.refusal.that.s.a.different.repository.confirm = esse é um repositório diferente. confirme a alteração para usá-lo.

journal.window.backup.response.backup.refusal.that.s.already.your.destination = esse já é o seu destino.

journal.window.backup.response.backup.refusal.that.setting.couldn.t.be.saved = não foi possível salvar essa configuração porque um valor era inválido.

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.couldn = não foi possível preparar a restauração a partir do backup criptografado.

journal.window.backup.response.backup.refusal.the.restore.from.encrypted.backup.didn = a restauração a partir do backup criptografado não terminou.

journal.window.backup.response.backup.refusal.this.journal.already.has.a.hosted = este diário já está vinculado ao backup criptografado, operado por sol pbc.

journal.window.backup.response.destination.result.message.a.backup.there.doesn.t.open = um backup que está lá não abre com a chave deste diário

journal.window.backup.response.destination.result.message.backup.destination.is.reachable.and.needs = o destino do backup está acessível e precisa de configuração

journal.window.backup.response.destination.result.message.backup.repository.is.reachable = o repositório de backup está acessível

journal.window.backup.response.destination.result.message.could.not.reach.the.backup.destination = não foi possível se conectar ao destino do backup

journal.window.backup.response.destination.result.message.repository.is.locked.try.again.shortly = o repositório está bloqueado; tente novamente em instantes

journal.window.backup.response.destination.result.message.repository.password.was.rejected = a senha do repositório foi recusada

journal.window.backup.response.destination.result.message.the.destination.rejected.the.credentials = o destino recusou as credenciais

journal.window.backup.response.destination.result.message.these.credentials.can.t.open.a = estas credenciais não conseguem abrir um bucket com esse nome

journal.window.backup.response.detail.missing.field = falta{ $slot1 }{ $name }

journal.window.backup.response.detail.missing.request.body = falta o corpo da solicitação

journal.window.backup.response.hosted.restore.handoff.refusal.detail.a.hosted.restore.handoff.is.already = Uma transferência de restauração hospedada já está sendo preparada.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.has = Essa capacidade de transferência de restauração hospedada expirou.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.capability.is = Essa capacidade de transferência de restauração hospedada não é válida.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.that.hosted.restore.handoff.is.not = Essa transferência de restauração hospedada não está pronta para esta etapa.

journal.window.backup.response.hosted.restore.handoff.refusal.detail.the.hosted.restore.handoff.is.no = A transferência de restauração hospedada não está mais atualizada.

journal.window.backup.response.offload.change.partial = não foi possível concluir a alteração na liberação de espaço de mídia; recarregue antes de tentar de novo.

journal.window.backup.response.pause.message = o backup está em pausa. retome-o primeiro.

journal.window.backup.response.storage.retention.result.your.b2.bucket.only.hides.deleted = seu bucket B2 apenas oculta os arquivos excluídos, a menos que uma regra de ciclo de vida para o bucket inteiro os remova, então cópias deste backup continuam lá até você adicionar uma regra ou excluí-las por conta própria.

journal.window.backup.response.storage.retention.result.your.bucket.can.lock.files.against = seu bucket pode bloquear arquivos contra exclusão, então cópias deste backup continuam lá até que todo bloqueio termine e você exclua essas versões ou as regras do próprio provedor as removam.

journal.window.backup.response.storage.retention.result.your.journal.couldn.t.check.whether = seu diário não conseguiu verificar se o seu armazenamento guarda arquivos excluídos, então confira as configurações de controle de versão, ciclo de vida e bloqueio do seu bucket para garantir que este backup foi removido.

journal.window.backup.response.storage.retention.result.your.storage.keeps.earlier.versions.of = seu armazenamento guarda versões anteriores de arquivos excluídos, então cópias deste backup continuam no seu bucket até você excluir essas versões ou as regras do próprio provedor as removerem.

journal.window.backup.response.tool.manifest.invalid = parte da instalação do seu diário está danificada; reinstale seu diário.

journal.window.backup.response.tool.manifest.missing = falta parte da instalação do seu diário; reinstale seu diário.

journal.window.backup.response.tool.member.unreadable = não foi possível ler parte da instalação do seu diário; se isso continuar acontecendo, reinstale seu diário.

journal.window.backup.response.tool.package.mismatch = a instalação do seu diário não corresponde; se você acabou de atualizar, reinicie seu diário; caso contrário, reinstale-o.

journal.window.backup.response.tool.restart.update = reinicie seu diário para concluir a atualização.

journal.window.backup.response.tool.screen.ocr.unavailable = a leitura do texto da tela não está disponível neste computador.

journal.window.backup.response.tool.unsafe.path = parte da instalação do seu diário não está como deveria; reinstale seu diário.

journal.window.backup.response.tool.unsupported.location = esta cópia do diário não está sendo executada a partir de um pacote instalado, então os arquivos dela não podem ser verificados.

journal.window.backup.response.tool.wrong.product = o que está instalado aqui não é o diário; reinstale seu diário.

journal.window.backup.response.tool.wrong.target = seu diário foi compilado para outro tipo de computador; reinstale a versão para este.

journal.window.backup.status.activity.active.label = { $operation_kind ->
        [setup] configuração do backup: em andamento
        [rotate] substituição da chave de recuperação: em andamento
        [stop] desativação do backup: em andamento
        [restore] restauração: em andamento
        [prepare] preparação da cópia: em andamento
       *[approve] aprovação do arquivamento: em andamento
    }

journal.window.backup.status.activity.active.sentence = { $operation_kind ->
        [setup] configuração do backup: em andamento.
        [rotate] substituição da chave de recuperação: em andamento.
        [stop] desativação do backup: em andamento.
        [restore] restauração: em andamento.
        [prepare] preparação da cópia: em andamento.
       *[approve] aprovação do arquivamento: em andamento.
    }

journal.window.backup.status.activity.cancelled.label = { $operation_kind ->
        [setup] configuração do backup: cancelada
        [rotate] substituição da chave de recuperação: cancelada
        [stop] desativação do backup: cancelada
        [restore] restauração: cancelada
        [prepare] preparação da cópia: cancelada
       *[approve] aprovação do arquivamento: cancelada
    }

journal.window.backup.status.activity.cancelled.sentence = { $operation_kind ->
        [setup] configuração do backup: cancelada.
        [rotate] substituição da chave de recuperação: cancelada.
        [stop] desativação do backup: cancelada.
        [restore] restauração: cancelada.
        [prepare] preparação da cópia: cancelada.
       *[approve] aprovação do arquivamento: cancelada.
    }

journal.window.backup.status.activity.cancelling.label = { $operation_kind ->
        [setup] configuração do backup: cancelando
        [rotate] substituição da chave de recuperação: cancelando
        [stop] desativação do backup: cancelando
        [restore] restauração: cancelando
        [prepare] preparação da cópia: cancelando
       *[approve] aprovação do arquivamento: cancelando
    }

journal.window.backup.status.activity.cancelling.sentence = { $operation_kind ->
        [setup] configuração do backup: cancelando.
        [rotate] substituição da chave de recuperação: cancelando.
        [stop] desativação do backup: cancelando.
        [restore] restauração: cancelando.
        [prepare] preparação da cópia: cancelando.
       *[approve] aprovação do arquivamento: cancelando.
    }

journal.window.backup.status.activity.cleanup.label = { $operation_kind ->
        [setup] configuração do backup: aguardando limpeza
        [rotate] substituição da chave de recuperação: aguardando limpeza
        [stop] desativação do backup: aguardando limpeza
        [restore] restauração: aguardando limpeza
        [prepare] preparação da cópia: aguardando limpeza
       *[approve] aprovação do arquivamento: aguardando limpeza
    }

journal.window.backup.status.activity.cleanup.sentence = { $operation_kind ->
        [setup] configuração do backup: aguardando limpeza.
        [rotate] substituição da chave de recuperação: aguardando limpeza.
        [stop] desativação do backup: aguardando limpeza.
        [restore] restauração: aguardando limpeza.
        [prepare] preparação da cópia: aguardando limpeza.
       *[approve] aprovação do arquivamento: aguardando limpeza.
    }

journal.window.backup.status.activity.completed.label = { $operation_kind ->
        [setup] configuração do backup: concluída
        [rotate] substituição da chave de recuperação: concluída
        [stop] desativação do backup: concluída
        [restore] restauração: concluída
        [prepare] preparação da cópia: concluída
       *[approve] aprovação do arquivamento: concluída
    }

journal.window.backup.status.activity.degraded.label = { $operation_kind ->
        [setup] configuração do backup: concluída com problemas
        [rotate] substituição da chave de recuperação: concluída com problemas
        [stop] desativação do backup: concluída com problemas
        [restore] restauração: concluída com problemas
        [prepare] preparação da cópia: concluída com problemas
       *[approve] aprovação do arquivamento: concluída com problemas
    }

journal.window.backup.status.activity.degraded.sentence = { $operation_kind ->
        [setup] configuração do backup: concluída com problemas.
        [rotate] substituição da chave de recuperação: concluída com problemas.
        [stop] desativação do backup: concluída com problemas.
        [restore] restauração: concluída com problemas.
        [prepare] preparação da cópia: concluída com problemas.
       *[approve] aprovação do arquivamento: concluída com problemas.
    }

journal.window.backup.status.activity.failed.label = { $operation_kind ->
        [setup] configuração do backup: não foi possível concluir
        [rotate] substituição da chave de recuperação: não foi possível concluir
        [stop] desativação do backup: não foi possível concluir
        [restore] restauração: não foi possível concluir
        [prepare] preparação da cópia: não foi possível concluir
       *[approve] aprovação do arquivamento: não foi possível concluir
    }

journal.window.backup.status.activity.failed.sentence = { $operation_kind ->
        [setup] configuração do backup: não foi possível concluir.
        [rotate] substituição da chave de recuperação: não foi possível concluir.
        [stop] desativação do backup: não foi possível concluir.
        [restore] restauração: não foi possível concluir.
        [prepare] preparação da cópia: não foi possível concluir.
       *[approve] aprovação do arquivamento: não foi possível concluir.
    }

journal.window.backup.status.activity.refused.label = { $operation_kind ->
        [setup] configuração do backup: não foi possível iniciar
        [rotate] substituição da chave de recuperação: não foi possível iniciar
        [stop] desativação do backup: não foi possível iniciar
        [restore] restauração: não foi possível iniciar
        [prepare] preparação da cópia: não foi possível iniciar
       *[approve] aprovação do arquivamento: não foi possível iniciar
    }

journal.window.backup.status.activity.refused.sentence = { $operation_kind ->
        [setup] configuração do backup: não foi possível iniciar.
        [rotate] substituição da chave de recuperação: não foi possível iniciar.
        [stop] desativação do backup: não foi possível iniciar.
        [restore] restauração: não foi possível iniciar.
        [prepare] preparação da cópia: não foi possível iniciar.
       *[approve] aprovação do arquivamento: não foi possível iniciar.
    }

journal.window.backup.status.activity.subscription.label = { $operation_kind ->
        [setup] configuração do backup: aguardando conclusão no portal de serviços
        [rotate] substituição da chave de recuperação: aguardando conclusão no portal de serviços
        [stop] desativação do backup: aguardando conclusão no portal de serviços
        [restore] restauração: aguardando conclusão no portal de serviços
        [prepare] preparação da cópia: aguardando conclusão no portal de serviços
       *[approve] aprovação do arquivamento: aguardando conclusão no portal de serviços
    }

journal.window.backup.status.activity.subscription.sentence = { $operation_kind ->
        [setup] configuração do backup: aguardando conclusão no portal de serviços.
        [rotate] substituição da chave de recuperação: aguardando conclusão no portal de serviços.
        [stop] desativação do backup: aguardando conclusão no portal de serviços.
        [restore] restauração: aguardando conclusão no portal de serviços.
        [prepare] preparação da cópia: aguardando conclusão no portal de serviços.
       *[approve] aprovação do arquivamento: aguardando conclusão no portal de serviços.
    }

journal.window.backup.status.attempt.earlier.setup = a última tentativa registrada usou um destino diferente ou credenciais diferentes para salvar backups.

journal.window.backup.status.backup.off = o backup está desativado.

journal.window.backup.status.backup.off.superseded = o backup está desativado. outra cópia do seu diário assumiu o backup criptografado.

journal.window.backup.status.check.result.date.known.label = { $outcome ->
        [completed] concluído, { $recorded_at }
        [failed] falha, { $recorded_at }
        [never-recorded] nenhuma tentativa concluída registrada, { $recorded_at }
       *[could-not-run] não foi possível executar, { $recorded_at }
    }

journal.window.backup.status.check.result.date.known.sentence = { $outcome ->
        [completed] concluído, { $recorded_at }.
        [failed] falha, { $recorded_at }.
        [never-recorded] nenhuma tentativa concluída registrada, { $recorded_at }.
       *[could-not-run] não foi possível executar, { $recorded_at }.
    }

journal.window.backup.status.check.result.date.unknown.label = { $outcome ->
        [completed] concluído, data desconhecida
        [failed] falha, data desconhecida
        [never-recorded] nenhuma tentativa concluída registrada, data desconhecida
       *[could-not-run] não foi possível executar, data desconhecida
    }

journal.window.backup.status.check.result.date.unknown.sentence = { $outcome ->
        [completed] concluído, data desconhecida.
        [failed] falha, data desconhecida.
        [never-recorded] nenhuma tentativa concluída registrada, data desconhecida.
       *[could-not-run] não foi possível executar, data desconhecida.
    }

journal.window.backup.status.copy.setup = { $state ->
        [current] esta cópia usou seu destino e suas credenciais atuais para salvar backups.
        [earlier] esta cópia usou um destino diferente ou credenciais diferentes para salvar backups.
       *[unknown] seu diário não sabe dizer se esta cópia usou seu destino e suas credenciais atuais.
    }

journal.window.backup.status.fact.last.check = última verificação por amostra

journal.window.backup.status.fact.last.success = última cópia bem-sucedida

journal.window.backup.status.fact.latest.attempt = última tentativa

journal.window.backup.status.fact.name = backup

journal.window.backup.status.fact.off = desativado

journal.window.backup.status.fact.on = ativado

journal.window.backup.status.fact.operation = operação

journal.window.backup.status.last.attempt.completed.date = seu último backup terminou: { $completed_at }.

journal.window.backup.status.outcome.unknown = desconhecido

journal.window.backup.status.paused.label.date = você pausou, { $paused_at }

journal.window.backup.status.paused.on.date = você pausou o backup ({ $paused_at }).

journal.window.backup.status.schedule.configuration = { $state ->
        [scheduled] os backups automáticos estão programados.
        [off] não há backups automáticos programados.
       *[unknown] a programação dos backups automáticos é desconhecida.
    }

journal.window.backup.status.visible.text.technical.details = detalhes técnicos

journal.window.backup.status.window.explanation.another.copy.of.your.journal.took = outra cópia do seu diário assumiu o backup criptografado.

journal.window.backup.status.window.explanation.backup.is.on.the.latest.attempt = o backup está ativado. a última tentativa é desconhecida.

journal.window.backup.status.window.explanation.backup.status.is.unavailable.right.now = o estado do backup está indisponível agora.

journal.window.backup.status.window.explanation.encrypted.backup.can.t.reach.storage = o backup criptografado não consegue se conectar ao armazenamento a partir do computador do seu diário.

journal.window.backup.status.window.explanation.encrypted.backup.can.t.run.on = o backup criptografado não pode ser executado no computador do seu diário.

journal.window.backup.status.window.explanation.encrypted.backup.couldn.t.be.reached = não foi possível se conectar ao backup criptografado.

journal.window.backup.status.window.explanation.encrypted.backup.didn.t.return.usable = seu diário não conseguiu obter as configurações de que precisa para fazer backup.

journal.window.backup.status.window.explanation.encrypted.backup.isn.t.turned.on = o backup criptografado não está ativado no portal de serviços.

journal.window.backup.status.window.explanation.it.ran.out.of.time = o tempo acabou.

journal.window.backup.status.window.explanation.paused.by.you.date.isn.t = você pausou, data desconhecida

journal.window.backup.status.window.explanation.some.of.your.journal.couldn.t = não foi possível ler parte do seu diário, então a cópia armazenada está incompleta.

journal.window.backup.status.window.explanation.the.backup.key.couldn.t.open = a chave do backup não conseguiu abrir o destino.

journal.window.backup.status.window.explanation.the.backup.lock.was.already.held = seu backup foi bloqueado por outra tarefa de backup ou por uma que foi interrompida.

journal.window.backup.status.window.explanation.the.backup.tool.stopped.for.a = a ferramenta de backup parou por um motivo que não informou.

journal.window.backup.status.window.explanation.the.backup.tool.stopped.with.an = a ferramenta de backup parou com um erro.

journal.window.backup.status.window.explanation.the.last.recorded.backup.spot.check = a última verificação por amostra do backup registrada falhou.

journal.window.backup.status.window.explanation.the.latest.recorded.backup.attempt.failed = a última tentativa de backup registrada falhou.

journal.window.backup.status.window.explanation.the.latest.recorded.backup.copy.is = a última cópia de backup registrada está incompleta.

journal.window.backup.status.window.explanation.the.reason.wasn.t.recorded = o motivo não foi registrado.

journal.window.backup.status.window.explanation.the.repository.in.your.backup.settings = o repositório nas configurações do seu backup não começa com { $slot1 } ou { $slot2 } de acordo com o tipo de armazenamento dele, então o backup parou. altere o destino para um repositório que comece com { $slot3 } ou { $slot4 }

journal.window.backup.status.window.explanation.these.are.recorded.results.they.don = isto é o que seu diário registrou, não uma nova verificação do seu backup.

journal.window.backup.status.window.explanation.this.computer.can.t.set.up = o computador do seu diário não consegue configurar nem restaurar o backup criptografado.

journal.window.backup.status.window.explanation.this.computer.s.link.to.encrypted = o vínculo do seu diário com o backup criptografado foi recusado.

journal.window.backup.status.window.explanation.you.paused.backup.the.date.isn = você pausou o backup. a data é desconhecida.

journal.window.backup.status.window.explanation.your.backup.destination.couldn.t.be = não foi possível encontrar o destino do seu backup.

journal.window.backup.storage.user.backend = seu próprio armazenamento · { $storage_backend }

journal.window.backup.verification.parts.checked = { $parts_quantity ->
        [one] 1 de { $parts } parte do seu backup foi verificada.
        [many] 1 de { $parts } de partes do seu backup foi verificada.
       *[other] 1 de { $parts } partes do seu backup foi verificada.
    }

journal.window.backup.verification.parts.checked.all = todo o seu backup foi verificado nesta semana.

journal.window.backup.verification.passed = nenhum problema encontrado nos dados verificados

journal.window.backup.visible.text.checking.backup.status = verificando o estado do backup…

journal.window.backup.visible.text.loading.backup.settings = carregando as configurações do backup…

journal.window.backup.visible.text.need.a.one.time.portable.zip = precisa de um ZIP portátil único em vez de um backup contínuo?

journal.window.backup.visible.text.older.files.moved.off.this.computer = os arquivos mais antigos saíram do computador do seu diário. seu backup completo também inclui os arquivos que ainda estão lá.

journal.window.backup.window.explanation.a.backup.waits.until.this.finishes = um backup aguarda isto terminar. você pode sair desta página.

journal.window.content.action.heading = ### { $action } por { $actor }

journal.window.content.action.parameters = **Parâmetros:**

journal.window.content.action.source = **Fonte:** { $source }

journal.window.content.action.talent = **Tarefa de processamento:** [{ $id }](/app/thinking/#runs/run/{ $id })

journal.window.content.action.time = **Horário:** { $time }

journal.window.content.action.unknown = desconhecido

journal.window.content.activity.field.activity = - Atividade: { $value }

journal.window.content.activity.field.day = - Dia: { $value }

journal.window.content.activity.field.description = - Descrição: { $value }

journal.window.content.activity.field.details = - Detalhes: { $value }

journal.window.content.activity.field.facet = - Faceta: { $value }

journal.window.content.activity.field.kind = - Tipo: { $value }

journal.window.content.activity.field.level = - Nível do último segmento com engajamento: { $value }

journal.window.content.activity.field.time = - Horário: { $value }

journal.window.content.activity.hidden = - Oculto: sim

journal.window.content.activity.omitted = Nem tudo o que foi salvo com esta atividade coube nesta entrada. O registro completo da atividade tem tudo.

journal.window.content.activity.role.attendee = - Participantes: { $names }

journal.window.content.activity.role.camera = - Da câmera: { $names }

journal.window.content.activity.role.heard = - Na conversa: { $names }

journal.window.content.activity.role.mentioned = - Mencionados: { $names }

journal.window.content.activity.role.other = - Participação: { $names }

journal.window.content.activity.role.photo = - De uma foto: { $names }

journal.window.content.activity.role.visible = - Na tela: { $names }

journal.window.content.activity.saved.relation = Relação salva: { $value }

journal.window.content.activity.topics = Tópicos: { $topics }

journal.window.content.activity.untitled = Atividade sem título

journal.window.content.body.attribution = conforme registrado por { $source }

journal.window.content.body.attribution.from = conforme registrado por { $source }, de { $by }

journal.window.content.body.attribution.values = { $attribution }: { $values }

journal.window.content.body.heading = ## { $source } { $kind }: { $label }

journal.window.content.body.kind.default = vivência

journal.window.content.body.span = { $start } a { $end }

journal.window.content.browser.app.paused = app solstone em pausa

journal.window.content.browser.context = contexto: { $details }

journal.window.content.browser.duration.d = { $days } d

journal.window.content.browser.duration.dh = { $days } d { $hours } h

journal.window.content.browser.duration.h = { $hours } h

journal.window.content.browser.duration.hm = { $hours } h { $minutes } min

journal.window.content.browser.duration.m = { $minutes } min

journal.window.content.browser.duration.s = { $seconds } s

journal.window.content.browser.language = idioma { $lang }

journal.window.content.browser.media.playing = mídia em reprodução

journal.window.content.browser.media.playing.muted = mídia em reprodução, sem som

journal.window.content.browser.page.default = Página do navegador

journal.window.content.browser.tab.age = aba aberta há pelo menos { $duration }

journal.window.content.browser.tab.background = aba em segundo plano

journal.window.content.browser.tab.front = aba da frente

journal.window.content.browser.tab.front.focused = aba da frente, janela em foco

journal.window.content.browser.tab.front.unfocused = aba da frente, janela sem foco

journal.window.content.chat.speaker.assistant = Assistente

journal.window.content.chat.speaker.human = Pessoa

journal.window.content.chat.speaker.unknown = Desconhecido

journal.window.content.chat.speaker.you = Você

journal.window.content.chat.turn = **{ $speaker }:** { $text }

journal.window.content.desktop.activity.field.app = app: { $value }

journal.window.content.desktop.activity.field.app.id = app_id: { $value }

journal.window.content.desktop.activity.field.capability = capacidade: { $value }

journal.window.content.desktop.activity.field.cwd = cwd: { $value }

journal.window.content.desktop.activity.field.end = end_ms: { $value }

journal.window.content.desktop.activity.field.exe = exe: { $value }

journal.window.content.desktop.activity.field.kind = tipo: { $value }

journal.window.content.desktop.activity.field.method = método: { $value }

journal.window.content.desktop.activity.field.pane.title = pane_title: { $value }

journal.window.content.desktop.activity.field.path = caminho: { $value }

journal.window.content.desktop.activity.field.session = sessão: { $value }

journal.window.content.desktop.activity.field.start = start_ms: { $value }

journal.window.content.desktop.activity.field.state = estado: { $value }

journal.window.content.desktop.activity.field.status = status: { $value }

journal.window.content.desktop.activity.field.stream = fluxo: { $value }

journal.window.content.desktop.activity.field.title = título: { $value }

journal.window.content.desktop.activity.field.url = url: { $value }

journal.window.content.desktop.activity.field.window = janela: { $value }

journal.window.content.desktop.activity.heading = atividade da área de trabalho

journal.window.content.document.absent = Não especificado neste documento

journal.window.content.document.asset.unnamed = Bem sem nome

journal.window.content.document.detail.applies = Aplica-se a: { $value }

journal.window.content.document.detail.timing = Prazo: { $value }

journal.window.content.document.party.unnamed = Parte sem nome

journal.window.content.document.section.assets = Bens e propriedades

journal.window.content.document.section.conditions = Condições e gatilhos

journal.window.content.document.section.dates = Datas importantes

journal.window.content.document.section.overview = Visão geral

journal.window.content.document.section.parties = Partes e funções

journal.window.content.document.section.provisions = Principais disposições

journal.window.content.document.section.summary = Resumo

journal.window.content.entity.aka = **Também conhecido como:** { $items }

journal.window.content.entity.description.none = *(Nenhuma descrição disponível)*

journal.window.content.entity.name.unnamed = Sem nome

journal.window.content.entity.tags = **Etiquetas:** { $items }

journal.window.content.entity.type.unknown = Desconhecido

journal.window.content.event.created = **Criado em:** { $date }

journal.window.content.event.heading.occurred = ### { $kind }: { $title }

journal.window.content.event.heading.planned = ### { $kind } (planejado): { $title }

journal.window.content.event.participants.occurred = **Participantes:** { $names }

journal.window.content.event.participants.planned = **Participantes esperados:** { $names }

journal.window.content.event.time.occurred = **Horário em que ocorreu:** { $start }

journal.window.content.event.time.occurred.range = **Horário em que ocorreu:** { $start } - { $end }

journal.window.content.event.time.scheduled = **Horário programado:** { $start }

journal.window.content.event.time.scheduled.range = **Horário programado:** { $start } - { $end }

journal.window.content.event.type.default = Evento

journal.window.content.import.attendees = Participantes: { $attendees }

journal.window.content.import.book.by = ## { $book }, de { $author }

journal.window.content.import.book.unknown = Livro desconhecido

journal.window.content.import.duration.min = { $minutes } min

journal.window.content.import.event.untitled = Evento sem título

journal.window.content.import.links = Links: { $links }

journal.window.content.import.loc = Posição { $location }

journal.window.content.import.location = Local: { $location }

journal.window.content.import.note.line = Nota: { $content }

journal.window.content.import.note.untitled = Nota sem título

journal.window.content.import.page = Página { $page }

journal.window.content.import.tags = Etiquetas: { $tags }

journal.window.content.objects.class.bird = pássaro

journal.window.content.objects.class.bottle = garrafa

journal.window.content.objects.class.bowl = tigela

journal.window.content.objects.class.car = carro

journal.window.content.objects.class.cell.phone = celular

journal.window.content.objects.class.cup = copo

journal.window.content.objects.class.laptop = notebook

journal.window.content.objects.class.person = pessoa

journal.window.content.objects.class.tie = gravata

journal.window.content.objects.class.truck = caminhão

journal.window.content.objects.class.tv = tv

journal.window.content.objects.count = { $name } ×{ $count }

journal.window.content.objects.line = **Objetos:** { $summary }

journal.window.content.observation.observed = - { $content } (observado: { $day })

journal.window.content.possible.name = possível nome: { $name }

journal.window.content.protected.video.body = Uma janela do { $service } esteve na tela por cerca de { $duration } enquanto a recepção (tela e áudio) estava em pausa.

journal.window.content.protected.video.body.app = Uma janela do { $service } esteve na tela no { $app } por cerca de { $duration } enquanto a recepção (tela e áudio) estava em pausa.

journal.window.content.protected.video.body.app.title = Uma janela do { $service } esteve na tela no { $app }, com o título "{ $title }", por cerca de { $duration } enquanto a recepção (tela e áudio) estava em pausa.

journal.window.content.protected.video.body.title = Uma janela do { $service } esteve na tela, com o título "{ $title }", por cerca de { $duration } enquanto a recepção (tela e áudio) estava em pausa.

journal.window.content.protected.video.heading = ## Vídeo protegido: { $service }

journal.window.content.protected.video.minutes = { $quantity ->
        [one] { $quantity } minuto
        [many] { $quantity } de minutos
       *[other] { $quantity } minutos
    }

journal.window.content.raw.screen.category = **Categoria:** { $category }

journal.window.content.raw.screen.meeting = **Reunião** ({ $platform })

journal.window.content.raw.screen.participants = **Participantes:**

journal.window.content.raw.screen.share = **Compartilhamento de tela:**

journal.window.content.raw.screen.share.by = **Compartilhamento de tela por { $presenter }:**

journal.window.content.raw.screen.unknown = desconhecido

journal.window.content.raw.screen.unknown.title = Desconhecido

journal.window.content.screen.entities.heading = ## Entidades

journal.window.content.screen.entities.none = Não especificado

journal.window.content.screen.entity.default = Entidade

journal.window.content.workout.calories = { $kcal } kcal

journal.window.content.workout.distance = { $km } km

journal.window.content.workout.duration.h = { $hours } h

journal.window.content.workout.duration.hm = { $hours } h { $minutes } min

journal.window.content.workout.duration.m = { $minutes } min

journal.window.content.workout.elapsed = { $duration } decorridos

journal.window.content.workout.elevation = ganho de elevação { $m } m

journal.window.content.workout.flag.commute = deslocamento

journal.window.content.workout.flag.manual = inserido manualmente

journal.window.content.workout.heading = ## Treino do Strava: { $name }

journal.window.content.workout.hr.avg = frequência cardíaca média { $avg } bpm

journal.window.content.workout.hr.avg.max = frequência cardíaca média { $avg } bpm, máxima { $max } bpm

journal.window.content.workout.hr.max = frequência cardíaca máxima { $max } bpm

journal.window.content.workout.more = mais do Strava:

journal.window.content.workout.moving = { $duration } em movimento

journal.window.content.workout.name.default = treino

journal.window.content.workout.power.avg = potência média { $avg } W

journal.window.content.workout.power.avg.weighted = potência média { $avg } W, ponderada { $weighted } W

journal.window.content.workout.power.weighted = potência ponderada { $weighted } W

journal.window.content.workout.recorded = conforme registrado pelo Strava: { $details }

journal.window.content.workout.started = início { $time }

journal.window.items.action.clear.filter = limpar filtro

journal.window.items.action.show.all = mostrar tudo

journal.window.items.audio.player.label = áudio da gravação

journal.window.items.count.pages = { $quantity ->
        [one] { $count } página
        [many] { $count } de páginas
       *[other] { $count } páginas
    }

journal.window.items.empty.action.import = abrir importação

journal.window.items.empty.action.sources = abrir fontes

journal.window.items.empty.filter = nada aqui corresponde a esse filtro.

journal.window.items.empty.folder.kind.off = a opção "{ $kind }" está desativada para { $folder }. ative-a para esta pasta no app solstone nesse dispositivo.

journal.window.items.empty.journal.body = documentos, notas, transcrições, fotos e capturas de tela das suas pastas, importações e dispositivos aparecem aqui quando estão no seu diário.

journal.window.items.empty.journal.heading = ainda não há nada para explorar por tipo

journal.window.items.empty.kind = ainda não há { $kind } no seu diário.

journal.window.items.empty.scope.kind = ainda não há { $kind } de { $scope }.

journal.window.items.empty.sub = ainda não há nada em { $sub }.

journal.window.items.error.item = não foi possível carregar esse item.

journal.window.items.error.list = não foi possível carregar os itens.

journal.window.items.error.more = não foi possível carregar mais itens. tente novamente.

journal.window.items.filter.label = filtrar itens

journal.window.items.filter.placeholder = filtrar por título, arquivo ou prévia

journal.window.items.filters.toggle = filtro

journal.window.items.filters.toggle.on = filtro: ativado

journal.window.items.import.generic = arquivos importados

journal.window.items.kind.documents = documentos

journal.window.items.kind.notes = notas

journal.window.items.kind.photos = fotos

journal.window.items.kind.screenshots = capturas de tela

journal.window.items.kind.transcripts = transcrições

journal.window.items.list.label = lista de itens

journal.window.items.loading = carregando itens…

journal.window.items.loading.detail = carregando item…

journal.window.items.notice.degraded = não foi possível ler alguns itens no momento, então esta lista pode estar incompleta.

journal.window.items.notice.scope.missing = essa pasta ou importação não está mais na lista.

journal.window.items.photo.untitled = foto

journal.window.items.reader.ai.description = descrição gerada

journal.window.items.reader.choose = escolha um item para lê-lo aqui.

journal.window.items.reader.close = fechar

journal.window.items.reader.imported = importado: { $day }

journal.window.items.reader.jump.to = ir para

journal.window.items.reader.merged.fallback = não foi possível separar os vários itens desta entrada, então eles aparecem juntos aqui.

journal.window.items.reader.no.description = ainda não há descrição salva para esta imagem.

journal.window.items.reader.open.day = abrir em lembranças

journal.window.items.reader.open.photo.day = abrir este dia

journal.window.items.reader.screen.text = texto nesta captura de tela

journal.window.items.reader.truncated = este item é grande, então só a primeira parte é mostrada aqui. abra-o na página de lembranças para ver o resto.

journal.window.items.response.error.invalid.item = esse endereço de item não foi reconhecido.

journal.window.items.response.error.invalid.kind = esse tipo de item não foi reconhecido.

journal.window.items.response.error.invalid.scope = esse filtro de fonte não foi reconhecido.

journal.window.items.response.error.item.not.found = esse item não está mais no seu diário.

journal.window.items.response.error.owner.required = esta visualização está disponível apenas para o titular do diário.

journal.window.items.retry = tentar novamente

journal.window.items.scope.all = tudo

journal.window.items.scope.group.folders = pastas

journal.window.items.scope.group.imports = importações

journal.window.items.scope.label = fonte

journal.window.items.screenshot.untitled = captura de tela

journal.window.items.show.more = mostrar mais (restantes: { $remaining })

journal.window.items.source.email = e-mail

journal.window.items.source.import = importação

journal.window.items.source.obsidian = Obsidian

journal.window.items.source.photos = Fotos

journal.window.items.source.recording = gravação

journal.window.items.source.screenshots = capturas de tela

journal.window.items.sub.all = tudo

journal.window.items.sub.audio = áudio

journal.window.items.sub.devices = dispositivos

journal.window.items.sub.folders = pastas

journal.window.items.sub.imported = importados

journal.window.items.sub.obsidian = Obsidian

journal.window.items.sub.pdf = PDFs

journal.window.items.sub.text = texto

journal.window.items.sub.text.transcripts = transcrições em texto

journal.window.items.sub.word.other = Word e outros

journal.window.items.subtitle = documentos, notas, transcrições, fotos e capturas de tela em todo o seu diário.

journal.window.items.tabs.kind.label = tipo de item

journal.window.items.tabs.sub.label = filtrar dentro do tipo

journal.window.items.title = itens

journal.window.pin.offer.action.pin = { $view ->
    [body] fixar visualização do corpo
    [map] fixar mapa
    [speakers] fixar quem falou
   *[other] fixar { $view_name }
    }

journal.window.pin.offer.body.text = seu diário agora tem entradas na visualização do corpo.

journal.window.pin.offer.experiences.text = seu diário agora tem vivências.

journal.window.pin.offer.import.apple.text = sua exportação do app Saúde adicionou entradas na visualização do corpo.

journal.window.pin.offer.import.strava.text = sua exportação do Strava adicionou entradas na visualização do corpo.

journal.window.pin.offer.items.text = seu diário agora tem itens para explorar por tipo.

journal.window.pin.offer.map.location.text = seu diário agora tem localização no mapa.

journal.window.pin.offer.map.text = seu diário agora tem lugares no mapa.

journal.window.pin.offer.not.now = agora não

journal.window.pin.offer.open.body = abrir visualização do corpo

journal.window.pin.offer.pinned = { $view ->
    [body] a visualização do corpo está fixada.
    [map] o mapa está fixado.
    [speakers] a página de quem falou está fixada.
   *[other] a página "{ $view_name }" está fixada.
    }

journal.window.pin.offer.speakers.named.text = seu diário agora tem vozes na página de quem falou.

journal.window.pin.offer.speakers.text = seu diário agora tem vozes sem nome na página de quem falou.

journal.window.pin.offer.undo = desfazer

journal.window.status.report.failed = falha no relatório de estado

journal.window.status.report.unavailable = relatório de estado indisponível

journal.window.talent.pulse.body.unavailable = não foi possível resumir sua atividade recente.

journal.window.talent.pulse.gap.activities.read = não foi possível carregar as atividades de { $facet }: { $error }

journal.window.talent.pulse.gap.activity.empty = atividade concluída sem faceta ou id: (nenhum)

journal.window.talent.pulse.gap.activity.id = atividade concluída sem faceta ou id: { $activity }

journal.window.talent.pulse.gap.activity.missing = registro de atividade não encontrado: { $facet }/{ $activity }

journal.window.talent.pulse.gap.awareness.current = não foi possível ler a percepção atual: { $error }

journal.window.talent.pulse.gap.awareness.import = não foi possível ler a percepção de importação: { $error }

journal.window.talent.pulse.gap.day = trabalho concluído sem o dia de origem

journal.window.talent.pulse.gap.recent = não foi possível ler as entidades recentes: { $error }

journal.window.talent.pulse.gap.segment.id = segmento concluído sem id de segmento

journal.window.talent.pulse.gap.segment.missing = não foi possível encontrar o segmento concluído { $segment }

journal.window.talent.pulse.gap.segment.summary = nenhum resumo de atividade para o segmento { $segment }

journal.window.talent.pulse.gap.sense.invalid = indício da avaliação inválido para o segmento { $segment }

journal.window.talent.pulse.gap.sense.limit = não foi possível ler o indício da avaliação do segmento { $segment }: a avaliação de sentido excede o limite de contexto

journal.window.talent.pulse.gap.sense.read = não foi possível ler o indício da avaliação do segmento { $segment }: { $error }

journal.window.talent.pulse.title.unavailable = resumo indisponível

journal.window.talent.story.line.message.owner = Dito em uma mensagem de { $date }: "{ $quote }"

journal.window.talent.story.line.owner = Dito: "{ $quote }"

journal.window.talent.story.message.agent = Seu agente disse em uma mensagem de { $date }: "{ $quote }"

journal.window.talent.story.message.owner = Você disse em uma mensagem de { $date }: "{ $quote }"

journal.window.talent.story.notes.date.missing = data da mensagem indisponível

journal.window.talent.story.notes.date.missing.sender = { $sender } · data da mensagem indisponível

journal.window.talent.story.notes.heading = notas de tela (não verificadas)

journal.window.talent.story.notes.recorded = registro: { $date }

journal.window.talent.story.notes.recorded.app = registro: { $date } · { $app }

journal.window.talent.story.speech.named = { $name } disse: "{ $quote }"

journal.window.talent.story.speech.numbered = A pessoa { $speaker } disse: "{ $quote }"

journal.window.talent.story.speech.owner = Você disse: "{ $quote }"

journal.window.talent.story.speech.unknown = Uma pessoa não identificada disse: "{ $quote }"

journal.window.agents.permission.changes.apply = as alterações valem a partir da próxima solicitação dele.

journal.window.backup.copy.operation.reason.labels.backup.running = uma tarefa de backup está em execução, então nada foi desativado nem excluído. aguarde terminar e tente novamente.

journal.window.backup.copy.operation.reason.labels.teardown.not.started = não foi possível iniciar a desativação e a exclusão do seu backup. nenhuma alteração no backup foi feita. tente novamente e, se ainda não iniciar, procure ajuda.

journal.window.backup.copy.operation.reason.labels.teardown.partial = a desativação e a exclusão do seu backup pararam no meio, então parte ou tudo pode ter sido excluído. se o backup ainda estiver ativado, tente novamente para terminar. se parar de novo, procure ajuda.

journal.setup.restore.reason.configuration.unconfirmed = seu diário foi restaurado, mas não foi possível confirmar as configurações de backup dele. abra seu diário e verifique se o backup criptografado está ativado.

journal.window.agents.activity.tally.deleted = { $quantity ->
    [one] { $number_start }{ $count }{ $number_end } original excluído
    [many] { $number_start }{ $count }{ $number_end } de originais excluídos
   *[other] { $number_start }{ $count }{ $number_end } originais excluídos
    }

journal.window.agents.activity.tally.empty = { $quantity ->
    [one] { $number_start }{ $count }{ $number_end } sem correspondência
    [many] { $number_start }{ $count }{ $number_end } sem correspondência
   *[other] { $number_start }{ $count }{ $number_end } sem correspondência
    }

journal.window.agents.activity.tally.error = { $quantity ->
    [one] { $number_start }{ $count }{ $number_end } não concluída
    [many] { $number_start }{ $count }{ $number_end } não concluídas
   *[other] { $number_start }{ $count }{ $number_end } não concluídas
    }

journal.window.agents.activity.tally.refused = { $quantity ->
    [one] { $number_start }{ $count }{ $number_end } recusada
    [many] { $number_start }{ $count }{ $number_end } recusadas
   *[other] { $number_start }{ $count }{ $number_end } recusadas
    }

journal.window.agents.activity.tally.replayed = { $quantity ->
    [one] { $number_start }{ $count }{ $number_end } já armazenada
    [many] { $number_start }{ $count }{ $number_end } já armazenadas
   *[other] { $number_start }{ $count }{ $number_end } já armazenadas
    }

journal.window.agents.activity.tally.served = { $quantity ->
    [one] { $number_start }{ $count }{ $number_end } entregue
    [many] { $number_start }{ $count }{ $number_end } entregues
   *[other] { $number_start }{ $count }{ $number_end } entregues
    }

journal.window.agents.activity.tally.stored = { $quantity ->
    [one] { $number_start }{ $count }{ $number_end } armazenada
    [many] { $number_start }{ $count }{ $number_end } armazenadas
   *[other] { $number_start }{ $count }{ $number_end } armazenadas
    }

journal.window.agents.activity.tally.uncertain = { $quantity ->
    [one] { $number_start }{ $count }{ $number_end } desfecho desconhecido
    [many] { $number_start }{ $count }{ $number_end } de desfechos desconhecidos
   *[other] { $number_start }{ $count }{ $number_end } desfechos desconhecidos
    }

journal.window.agents.connection.replay.disconnected.route = { $route ->
    [local] seu diário desconectou { $agent_name } no computador do seu diário porque o token usado para manter a conexão foi usado duas vezes. conecte de novo com um novo código de pareamento.
    [lan] seu diário desconectou { $agent_name } na sua rede porque o token usado para manter a conexão foi usado duas vezes. conecte de novo com um novo código de pareamento.
    [relay] seu diário desconectou { $agent_name } no solstone.me porque o token usado para manter a conexão foi usado duas vezes. conecte de novo com um novo código de pareamento.
    [byo] seu diário desconectou { $agent_name } no seu próprio domínio porque o token usado para manter a conexão foi usado duas vezes. conecte de novo com um novo código de pareamento.
   *[other] seu diário desconectou { $agent_name } porque o token usado para manter a conexão foi usado duas vezes. conecte de novo com um novo código de pareamento.
    }

journal.window.agents.memory.receipt.erase.when = { $when ->
    [today] será apagada hoje a menos que você a recupere.
    [tomorrow] será apagada amanhã a menos que você a recupere.
   *[date] será apagada em { $erase_day } a menos que você a recupere.
    }

journal.window.backup.copy.destination.edit.refusals.setup.cut.short = uma configuração inicial anterior nesse destino foi interrompida e não pode ser concluída, então nada foi salvo. use uma pasta vazia no seu bucket.

journal.window.backup.copy.destination.existing.action = usar este backup

journal.window.backup.copy.destination.existing.back = informar outro destino

journal.window.backup.copy.destination.existing.lead = seu diário já tem um backup lá. se você o usar, as novas cópias serão adicionadas às que já estão nele.

journal.window.backup.copy.destination.existing.saved = salvo. seu diário já tem um backup lá, então você vai receber uma pergunta sobre ele quando ativar o backup.

journal.window.backup.copy.destination.existing.shared = se uma cópia do seu diário em outro computador também fizer backup lá, os dois computadores compartilham um único backup: desativar e excluir o backup em qualquer um deles exclui para os dois.

journal.window.backup.copy.destination.existing.title = usar o backup que já está lá?

journal.window.backup.copy.destination.in.use.saved = ativar o backup usa o destino que você salvou:

journal.window.backup.copy.destination.in.use.unsaved = salve este destino antes de ativar o backup, ou esvazie estes campos para usar o que você salvou:

journal.window.backup.copy.destination.in.use.unsaved.first = salve este destino antes de ativar o backup.

journal.window.backup.copy.destination.reason.labels.repository.key.refused = já existe um backup lá que sua chave de recuperação não consegue abrir. escolha outro destino.

journal.window.backup.copy.destination.reason.labels.setup.cut.short = uma configuração inicial anterior nesse destino foi interrompida e não pode ser concluída. use uma pasta vazia no seu bucket.

journal.window.backup.copy.operation.reason.labels.backup.changed = algo mudou no seu backup ou no seu diário enquanto isto estava em execução, então esta tentativa não excluiu nada. tente novamente.

journal.window.backup.copy.operation.reason.labels.backup.unread = seu diário não consegue saber pelo próprio registro o que a liberação de espaço de mídia moveu para o seu backup, e não conseguiu examinar seu backup para descobrir, então esta tentativa não excluiu nada. tente novamente e, se continuar parando, verifique sua conexão e o armazenamento do seu backup.

journal.window.backup.copy.operation.reason.labels.portal.error = o portal de serviços não deu uma resposta que seu diário pudesse usar. tente novamente em instantes.

journal.window.backup.copy.operation.reason.labels.restored.unconfirmed = seu diário foi restaurado, mas não foi possível confirmar as configurações de backup dele. verifique se o backup criptografado está ativado.

journal.window.backup.offload.restore.unreadable.file = não foi possível ler do seu backup

journal.window.backup.offload.restore.unreadable.files = { $files_quantity ->
    [one] não foi possível ler { $files } arquivo do seu backup.
    [many] não foi possível ler { $files } de arquivos do seu backup.
   *[other] não foi possível ler { $files } arquivos do seu backup.
    }

journal.window.backup.offload.restore.unreadable.heading = não foi possível restaurar tudo

journal.window.backup.offload.restore.unreadable.step = escolha "restaurar este dia" para tentar novamente. se isso não trouxer tudo de volta, procure ajuda. até tudo estar de volta, deixe seu backup como está: não o desative nem altere o destino dele. ele pode guardar a única cópia do que não voltou.

journal.window.backup.response.backup.refusal.your.destination.changed.since = seu destino de backup mudou desde que a pergunta foi feita, então nada foi ativado nem salvo.

journal.window.backup.response.destination.result.message.saved.without.being.checked = salvo, mas não verificado: o programa de backup não iniciou

journal.window.backup.response.destination.result.message.your.journal.already.has.a.backup = seu diário já tem um backup lá

journal.window.backup.status.check.unfinished.date.known = não foi possível concluir, { $recorded_at }

journal.window.backup.status.check.unfinished.date.unknown = não foi possível concluir, data desconhecida

journal.window.backup.status.check.unfinished.weekly.date.known = não foi possível concluir, { $recorded_at }. seu diário verifica de novo toda semana.

journal.window.backup.status.check.unfinished.weekly.date.unknown = não foi possível concluir, data desconhecida. seu diário verifica de novo toda semana.

journal.window.backup.status.last.attempt.completed.next.due = { $state ->
    [passed] seu último backup terminou: { $completed_at }. o próximo era previsto para { $due_at } e ainda não terminou.
   *[ahead] seu último backup terminou: { $completed_at }. o próximo está previsto para { $due_at }.
    }

journal.window.backup.status.no.message = nenhuma mensagem de erro foi salva com este item.

journal.window.backup.status.schedule.next.due = { $state ->
    [passed] o próximo backup era previsto para { $due_at } e ainda não terminou.
   *[ahead] o próximo backup está previsto para { $due_at }.
    }

journal.window.backup.status.step.check.cannot.finish = a verificação não conseguiu terminar. isso não significa que seu backup esteja danificado, mas procure ajuda com este problema.

journal.window.backup.status.step.check.computer.online = verifique se o computador do seu diário está online. se estiver, procure ajuda.

journal.window.backup.status.step.check.not.explained = uma versão mais antiga do seu diário não salvou o motivo pelo qual esta verificação falhou, então isso não diz se seu backup está danificado. se a próxima verificação semanal passar, este aviso some. se continuar aqui depois disso, procure ajuda.

journal.window.backup.status.step.check.storage = se o seu armazenamento ou as credenciais dele mudaram, escolha "alterar destino" em backup. para qualquer outra coisa, procure ajuda.

journal.window.backup.status.step.find.storage = verifique se seu bucket e sua pasta ainda estão lá. se mudaram de lugar, escolha "alterar destino" em backup. se sumiram, procure ajuda antes de configurar um novo.

journal.window.backup.status.step.get.help = procure ajuda com este problema.

journal.window.backup.status.step.key.is.kept = seu diário guarda esta chave por conta própria. ela não é sua chave de recuperação, então não há nada para você verificar ou substituir. procure ajuda com este problema.

journal.window.backup.status.step.leave.damaged = a verificação encontrou danos na cópia de backup. procure ajuda com este problema e deixe o backup como está até lá: não o desative nem altere o destino dele. para ter uma cópia separada do que ainda está no seu diário, exporte-o.

journal.window.backup.status.step.leave.replaced.storage = esta verificação foi do armazenamento que você usava antes. alguns originais mais antigos podem estar só lá, então deixe-o como está e procure ajuda com este problema.

journal.window.backup.status.step.link.again = se esta for uma cópia antiga do seu diário, pare-a e não a vincule. caso contrário, abra a página de backup e escolha "configurar backup" para vincular de novo. se sol pbc não guardar mais seu backup antigo, isso começa um novo. se o vínculo for recusado de novo, procure ajuda.

journal.window.backup.status.step.moved.computer = se você moveu seu diário para outro computador, não há nada para fazer aqui. se você quiser fazer backup a partir deste, ou não souber de outra cópia, procure ajuda antes de configurar o backup de novo.

journal.window.backup.status.step.reload = recarregue esta página para tentar novamente. se isto continuar, procure ajuda.

journal.window.backup.status.step.restart.computer = reinicie o computador do seu diário. se isto continuar, procure ajuda.

journal.window.backup.status.step.stay.online = mantenha seu diário online até um backup terminar. se ainda estourar o tempo limite, procure ajuda.

journal.window.backup.status.step.try.by.hand = escolha "fazer backup agora" em backup para tentar novamente. se isto acontecer de novo, procure ajuda.

journal.window.backup.status.step.turn.on.in.portal = ative lá e o backup retoma sozinho. 30 dias depois de o backup criptografado parar, sol pbc exclui o backup que guarda.

journal.window.backup.status.step.turn.on.in.portal.then.try = ative lá e depois escolha "fazer backup agora" em backup. 30 dias depois de o backup criptografado parar, sol pbc exclui o backup que guarda.

journal.window.backup.status.step.wait = seu diário tenta novamente sozinho. se isto continuar, procure ajuda.

journal.window.backup.teardown.question.again = o que seu diário encontrou não corresponde ao que você confirmou, então verifique isto de novo. parte do que está no seu backup pode não existir em nenhum outro lugar. esta tentativa não excluiu nada.

journal.window.backup.teardown.question.copies = { $files_quantity ->
    [one] a liberação de espaço de mídia copiou { $files } original mais antigo ({ $details }) para o seu backup, e seu diário não consegue associá-lo a uma gravação que ainda tenha.
    [many] a liberação de espaço de mídia copiou { $files } de originais mais antigos ({ $details }) para o seu backup, e seu diário não consegue associá-los a gravações que ainda tenha.
   *[other] a liberação de espaço de mídia copiou { $files } originais mais antigos ({ $details }) para o seu backup, e seu diário não consegue associá-los a gravações que ainda tenha.
    }

journal.window.backup.teardown.question.details.day = { $size }, envio em { $date }

journal.window.backup.teardown.question.details.range = { $size }, envio de { $first } a { $last }

journal.window.backup.teardown.question.details.undated = { $size }, data de envio desconhecida

journal.window.backup.teardown.question.keep = excluir seu backup exclui tudo isto também. seu diário não consegue restaurar isto do seu backup, então restaurar tudo primeiro não vai salvar isto. para manter isto, mantenha seu backup. para parar novos backups sem excluir nada, pause o backup em vez disso.

journal.window.backup.teardown.question.lead = parte do que está no seu backup pode não existir em nenhum outro lugar, então seu diário parou para conferir com você. esta tentativa não excluiu nada.

journal.window.backup.teardown.question.others = { $backups_quantity ->
    [one] o armazenamento do seu backup também guarda { $backups } backup ({ $details }) que seu diário não reconhece.
    [many] o armazenamento do seu backup também guarda { $backups } de backups ({ $details }) que seu diário não reconhece.
   *[other] o armazenamento do seu backup também guarda { $backups } backups ({ $details }) que seu diário não reconhece.
    }

journal.window.backup.teardown.question.size.unknown = tamanho desconhecido

journal.window.backup.teardown.question.unlooked = seu diário não conseguiu examinar seu backup inteiro, então pode haver coisas lá que ele não conhece.

journal.window.backup.copy.destination.edit.refusals.access = seu armazenamento recusou o acesso, então nada foi salvo. verifique o nome do bucket e se estas credenciais podem ler, gravar e excluir arquivos lá.

journal.window.backup.copy.destination.edit.refusals.backup.key.refused = seu armazenamento aceitou estas credenciais, mas a própria chave do seu diário não conseguiu abrir o backup lá, então nada foi salvo. procure ajuda com este problema.

journal.window.backup.copy.destination.reason.labels.access = seu armazenamento recusou o acesso. verifique o nome do bucket e se estas credenciais podem ler, gravar e excluir arquivos lá.

journal.window.backup.copy.destination.reason.labels.credentials.refused = o destino recusou as credenciais. verifique-as e tente novamente.

journal.window.backup.copy.management.rotate.failed.changing = a substituição por uma nova chave de recuperação não terminou. escolha "ver a chave de recuperação" e salve a nova chave, e guarde a antiga também. substitua a chave novamente para terminar com a mesma nova chave. se isso não funcionar, procure ajuda.

journal.window.backup.copy.management.rotate.failed.replaced = escolha "ver a chave de recuperação" e salve a chave que aparecer. ela é sua chave de recuperação agora e pode restaurar seu diário depois que um backup feito com ela terminar.

journal.window.backup.copy.management.rotate.failed.unchanged = sua chave de recuperação não foi substituída. guarde a que você salvou.

journal.window.backup.copy.management.status.labels.last.prune.failed = não terminou

journal.window.backup.copy.offload.restore.reason.labels.destination.admission.failed = seu diário não conseguiu abrir seu backup.

journal.window.backup.copy.offload.restore.reason.labels.hosted.entitlement.inactive = o backup criptografado não está ativado no portal de serviços, então a restauração da mídia parou.

journal.window.backup.copy.offload.restore.reason.labels.segment.identity = seu diário não conseguiu associar alguns arquivos a uma das gravações dele, então eles não foram restaurados.

journal.window.backup.copy.operation.reason.labels.backup.setup.changed = a configuração do seu backup mudou antes de a substituição por uma nova chave de recuperação terminar, então substituir a chave novamente não consegue concluir isso. escolha "ver a chave de recuperação" e salve a nova chave, e guarde a antiga também. depois procure ajuda.

journal.window.backup.copy.operation.reason.labels.destination.changed = as configurações do seu backup mudaram enquanto isso estava em execução, então ele parou. tente novamente.

journal.window.backup.copy.operation.reason.labels.journal.busy = outra alteração no seu diário ainda está em andamento. tente novamente em breve.

journal.window.backup.copy.operation.reason.labels.pds.recovery.bound = sua chave de recuperação não pode ser substituída porque o servidor de dados pessoais do seu diário depende dela.

journal.window.backup.copy.operation.reason.labels.recovery.key.refused = a chave de recuperação que seu diário tem não abre este backup, então a chave não pode ser substituída aqui. procure ajuda com este problema.

journal.window.backup.copy.operation.reason.labels.teardown.unknown = seu diário não consegue dizer até onde a desativação foi, então parte ou tudo do seu backup pode ter sido excluído. reinicie seu diário e abra o backup novamente. se o backup ainda estiver ativado, tente novamente para terminar.

journal.window.backup.offload.restore.step.again = nada foi removido do seu backup. tente novamente e, se acontecer de novo, procure ajuda.

journal.window.backup.offload.restore.step.conflict = se o arquivo no seu diário não for o que você quer, procure ajuda. até lá, deixe seu backup como está.

journal.window.backup.offload.restore.step.keep = procure ajuda com este problema. até lá, deixe seu backup como está: não o desative nem altere o destino dele. ele pode guardar a única cópia do que não voltou.

journal.window.backup.offload.restore.step.online = nada foi removido do seu backup. verifique se o computador do seu diário está online e tente novamente. se acontecer de novo, procure ajuda.

journal.window.backup.offload.restore.step.portal = ative lá e tente novamente. 30 dias depois que o backup criptografado parou, sol pbc exclui o backup que guarda.

journal.window.backup.offload.restore.step.restart = nada foi removido do seu backup. reinicie seu diário e tente novamente. se acontecer de novo, procure ajuda.

journal.window.backup.offload.restore.step.space = nada foi removido do seu backup. libere um pouco de espaço no computador do seu diário e tente novamente. se acontecer de novo, procure ajuda.

journal.window.backup.offload.stopped.step.daily = ela não remove um arquivo original até que a cópia dele no seu backup seja verificada. ela tenta de novo todo dia. se isso continuar, procure ajuda.

journal.window.backup.offload.stopped.step.once = ela não remove um arquivo original até que a cópia dele no seu backup seja verificada. procure ajuda se acontecer de novo.

journal.window.backup.response.destination.result.message.the.destination.refused.access = o destino recusou o acesso

journal.window.backup.restored.aside = { $files_quantity ->
        [one] a restauração do seu diário separou { $files } arquivo que não pôde ser associado a uma gravação. ele pode ser uma gravação que você quer de volta, ou uma cópia de algo que você apagou desde então.
        [many] a restauração do seu diário separou { $files } de arquivos que não puderam ser associados a uma gravação. eles podem ser gravações que você quer de volta, ou cópias de algo que você apagou desde então.
       *[other] a restauração do seu diário separou { $files } arquivos que não puderam ser associados a uma gravação. eles podem ser gravações que você quer de volta, ou cópias de algo que você apagou desde então.
    }

journal.window.backup.restored.aside.step = { $files_quantity ->
        [one] procure ajuda para colocá-lo de volta ou removê-lo.
        [many] procure ajuda para colocá-los de volta ou removê-los.
       *[other] procure ajuda para colocá-los de volta ou removê-los.
    }

journal.window.backup.restored.aside.stored = { $files_quantity ->
        [one] o armazenamento do seu backup ainda pode guardá-lo também.
        [many] o armazenamento do seu backup ainda pode guardá-los também.
       *[other] o armazenamento do seu backup ainda pode guardá-los também.
    }

journal.window.backup.restored.hide = ocultar isto

journal.window.backup.restored.untold = { $files_quantity ->
        [one] quando seu diário foi restaurado, { $files } arquivo não voltou, e seu diário não consegue dizer se foi removido de propósito. procure ajuda para encontrá-lo, e mantenha o armazenamento do seu backup até que alguém tenha ajudado você a procurá-lo: ele ainda pode estar lá.
        [many] quando seu diário foi restaurado, { $files } de arquivos não voltaram, e seu diário não consegue dizer se foram removidos de propósito. procure ajuda para encontrá-los, e mantenha o armazenamento do seu backup até que alguém tenha ajudado você a procurá-los: eles ainda podem estar lá.
       *[other] quando seu diário foi restaurado, { $files } arquivos não voltaram, e seu diário não consegue dizer se foram removidos de propósito. procure ajuda para encontrá-los, e mantenha o armazenamento do seu backup até que alguém tenha ajudado você a procurá-los: eles ainda podem estar lá.
    }

journal.window.backup.restored.untold.unknown = quando seu diário foi restaurado, não foi possível verificar se falta algum arquivo. procure ajuda para procurar os que faltarem, e mantenha o armazenamento do seu backup até que alguém tenha ajudado você nessa busca: eles ainda podem estar lá.

journal.window.items.reader.photo.text = texto na foto

journal.window.items.reader.small.copy = cópia reduzida

journal.window.agents.activity.filters.waiting = estas escolhas ainda não foram aplicadas.

journal.window.agents.agent.gone = esse agente não está mais conectado.

journal.window.backup.offload.counting.again = última contagem: { $counted_at }. contando de novo agora.

journal.window.backup.status.last.attempt.completed.running = seu último backup terminou: { $completed_at }. um está em andamento agora.

journal.window.backup.status.link.failing.guide = quando o backup não está funcionando

journal.window.backup.status.schedule.running = um backup está em execução agora.

journal.window.items.show.newer = mostrar mais recentes (restantes: { $remaining })

journal.window.backup.offload.storage.elsewhere = seu diário fez backup de algumas gravações de { $dates } em um armazenamento anterior. mantenha esse armazenamento. se puder voltar para ele, você pode tentar restaurar essas gravações lá.

journal.window.backup.offload.storage.restore = seu diário vai tentar restaurar as gravações do backup que usa agora.

journal.window.backup.offload.storage.skipped = algumas gravações das quais seu diário fez backup em um armazenamento anterior não voltaram.

journal.window.backup.offload.storage.unknown = seu diário não consegue dizer qual backup guarda algumas gravações de { $dates }. mantenha qualquer armazenamento de backup anterior até saber.

journal.window.backup.offload.storage.elsewhere.days = { $days_quantity ->
    [one] seu diário fez backup de algumas gravações de { $days } dia em um armazenamento anterior. mantenha esse armazenamento. se puder voltar para ele, você pode tentar restaurar essas gravações lá.
    [many] seu diário fez backup de algumas gravações de { $days } de dias diferentes em um armazenamento anterior. mantenha esse armazenamento. se puder voltar para ele, você pode tentar restaurar essas gravações lá.
   *[other] seu diário fez backup de algumas gravações de { $days } dias diferentes em um armazenamento anterior. mantenha esse armazenamento. se puder voltar para ele, você pode tentar restaurar essas gravações lá.
}

journal.window.backup.offload.storage.unknown.days = { $days_quantity ->
    [one] seu diário não consegue dizer qual backup guarda algumas gravações de { $days } dia. mantenha qualquer armazenamento de backup anterior até saber.
    [many] seu diário não consegue dizer qual backup guarda algumas gravações de { $days } de dias diferentes. mantenha qualquer armazenamento de backup anterior até saber.
   *[other] seu diário não consegue dizer qual backup guarda algumas gravações de { $days } dias diferentes. mantenha qualquer armazenamento de backup anterior até saber.
}

journal.window.items.notice.degraded.days = não foi possível ler algo de { $days }, então esta lista pode estar incompleta.

journal.window.talent.story.speech.someone = Alguém disse: "{ $quote }"

journal.window.talent.story.speech.someone.more = { $said } "{ $quote }"

journal.window.agents.activity.asked.speaker.owner = o que você disse

journal.window.agents.activity.item.activity = uma atividade em { $name }

journal.window.agents.activity.partial = { $quantity ->
    [one] estes totais cobrem { $count } solicitação mais recente.
    [many] estes totais cobrem { $count } de solicitações mais recentes.
   *[other] estes totais cobrem { $count } solicitações mais recentes.
}

journal.window.backup.linked.chronicle = o backup parou porque chronicle é uma pasta vinculada. o backup não pode incluir o conteúdo dela.

journal.window.backup.linked.folders = o último backup salvou os links para estas pastas, mas deixou o conteúdo delas de fora: { $folders }

journal.window.backup.copy.action.labels.confirm.key = confirmar chave

journal.window.agents.permission.unsaved.count =
    { $quantity ->
        [one] { $count } alteração ainda não foi salva
        [many] { $count } de alterações ainda não foram salvas
       *[other] { $count } alterações ainda não foram salvas
    }

journal.window.backup.copy.management.rotate.confirm.leak = alguém que já abriu ou copiou seu backup ainda pode ler o que copiou. se essa pessoa também conseguir chegar ao lugar onde ele está armazenado, pode ler o restante dele e todos os backups mais novos, e talvez consiga excluir tudo.

journal.window.backup.copy.management.rotate.confirm.leak.hosted = o lugar onde seu backup está armazenado pode ser acessado por qualquer pessoa que consiga entrar no portal de serviços como você. se outra pessoa puder fazer isso, bloqueie o acesso dela lá antes de substituir sua chave. certifique-se de que só você consegue abrir seu e-mail, porque os códigos de acesso vão para lá. depois, remova do portal de serviços qualquer e-mail ou chave de acesso que não pertença a você e encerre a sessão em todos os outros dispositivos. se não conseguir remover algum deles, substitua sua chave mesmo assim e procure ajuda. agora, substitua sua chave, mesmo que você já tenha feito isso antes destas etapas. alguém que já abriu seu backup ainda pode, por até mais três dias, chegar ao lugar onde ele está armazenado e poderia encontrar sua nova chave no próximo backup. se alguém pode ter aberto seu backup, substitua sua chave mais uma vez depois de três dias.

journal.window.backup.copy.management.rotate.confirm.leak.own = para manter essa pessoa fora do seu armazenamento, primeiro termine de substituir sua chave e salve a nova. depois, crie novas credenciais no seu provedor de armazenamento, use "alterar destino" para inseri-las aqui e exclua as antigas lá imediatamente.

journal.window.backup.copy.management.rotate.confirm.leak.title = se outra pessoa puder ter sua chave antiga, substituí-la pode não ser suficiente

journal.window.backup.copy.management.rotate.confirm.leak.wait = termine isto primeiro. quando estiver concluído, você pode ler aqui como manter alguém fora do seu armazenamento.

journal.window.backup.copy.management.rotate.failed.left = sua chave de recuperação não foi substituída, porque a configuração do seu backup mudou ou não pôde ser verificada. escolha "substituir a chave de recuperação" novamente e leia primeiro o que aparecer. se isso acontecer de novo, procure ajuda.

journal.window.backup.copy.management.rotate.left.at = uma substituição de chave nunca terminou no seu armazenamento anterior, "{ $where }".

journal.window.backup.copy.management.rotate.left.body = você pode substituir sua chave aqui. se seu backup anterior ainda existir, ao fazer isso, seu diário vai abrir mão dele: não poderá mais usar esse backup, sua nova chave não o abrirá, e alguém com uma chave antiga ainda poderá abri-lo. caso você ainda possa precisar dele, procure ajuda primeiro.

journal.window.backup.copy.management.rotate.left.earlier = uma substituição de chave nunca terminou no seu armazenamento anterior.

journal.window.backup.copy.management.rotate.left.hosted = uma substituição de chave nunca terminou no seu backup criptografado anterior, operado por sol pbc.

journal.window.backup.copy.management.rotate.left.refused = seu diário não consegue fazer backup neste armazenamento, então nada foi salvo. esse armazenamento pode ter um backup que precisa de uma chave de recuperação anterior, ou não foi possível verificá-lo. tente novamente ou escolha outro bucket ou outra pasta. se isso não funcionar, procure ajuda.

journal.window.backup.copy.management.rotate.left.refused.enable = seu diário não consegue fazer backup neste armazenamento. ele tem um backup do qual seu diário abriu mão quando você substituiu sua chave de recuperação. escolha outro bucket ou outra pasta.

journal.window.backup.copy.management.rotate.left.refused.hosted = seu diário não consegue voltar ao seu backup criptografado anterior, operado por sol pbc, ou não foi possível verificá-lo. tente novamente e, se isso não funcionar, procure ajuda.
