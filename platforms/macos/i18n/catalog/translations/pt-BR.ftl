journal.mac.admin.terminal.failure.body = não foi possível abrir o Terminal. tente novamente.

journal.mac.admin.terminal.failure.terminal.missing = não foi possível encontrar o Terminal neste mac.

journal.mac.admin.terminal.failure.title = não foi possível abrir o terminal de administrador

journal.mac.admin.terminal.menu.item.title = abrir o terminal de administrador

journal.mac.app.journal = journal

journal.mac.backup.setup.hint = o backup mantém seu diário protegido. configure-o a partir do seu diário.

journal.mac.connection.invalid.response = o app do diário não conseguiu ler o que veio do seu diário.

journal.mac.connection.link.failed = o app do diário não conseguiu abrir seu diário no navegador. tente novamente.

journal.mac.connection.refused = o app do diário não conseguiu se conectar ao seu diário neste mac.

journal.mac.connection.timed.out = o app do diário esperou tempo demais pelo seu diário. tente novamente.

journal.mac.connection.unavailable = seu diário ainda não está pronto para o app do diário. tente novamente em instantes.

journal.mac.devices.add.device = parear um dispositivo

journal.mac.devices.cancel = cancelar

journal.mac.devices.close = fechar

journal.mac.devices.copied = copiado ✓

journal.mac.devices.copy.link = copiar link

journal.mac.devices.detail.network = { $network } · { $activity }

journal.mac.devices.detail.network.paired = { $network } · { $activity } · pareado em { $date }

journal.mac.devices.detail.paired = { $activity } · pareado em { $date }

journal.mac.devices.empty.body = pareie um dispositivo e ele passa a fazer parte do seu diário.

journal.mac.devices.empty.title = nenhum dispositivo ainda

journal.mac.devices.expires.in = expira em { $minutes }:{ $seconds }

journal.mac.devices.link.expired.body = abra um novo link para parear um dispositivo.

journal.mac.devices.link.expired.title = link expirado

journal.mac.devices.loading = carregando dispositivos...

journal.mac.devices.local.network.closed = fechado para dispositivos na sua rede

journal.mac.devices.local.network.closed.note = os dispositivos ainda podem parear pela sua rede privada quando ela estiver ativada. para parear um celular ou outro computador pela sua própria rede, abra seu diário para ela.

journal.mac.devices.local.network.closing.note = seu diário está se fechando para os dispositivos na sua rede. reabra-o aqui se quiser que dispositivos na mesma rede pareiem diretamente.

journal.mac.devices.local.network.failed = não foi possível alterar se o seu diário está aberto para dispositivos na sua rede. tente novamente.

journal.mac.devices.local.network.not.reachable = os dispositivos não conseguem se conectar ao seu diário agora.

journal.mac.devices.local.network.open = aberto para dispositivos na sua rede

journal.mac.devices.local.network.open.cta = abrir para dispositivos na sua rede

journal.mac.devices.model.last.seen = visto pela última vez { $time }

journal.mac.devices.model.last.seen.just.now = visto pela última vez agora há pouco

journal.mac.devices.model.last.seen.unknown = visto pela última vez: desconhecido

journal.mac.devices.model.never.connected = nunca se conectou

journal.mac.devices.model.status = estado { $status }

journal.mac.devices.network.home = este mac

journal.mac.devices.network.local = rede local

journal.mac.devices.not.ready.body = não foi possível carregar seus dispositivos agora. tente novamente em instantes.

journal.mac.devices.not.ready.title = os dispositivos não estão prontos

journal.mac.devices.not.running.body = inicie o diário e depois tente novamente.

journal.mac.devices.not.running.title = o diário não está em execução

journal.mac.devices.open.fresh.link = abrir um novo link

journal.mac.devices.paired.done = concluído

journal.mac.devices.paired.heading = "{ $label }" agora pode se conectar ao seu diário

journal.mac.devices.paired.heading.unnamed = um novo dispositivo agora pode se conectar ao seu diário

journal.mac.devices.paired.note = nesse dispositivo, verifique se ele mostra esta mesma marca e depois responda por lá. não foi você que pareou?

journal.mac.devices.paired.note.anywhere = nesse dispositivo, verifique se ele mostra esta mesma marca e depois responda por lá. ele pode se conectar ao seu diário de qualquer lugar. não foi você que pareou?

journal.mac.devices.paired.remove.failed = não foi possível desparear este dispositivo. tente novamente ou remova-o em dispositivos.

journal.mac.devices.paired.removed = despareado. o dispositivo não pode se conectar ao seu diário até ser pareado de novo.

journal.mac.devices.paired.unpair = desparear este dispositivo

journal.mac.devices.pairing.code = código de pareamento

journal.mac.devices.pairing.failed.title = não foi possível abrir o pareamento

journal.mac.devices.pairing.instructions = escaneie este código ou abra o link no dispositivo que você quer parear.

journal.mac.devices.pairing.link.label = link de pareamento

journal.mac.devices.pairing.local.network.closed.body = seu diário está fechado para dispositivos na sua rede, então outro dispositivo ainda não consegue se conectar a ele diretamente. abra seu diário para dispositivos na sua rede para continuar o pareamento, ou ative sua rede privada no seu diário para parear de qualquer lugar.

journal.mac.devices.pairing.local.network.closed.title = fechado para dispositivos na sua rede

journal.mac.devices.pairing.opening = abrindo o pareamento...

journal.mac.devices.pairing.title = parear um dispositivo

journal.mac.devices.pane.title = dispositivos

journal.mac.devices.peer.journals.header = outros diários

journal.mac.devices.remove = remover

journal.mac.devices.revoke.body = { $name } perde o acesso ao seu diário. você pode parear esse dispositivo de novo depois.{ $space1 }{ $detail }

journal.mac.devices.revoke.failed = não foi possível remover este dispositivo

journal.mac.devices.revoke.title = remover { $name }?

journal.mac.devices.try.again = tentar novamente

journal.mac.devices.unnamed.device = dispositivo sem nome

journal.mac.devices.unnamed.journal = diário sem nome

journal.mac.devices.your.devices.header = seus dispositivos

journal.mac.events.completed = configuração inicial ok

journal.mac.events.completed.duration = configuração inicial ok ({ $duration_ms }ms)

journal.mac.events.doctor.check = { $space0 }[{ $label }] { $name } - { $detail }

journal.mac.events.doctor.started = diagnóstico iniciado

journal.mac.events.doctor.status = diagnóstico: { $status }

journal.mac.events.doctor.summary = { $total ->
    [one] diagnóstico: { $total } verificação (falhas: { $failed }, avisos: { $warnings }, puladas: { $skipped })
    [many] diagnóstico: { $total } de verificações (falhas: { $failed }, avisos: { $warnings }, puladas: { $skipped })
   *[other] diagnóstico: { $total } verificações (falhas: { $failed }, avisos: { $warnings }, puladas: { $skipped })
    }

journal.mac.events.done = etapa { $step } concluída ({ $outcome })

journal.mac.events.done.duration = etapa { $step } concluída ({ $outcome }, { $duration_ms }ms)

journal.mac.events.fail = falha

journal.mac.events.failed = falha na configuração inicial

journal.mac.events.failed.step = falha na configuração inicial em { $failed_step }

journal.mac.events.malformed = [evento malformado] { $raw }

journal.mac.events.ok = ok

journal.mac.events.skip = pulada

journal.mac.events.skipped = etapa { $step } pulada

journal.mac.events.skipped.reason = etapa { $step } pulada ({ $reason })

journal.mac.events.started = a configuração inicial começou

journal.mac.events.started.version = a configuração inicial começou (versão { $version }, { $mode })

journal.mac.events.step = etapa: { $step }

journal.mac.events.step.failed = falha na etapa { $step }: { $message }

journal.mac.events.step.indexed = etapa { $index }/{ $total }: { $step }

journal.mac.events.unknown = desconhecida

journal.mac.events.unparseable = [linha não interpretável] { $raw }

journal.mac.events.unrecognized = [evento não reconhecido] { $raw }

journal.mac.events.warn = aviso

journal.mac.events.warning = { $space0 }aviso: { $text }

journal.mac.events.warning.fix = { $space0 }aviso: { $text } (correção: { $fix_hint })

journal.mac.first.run.model.setup.did.not.finish = a configuração inicial não terminou

journal.mac.first.run.model.setup.reported.completion.twice = a configuração inicial informou a conclusão duas vezes

journal.mac.first.run.model.setup.timed.out = tempo esgotado na configuração inicial

journal.mac.health.check.denied = negado

journal.mac.health.check.granted = permitido

journal.mac.health.check.microphone = microfone

journal.mac.health.check.screen.recording = gravação da tela

journal.mac.health.check.unknown.checking.permissions = desconhecido, verificando permissões

journal.mac.health.microphone.permission.help = abra Ajustes do Sistema › Privacidade e Segurança e permita Microfone para o { $product }

journal.mac.health.screen.permission.help = abra Ajustes do Sistema › Privacidade e Segurança e permita Gravação do Áudio do Sistema e da Tela para o { $product }

journal.mac.home.browser.explanation = este app mantém seu diário em execução neste mac. o próprio diário abre no seu navegador.

journal.mac.home.unconfigured = nada aqui ainda. o próximo passo é criar seu diário.

journal.mac.info.cfbundle.display.name = journal

journal.mac.info.cfbundle.name = journal

journal.mac.info.nshuman.readable.copyright = © 2026 { $company }. todos os direitos reservados.

journal.mac.local.endpoint.unavailable = seu diário ainda não está pronto para o app do diário. tente novamente em instantes.

journal.mac.location.cancel = cancelar

journal.mac.location.leave.setup.confirm = a configuração inicial é interrompida.

journal.mac.location.new.journal.hosted.share = se você restaurar o backup deste diário lá, o novo diário assume o backup, e este deixa de fazer backup até você ativar o backup novamente.

journal.mac.location.other.journals = outros diários neste mac

journal.mac.location.same.mark.template = os dois têm a mesma marca, então seus dispositivos se conectam ao que estiver em execução.

journal.mac.location.shared.hosted.template = o diário em { $path } compartilha este backup criptografado operado por { $company }, e só um pode usá-lo. se este diário deixar de fazer backup, ative o backup novamente no painel backup.

journal.mac.location.show.in.finder = mostrar no Finder

journal.mac.location.start.new.journal = começar um novo diário

journal.mac.location.start.new.journal.confirm.template = seu diário em { $path } para e continua lá, sem alterações. em seguida começa a configuração inicial, onde você pode restaurar de um backup.

journal.mac.location.start.new.journal.confirm.title = começar um novo diário?

journal.mac.location.start.new.journal.help = seu diário para e continua na pasta dele, sem alterações. durante a configuração inicial você pode restaurar de um backup, e pode voltar para este diário aqui.

journal.mac.location.switch.button = mudar

journal.mac.location.switch.confirm.template = seu diário em { $path } para e continua lá, sem alterações. você pode voltar para ele aqui.

journal.mac.location.switch.confirm.title.template = mudar para o diário em { $path }?

journal.mac.location.switch.to.journal = mudar para este diário

journal.mac.lock.action = remover o PIN do painel

journal.mac.lock.body = suas lembranças continuam no seu diário. o painel vai abrir sem PIN em todos os dispositivos.

journal.mac.lock.clear = remover o PIN

journal.mac.lock.failed = não foi possível remover o PIN do painel. tente novamente.

journal.mac.lock.off = o PIN do painel está desativado.

journal.mac.lock.title = remover o PIN do painel?

journal.mac.restart.journal.path.unreadable = falha ao reiniciar: não foi possível ler o caminho do diário

journal.mac.restart.restart.failed.journal.did.not.come.back = falha ao reiniciar: o diário não voltou

journal.mac.restart.restart.failed.journal.did.not.restart = falha ao reiniciar: o diário não reiniciou

journal.mac.runtime.bundle.missing = o ambiente de execução nativo do diário incluído no app está ausente em { $path }

journal.mac.runtime.child.admission.failed = não foi possível verificar a admissão do processo filho do diário

journal.mac.runtime.child.containment.pending = a contenção do processo filho do diário está em andamento

journal.mac.runtime.child.unconfigured = o processo filho do diário não está configurado

journal.mac.runtime.couldn.t.get.ready.continuing = não foi possível preparar { $library }; continuando

journal.mac.runtime.executable.missing = o executável nativo do { $product } incluído no app está ausente em { $path }

journal.mac.runtime.installer.readiness.gate.failed = não foi possível preparar o diário para este mac

journal.mac.runtime.journal.child.breaker.tripped = seu diário parou de repente várias vezes em um minuto

journal.mac.runtime.journal.child.containment.unresolved = seu diário parou, e não foi possível confirmar que todos os processos dele foram encerrados

journal.mac.runtime.journal.drive.cannot.run = seu diário não pode funcionar nesta unidade porque ela não consegue salvar arquivos do jeito que o diário precisa. use uma unidade formatada para mac para o seu diário.

journal.mac.runtime.journal.materialize.failed = não foi possível configurar seu diário. tente novamente e, se continuar acontecendo, instale o app do diário de novo a partir de solstone.app.

journal.mac.runtime.journal.readiness.timeout = o diário não ficou pronto a tempo

journal.mac.runtime.journal.setup.needed.before.upgrade = é preciso configurar o diário antes que a atualização possa continuar

journal.mac.runtime.journal.spawn.blocked.legacy.service = outra coisa está configurada para executar seu diário

journal.mac.runtime.journal.spawn.blocked.ports = as portas do diário ainda estão em uso

journal.mac.runtime.journal.spawn.port.check.failed = não foi possível verificar se as portas do diário estão livres

journal.mac.runtime.journal.spawn.port.held.elsewhere = seu diário não pode iniciar porque outro app está usando a conexão de que ele precisa neste mac. em um mac compartilhado, geralmente é o diário de outra conta.

journal.mac.runtime.journal.spawn.service.check.failed = não foi possível saber se outra coisa está executando seu diário

journal.mac.runtime.release.identity.missing = journal.app está sem uma identidade de versão válida

journal.mac.runtime.required.models.failed = { $command } falhou (código de saída { $exit_code }, término { $reason })

journal.mac.settings.backup = backup

journal.mac.settings.copied = copiado

journal.mac.settings.copy = copiar

journal.mac.settings.couldn.t.copy.select.the.text.and.copy.it = não foi possível copiar. selecione o texto e copie-o.

journal.mac.settings.disk.used = espaço usado em disco

journal.mac.settings.health = estado

journal.mac.settings.launch.the.journal.when.you.log.in = abrir o diário ao entrar

journal.mac.settings.location = local

journal.mac.settings.open.backup = abrir backup

journal.mac.settings.open.your.journal = abrir seu diário

journal.mac.settings.restart = reiniciar

journal.mac.settings.run.state = estado de execução

journal.mac.settings.run.state.link = estado de execução →

journal.mac.settings.start = iniciar

journal.mac.settings.startup = inicialização

journal.mac.settings.stop = parar

journal.mac.settings.the.journal.app.is.available = o app do diário { $version } está disponível.

journal.mac.settings.the.journal.update.check.failed = não foi possível buscar atualizações do diário.

journal.mac.settings.update.failed.with.version = não foi possível buscar atualizações. o app do diário { $version } foi encontrado antes.

journal.mac.settings.update.needs.attention = a atualização precisa de atenção

journal.mac.settings.view.journal.updates = ver atualizações do diário

journal.mac.settings.your.journal.at.a.glance = seu diário, num relance

journal.mac.settings.your.journal.mark.not.read.yet = seu diário, marca ainda não lida

journal.mac.setup.adopt.failed = não foi possível abrir este diário

journal.mac.setup.adopt.landing.line = nada foi movido. seu diário sempre esteve aqui. você o reconhece pela marca dele.

journal.mac.setup.adopt.opening = abrindo este diário

journal.mac.setup.adopt.title = diário encontrado

journal.mac.setup.back = voltar

journal.mac.setup.choose.location = escolher

journal.mac.setup.chrome.of = { $done } de { $total }

journal.mac.setup.continue.button = continuar

journal.mac.setup.continue.in.the.solstone.app = continuar no app { $product }

journal.mac.setup.download.bytes = { $done } / { $total }

journal.mac.setup.finish.in.browser.line = esta janela segue adiante quando você terminar.

journal.mac.setup.finish.in.browser.title = termine de configurar no seu navegador

journal.mac.setup.folder.holds.another.journal = esta pasta se sobrepõe a outro diário neste mac. escolha outra pasta.

journal.mac.setup.go.back.to.the.journal.in = voltar ao diário em { $path }

journal.mac.setup.handoff.choice = para mudar de diário, termine a configuração no app { $product } ou pule essa etapa. você pode parear o app depois em dispositivos.

journal.mac.setup.handoff.claimed = a configuração já começou no app { $product }. abra-o para terminar.

journal.mac.setup.handoff.competing.setup = o app { $product } já está concluindo outra configuração. termine-a por lá ou abra este diário aqui.

journal.mac.setup.handoff.dismiss = pular a configuração do app

journal.mac.setup.handoff.dismiss.failed = não foi possível pular a configuração do app. encerre e reabra o app do diário para verificar a configuração.

journal.mac.setup.handoff.held.pairing = o app { $product } já está conectado a um diário. abra o app { $product } para alterar essa conexão ou abra este diário aqui.

journal.mac.setup.handoff.later = você pode parear o app { $product } depois em dispositivos.

journal.mac.setup.handoff.locked = termine a configuração no app { $product } antes de mudar de diário.

journal.mac.setup.handoff.not.delivered = não foi possível continuar a configuração no app { $product }.

journal.mac.setup.handoff.pending = a configuração ainda não continuou no app { $product }. abra-o para continuar ou tente novamente aqui.

journal.mac.setup.journal.folder = pasta do diário

journal.mac.setup.location.field = local

journal.mac.setup.login.item.change.failed = não foi possível alterar a opção de abrir ao entrar.

journal.mac.setup.login.item.unavailable = a opção de abrir ao entrar não está disponível com o app neste local.

journal.mac.setup.name.error.invalid = digite seu nome como texto simples.

journal.mac.setup.name.error.required = digite o nome que você quer que seu diário use.

journal.mac.setup.name.help = seu diário usa esse nome nos resumos e nas transcrições, e para saber qual voz é a sua. você pode alterar quando quiser nas configurações.

journal.mac.setup.name.label = seu nome

journal.mac.setup.name.location.title = vamos criar seu diário neste mac

journal.mac.setup.name.placeholder = primeiro nome, ou como chamam você

journal.mac.setup.on.this.mac = neste mac

journal.mac.setup.on.this.mac.description = as solicitações ao modelo ficam neste mac. continuar inicia o download.

journal.mac.setup.open.your.journal = abrir seu diário

journal.mac.setup.reopen.in.browser.button = abrir a página de configuração

journal.mac.setup.restore.from.backup = restaurar de um backup

journal.mac.setup.runner.failed = não foi possível terminar de configurar seu diário. tente novamente.

journal.mac.setup.set.up.solstone = configurar o { $product }

journal.mac.setup.setup.progress.not.saved = não foi possível salvar o progresso da configuração.

journal.mac.setup.setup.subtitle = isso pode levar um minuto.

journal.mac.setup.setup.title = configurando seu diário

journal.mac.setup.start.automatically.help = iniciar automaticamente depois que você entrar neste mac.

journal.mac.setup.start.setup = iniciar a configuração

journal.mac.setup.step.progress = etapa { $step } de 7

journal.mac.setup.the.solstone.app = o app { $product }

journal.mac.setup.the.solstone.app.description = funciona neste mac. o microfone, a tela e o som do computador ficam desativados até você ativar cada um.

journal.mac.setup.thinking = pensamento

journal.mac.setup.thinking.description = ajuda seu diário a dar sentido ao que guarda. você escolhe onde durante a configuração ou depois.

journal.mac.setup.thinking.failed = não foi possível concluir esta etapa. tente novamente.

journal.mac.setup.try.again = tentar novamente

journal.mac.setup.what.this.sets.up = o que isto configura

journal.mac.setup.what.this.sets.up.journal = fica neste mac e guarda tudo o que entra nele.

journal.mac.setup.where.does.thinking.happen = onde o pensamento acontece?

journal.mac.setup.where.does.thinking.happen.description = seu diário fica neste mac, seja qual for a sua escolha. isto só decide onde o pensamento acontece.

journal.mac.setup.where.your.journal.lives = onde seu diário fica

journal.mac.setup.where.your.journal.lives.description = tudo o que seu diário guarda fica nesta pasta, neste mac.

journal.mac.setup.your.journal = seu diário

journal.mac.updates.deferred = a atualização do seu diário vai continuar depois que o diário estiver pronto.

journal.mac.updates.ready.to.install = o app do diário { $version } foi baixado e está pronto para instalar.

journal.mac.window.model.backup = backup

journal.mac.window.model.blocked = bloqueado

journal.mac.window.model.devices = dispositivos

journal.mac.window.model.healthy = em execução

journal.mac.window.model.home = início

journal.mac.window.model.journal = journal

journal.mac.window.model.location = local

journal.mac.window.model.not.set = não definido

journal.mac.window.model.run.state = estado de execução

journal.mac.window.model.running = em execução

journal.mac.window.model.starting = iniciando…

journal.mac.window.model.startup = inicialização

journal.mac.window.model.stopped = parado

journal.mac.window.model.unknown = desconhecido

journal.mac.window.model.updates = atualizações

journal.mac.setup.details = detalhes técnicos

journal.mac.setup.directory.failed = não foi possível preparar as pastas de que o app do diário precisa. verifique se há espaço neste mac e tente novamente.

journal.mac.setup.help = obter ajuda

journal.mac.setup.identity.refused = o app do diário não conseguiu confirmar que pode usar este diário. obtenha ajuda antes de tentar novamente.

journal.mac.setup.location.invalid = seu diário não pode ser executado aqui. escolha outra pasta em um disco formatado para mac.

journal.mac.setup.skills = skills do diário
