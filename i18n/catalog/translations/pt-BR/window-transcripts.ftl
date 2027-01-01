journal.setup.folder.change = alterar pasta

journal.setup.folder.continue = continuar

journal.setup.folder.help = onde o seu diário é mantido no computador do seu diário.

journal.setup.folder.title = pasta do diário

journal.setup.help.text = travou em alguma coisa ou tem uma pergunta?

journal.setup.identity.ca.invalid = CA local inválida: { $detail }

journal.setup.identity.ca.randomness.unavailable = CSPRNG do sistema indisponível

journal.setup.identity.foreign = não foi possível verificar esta instalação.{ $paragraph }detalhes: { $error }{ $paragraph }as ferramentas de linha de comando ou o suporte em segundo plano neste computador foram configurados por outra instalação do { $platform }, por isso nada foi alterado.

journal.setup.identity.invalid = estado inválido do link local: { $detail }

journal.setup.identity.io.error = { $path }: { $error }

journal.setup.identity.locations = não foi possível verificar esta instalação.{ $paragraph }detalhes: { $error }{ $paragraph }os locais de recuperação da configuração inicial estão indisponíveis: { $location_error }

journal.setup.identity.lock.timeout = não foi possível obter a trava de { $path } em { $seconds } s

journal.setup.identity.mark.asset.invalid = recurso gráfico da marca inválido: { $detail }

journal.setup.identity.mark.jid.invalid = ID do diário inválido: { $detail }

journal.setup.identity.no.candidate = não existe nenhuma identidade de link candidata preparada

journal.setup.identity.program.folder = Reinstalar ou desinstalar remove esta pasta do programa. Escolha um local para o diário fora dela. Se o seu diário já estiver ali, encerre o app do diário. Se a configuração inicial terminou, execute `solstone journal service stop`, depois `solstone journal service uninstall` e aguarde até concluir com sucesso. Mova a pasta inteira do diário para fora da pasta do programa antes de reinstalar ou desinstalar e, em seguida, selecione o novo local com `solstone journal setup --accept-existing-journal --journal "D:\journal"`, substituindo D:\journal pelo novo local.

journal.setup.identity.recover = não foi possível verificar esta instalação.{ $paragraph }detalhes: { $error }{ $paragraph }para recuperar, pare o serviço, remova os artefatos de configuração desta instalação e execute `{ $setup }` novamente:{ $stop_service }{ $steps }{ $paragraph }o seu diário em si não foi alterado. nenhum deles guarda as suas lembranças.

journal.setup.identity.spki.invalid = SPKI do diário inválido: { $detail }

journal.setup.identity.state.ca.bundle.is.not.a.directory = estado inválido do link local: o pacote de CA não é um diretório

journal.setup.identity.state.candidate.ca.is.not.a.directory = estado inválido do link local: a CA candidata não é um diretório

journal.setup.identity.state.candidate.cert.pem = estado inválido do link local: { $candidate_cert }: { $error }

journal.setup.identity.state.candidate.directory = estado inválido do link local: diretório candidato: { $error }

journal.setup.identity.state.candidate.private.pem = estado inválido do link local: { $candidate_key }: { $error }

journal.setup.identity.state.cert.pem = estado inválido do link local: { $cert_file }: { $error }

journal.setup.identity.state.identity.directory = estado inválido do link local: diretório de identidade: { $error }

journal.setup.identity.state.private.pem = estado inválido do link local: { $key_file }: { $error }

journal.setup.identity.state.state.instance.id.does.not.match.the.ca.public.key = estado inválido do link local: o { $identity_key } do estado não corresponde à chave pública da CA

journal.setup.identity.state.state.json = estado inválido do link local: { $state_file }: { $error }

journal.setup.identity.state.state.json.instance.id.is.missing = estado inválido do link local: { $state_file }: falta { $identity_key }

journal.setup.identity.state.state.json.locked.at.is.missing = estado inválido do link local: { $state_file }: falta { $locked_key }

journal.setup.identity.state.state.json.must.be.an.object = estado inválido do link local: { $state_file } precisa ser um objeto

journal.setup.identity.uncertain = não foi possível verificar esta instalação.{ $paragraph }detalhes: { $error }{ $paragraph }a configuração inicial não conseguiu saber a qual instalação pertencem as ferramentas de linha de comando ou o suporte em segundo plano. deixe-os no lugar e inclua estes detalhes em uma solicitação de suporte.

journal.setup.identity.windows = não foi possível verificar esta instalação.{ $paragraph }detalhes: { $error }{ $paragraph }para recuperar, primeiro execute `{ $uninstall }`. se falhar, pare aqui e inclua estes detalhes em uma solicitação de suporte. se der certo, execute estes comandos no { $shell } e depois execute `{ $setup }` novamente:{ $commands }{ $paragraph }o seu diário em si não foi alterado. nenhum deles guarda as suas lembranças.

journal.setup.thinking.change = alterar

journal.setup.thinking.check.unknown = não foi possível verificar a configuração local.

journal.setup.thinking.choose.later = escolha o pensamento quando quiser. até lá, o seu diário mantém tudo.

journal.setup.thinking.default.line = no computador do seu diário · { $size }

journal.setup.thinking.later = decidir depois

journal.setup.thinking.requirements = requisitos

journal.setup.thinking.size.unknown = tamanho do download indisponível

journal.window.dashboard.lock.delete = apagar

journal.window.dashboard.lock.demo = para publicar este painel, prepare uma cópia separada do diário sem PIN.

journal.window.dashboard.lock.enter = entrar

journal.window.dashboard.lock.forgot = esqueceu o PIN?

journal.window.dashboard.lock.heading = o painel do seu diário está bloqueado

journal.window.dashboard.lock.import.hint = a tela de importações abre depois que você desbloquear.

journal.window.dashboard.lock.memories = as suas lembranças continuam no seu diário.

journal.window.dashboard.lock.now = bloquear

journal.window.dashboard.lock.now.hint = bloquear o painel agora

journal.window.dashboard.lock.prompt = digite o PIN do seu diário

journal.window.dashboard.lock.prompt.switched = digite o PIN deste diário

journal.window.dashboard.lock.recover = no dispositivo onde o seu diário fica, escolha 'remover o PIN do painel' no app do diário. se o seu diário fica em um computador, você pode executar este comando lá.

journal.window.dashboard.lock.retry = tentar novamente

journal.window.dashboard.lock.retry.detail = verifique a conexão com o seu diário e tente novamente.

journal.window.dashboard.lock.switched = este não é o diário que estava aqui antes. digite um PIN só se quiser abrir este.

journal.window.dashboard.lock.switched.check = confira qual diário é este antes de digitar um PIN.

journal.window.dashboard.lock.unavailable = não foi possível conectar ao seu diário

journal.window.dashboard.lock.wait = muitas tentativas erradas. aguarde antes de tentar novamente.

journal.window.dashboard.lock.wrong = PIN errado. tente novamente.

journal.window.devices.inspect.aria = examinar { $device }

journal.window.devices.security.update.needed = atualização de segurança necessária

journal.window.devices.security.version.running = na versão { $installed } · atualize para a { $fixed_in } ou posterior

journal.window.devices.security.version.target = atualize para a { $fixed_in } ou posterior

journal.window.map.accessible.name.edit.this.place = editar este lugar

journal.window.map.accessible.name.location.accuracy = precisão da localização

journal.window.map.accessible.name.map = mapa

journal.window.map.accessible.name.map.of.the.records.listed.here = mapa dos itens listados aqui, com cidades e limites

journal.window.map.accessible.name.more.of.your.location = mais da sua localização

journal.window.map.accessible.name.other.weeks.and.this.month = outras semanas e este mês

journal.window.map.accessible.name.the.day.in.order = o dia, em ordem

journal.window.map.accessible.name.the.stops.across.the.day.shown = as paradas ao longo do dia, mostradas na lista abaixo

journal.window.map.accessible.name.visits.and.stays.across.the.day = visitas e estadias ao longo do dia

journal.window.map.accessible.name.zoom = zoom

journal.window.map.accessible.name.zoom.in = aumentar zoom

journal.window.map.accessible.name.zoom.out = diminuir zoom

journal.window.map.accuracy.download.button = baixar { $size }

journal.window.map.accuracy.download.explanation = são{ $slot1 }{ $size }{ $slot2 }de { $slot3 }, o mesmo download para todo mundo, então baixá-lo não diz nada sobre onde você esteve. os nomes são consultados no seu computador.

journal.window.map.accuracy.download.progress = baixando a precisão da localização:{ $slot1 }{ $received }{ $slot2 }de{ $slot3 }{ $total }. você pode continuar usando o seu diário durante o download.

journal.window.map.accuracy.explanation.names = uma visita informada pelo seu celular é nomeada pelos lugares dentro da margem de erro do celular: "perto de { $slot1 }".

journal.window.map.accuracy.explanation.outlines = uma visita informada pelo seu celular é nomeada pelo prédio, parque ou campus onde aconteceu e pelos lugares dentro da margem de erro do celular: "em { $slot1 }", "perto de { $slot2 }".

journal.window.map.accuracy.offered.names = com a precisão da localização, uma visita informada pelo seu celular é nomeada pelos lugares dentro da margem de erro do celular: "perto de { $slot1 }".

journal.window.map.accuracy.offered.outlines = com a precisão da localização, uma visita informada pelo seu celular é nomeada pelo prédio, parque ou campus onde aconteceu e pelos lugares dentro da margem de erro do celular: "em { $slot1 }", "perto de { $slot2 }".

journal.window.map.accuracy.remove.effect = libera { $storage }; os nomes voltam a ser os da cidade próxima.

journal.window.map.accuracy.status.verification.unavailable = não foi possível verificar os pacotes de precisão de lugares instalados

journal.window.map.accuracy.storage.insufficient = não há espaço livre suficiente: a precisão da localização precisa de { $required_storage } livres, além de uma folga.

journal.window.map.accuracy.update.available = a precisão da localização está ativada. há um download mais recente disponível em updates.solstone.app: { $size }.

journal.window.map.area.label.at.place = em{ $slot1 }{ $name }

journal.window.map.area.label.inside = dentro de{ $slot1 }{ $place }

journal.window.map.area.label.inside.qualified = dentro de{ $slot1 }{ $place }{ $slot2 }{ $qualifier }

journal.window.map.area.label.near = perto de{ $slot1 }{ $place }{ $slot2 }{ $qualifier }

journal.window.map.area.label.near.place = perto de{ $slot1 }{ $name }

journal.window.map.area.label.qualified = { $region }{ $slot1 }{ $country }

journal.window.map.area.no.town = um lugar sem cidade com nome por perto

journal.window.map.attribution.base = cidades de { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · limites de Natural Earth

journal.window.map.attribution.outlines = cidades de { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · limites de Natural Earth · lugares e contornos de { $overture_start }Overture Maps{ $overture_end }

journal.window.map.attribution.places = cidades de { $geonames_start }GeoNames{ $geonames_end } ({ $licence_start }CC BY 4.0{ $licence_end }) · limites de Natural Earth · lugares de { $overture_start }Overture Maps{ $overture_end }

journal.window.map.button.label.clear = limpar

journal.window.map.button.label.download.again = baixar novamente

journal.window.map.button.label.fit = ajustar

journal.window.map.button.label.remove.location.accuracy = remover precisão da localização

journal.window.map.button.label.save = salvar

journal.window.map.button.label.show.on.the.map = mostrar no mapa

journal.window.map.button.label.update = atualizar

journal.window.map.calendar.day.name = { $state ->
    [stops] { $date }, paradas
    [elsewhere] { $date }, paradas em outro lugar: { $places }
    [no-stops] { $date }, nenhuma parada
    [no-location] { $date }, nenhuma localização guardada
    [unreadable] { $date }, não foi possível ler a localização
    [kept] { $date }, localização guardada
   *[unknown] { $date }, { $state_label }
}

journal.window.map.calendar.day.name.selected = { $state ->
    [stops] { $date }, paradas, tem uma parada na área escolhida
    [elsewhere] { $date }, paradas em outro lugar: { $places }, tem uma parada na área escolhida
    [no-stops] { $date }, nenhuma parada, tem uma parada na área escolhida
    [no-location] { $date }, nenhuma localização guardada, tem uma parada na área escolhida
    [unreadable] { $date }, não foi possível ler a localização, tem uma parada na área escolhida
    [kept] { $date }, localização guardada, tem uma parada na área escolhida
   *[unknown] { $date }, { $state_label }, tem uma parada na área escolhida
}

journal.window.map.calendar.group.accessible.name = dias de{ $slot1 }{ $month }. use as setas do teclado para ir de um dia a outro.

journal.window.map.calendar.location.kept = localização guardada

journal.window.map.calendar.location.none = nenhuma localização guardada

journal.window.map.calendar.stops.elsewhere = paradas em outro lugar

journal.window.map.calendar.stops.here = paradas aqui

journal.window.map.calendar.stops.none = nenhuma parada

journal.window.map.count.area = { $quantity ->
    [one] { $count } área
    [many] { $count } de áreas
   *[other] { $count } áreas
}

journal.window.map.count.day = { $quantity ->
    [one] { $count } dia
    [many] { $count } de dias
   *[other] { $count } dias
}

journal.window.map.count.night = { $quantity ->
    [one] { $count } noite
    [many] { $count } de noites
   *[other] { $count } noites
}

journal.window.map.count.reading = { $quantity ->
    [one] { $count } leitura
    [many] { $count } de leituras
   *[other] { $count } leituras
}

journal.window.map.count.spot = { $quantity ->
    [one] { $count } ponto
    [many] { $count } de pontos
   *[other] { $count } pontos
}

journal.window.map.count.visit = { $quantity ->
    [one] { $count } visita
    [many] { $count } de visitas
   *[other] { $count } visitas
}

journal.window.map.date.long = { $weekday },{ $slot1 }{ $day }{ $slot2 }de { $month }

journal.window.map.date.short = { $day }{ $slot1 }de { $month }

journal.window.map.date.short.weekday = { $weekday }{ $slot1 }{ $date }

journal.window.map.date.short.weekday.comma = { $weekday },{ $slot1 }{ $date }

journal.window.map.date.short.year = { $day }{ $slot1 }de { $month } de{ $slot2 }{ $year }

journal.window.map.date.time = { $day }{ $slot1 }{ $clock }

journal.window.map.date.time.range = { $first }{ $slot1 }a{ $slot2 }{ $last }

journal.window.map.day.location.none = o seu diário não tem localização de { $date }. a localização pode ter sido pausada ou desativada, ou o celular pode não ter conseguido se conectar ao seu diário. o seu diário não sabe dizer qual foi o caso.

journal.window.map.device.android.phone = celular { $slot1 }

journal.window.map.device.android.tablet = tablet { $slot1 }

journal.window.map.device.detail.tier.balanced = nível de detalhe no app solstone: { $level_start }lugares + deslocamentos{ $level_end }.

journal.window.map.device.detail.tier.full = nível de detalhe no app solstone: { $level_start }o quadro completo{ $level_end }.

journal.window.map.device.detail.tier.light = nível de detalhe no app solstone: { $level_start }apenas lugares{ $level_end }.

journal.window.map.device.from = de{ $slot1 }{ $device }

journal.window.map.device.from.android.phone = do seu celular android

journal.window.map.device.from.android.phone.named = do seu celular android ({ $device_name })

journal.window.map.device.from.android.tablet = do seu tablet android

journal.window.map.device.from.android.tablet.named = do seu tablet android ({ $device_name })

journal.window.map.device.from.checkin = { $quantity ->
    [one] do seu check-in
    [many] dos seus check-ins
   *[other] dos seus check-ins
}

journal.window.map.device.from.ipad = do seu ipad

journal.window.map.device.from.ipad.named = do seu ipad ({ $device_name })

journal.window.map.device.from.iphone = do seu iphone

journal.window.map.device.from.iphone.named = do seu iphone ({ $device_name })

journal.window.map.device.from.phone = do seu celular

journal.window.map.device.from.phone.named = do seu celular ({ $device_name })

journal.window.map.device.from.photo = { $quantity ->
    [one] da sua foto
    [many] das suas fotos
   *[other] das suas fotos
}

journal.window.map.device.from.tablet = do seu tablet

journal.window.map.device.from.tablet.named = do seu tablet ({ $device_name })

journal.window.map.device.from.watch = do seu relógio

journal.window.map.device.from.watch.named = do seu relógio ({ $device_name })

journal.window.map.device.interrupted.android.phone = { $quantity ->
    [one] o seu celular android informou que a localização foi interrompida { $count } vez neste dia.
    [many] o seu celular android informou que a localização foi interrompida { $count } de vezes neste dia.
   *[other] o seu celular android informou que a localização foi interrompida { $count } vezes neste dia.
}

journal.window.map.device.interrupted.android.phone.twice = o seu celular android informou que a localização foi interrompida duas vezes neste dia.

journal.window.map.device.interrupted.android.tablet = { $quantity ->
    [one] o seu tablet android informou que a localização foi interrompida { $count } vez neste dia.
    [many] o seu tablet android informou que a localização foi interrompida { $count } de vezes neste dia.
   *[other] o seu tablet android informou que a localização foi interrompida { $count } vezes neste dia.
}

journal.window.map.device.interrupted.android.tablet.twice = o seu tablet android informou que a localização foi interrompida duas vezes neste dia.

journal.window.map.device.interrupted.ipad = { $quantity ->
    [one] o seu ipad informou que a localização foi interrompida { $count } vez neste dia.
    [many] o seu ipad informou que a localização foi interrompida { $count } de vezes neste dia.
   *[other] o seu ipad informou que a localização foi interrompida { $count } vezes neste dia.
}

journal.window.map.device.interrupted.ipad.twice = o seu ipad informou que a localização foi interrompida duas vezes neste dia.

journal.window.map.device.interrupted.iphone = { $quantity ->
    [one] o seu iphone informou que a localização foi interrompida { $count } vez neste dia.
    [many] o seu iphone informou que a localização foi interrompida { $count } de vezes neste dia.
   *[other] o seu iphone informou que a localização foi interrompida { $count } vezes neste dia.
}

journal.window.map.device.interrupted.iphone.twice = o seu iphone informou que a localização foi interrompida duas vezes neste dia.

journal.window.map.device.interrupted.phone = { $quantity ->
    [one] o seu celular informou que a localização foi interrompida { $count } vez neste dia.
    [many] o seu celular informou que a localização foi interrompida { $count } de vezes neste dia.
   *[other] o seu celular informou que a localização foi interrompida { $count } vezes neste dia.
}

journal.window.map.device.interrupted.phone.twice = o seu celular informou que a localização foi interrompida duas vezes neste dia.

journal.window.map.device.interrupted.tablet = { $quantity ->
    [one] o seu tablet informou que a localização foi interrompida { $count } vez neste dia.
    [many] o seu tablet informou que a localização foi interrompida { $count } de vezes neste dia.
   *[other] o seu tablet informou que a localização foi interrompida { $count } vezes neste dia.
}

journal.window.map.device.interrupted.tablet.twice = o seu tablet informou que a localização foi interrompida duas vezes neste dia.

journal.window.map.device.interrupted.unknown = { $quantity ->
    [one] o seu dispositivo ({ $device }) informou que a localização foi interrompida { $count } vez neste dia.
    [many] o seu dispositivo ({ $device }) informou que a localização foi interrompida { $count } de vezes neste dia.
   *[other] o seu dispositivo ({ $device }) informou que a localização foi interrompida { $count } vezes neste dia.
}

journal.window.map.device.interrupted.unknown.twice = o seu dispositivo ({ $device }) informou que a localização foi interrompida duas vezes neste dia.

journal.window.map.device.interrupted.watch = { $quantity ->
    [one] o seu relógio informou que a localização foi interrompida { $count } vez neste dia.
    [many] o seu relógio informou que a localização foi interrompida { $count } de vezes neste dia.
   *[other] o seu relógio informou que a localização foi interrompida { $count } vezes neste dia.
}

journal.window.map.device.interrupted.watch.twice = o seu relógio informou que a localização foi interrompida duas vezes neste dia.

journal.window.map.device.phone = celular

journal.window.map.device.possessive = seu{ $slot1 }{ $device }

journal.window.map.device.possessive.named = seu{ $slot1 }{ $device }{ $slot2 }({ $name })

journal.window.map.device.precision.off = a localização precisa está desativada para o solstone no seu dispositivo ({ $device }), por isso as leituras dele indicam a cidade, não o prédio.

journal.window.map.device.precision.off.android.phone = a localização precisa está desativada para o solstone no seu celular android, por isso as leituras dele indicam a cidade, não o prédio.

journal.window.map.device.precision.off.android.tablet = a localização precisa está desativada para o solstone no seu tablet android, por isso as leituras dele indicam a cidade, não o prédio.

journal.window.map.device.precision.off.ipad = a localização precisa está desativada para o solstone no seu ipad, por isso as leituras dele indicam a cidade, não o prédio.

journal.window.map.device.precision.off.iphone = a localização precisa está desativada para o solstone no seu iphone, por isso as leituras dele indicam a cidade, não o prédio.

journal.window.map.device.precision.off.phone = a localização precisa está desativada para o solstone no seu celular, por isso as leituras dele indicam a cidade, não o prédio.

journal.window.map.device.precision.off.tablet = a localização precisa está desativada para o solstone no seu tablet, por isso as leituras dele indicam a cidade, não o prédio.

journal.window.map.device.precision.off.watch = a localização precisa está desativada para o solstone no seu relógio, por isso as leituras dele indicam a cidade, não o prédio.

journal.window.map.device.stay.android.phone = uma estadia que o seu diário calculou a partir de leituras do seu celular android

journal.window.map.device.stay.android.phone.named = uma estadia que o seu diário calculou a partir de leituras do seu celular android ({ $device_name })

journal.window.map.device.stay.android.tablet = uma estadia que o seu diário calculou a partir de leituras do seu tablet android

journal.window.map.device.stay.android.tablet.named = uma estadia que o seu diário calculou a partir de leituras do seu tablet android ({ $device_name })

journal.window.map.device.stay.ipad = uma estadia que o seu diário calculou a partir de leituras do seu ipad

journal.window.map.device.stay.ipad.named = uma estadia que o seu diário calculou a partir de leituras do seu ipad ({ $device_name })

journal.window.map.device.stay.iphone = uma estadia que o seu diário calculou a partir de leituras do seu iphone

journal.window.map.device.stay.iphone.named = uma estadia que o seu diário calculou a partir de leituras do seu iphone ({ $device_name })

journal.window.map.device.stay.phone = uma estadia que o seu diário calculou a partir de leituras do seu celular

journal.window.map.device.stay.phone.named = uma estadia que o seu diário calculou a partir de leituras do seu celular ({ $device_name })

journal.window.map.device.stay.tablet = uma estadia que o seu diário calculou a partir de leituras do seu tablet

journal.window.map.device.stay.tablet.named = uma estadia que o seu diário calculou a partir de leituras do seu tablet ({ $device_name })

journal.window.map.device.stay.watch = uma estadia que o seu diário calculou a partir de leituras do seu relógio

journal.window.map.device.stay.watch.named = uma estadia que o seu diário calculou a partir de leituras do seu relógio ({ $device_name })

journal.window.map.device.tablet = tablet

journal.window.map.device.visit.android.phone = uma visita informada pelo seu celular android

journal.window.map.device.visit.android.phone.named = uma visita informada pelo seu celular android ({ $device_name })

journal.window.map.device.visit.android.tablet = uma visita informada pelo seu tablet android

journal.window.map.device.visit.android.tablet.named = uma visita informada pelo seu tablet android ({ $device_name })

journal.window.map.device.visit.ipad = uma visita informada pelo seu ipad

journal.window.map.device.visit.ipad.named = uma visita informada pelo seu ipad ({ $device_name })

journal.window.map.device.visit.iphone = uma visita informada pelo seu iphone

journal.window.map.device.visit.iphone.named = uma visita informada pelo seu iphone ({ $device_name })

journal.window.map.device.visit.phone = uma visita informada pelo seu celular

journal.window.map.device.visit.phone.named = uma visita informada pelo seu celular ({ $device_name })

journal.window.map.device.visit.tablet = uma visita informada pelo seu tablet

journal.window.map.device.visit.tablet.named = uma visita informada pelo seu tablet ({ $device_name })

journal.window.map.device.visit.watch = uma visita informada pelo seu relógio

journal.window.map.device.visit.watch.named = uma visita informada pelo seu relógio ({ $device_name })

journal.window.map.disclosure.label.how.places.are.worked.out = como os lugares são calculados

journal.window.map.disclosure.label.how.the.month.is.drawn = como o mês é desenhado

journal.window.map.disclosure.label.how.this.is.drawn = como isto é desenhado

journal.window.map.disclosure.label.licences = licenças

journal.window.map.disclosure.label.why.these.words = por que estas palavras

journal.window.map.entry.area.town.away.reason = { $town } é a cidade que melhor representa esta área, a { $distance } de distância.

journal.window.map.entry.checkin.within.inside.place = a localização do check-in está dentro de um raio de { $margin }, e todo esse raio fica dentro de { $place }.

journal.window.map.entry.checkin.within.near.place = { $place } fica a { $distance }; a localização do check-in está dentro de um raio de { $margin }.

journal.window.map.entry.checkin.within.near.place.category = { $place } ({ $category }) fica a { $distance }; a localização do check-in está dentro de um raio de { $margin }.

journal.window.map.entry.checkin.margin.too.wide = o lugar deste check-in pode ser uma cidade ou área inteira, grande demais para nomear um prédio ou os lugares próximos.

journal.window.map.entry.checkin.within = a localização do check-in, com a margem de erro, fica dentro de { $area }.

journal.window.map.entry.lines.unreadable = { $quantity ->
    [one] { $count } linha que o seu diário não conseguiu ler
    [many] { $count } de linhas que o seu diário não conseguiu ler
   *[other] { $count } linhas que o seu diário não conseguiu ler
}

journal.window.map.entry.margin.within = toda essa área fica dentro de { $area }.

journal.window.map.entry.open.arrival = até { $departure }, chegada desconhecida

journal.window.map.entry.open.departure = desde { $arrival }, saída não informada

journal.window.map.entry.photo.within.inside.place = a localização da foto está dentro de um raio de { $margin }, e todo esse raio fica dentro de { $place }.

journal.window.map.entry.photo.within.near.place = { $place } fica a { $distance }; a localização da foto está dentro de um raio de { $margin }.

journal.window.map.entry.photo.within.near.place.category = { $place } ({ $category }) fica a { $distance }; a localização da foto está dentro de um raio de { $margin }.

journal.window.map.entry.photo.within.too.wide = a localização da foto está dentro de um raio de { $margin }, grande demais para nomear um prédio ou os lugares próximos.

journal.window.map.entry.photo.within = a localização da foto, com a margem de erro, fica dentro de { $area }.

journal.window.map.entry.precision.approximate = aproximado

journal.window.map.entry.readings.rough = { $quantity ->
    [one] { $count } é imprecisa, com margem de erro de { $distance } ou mais
    [many] { $count } são imprecisas, cada uma com margem de erro de { $distance } ou mais
   *[other] { $count } são imprecisas, cada uma com margem de erro de { $distance } ou mais
}

journal.window.map.entry.readings.within = todas as leituras aqui, com suas margens de erro, ficam dentro de { $area }.

journal.window.map.entry.reported.visit = uma visita que{ $slot1 }{ $device }{ $slot2 }informou

journal.window.map.entry.stay.within.inside.place = estas leituras, com suas margens, ficam todas a até { $margin } do centro delas, e toda essa área fica dentro de { $place }.

journal.window.map.entry.stay.within.near.place = { $place } fica a { $distance }; estas leituras, com suas margens, ficam todas a até { $margin } do centro delas.

journal.window.map.entry.stay.within.near.place.category = { $place } ({ $category }) fica a { $distance }; estas leituras, com suas margens, ficam todas a até { $margin } do centro delas.

journal.window.map.entry.stay.precise.within.reason = { $quantity ->
    [one] { $count } leitura precisa está listada para esta estadia.
    [many] o seu diário calculou esta estadia a partir de { $count } de leituras precisas que ficaram a até { $distance } da primeira delas por pelo menos cinco minutos. os horários dela são o da primeira e o da última leitura.
   *[other] o seu diário calculou esta estadia a partir de { $count } leituras precisas que ficaram a até { $distance } da primeira delas por pelo menos cinco minutos. os horários dela são o da primeira e o da última leitura.
}

journal.window.map.entry.stay.recorded.device = uma estadia que o seu diário calculou a partir de leituras de { $device }

journal.window.map.entry.stay.within = estas leituras, com suas margens, ficam todas dentro de { $area }.

journal.window.map.entry.time.arrival = chegada{ $slot1 }{ $time }

journal.window.map.entry.time.departure = saída{ $slot1 }{ $time }

journal.window.map.entry.time.missing.arrival = chegada desconhecida

journal.window.map.entry.time.missing.departure = saída não informada

journal.window.map.entry.transcripts.segments = { $quantity ->
        [one] abrir em lembranças: { $count } segmento
        [many] abrir em lembranças: { $count } de segmentos
       *[other] abrir em lembranças: { $count } segmentos
    }

journal.window.map.entry.visit.within.inside.place = o seu dispositivo situou você dentro de um raio de { $margin }, e todo esse raio fica dentro de { $place }.

journal.window.map.entry.visit.within.near.place = { $place } fica a { $distance }; o seu dispositivo situou você dentro de um raio de { $margin }.

journal.window.map.entry.visit.within.near.place.category = { $place } ({ $category }) fica a { $distance }; o seu dispositivo situou você dentro de um raio de { $margin }.

journal.window.map.entry.visit.within.too.wide = o seu dispositivo situou você dentro de um raio de { $margin }, grande demais para nomear um prédio ou os lugares próximos.

journal.window.map.entry.visit.within = a posição do seu dispositivo, com a margem de erro, fica dentro de { $area }.

journal.window.map.field.label.call.it = chamar de

journal.window.map.field.label.hide.this.place = ocultar este lugar

journal.window.map.field.label.name = nome

journal.window.map.heading.couldn.t.open.this.day.s = não foi possível abrir a localização deste dia.

journal.window.map.heading.no.location.in.your.journal.yet = ainda não há localização no seu diário

journal.window.map.heading.no.location.kept.for.this.day = nenhuma localização guardada para este dia

journal.window.map.label.about.distance = cerca de { $distance }

journal.window.map.leaflet.zoom.in = Aumentar zoom

journal.window.map.leaflet.zoom.out = Diminuir zoom

journal.window.map.link.label.next.month = próximo mês

journal.window.map.link.label.open.in.transcripts = abrir em lembranças

journal.window.map.link.label.open.the.day = abrir o dia

journal.window.map.link.label.place = lugar

journal.window.map.link.label.places = lugares

journal.window.map.link.label.previous.month = mês anterior

journal.window.map.link.label.the.day = o dia

journal.window.map.link.label.the.week.after = a semana seguinte

journal.window.map.link.label.the.week.before = a semana anterior

journal.window.map.link.label.this.month = este mês

journal.window.map.link.label.this.week = esta semana

journal.window.map.month.area.around = ao redor de{ $slot1 }{ $name }

journal.window.map.month.area.clipped = só conta a parte dentro de { $month }.

journal.window.map.month.area.days.in.month = { $quantity ->
    [one] { $count } dia neste mês
    [many] { $count } de dias neste mês
   *[other] { $count } dias neste mês
}

journal.window.map.month.area.days.ratio = { $days_with_stops } de { $days_in_month }

journal.window.map.month.area.days.show.all = { $quantity ->
    [one] mostrar { $count } dia
    [many] mostrar todos os { $count } de dias
   *[other] mostrar todos os { $count } dias
}

journal.window.map.month.area.distance.first = { $direction ->
   *[east] { $distance } a leste da primeira área listada
    [north-east] { $distance } a nordeste da primeira área listada
    [north] { $distance } ao norte da primeira área listada
    [north-west] { $distance } a noroeste da primeira área listada
    [west] { $distance } a oeste da primeira área listada
    [south-west] { $distance } a sudoeste da primeira área listada
    [south] { $distance } ao sul da primeira área listada
    [south-east] { $distance } a sudeste da primeira área listada
}

journal.window.map.month.area.distance.month = { $direction ->
   *[east] { $distance } a leste da área com mais dias de parada
    [north-east] { $distance } a nordeste da área com mais dias de parada
    [north] { $distance } ao norte da área com mais dias de parada
    [north-west] { $distance } a noroeste da área com mais dias de parada
    [west] { $distance } a oeste da área com mais dias de parada
    [south-west] { $distance } a sudoeste da área com mais dias de parada
    [south] { $distance } ao sul da área com mais dias de parada
    [south-east] { $distance } a sudeste da área com mais dias de parada
}

journal.window.map.month.area.distance.trip = { $direction ->
   *[east] { $distance } a leste da área com mais dias de parada desta viagem
    [north-east] { $distance } a nordeste da área com mais dias de parada desta viagem
    [north] { $distance } ao norte da área com mais dias de parada desta viagem
    [north-west] { $distance } a noroeste da área com mais dias de parada desta viagem
    [west] { $distance } a oeste da área com mais dias de parada desta viagem
    [south-west] { $distance } a sudoeste da área com mais dias de parada desta viagem
    [south] { $distance } ao sul da área com mais dias de parada desta viagem
    [south-east] { $distance } a sudeste da área com mais dias de parada desta viagem
}

journal.window.map.month.area.live.days = { $quantity ->
    [one] { $name }, { $count } dia neste mês
    [many] { $name }, { $count } de dias neste mês
   *[other] { $name }, { $count } dias neste mês
}

journal.window.map.month.area.open.stops = { $quantity ->
    [one] { $count } visita está sem chegada ou saída, então o tempo dela não entra nas horas nem nas noites. o dia dela continua contando.
    [many] { $count } de visitas estão sem chegada ou saída, então o tempo delas não entra nas horas nem nas noites. os dias delas continuam contando.
   *[other] { $count } visitas estão sem chegada ou saída, então o tempo delas não entra nas horas nem nas noites. os dias delas continuam contando.
}

journal.window.map.month.area.size = uma área com { $size } de extensão

journal.window.map.month.areas.list.region = { $quantity ->
    [one] { $count } área { $area }, em ordem de mais dias.
    [many] { $count } de áreas { $area }, em ordem de mais dias.
   *[other] { $count } áreas { $area }, em ordem de mais dias.
}

journal.window.map.month.areas.list.region.home = { $quantity ->
    [one] { $count } área ao redor de { $area }, em ordem de mais dias.
    [many] { $count } de áreas ao redor de { $area }, em ordem de mais dias.
   *[other] { $count } áreas ao redor de { $area }, em ordem de mais dias.
}

journal.window.map.month.areas.list.region.shared = { $quantity ->
    [one] { $count } área { $area }, toda em { $region }, em ordem de mais dias.
    [many] { $count } de áreas { $area }, todas em { $region }, em ordem de mais dias.
   *[other] { $count } áreas { $area }, todas em { $region }, em ordem de mais dias.
}

journal.window.map.month.areas.list.region.shared.home = { $quantity ->
    [one] { $count } área ao redor de { $area }, toda em { $region }, em ordem de mais dias.
    [many] { $count } de áreas ao redor de { $area }, todas em { $region }, em ordem de mais dias.
   *[other] { $count } áreas ao redor de { $area }, todas em { $region }, em ordem de mais dias.
}

journal.window.map.month.areas.list.trip = { $quantity ->
    [one] { $count } área na viagem de { $date }, em ordem de mais dias.
    [many] { $count } de áreas na viagem de { $date }, em ordem de mais dias.
   *[other] { $count } áreas na viagem de { $date }, em ordem de mais dias.
}

journal.window.map.month.areas.list.trip.shared = { $quantity ->
    [one] { $count } área na viagem de { $date }, toda em { $region }, em ordem de mais dias.
    [many] { $count } de áreas na viagem de { $date }, todas em { $region }, em ordem de mais dias.
   *[other] { $count } áreas na viagem de { $date }, todas em { $region }, em ordem de mais dias.
}

journal.window.map.month.areas.live.zoom = { $quantity ->
    [one] zoom em { $count } área
    [many] zoom em { $count } de áreas
   *[other] zoom em { $count } áreas
}

journal.window.map.month.areas.outlined = { $quantity ->
    [one] { $count } área contornada
    [many] { $count } de áreas contornadas
   *[other] { $count } áreas contornadas
}

journal.window.map.month.areas.outside.show.all = { $quantity ->
    [one] { $count } área fora do mapa · mostrar tudo
    [many] { $count } de áreas fora do mapa · mostrar tudo
   *[other] { $count } áreas fora do mapa · mostrar tudo
}

journal.window.map.month.areas.show.all = { $quantity ->
    [one] mostrar { $count } área
    [many] mostrar todas as { $count } de áreas
   *[other] mostrar todas as { $count } áreas
}

journal.window.map.month.day.location.none = o seu diário não tem localização de{ $slot1 }{ $date }. a localização pode ter sido pausada ou desativada, ou o celular pode não ter conseguido se conectar ao seu diário. o seu diário não sabe dizer qual foi o caso.

journal.window.map.month.day.stay.readings = { $quantity ->
    [one] { $count } leitura do seu celular está listada para esta estadia
    [many] uma estadia que o seu diário calculou a partir de { $count } de leituras do seu celular
   *[other] uma estadia que o seu diário calculou a partir de { $count } leituras do seu celular
}

journal.window.map.month.days.show.fewer = mostrar menos dias

journal.window.map.month.explanation.midnight = só o tempo dentro de{ $slot1 }{ $month }{ $slot2 }conta. uma visita que começou em{ $slot3 }{ $day }{ $slot4 }de { $previous }{ $slot5 }conta a partir da meia-noite.

journal.window.map.month.heading = { $month } de{ $slot1 }{ $year }

journal.window.map.month.live.areas.all = mostrando todas as áreas

journal.window.map.month.live.choice.none = nada escolhido

journal.window.map.month.live.fit = mapa ajustado

journal.window.map.month.live.showing.choice = mostrando{ $slot1 }{ $name }

journal.window.map.month.live.showing.home = mostrando ao redor de { $area }

journal.window.map.month.location.gaps = { $quantity ->
    [one] nenhuma localização foi guardada em { $count } dia.
    [many] nenhuma localização foi guardada em { $count } de dias.
   *[other] nenhuma localização foi guardada em { $count } dias.
}

journal.window.map.month.map.area.summary = { $shaded_quantity ->
    [one] mapa de { $area }: { $shaded_areas } área sombreada, com { $size } de extensão. a mesma área está listada em áreas deste mês.
    [many] mapa de { $area }: { $shaded_areas } de áreas sombreadas, cada uma com { $size } de extensão. as mesmas áreas estão listadas em áreas deste mês.
   *[other] mapa de { $area }: { $shaded_areas } áreas sombreadas, cada uma com { $size } de extensão. as mesmas áreas estão listadas em áreas deste mês.
}

journal.window.map.month.map.area.summary.home = { $shaded_quantity ->
    [one] mapa da área ao redor de { $area }: { $shaded_areas } área sombreada, com { $size } de extensão. a mesma área está listada em áreas deste mês.
    [many] mapa da área ao redor de { $area }: { $shaded_areas } de áreas sombreadas, cada uma com { $size } de extensão. as mesmas áreas estão listadas em áreas deste mês.
   *[other] mapa da área ao redor de { $area }: { $shaded_areas } áreas sombreadas, cada uma com { $size } de extensão. as mesmas áreas estão listadas em áreas deste mês.
}

journal.window.map.month.map.group.summary = { $shaded_quantity ->
    [one] { $area_quantity ->
        [one] mapa de { $area }: { $shaded_areas } área sombreada, com { $size } de extensão, contendo { $areas } área listada em áreas deste mês.
        [many] mapa de { $area }: { $shaded_areas } área sombreada, com { $size } de extensão, contendo { $areas } de áreas listadas em áreas deste mês.
       *[other] mapa de { $area }: { $shaded_areas } área sombreada, com { $size } de extensão, contendo { $areas } áreas listadas em áreas deste mês.
    }
    [many] { $area_quantity ->
        [one] mapa de { $area }: { $shaded_areas } de áreas sombreadas, cada uma com { $size } de extensão, contendo { $areas } área listada em áreas deste mês.
        [many] mapa de { $area }: { $shaded_areas } de áreas sombreadas, cada uma com { $size } de extensão, contendo { $areas } de áreas listadas em áreas deste mês.
       *[other] mapa de { $area }: { $shaded_areas } de áreas sombreadas, cada uma com { $size } de extensão, contendo { $areas } áreas listadas em áreas deste mês.
    }
   *[other] { $area_quantity ->
        [one] mapa de { $area }: { $shaded_areas } áreas sombreadas, cada uma com { $size } de extensão, contendo { $areas } área listada em áreas deste mês.
        [many] mapa de { $area }: { $shaded_areas } áreas sombreadas, cada uma com { $size } de extensão, contendo { $areas } de áreas listadas em áreas deste mês.
       *[other] mapa de { $area }: { $shaded_areas } áreas sombreadas, cada uma com { $size } de extensão, contendo { $areas } áreas listadas em áreas deste mês.
    }
}

journal.window.map.month.map.group.summary.home = { $shaded_quantity ->
    [one] { $area_quantity ->
        [one] mapa da área ao redor de { $area }: { $shaded_areas } área sombreada, com { $size } de extensão, contendo { $areas } área listada em áreas deste mês.
        [many] mapa da área ao redor de { $area }: { $shaded_areas } área sombreada, com { $size } de extensão, contendo { $areas } de áreas listadas em áreas deste mês.
       *[other] mapa da área ao redor de { $area }: { $shaded_areas } área sombreada, com { $size } de extensão, contendo { $areas } áreas listadas em áreas deste mês.
    }
    [many] { $area_quantity ->
        [one] mapa da área ao redor de { $area }: { $shaded_areas } de áreas sombreadas, cada uma com { $size } de extensão, contendo { $areas } área listada em áreas deste mês.
        [many] mapa da área ao redor de { $area }: { $shaded_areas } de áreas sombreadas, cada uma com { $size } de extensão, contendo { $areas } de áreas listadas em áreas deste mês.
       *[other] mapa da área ao redor de { $area }: { $shaded_areas } de áreas sombreadas, cada uma com { $size } de extensão, contendo { $areas } áreas listadas em áreas deste mês.
    }
   *[other] { $area_quantity ->
        [one] mapa da área ao redor de { $area }: { $shaded_areas } áreas sombreadas, cada uma com { $size } de extensão, contendo { $areas } área listada em áreas deste mês.
        [many] mapa da área ao redor de { $area }: { $shaded_areas } áreas sombreadas, cada uma com { $size } de extensão, contendo { $areas } de áreas listadas em áreas deste mês.
       *[other] mapa da área ao redor de { $area }: { $shaded_areas } áreas sombreadas, cada uma com { $size } de extensão, contendo { $areas } áreas listadas em áreas deste mês.
    }
}

journal.window.map.month.map.nothing.drawn = nada desenhado aqui

journal.window.map.month.readings.undrawn = { $quantity ->
    [one] não desenhada: { $count } leitura.
    [many] não desenhadas: { $count } de leituras.
   *[other] não desenhadas: { $count } leituras.
}

journal.window.map.month.stops.calendar = { $stops_quantity ->
    [one] { $days_with_stops } de { $days_in_month } dias tem paradas
    [many] { $days_with_stops } de { $days_in_month } dias têm paradas
   *[other] { $days_with_stops } de { $days_in_month } dias têm paradas
}

journal.window.map.month.stops.glance = { $stops_quantity ->
    [one] { $days_with_stops } de { $days_in_month } dias tem paradas.
    [many] { $days_with_stops } de { $days_in_month } dias têm paradas.
   *[other] { $days_with_stops } de { $days_in_month } dias têm paradas.
}

journal.window.map.month.stops.glance.home.days = { $stops_quantity ->
    [one] { $days_with_stops } de { $days_in_month } dias tem paradas: { $home_days } ao redor de { $home_area }.
    [many] { $days_with_stops } de { $days_in_month } dias têm paradas: { $home_days } ao redor de { $home_area }.
   *[other] { $days_with_stops } de { $days_in_month } dias têm paradas: { $home_days } ao redor de { $home_area }.
}

journal.window.map.month.stops.glance.trips.far.days = { $trip_quantity ->
    [one] { $days_with_stops } de { $days_in_month } dias { $stops_quantity ->
        [one] tem
        [many] têm
       *[other] têm
    } paradas: { $home_days } ao redor de { $home_area }, e { $trips } viagem a mais de { $distance } de distância.
    [many] { $days_with_stops } de { $days_in_month } dias { $stops_quantity ->
        [one] tem
        [many] têm
       *[other] têm
    } paradas: { $home_days } ao redor de { $home_area }, e { $trips } de viagens a mais de { $distance } de distância.
   *[other] { $days_with_stops } de { $days_in_month } dias { $stops_quantity ->
        [one] tem
        [many] têm
       *[other] têm
    } paradas: { $home_days } ao redor de { $home_area }, e { $trips } viagens a mais de { $distance } de distância.
}

journal.window.map.month.stops.undrawn.hidden = { $quantity ->
    [one] { $count } lugar que você ocultou
    [many] { $count } de lugares que você ocultou
   *[other] { $count } lugares que você ocultou
}

journal.window.map.month.stops.undrawn.over.margin = { $quantity ->
    [one] { $count } parada com margem de erro acima de { $margin } ou sem margem informada
    [many] { $count } de paradas com margem de erro acima de { $margin } ou sem margem informada
   *[other] { $count } paradas com margem de erro acima de { $margin } ou sem margem informada
}

journal.window.map.month.strip.faded.bar = uma barra esmaecida está sem chegada ou saída.

journal.window.map.month.strip.visits.and.stays = barras preenchidas mostram paradas informadas. barras contornadas mostram estadias calculadas pelo seu diário.

journal.window.map.month.time.all.day = o dia todo

journal.window.map.month.time.from = desde{ $slot1 }{ $time }

journal.window.map.month.time.until = até{ $slot1 }{ $time }

journal.window.map.month.zoom.notice = com zoom.

journal.window.map.months.label.april = abril

journal.window.map.months.label.august = agosto

journal.window.map.months.label.december = dezembro

journal.window.map.months.label.february = fevereiro

journal.window.map.months.label.january = janeiro

journal.window.map.months.label.july = julho

journal.window.map.months.label.june = junho

journal.window.map.months.label.march = março

journal.window.map.months.label.may = maio

journal.window.map.months.label.november = novembro

journal.window.map.months.label.october = outubro

journal.window.map.months.label.september = setembro

journal.window.map.navigation.go.day = ir para { $date }

journal.window.map.navigation.go.month = ir para { $month } de { $year }

journal.window.map.option.label.home = casa

journal.window.map.option.label.nothing = nada

journal.window.map.option.label.work = trabalho

journal.window.map.place.named.link = um lugar que você chamou de "{ $name }"

journal.window.map.place.named.reason = você deu a este lugar o nome "{ $name }".

journal.window.map.place.stays.show.more = mostrar mais (restantes: { $remaining })

journal.window.map.place.visibility.hidden = · oculto

journal.window.map.response.accuracy.busy = a precisão da localização já está sendo baixada.

journal.window.map.response.accuracy.busy.detail = Há um download em andamento

journal.window.map.response.accuracy.download.failed = não foi possível baixar a precisão da localização.

journal.window.map.response.accuracy.not.offered = esta versão do seu diário não tem download de precisão da localização.

journal.window.map.response.accuracy.not.offered.detail = Nada disponível

journal.window.map.response.accuracy.remove.failed = não foi possível remover a precisão da localização.

journal.window.map.response.area.unavailable = não foi possível ler os nomes de lugares que vêm com o seu diário.

journal.window.map.response.day.invalid = não foi possível usar esse dia.

journal.window.map.response.day.invalid.detail = Dia não encontrado

journal.window.map.response.edit.alias = { $slot1 } deve ser { $slot2 }, { $slot3 } ou { $slot4 }

journal.window.map.response.edit.body = O corpo deve ser um objeto { $slot1 }

journal.window.map.response.edit.failed = não foi possível salvar essa alteração.

journal.window.map.response.edit.hidden = { $slot1 } deve ser { $slot2 } ou { $slot3 }

journal.window.map.response.edit.invalid = não foi possível usar essa alteração.

journal.window.map.response.edit.name = { $slot1 } precisa ser uma string ou { $slot2 }

journal.window.map.response.month.invalid = não foi possível usar esse mês.

journal.window.map.response.month.invalid.detail = O mês precisa ser { $slot1 }

journal.window.map.response.place.unknown = esse lugar não está no seu diário.

journal.window.map.response.place.unknown.detail = Lugar não encontrado

journal.window.map.section.heading.areas.this.month = áreas deste mês

journal.window.map.section.heading.day.by.day = dia a dia

journal.window.map.section.heading.deleting.any.of.this = excluir qualquer parte disto

journal.window.map.section.heading.edit.this.place = editar este lugar

journal.window.map.section.heading.location.accuracy = precisão da localização

journal.window.map.section.heading.the.day.in.order = o dia, em ordem

journal.window.map.section.heading.the.map = o mapa

journal.window.map.section.heading.the.month.at.a.glance = o mês em um relance

journal.window.map.section.heading.visits.and.stays.here = visitas e estadias aqui

journal.window.map.status.text.couldn.t.open.this.month.s = não foi possível abrir a localização deste mês.

journal.window.map.text.loading = carregando…

journal.window.map.text.loading.this.day.s.location = carregando a localização deste dia…

journal.window.map.text.loading.your.journal.s.location = carregando a localização do seu diário…

journal.window.map.time.since = desde { $start }

journal.window.map.time.until = até { $end }

journal.window.map.visible.text.a.hidden.place.is.off.the = um lugar oculto fica fora do mapa, e o que o seu diário escreve sobre onde você esteve a cada dia o deixa de fora: na busca, para agentes conectados e nas atividades. os novos resumos diários também o deixam de fora.

journal.window.map.visible.text.a.place.is.a.spot.your = um lugar é um ponto em que o seu celular informou uma visita, ou em que houve uma estadia, em duas datas diferentes, perto o bastante para ser um mesmo ponto. uma localização aproximada nunca cria um lugar.

journal.window.map.visible.text.a.place.lasts.as.long.as = um lugar dura enquanto durar um segmento de onde ele veio. exclua esses segmentos na página de lembranças e o lugar, e o nome dele, também somem.

journal.window.map.visible.text.a.place.starts.from.visits.within = um lugar começa a partir de visitas ou estadias em duas ou mais datas, todas a até { $near } umas das outras e a mais de { $apart } de qualquer outro lugar. as posteriores, a até { $near } dele, passam a fazer parte dele. uma estadia ou visita com margem de erro acima de { $near } nunca cria um lugar nem entra em um.

journal.window.map.visible.text.a.place.you.hid.isn.t = um lugar que você ocultou não é desenhado. as visitas dele ainda aparecem na lista de cada dia.

journal.window.map.visible.text.a.stay.is.worked.out.within = uma estadia é calculada a partir de leituras precisas, sem mais de cinco minutos entre uma e outra, que ficaram a até { $distance } da primeira delas por pelo menos cinco minutos. leituras aproximadas nunca criam uma estadia. os horários dela são o da primeira e o da última leitura.

journal.window.map.visible.text.a.stop.at.one.of.your.places = uma parada em um dos seus lugares é desenhada onde o lugar está, por isso um lugar nunca fica dividido entre duas áreas. uma parada sem margem de erro informada, ou com margem acima de { $margin }, não é desenhada, nem o tempo entre as paradas.

journal.window.map.visible.text.also.in.this.area = também nesta área

journal.window.map.visible.text.checking.location.accuracy.before.using.it = verificando a precisão da localização antes de usá-la. você pode continuar usando o seu diário.

journal.window.map.visible.text.days.here = dias aqui

journal.window.map.visible.text.days.with.a.stop = dias com parada

journal.window.map.visible.text.each.area.is.about.across = cada área tem cerca de { $distance } de extensão. ela inclui paradas informadas e quaisquer estadias calculadas pelo seu diário.

journal.window.map.visible.text.every.record.above.opens.in.transcripts = todo item acima abre na página de lembranças, onde você exclui os segmentos dele como qualquer outro. um segmento excluído sai da página de mapa e da busca.

journal.window.map.visible.text.filled.bars.are.visits.your.phone = barras preenchidas mostram paradas informadas. barras contornadas mostram estadias calculadas pelo seu diário. escolha um dia para ver as leituras dele.

journal.window.map.visible.text.for.readings.the.times.are.the = no caso das leituras, os horários são o da primeira e o da última leitura da linha. eles não dizem por quanto tempo você esteve em algum lugar.

journal.window.map.visible.text.hidden = oculto

journal.window.map.visible.text.hours.are.shown.for.one.area = as horas são mostradas para uma área de cada vez, e só para o tempo com início e fim conhecidos. elas não são somadas entre áreas, porque dois relatos podem colocar a mesma hora em duas áreas.

journal.window.map.visible.text.hours.with.both.ends.known = horas com início e fim conhecidos

journal.window.map.visible.text.location.accuracy.is.on = a precisão da localização está ativada.

journal.window.map.visible.text.location.accuracy.is.unavailable = a precisão da localização está indisponível.

journal.window.map.visible.text.location.may.have.been.paused.or = a localização pode ter sido pausada ou desativada, ou o celular pode não ter conseguido se conectar ao seu diário. o seu diário não sabe dizer qual foi o caso.

journal.window.map.visible.text.location.was.kept.this.day.but = a localização foi guardada neste dia, mas não há paradas.

journal.window.map.visible.text.named.features.only.streets.not.shown = apenas elementos com nome; as ruas não são mostradas.

journal.window.map.visible.text.nights = noites

journal.window.map.visible.text.no.location.kept.for.this.day = nenhuma localização guardada para este dia.

journal.window.map.visible.text.no.location.kept.for.this.month = nenhuma localização guardada para este mês.

journal.window.map.visible.text.no.places.yet = ainda não há lugares.

journal.window.map.visible.text.no.stops.to.draw.this.month = não há paradas para desenhar neste mês.

journal.window.map.visible.text.not.drawn.here = não desenhado aqui:

journal.window.map.visible.text.nothing.drawn.here = · nada desenhado aqui

journal.window.map.visible.text.on.the.map.a.run.of = no mapa, uma sequência de leituras precisas aparece como um único ponto na leitura do meio, para que um dia não pareça um trajeto. a lista conta todas as leituras.

journal.window.map.visible.text.one.stop.one.row = quando mais de um dos seus dispositivos esteve em uma parada, ela aparece em uma só linha. as leituras feitas ali naquele horário contam junto com ela.

journal.window.map.visible.text.saved = salvo.

journal.window.map.visible.text.shades.run.from.day.lightest.through = os cinco tons mostram em quantos dias você parou aqui. os intervalos são 1 dia, 2 a 3 dias, 4 a 7 dias, 8 a 14 dias e 15 dias ou mais.

journal.window.map.visible.text.show.fewer = mostrar menos

journal.window.map.visible.text.stops = paradas

journal.window.map.visible.text.stops.in.order = paradas, em ordem

journal.window.map.visible.text.that.change.couldn.t.be.saved = não foi possível salvar essa alteração.

journal.window.map.visible.text.the.shade.counts.days.not.hours = o tom conta dias, não horas. um dia conta uma vez em uma área, por mais relatos que tenha, e uma visita conta no dia dela mesmo quando a chegada ou a saída não é conhecida.

journal.window.map.visible.text.the.stops.your.journal.holds.for = as paradas que o seu diário guarda deste mês. cada área é sombreada conforme o número de dias com parada nela.

journal.window.map.visible.text.there.s.no.street.map.a = não há mapa de ruas. um mapa de ruas é carregado pedaço por pedaço de um serviço de mapas, e pedir o pedaço certo informa a esse serviço onde você esteve.

journal.window.map.visible.text.there.s.no.street.map.the = não há mapa de ruas. os nomes são os que vieram com o seu diário ou que você baixou, e nada é pedido a nenhum serviço de mapas.

journal.window.map.visible.text.to.remove.a.visit.or.stay = para remover uma visita ou estadia, abra o dia dela e exclua as entradas dela na página de lembranças. um lugar dura enquanto durar uma visita ou estadia nele.

journal.window.map.visible.text.what.you.call.a.place.a = o que você usa para chamar um lugar, um nome ou casa ou trabalho, é usado na busca e pelo próprio pensamento do seu diário, e um agente que pode ver transcrições de todo o seu diário pode ler isso.

journal.window.map.visible.text.where = onde

journal.window.map.visible.text.where.starts.around.the.area.within = "onde" começa em torno da área com mais dias: todas as paradas a até { $distance } dela. qualquer sequência de dias com uma parada mais distante é uma viagem, identificada pelas datas.

journal.window.map.visible.text.with.location.accuracy.a.visit.can = com a precisão da localização, uma visita pode dizer "perto de" lugares dentro da margem de erro do seu celular. cada item diz por que está escrito assim.

journal.window.map.visible.text.with.location.accuracy.a.visit.can.variant2 = com a precisão da localização, uma visita pode dizer "em" um lugar quando toda a margem de erro do seu celular fica dentro do contorno dele, e "perto de" lugares dentro dessa margem. "dentro de" significa que toda a margem fica dentro de um contorno maior, um bairro ou uma cidade. cada item diz por que está escrito assim.

journal.window.map.visible.text.without.it.a.visit.is.named = sem ela, uma visita é nomeada pela cidade próxima.

journal.window.map.visible.text.without.location.accuracy.each.reading.is = sem a precisão da localização, cada leitura recebe o nome da cidade que melhor representa a área, que nem sempre é a cidade onde você esteve. por isso aparece "perto de".

journal.window.map.visible.text.you.can.name.a.place.hiding.within = você pode dar um nome a um lugar, chamá-lo de casa ou trabalho, ou ocultá-lo. ocultar mantém fora do mapa tudo o que estiver a até { $distance } dele, e o que o seu diário escreve sobre onde você esteve a cada dia o deixa de fora. a lista do dia aqui continua mostrando o lugar.

journal.window.map.visible.text.your.journal.couldn.t.read.the = o seu diário não conseguiu ler a localização guardada deste dia.

journal.window.map.visible.text.your.journal.draws.this.from.the = o seu diário desenha isto a partir das leituras que o seu celular enviou a ele e dos nomes que vieram com o diário ou que você baixou. nada é pedido a nenhum serviço de mapas.

journal.window.map.visible.text.your.phone.often.reports.an.arrival = o seu celular costuma informar primeiro a chegada e depois a visita inteira. os dois relatos são uma única visita.

journal.window.map.week.heading = a semana de{ $slot1 }{ $date }

journal.window.map.week.readings.without.stops = { $quantity ->
    [one] { $count } leitura, sem visitas nem estadias
    [many] { $count } de leituras, sem visitas nem estadias
   *[other] { $count } leituras, sem visitas nem estadias
}

journal.window.map.window.explanation.a.place.in.your.journal = um lugar no seu diário

journal.window.map.window.explanation.a.segment.your.journal.couldn.t = um segmento que o seu diário não conseguiu ler

journal.window.map.window.explanation.a.stay.your.journal.worked.out = uma estadia calculada pelo seu diário

journal.window.map.window.explanation.a.visit.your.device.reported = uma visita informada pelo seu dispositivo

journal.window.map.window.explanation.a.visit.your.phone.reported = uma visita informada pelo seu celular

journal.window.map.window.explanation.approximate.location.each.reading.is.only = localização aproximada: cada leitura só é precisa dentro de alguns quilômetros, o bastante para indicar a cidade, não o prédio.

journal.window.map.window.explanation.approximate.location.miles = localização aproximada: cada leitura só é precisa dentro de algumas milhas, o bastante para indicar a cidade, não o prédio.

journal.window.map.window.explanation.choose.a.day.in.the.calendar = escolha um dia no calendário.

journal.window.map.window.explanation.choose.an.area.on.the.map = escolha uma área no mapa ou na lista, ou um dia no calendário.

journal.window.map.window.explanation.each.bar.is.a.visit.your = cada barra mostra uma parada informada.

journal.window.map.window.explanation.from.a.checkin = de um check-in

journal.window.map.window.explanation.from.a.photo = de uma foto

journal.window.map.window.explanation.hidden.from.the.map = oculto do mapa

journal.window.map.window.explanation.in.the.chosen.area = na área escolhida

journal.window.map.window.explanation.location.accuracy.couldn.t.be.downloaded = não foi possível baixar a precisão da localização. tente novamente daqui a pouco.

journal.window.map.window.explanation.location.accuracy.couldn.t.be.saved = não foi possível salvar a precisão da localização na pasta do seu diário.

journal.window.map.window.explanation.location.accuracy.failed.its.file.check = a precisão da localização não passou na verificação do arquivo. baixe novamente antes de usar.

journal.window.map.window.explanation.location.comes.from.the.solstone.app = a localização vem do app solstone no seu celular, depois que você a ativa lá. tudo o que o app recebe vai para o seu diário e aparece aqui, dia a dia.

journal.window.map.window.explanation.location.couldn.t.be.read = não foi possível ler a localização

journal.window.map.window.explanation.map.fitted.to.these.areas = mapa ajustado a estas áreas

journal.window.map.window.explanation.margin.of.error.over.or = margem de erro acima de { $margin } ou não informada

journal.window.map.window.explanation.no.named.town.nearby = nenhuma cidade com nome por perto

journal.window.map.window.explanation.open.it.in.transcripts.to.see = abra na página de lembranças para ver ou excluir

journal.window.map.window.explanation.the.area.with.the.most.days = a área com mais dias

journal.window.map.window.explanation.this.trip.s.busiest.area = a área com mais dias de parada desta viagem

journal.window.map.window.explanation.this.version.of.your.journal.has = esta versão do seu diário não tem download de precisão da localização.

journal.window.map.window.explanation.tied.for.the.most.days = empate no maior número de dias

journal.window.map.window.explanation.where.two.reports.cover.the.same = quando dois relatos cobrem o mesmo período, as horas contam esse tempo uma só vez.

journal.window.map.window.explanation.your.journal.couldn.t.read.part = o seu diário não conseguiu ler parte da localização deste dia.

journal.window.map.window.explanation.your.watch.gives.only.approximate.location = o seu relógio só fornece a localização aproximada, por isso as leituras dele indicam a cidade, não o prédio.

journal.window.oauth.callback.failure = o acesso não foi concluído. volte ao seu diário e tente novamente

journal.window.oauth.callback.success = você entrou. pode fechar esta aba e voltar ao seu diário

journal.window.oauth.cancel.after.code = mudou de ideia? feche esta aba. nada está conectado, e este código não vai funcionar de novo.

journal.window.oauth.cancel.before.code = não foi você, ou não esperava por isso? feche esta aba. nada foi conectado, e este código continua sem uso.

journal.window.oauth.cancel.reconnect = mudou de ideia? feche esta aba. nada muda, e este código não vai funcionar de novo.

journal.window.oauth.closed.continue = continuar com o meu código

journal.window.oauth.closed.heading = crie um código de pareamento primeiro.

journal.window.oauth.closed.instructions = o seu diário só permite que um agente se conecte enquanto um código de pareamento de uso único está aberto.

journal.window.oauth.closed.open.app = abrir o app solstone

journal.window.oauth.closed.step.one = abra o seu diário e vá até agentes › conectar um agente.

journal.window.oauth.closed.step.three = volte a esta aba e escolha "continuar com o meu código".

journal.window.oauth.closed.step.two = escolha o seu agente para receber um código de pareamento.

journal.window.oauth.code.explanation = estar no seu diário para ler o código é o que prova que é você. sem senha, sem precisar entrar.

journal.window.oauth.code.heading = código de pareamento

journal.window.oauth.code.label = digite o código mostrado no seu diário, em agentes › conectar um agente

journal.window.oauth.code.matched = o código confere

journal.window.oauth.code.placeholder = XXXX XXXX

journal.window.oauth.connect.button = conectar { $client_name }

journal.window.oauth.connect.heading = { $client_name } quer se conectar ao seu diário.

journal.window.oauth.connect.return = quando você terminar, o fluxo volta para { $return_host }.

journal.window.oauth.connect.return.and.scope = quando você terminar, o fluxo volta para { $return_host }. esse agente pode salvar e encontrar de novo as próprias notas. as outras leituras do diário ficam dentro do que você escolher.

journal.window.oauth.connect.with.everyday = conectar { $client_name } com acesso do dia a dia

journal.window.oauth.connect.with.everything = conectar { $client_name } com tudo

journal.window.oauth.error.agent.code = este código não funciona mais para o agente para o qual foi criado. crie um novo na tela de agentes e depois conecte de novo pelo seu agente.

journal.window.oauth.error.attempts = muitos códigos errados para esta solicitação. conecte de novo pelo seu agente.

journal.window.oauth.error.code = este código de pareamento não funciona mais. crie um novo na tela de agentes e depois conecte de novo pelo seu agente.

journal.window.oauth.error.expired = esta solicitação expirou ou não é mais válida. conecte de novo pelo seu agente, com um novo código da tela de agentes se o seu não estiver mais aberto.

journal.window.oauth.error.facets = não foi possível verificar as facetas escolhidas; volte ao seu diário e tente novamente

journal.window.oauth.error.form.size = a solicitação de autorização excede o limite de tamanho

journal.window.oauth.error.locked = foram digitados muitos códigos errados. crie um novo código na tela de agentes e depois conecte de novo pelo seu agente.

journal.window.oauth.error.locked.heading = este código de pareamento está bloqueado.

journal.window.oauth.error.no.code = não há nenhum código de pareamento aberto. crie um na tela de agentes e depois conecte de novo pelo seu agente.

journal.window.oauth.error.start = não foi possível iniciar a solicitação de autorização

journal.window.oauth.error.unavailable = a autorização está temporariamente indisponível

journal.window.oauth.facets.all.detail = abrange todo o seu diário, incluindo entradas sem faceta e quaisquer facetas que você adicionar depois. desmarque para limitar este agente a facetas específicas.

journal.window.oauth.facets.choose.for = escolha quais facetas { $client_name } pode ver

journal.window.oauth.facets.empty = o seu diário ainda não tem facetas.

journal.window.oauth.facets.empty.hint = o seu diário ainda não tem facetas. mantenha todas as facetas do seu diário marcadas até criar algumas.

journal.window.oauth.preset.custom = personalizado

journal.window.oauth.preset.everyday = dia a dia

journal.window.oauth.preset.everything = tudo

journal.window.oauth.preset.label = nível de acesso

journal.window.oauth.receipt.band.everyday = contexto do dia a dia

journal.window.oauth.receipt.band.extras = opções extras

journal.window.oauth.receipt.band.sensitive = pessoal e sensível

journal.window.oauth.receipt.can.save = pode salvar

journal.window.oauth.receipt.extra.audio = clipes de áudio

journal.window.oauth.receipt.extra.cycle = ciclo e gravidez

journal.window.oauth.receipt.extra.screenshots = capturas de tela

journal.window.oauth.receipt.facets.all = todas as facetas do seu diário

journal.window.oauth.receipt.facets.note = abrange todo o seu diário, incluindo entradas sem faceta e quaisquer facetas que você adicionar depois

journal.window.oauth.receipt.kinds = tipos

journal.window.oauth.receipt.kinds.count.all = todos os { $total } incluídos

journal.window.oauth.receipt.kinds.count.partial = { $included } de { $total } incluídos · { $excluded } de fora

journal.window.oauth.receipt.own.notes = as próprias notas

journal.window.oauth.receipt.sr.included = incluído:

journal.window.oauth.receipt.sr.not.included = não incluído:

journal.window.oauth.receipt.status.included = incluído

journal.window.oauth.receipt.status.left.out = de fora

journal.window.oauth.receipt.status.partial = { $included } de { $total } incluídos

journal.window.oauth.receipt.tiles.note = as sugestões aguardam a sua revisão na tela de tiles

journal.window.oauth.reconnect.body = o código confere. você o criou no seu diário para este agente, por isso o agente se conecta de novo como { $agent_name }.

journal.window.oauth.reconnect.body.live = o código confere. você o criou no seu diário para este agente, por isso o agente se conecta de novo como { $agent_name }. o que está conectado agora deixa de funcionar.

journal.window.oauth.reconnect.body.live.memories = { $quantity ->
    [one] o código confere. você o criou no seu diário para este agente, por isso o agente se conecta de novo como { $agent_name } e pode encontrar de novo { $memory_count } lembrança que guardou. o que está conectado agora deixa de funcionar.
    [many] o código confere. você o criou no seu diário para este agente, por isso o agente se conecta de novo como { $agent_name } e pode encontrar de novo { $memory_count } de lembranças que guardou. o que está conectado agora deixa de funcionar.
   *[other] o código confere. você o criou no seu diário para este agente, por isso o agente se conecta de novo como { $agent_name } e pode encontrar de novo { $memory_count } lembranças que guardou. o que está conectado agora deixa de funcionar.
}

journal.window.oauth.reconnect.body.memories = { $quantity ->
    [one] o código confere. você o criou no seu diário para este agente, por isso o agente se conecta de novo como { $agent_name } e pode encontrar de novo { $memory_count } lembrança que guardou.
    [many] o código confere. você o criou no seu diário para este agente, por isso o agente se conecta de novo como { $agent_name } e pode encontrar de novo { $memory_count } de lembranças que guardou.
   *[other] o código confere. você o criou no seu diário para este agente, por isso o agente se conecta de novo como { $agent_name } e pode encontrar de novo { $memory_count } lembranças que guardou.
}

journal.window.oauth.reconnect.button = conectar { $agent_name } de novo

journal.window.oauth.reconnect.current.access = acesso atual

journal.window.oauth.reconnect.edit.action = editar permissões

journal.window.oauth.reconnect.edit.heading = alterar o que { $agent_name } pode ver

journal.window.oauth.reconnect.edit.heading.all = alterar as permissões de { $agent_name }

journal.window.oauth.reconnect.heading = conectar { $agent_name } de novo?

journal.window.oauth.reconnect.scope = escolha o que { $agent_name } pode ver.

journal.window.oauth.reconnect.scope.live = isto é o que { $agent_name } pode ver agora. altere isso aqui ou depois na tela de agentes.

journal.window.oauth.scope.choose.detail = { $client_name } pode salvar as próprias notas. todo o resto fica dentro do que você escolher.

journal.window.oauth.scope.choose.heading = conectar { $client_name }?

journal.window.oauth.scope.facets = apenas as facetas que você escolher

journal.window.oauth.scope.heading = o que { $client_name } pode ver

journal.window.oauth.scope.kinds = que tipos de material

journal.window.oauth.scope.required.after.code = mantenha todas as facetas do seu diário marcadas ou escolha pelo menos uma faceta, e escolha pelo menos um tipo de material.

journal.window.oauth.scope.required.after.code.tiles = escolha pelo menos um tipo de material ou escolha ler e sugerir tiles. se você escolher tipos de material, mantenha todas as facetas do seu diário marcadas ou escolha pelo menos uma faceta.

journal.window.oauth.scope.required.before.code = escolha todo o seu diário ou apenas as facetas que você escolher, e pelo menos um tipo de material. o seu código não foi usado, então digite-o de novo abaixo.

journal.window.oauth.scope.whole = todo o seu diário

journal.window.oauth.scope.whole.detail = tudo o que está no seu diário agora e tudo o que for adicionado depois, incluindo facetas que você criar depois.

journal.window.oauth.step.one = etapa 1 de 2

journal.window.oauth.step.two = etapa 2 de 2

journal.window.oauth.step.two.reconnect = etapa 2 de 2 · reconectar

journal.window.oauth.wrong.code = o código não confere. digite-o de novo, ou crie um novo na tela de agentes e depois conecte de novo pelo seu agente.

journal.window.search.agent.action = ação

journal.window.search.agent.activity = atividade

journal.window.search.agent.audio = áudio

journal.window.search.agent.audio.transcript = transcrição de áudio

journal.window.search.agent.body = corpo

journal.window.search.agent.brief = resumo

journal.window.search.agent.browser = navegador

journal.window.search.agent.calendar = calendário

journal.window.search.agent.conversation.transcript = transcrição de conversa

journal.window.search.agent.describe = descrição

journal.window.search.agent.desktop.activity = atividade da área de trabalho

journal.window.search.agent.document.transcript = transcrição de documento

journal.window.search.agent.documents = documentos

journal.window.search.agent.entity.attached = nota

journal.window.search.agent.entity.detected = nota

journal.window.search.agent.event = evento

journal.window.search.agent.event.transcript = transcrição de evento

journal.window.search.agent.flow = fluxo

journal.window.search.agent.granola = granola

journal.window.search.agent.image.transcript = transcrição de imagem

journal.window.search.agent.import = importação

journal.window.search.agent.imported = importado

journal.window.search.agent.location = localização

journal.window.search.agent.memory = lembrança

journal.window.search.agent.morning.briefing = resumo diário

journal.window.search.agent.note.transcript = transcrição de nota

journal.window.search.agent.objects = objetos

journal.window.search.agent.observation = nota

journal.window.search.agent.possible.names = nomes possíveis

journal.window.search.agent.protected.video = vídeo protegido

journal.window.search.agent.pulse = resumo

journal.window.search.agent.reflection = reflexão

journal.window.search.agent.screen = tela

journal.window.search.agent.screen.text = texto da tela

journal.window.search.agent.screenshot.transcript = transcrição de captura de tela

journal.window.search.agent.sense = análise de segmento

journal.window.search.agent.session.review = revisão da sessão

journal.window.search.agent.story = história

journal.window.search.agent.topics = tópicos

journal.window.search.banner.absent = o seu diário ainda não criou o índice de busca.

journal.window.search.banner.absent.waiting = { $waiting_quantity ->
    [one] o seu diário ainda não criou o índice de busca ({ $waiting } entrada aguardando).
    [many] o seu diário ainda não criou o índice de busca ({ $waiting } de entradas aguardando).
   *[other] o seu diário ainda não criou o índice de busca ({ $waiting } entradas aguardando).
}

journal.window.search.banner.behind = a busca ainda não está em dia com o seu diário, por isso alguns resultados podem estar desatualizados.

journal.window.search.banner.behind.changes = { $changes_quantity ->
    [one] a busca está alcançando { $changes } alteração, por isso alguns resultados podem ainda não estar atualizados.
    [many] a busca está alcançando { $changes } de alterações, por isso alguns resultados podem ainda não estar atualizados.
   *[other] a busca está alcançando { $changes } alterações, por isso alguns resultados podem ainda não estar atualizados.
}

journal.window.search.banner.build.action = criar índice de busca

journal.window.search.banner.failing = o índice de busca está com um problema, por isso os resultados podem estar incompletos ou indisponíveis.

journal.window.search.banner.open.status = abrir o estado

journal.window.search.banner.rebuilding = criando o índice de busca…

journal.window.search.banner.rebuilding.progress = criando o índice de busca… ({ $indexed } de { $discovered } entradas indexadas)

journal.window.search.banner.rebuilding.waiting = { $waiting_quantity ->
    [one] criando o índice de busca… ({ $waiting } entrada aguardando)
    [many] criando o índice de busca… ({ $waiting } de entradas aguardando)
   *[other] criando o índice de busca… ({ $waiting } entradas aguardando)
}

journal.window.search.banner.unreadable = não foi possível ler o índice de busca, por isso a busca não está disponível agora.

journal.window.search.banner.update.action = atualizar agora

journal.window.search.banner.update.busy = atualizando…

journal.window.search.banner.update.failed = não foi possível iniciar a atualização do índice de busca. tente novamente.

journal.window.search.count.results.across.days = { $match_quantity ->
    [one] { $day_quantity ->
        [one] { $match_count } correspondência em { $day_count } dia.
        [many] { $match_count } correspondência em { $day_count } de dias.
       *[other] { $match_count } correspondência em { $day_count } dias.
    }
    [many] { $day_quantity ->
        [one] { $match_count } de correspondências em { $day_count } dia.
        [many] { $match_count } de correspondências em { $day_count } de dias.
       *[other] { $match_count } de correspondências em { $day_count } dias.
    }
   *[other] { $day_quantity ->
        [one] { $match_count } correspondências em { $day_count } dia.
        [many] { $match_count } correspondências em { $day_count } de dias.
       *[other] { $match_count } correspondências em { $day_count } dias.
    }
}

journal.window.search.count.results.shown.for.day = { $match_quantity ->
    [one] { $shown_quantity ->
        [one] mostrando { $shown_count } mais relevante de { $match_count } correspondência deste dia.
        [many] mostrando as { $shown_count } mais relevantes de { $match_count } correspondência deste dia.
       *[other] mostrando as { $shown_count } mais relevantes de { $match_count } correspondência deste dia.
    }
    [many] { $shown_quantity ->
        [one] mostrando { $shown_count } mais relevante de { $match_count } de correspondências deste dia.
        [many] mostrando as { $shown_count } mais relevantes de { $match_count } de correspondências deste dia.
       *[other] mostrando as { $shown_count } mais relevantes de { $match_count } de correspondências deste dia.
    }
   *[other] { $shown_quantity ->
        [one] mostrando { $shown_count } mais relevante de { $match_count } correspondências deste dia.
        [many] mostrando as { $shown_count } mais relevantes de { $match_count } correspondências deste dia.
       *[other] mostrando as { $shown_count } mais relevantes de { $match_count } correspondências deste dia.
    }
}

journal.window.search.date.from = de

journal.window.search.date.invalid = escolha uma data final igual ou posterior à data inicial.

journal.window.search.date.range = período

journal.window.search.date.through = até

journal.window.search.entry.close = fechar entrada

journal.window.search.entry.loading = carregando a entrada…

journal.window.search.entry.open = ler mais

journal.window.search.entry.reindexed = este arquivo foi indexado de novo depois da sua busca, por isso isto pode não corresponder ao resultado

journal.window.search.entry.stored.record = o registro armazenado

journal.window.search.glow.label = glow

journal.window.search.glow.modality.front = câmera frontal

journal.window.search.glow.modality.rear = câmera traseira

journal.window.search.glow.modality.tapped = por toque

journal.window.search.glow.modality.typed = digitado

journal.window.search.glow.open = abrir o glow

journal.window.search.heading = buscar no seu diário

journal.window.search.hit.names = nomes

journal.window.search.link.agents = abrir em agentes

journal.window.search.link.day = abrir esse dia →

journal.window.search.link.entity = abrir entidade

journal.window.search.link.map = abrir no mapa

journal.window.search.link.transcript = abrir em lembranças

journal.window.search.link.week = abrir essa semana →

journal.window.search.message.assistant = Assistente

journal.window.search.message.everyone = todos

journal.window.search.message.meta = { $sender } para { $recipients }

journal.window.search.message.meta.subject = { $base } · { $subject }

journal.window.search.message.sender.subject = { $sender } · { $subject }

journal.window.search.message.unknown = Desconhecido

journal.window.search.message.you = você

journal.window.search.paging.accessible.name = páginas de resultados da busca

journal.window.search.paging.day = mais deste dia

journal.window.search.paging.first = voltar aos primeiros resultados

journal.window.search.paging.newer = dias correspondentes mais recentes

journal.window.search.paging.older = dias correspondentes mais antigos

journal.window.search.query.label = palavras ou frase

journal.window.search.query.placeholder = o que você quer encontrar?

journal.window.search.query.submit = buscar

journal.window.search.response.agent.name = o nome do agente não pode ficar vazio nem incluir um caminho

journal.window.search.response.date.format = { $field }{ $slot1 }precisa ser { $slot2 }

journal.window.search.response.date.real = { $field }{ $slot1 }precisa ser um dia que existe

journal.window.search.response.date.reverse = { $slot1 } precisa ser <= { $slot2 }

journal.window.search.response.day.format = { $slot1 } precisa ser { $slot2 }

journal.window.search.response.entry.absent = esta entrada não está mais indexada. busque de novo para atualizar os resultados.

journal.window.search.response.entry.invalid = referência de entrada inválida

journal.window.search.response.entry.large = esta entrada é longa demais para mostrar aqui.

journal.window.search.response.file.not.found = esse arquivo não está disponível.

journal.window.search.response.file.read.failed = não foi possível ler esse arquivo.

journal.window.search.response.filter.agent = não há nenhum agente chamado{ $slot1 }{ $name }. agentes:{ $slot2 }{ $available }

journal.window.search.response.filter.facet = não há nenhuma faceta chamada{ $slot1 }{ $name }. facetas:{ $slot2 }{ $available }

journal.window.search.response.index.read.detail = não foi possível ler o índice de busca. tente novamente.

journal.window.search.response.invalid.day = não foi possível usar esse dia.

journal.window.search.response.invalid.path = não foi possível usar esse caminho.

journal.window.search.response.invalid.value = não foi possível usar um desses valores.

journal.window.search.response.read.agent.absent = nenhuma saída desse tipo foi encontrada para esse dia

journal.window.search.response.read.bound = { $slot1 } precisa ser { $slot2 } nas leituras { $slot3 }

journal.window.search.response.read.entity = resultados de entidade não têm arquivo para ler

journal.window.search.response.read.entry.fields = uma entrada indexada exige { $slot1 }, { $slot2 } e { $slot3 } do mesmo resultado de busca

journal.window.search.response.read.failed = não foi possível ler o arquivo do diário

journal.window.search.response.read.file.absent = arquivo do diário não encontrado

journal.window.search.response.read.mixed.entry = uma entrada indexada não pode ser combinada com { $slot1 }, { $slot2 } ou { $slot3 }

journal.window.search.response.read.mixed.file = { $slot1 } não pode ser combinado com { $slot2 }, { $slot3 } ou { $slot4 }

journal.window.search.response.read.required = { $slot1 } ou { $slot2 } é obrigatório

journal.window.search.response.read.suffix = retire o sufixo { $slot1 } do resultado da busca antes de ler um caminho

journal.window.search.response.search.failed = não foi possível buscar no seu diário agora.

journal.window.search.response.segment.invalid = chave de segmento inválida

journal.window.search.status.details = detalhes

journal.window.search.status.empty.query = digite uma palavra ou frase para buscar no seu diário.

journal.window.search.status.entry.failed = não foi possível abrir esta entrada.{ $slot1 }{ $detail }

journal.window.search.status.entry.failure.details = não foi possível abrir esta entrada. { $detail } { $diagnostic }

journal.window.search.status.entry.failure.retry = não foi possível abrir esta entrada. tente novamente.

journal.window.search.status.entry.failure.retry.diagnostic = não foi possível abrir esta entrada. tente novamente. { $diagnostic }

journal.window.search.status.failure.index.absent = não foi possível buscar no seu diário: o seu diário ainda não tem um índice de busca.

journal.window.search.status.failure.index.empty = não foi possível buscar no seu diário: ainda não há nada indexado.

journal.window.search.status.failure.index.locked = não foi possível buscar no seu diário: o índice de busca está ocupado agora.

journal.window.search.status.failure.index.unreadable = não foi possível buscar no seu diário: não foi possível ler o índice de busca.

journal.window.search.status.failure.retry = não foi possível buscar no seu diário. tente novamente.

journal.window.search.status.index.rebuilding = a busca está sendo recriada, então dias antigos podem estar faltando por enquanto.

journal.window.search.status.initial = busque em todo o seu diário. coloque uma "frase exata" entre aspas ou restrinja a um período acima para ter resultados mais rápidos.

journal.window.search.status.loading = buscando no seu diário…

journal.window.search.status.narrow = adicione palavras para restringir essas correspondências.

journal.window.search.status.none = nenhuma correspondência. tente menos palavras ou um período maior.

journal.window.search.status.progress = ainda buscando…{ $slot1 }{ $seconds }{ $slot2 }s.

journal.window.search.status.progress.all.days = ainda buscando…{ $slot1 }{ $seconds }{ $slot2 }s. um único dia costuma ser muito mais rápido.

journal.window.search.status.relaxed = nada correspondeu à sua busca exata, então estas são correspondências mais amplas.

journal.window.search.status.retry = tentar novamente

journal.window.search.status.search.failed.other = não foi possível buscar no seu diário.{ $slot1 }{ $detail }

journal.window.search.transactions.only = apenas lançamentos

journal.window.transcripts.preview.unavailable = não foi possível abrir esta lembrança. confira o dia para ver o que há nele.

journal.window.transcripts.accessible.label.current.time = horário atual

journal.window.transcripts.accessible.label.screenshot.viewer = visualizador de capturas de tela

journal.window.transcripts.accessible.name.body.context.events = eventos dos dados do corpo relacionados

journal.window.transcripts.accessible.name.close = fechar

journal.window.transcripts.accessible.name.copy.stream.id = copiar o id do fluxo

journal.window.transcripts.accessible.name.day.timeline = linha do tempo do dia

journal.window.transcripts.accessible.name.items = itens

journal.window.transcripts.also.at.this.time = também neste horário:

journal.window.transcripts.also.item = { $label }, { $span }

journal.window.transcripts.analysis.analyzing.audio = áudio · analisando…

journal.window.transcripts.analysis.analyzing.image = fotos · analisando…

journal.window.transcripts.analysis.analyzing.other = { $modality } · analisando…

journal.window.transcripts.analysis.analyzing.screen = tela · analisando…

journal.window.transcripts.analysis.failed.audio = áudio · a análise falhou

journal.window.transcripts.analysis.failed.image = fotos · a análise falhou

journal.window.transcripts.analysis.failed.other = { $modality } · a análise falhou

journal.window.transcripts.analysis.failed.screen = tela · a análise falhou

journal.window.transcripts.analysis.pending.audio = áudio · análise pendente

journal.window.transcripts.analysis.pending.image = fotos · análise pendente

journal.window.transcripts.analysis.pending.other = { $modality } · análise pendente

journal.window.transcripts.analysis.pending.screen = tela · análise pendente

journal.window.transcripts.analysis.request.failed = a solicitação de análise falhou

journal.window.transcripts.analysis.state.analyzing = analisando

journal.window.transcripts.analysis.state.empty.image = nenhum detalhe encontrado nas fotos

journal.window.transcripts.analysis.state.empty.no.audio = gravação vazia · nenhum áudio encontrado

journal.window.transcripts.analysis.state.empty.no.frames = mídia de tela vazia · nenhum quadro encontrado

journal.window.transcripts.analysis.state.empty.no.speech = nenhuma fala encontrada

journal.window.transcripts.analysis.state.empty.other = nada encontrado

journal.window.transcripts.analysis.state.empty.screen = nada para descrever

journal.window.transcripts.analysis.state.failed.audio = não foi possível transcrever esta gravação

journal.window.transcripts.analysis.state.failed.final = não foi possível ler este arquivo

journal.window.transcripts.analysis.state.failed.other = não foi possível processar este segmento

journal.window.transcripts.analysis.state.failed.screen = não foi possível descrever esta mídia de tela

journal.window.transcripts.analysis.state.pending = pendente

journal.window.transcripts.analysis.state.purged = original indisponível

journal.window.transcripts.analyzing.label.label.analyzing = analisando…

journal.window.transcripts.audio.warning.capture = o áudio deste segmento pode estar incompleto.{ $slot1 }{ $stage }:{ $slot2 }{ $domain }{ $slot3 }({ $code })

journal.window.transcripts.audio.warning.history = uma tentativa anterior de copiar o áudio teve um problema. a cópia mais recente foi concluída.

journal.window.transcripts.audio.warning.incomplete = o áudio deste segmento pode estar incompleto.

journal.window.transcripts.audio.warning.remix = o áudio deste segmento pode estar incompleto.{ $slot1 }{ $stage }:{ $slot2 }{ $state }

journal.window.transcripts.awaiting.thinking.label.label.awaiting.thinking = aguardando o pensamento

journal.window.transcripts.body.context = dados do corpo relacionados

journal.window.transcripts.body.entries.held = { $entries_quantity ->
    [one] { $entries } entrada presente
    [many] { $entries } de entradas presentes
   *[other] { $entries } entradas presentes
}

journal.window.transcripts.body.entry.count = { $entries_quantity ->
    [one] { $entries } entrada
    [many] { $entries } de entradas
   *[other] { $entries } entradas
}

journal.window.transcripts.body.full.day = dia inteiro

journal.window.transcripts.body.hidden.copy.hidden.you.hid.this.day.s.body = você ocultou os dados do corpo deste dia.

journal.window.transcripts.body.hour = hora

journal.window.transcripts.body.hour.with.data = { $hour } · { $summary }

journal.window.transcripts.body.hour.without.data = { $hour } · sem dados do corpo

journal.window.transcripts.body.hours.remaining = { $hours_quantity ->
    [one] e mais { $hours } hora
    [many] e mais { $hours } de horas
   *[other] e mais { $hours } horas
}

journal.window.transcripts.body.panel.more.count = { $quantity ->
    [one] +{ $count } a mais em corpo
    [many] +{ $count } a mais em corpo
   *[other] +{ $count } a mais em corpo
}

journal.window.transcripts.body.section.brief = resumo

journal.window.transcripts.body.section.events = eventos

journal.window.transcripts.body.section.sources = fontes

journal.window.transcripts.body.sleep.count = { $sessions_quantity ->
    [one] { $sessions } sessão de sono
    [many] { $sessions } de sessões de sono
   *[other] { $sessions } sessões de sono
}

journal.window.transcripts.body.workout.count = { $workouts_quantity ->
    [one] { $workouts } treino
    [many] { $workouts } de treinos
   *[other] { $workouts } treinos
}

journal.window.transcripts.browse.after = próxima linha

journal.window.transcripts.browse.all = todas as fontes

journal.window.transcripts.browse.at = às { $time }

journal.window.transcripts.browse.back = voltar ao dia

journal.window.transcripts.browse.before = linha anterior

journal.window.transcripts.browse.body = corpo

journal.window.transcripts.browse.choose = escolha um horário

journal.window.transcripts.browse.close = fechar

journal.window.transcripts.browse.compareerror = não foi possível comparar esses dias

journal.window.transcripts.browse.day = dia inteiro

journal.window.transcripts.browse.earlier = janela anterior

journal.window.transcripts.browse.entries = entradas

journal.window.transcripts.browse.entries.count = { $quantity ->
    [one] { $count } entrada
    [many] { $count } de entradas
   *[other] { $count } entradas
}

journal.window.transcripts.browse.filtered = nada desta fonte aqui

journal.window.transcripts.browse.four = 4 horas

journal.window.transcripts.browse.future = próxima às { $time }

journal.window.transcripts.browse.gap = nenhuma entrada nesta janela

journal.window.transcripts.browse.generated = descrição gerada

journal.window.transcripts.browse.go = ir

journal.window.transcripts.browse.half = 30 minutos

journal.window.transcripts.browse.hour = 1 hora

journal.window.transcripts.browse.hours = horas

journal.window.transcripts.browse.later = janela posterior

journal.window.transcripts.browse.line = linha { $line } de { $total } da prévia

journal.window.transcripts.browse.list = lista

journal.window.transcripts.browse.loading = carregando prévias

journal.window.transcripts.browse.locationerror = a localização não carregou

journal.window.transcripts.browse.minute = ir para um minuto

journal.window.transcripts.browse.missing = sem prévia

journal.window.transcripts.browse.more = mostrar mais

journal.window.transcripts.browse.nearby = outras entradas neste horário

journal.window.transcripts.browse.next = próxima entrada

journal.window.transcripts.browse.none = nenhuma entrada

journal.window.transcripts.browse.overview = visão geral do dia

journal.window.transcripts.browse.past = anterior às { $time }

journal.window.transcripts.browse.photos = fotos

journal.window.transcripts.browse.position = entrada { $current } de { $total }

journal.window.transcripts.browse.prev = entrada anterior

journal.window.transcripts.browse.previews = prévias

journal.window.transcripts.browse.previewserror = as prévias não carregaram

journal.window.transcripts.browse.prompt = escolha uma entrada para ler aqui.

journal.window.transcripts.browse.quarter = 15 minutos

journal.window.transcripts.browse.retry = tentar novamente

journal.window.transcripts.browse.screen = texto da tela

journal.window.transcripts.browse.sources = fontes

journal.window.transcripts.browse.time = ir para o horário

journal.window.transcripts.browse.unknown = fonte desconhecida

journal.window.transcripts.browse.untimed = sem horário registrado

journal.window.transcripts.browse.week = mesmo horário a semana toda

journal.window.transcripts.browse.window = janela de tempo

journal.window.transcripts.btn.label.failed.label.try.again = tentar novamente

journal.window.transcripts.btn.label.pending.label.analyze.now = analisar agora

journal.window.transcripts.btn.title.audio.transcribe.this.segment.s.audio.and = transcrever o áudio deste segmento e adicionar as palavras ao seu diário.

journal.window.transcripts.btn.title.image.describe.this.segment.s.photos.and = descrever as fotos deste segmento e adicionar as descrições ao seu diário.

journal.window.transcripts.btn.title.label.process.this.segment.and.add.the = processar este segmento e adicionar os resultados ao seu diário.

journal.window.transcripts.btn.title.screen.describe.this.segment.s.screen.and = descrever a tela deste segmento e adicionar as descrições ao seu diário.

journal.window.transcripts.button.label.close = fechar

journal.window.transcripts.button.label.open.details = abrir os detalhes

journal.window.transcripts.consent.stretch.content.kinds = isso é { $content_kinds }.

journal.window.transcripts.consent.stretch.copy.arriving.anything.still.arriving.from.a.device = tudo o que ainda está chegando de um dispositivo

journal.window.transcripts.consent.stretch.copy.audio.audio = áudio

journal.window.transcripts.consent.stretch.copy.body.body.data = dados do corpo

journal.window.transcripts.consent.stretch.copy.import.running.anything.from.an.import.that.s = tudo o que vem de uma importação que ainda está em andamento

journal.window.transcripts.consent.stretch.copy.imported.things.you.imported = itens que você importou

journal.window.transcripts.consent.stretch.copy.inflight.to.move.those.delete.this.stretch = para mover essas coisas, exclua este período de novo quando elas estiverem prontas.

journal.window.transcripts.consent.stretch.copy.location.location = localização

journal.window.transcripts.consent.stretch.copy.made.the.entities.you.re.tending.and = as entidades de que você cuida, e o que o seu diário escreveu sobre elas, que ainda pode mencionar o período

journal.window.transcripts.consent.stretch.copy.made.the.entities.you.re.tending.and.variant2 = as entidades de que você cuida, e o que o seu diário escreveu sobre elas, que não são apagados e ainda podem mencionar o período

journal.window.transcripts.consent.stretch.copy.madebody.activities.summaries.and.entities.made.from = atividades, resumos e entidades criados a partir dele, que ainda podem mencioná-lo

journal.window.transcripts.consent.stretch.copy.madebody.activities.summaries.and.entities.made.from.variant2 = atividades, resumos e entidades criados a partir dele, que não são apagados e ainda podem mencioná-lo

journal.window.transcripts.consent.stretch.copy.madechanges.activities.made.from.it.drop.it = as atividades criadas a partir dele o descartam agora, e os textos gerados dos dias e semanas dele saem da busca. depois o seu diário os escreve de novo com o que restou, usando o pensamento que você escolheu. as entidades detectadas também o descartam, e quaisquer amostras de voz dele saem das suas vozes conhecidas.

journal.window.transcripts.consent.stretch.copy.memories.memories.your.agents.saved.about.that = lembranças que os seus agentes salvaram sobre aquele período

journal.window.transcripts.consent.stretch.copy.other.other.things.in.your.journal = outras coisas no seu diário

journal.window.transcripts.consent.stretch.copy.processing.anything.your.journal.is.still.working = tudo em que o seu diário ainda está trabalhando

journal.window.transcripts.consent.stretch.copy.reach.it.all.leaves.your.journal.now = tudo sai do seu diário agora e não pode ser recuperado.

journal.window.transcripts.consent.stretch.copy.reach.it.all.leaves.your.journal.now.variant2 = tudo sai do seu diário agora e fica na lixeira como uma coisa só; depois é apagado. você pode recuperar até lá.

journal.window.transcripts.consent.stretch.copy.screen.screen = tela

journal.window.transcripts.consent.stretch.copy.stayslead.these.stay.in.your.journal = estas coisas permanecem no seu diário:

journal.window.transcripts.consent.stretch.copy.title.delete.a.stretch.of.time = excluir um período?

journal.window.transcripts.consent.stretch.copy.title.erase.this.stretch.of.time.now = apagar este período agora?

journal.window.transcripts.consent.stretch.copy.whole.day.whole.day.body.data.like.a = dados do corpo do dia inteiro, como a pontuação de sono ou de prontidão de um dia, de um dia que isto não cobre por completo

journal.window.transcripts.consent.stretch.erase.range = isto apaga tudo no seu diário de { $start_time } a { $end_time }.

journal.window.transcripts.consent.stretch.journal.zone = os horários estão no fuso horário do seu diário, { $journal_zone }.

journal.window.transcripts.consent.stretch.move.range = isto move tudo no seu diário de { $start_time } a { $end_time }.

journal.window.transcripts.consent.trash.copy.analysis.analysis.stored.with.it = análise guardada com ele

journal.window.transcripts.consent.trash.copy.audio.audio = áudio

journal.window.transcripts.consent.trash.copy.conversation.conversation = conversa

journal.window.transcripts.consent.trash.copy.erase.if.it.s.the.last.segment = se for o último segmento da importação dele, a importação, qualquer arquivo que ela tenha guardado e quaisquer segmentos dela na lixeira são apagados junto.

journal.window.transcripts.consent.trash.copy.erase.if.these.include.the.last.segments = se entre eles estiverem os últimos segmentos de uma importação, a importação, qualquer arquivo que ela tenha guardado e quaisquer segmentos dela na lixeira são apagados junto.

journal.window.transcripts.consent.trash.copy.erasefound.detected.entities.drop.them.too.and = as entidades detectadas também os descartam, e quaisquer amostras de voz deles saem das suas vozes conhecidas. as entidades de que você cuida não são apagadas, e o que o seu diário escreveu sobre elas ainda pode mencioná-los.

journal.window.transcripts.consent.trash.copy.eraselead.this.erases.each.segment.s.own = isto apaga, de cada segmento:

journal.window.transcripts.consent.trash.copy.erasenow.erase.now = apagar agora

journal.window.transcripts.consent.trash.copy.erasereach.they.leave.your.journal.now.and = eles saem do seu diário agora e não podem ser recuperados.

journal.window.transcripts.consent.trash.copy.erasestays.activities.made.from.them.drop.them = as atividades criadas a partir deles os descartam agora, e os textos gerados dos dias e semanas deles saem da busca. depois o seu diário os escreve de novo com o que restou, usando o pensamento que você escolheu.

journal.window.transcripts.consent.trash.copy.found.detected.entities.drop.it.too.and = as entidades detectadas também o descartam, e quaisquer amostras de voz dele saem das suas vozes conhecidas. as entidades de que você cuida permanecem, e o que o seu diário escreveu sobre elas ainda pode mencioná-lo.

journal.window.transcripts.consent.trash.copy.found.detected.entities.drop.it.too.and.variant2 = as entidades detectadas também o descartam, e quaisquer amostras de voz dele saem das suas vozes conhecidas. as entidades de que você cuida não são apagadas, e o que o seu diário escreveu sobre elas ainda pode mencioná-lo.

journal.window.transcripts.consent.trash.copy.lead.this.erases.the.segment.s.own = isto apaga, do próprio segmento:

journal.window.transcripts.consent.trash.copy.lead.this.moves.the.segment.s.own = isto move, do próprio segmento:

journal.window.transcripts.consent.trash.copy.location.location = localização

journal.window.transcripts.consent.trash.copy.many.the.files.its.import.kept.stay = os arquivos que a importação guardou permanecem no seu diário, porque outros segmentos ainda vêm deles. para removê-los, exclua a importação.

journal.window.transcripts.consent.trash.copy.manyone.other.segment.from.those.imports.in = 1 outro segmento dessas importações que está na lixeira também é apagado.

journal.window.transcripts.consent.trash.copy.messages.message = mensagem

journal.window.transcripts.consent.trash.copy.messages.messages = mensagens

journal.window.transcripts.consent.trash.copy.move.if.it.s.the.last.segment = se for o último segmento da importação dele, a importação e qualquer arquivo que ela tenha guardado vão para a lixeira junto.

journal.window.transcripts.consent.trash.copy.move.if.these.include.the.last.segments = se entre eles estiverem os últimos segmentos de uma importação, a importação e qualquer arquivo que ela tenha guardado vão para a lixeira junto.

journal.window.transcripts.consent.trash.copy.movefound.detected.entities.drop.them.too.and = as entidades detectadas também os descartam, e quaisquer amostras de voz deles saem das suas vozes conhecidas. as entidades de que você cuida permanecem, e o que o seu diário escreveu sobre elas ainda pode mencioná-los.

journal.window.transcripts.consent.trash.copy.movelead.this.moves.each.segment.s.own = isto move, de cada segmento:

journal.window.transcripts.consent.trash.copy.movereach.they.leave.your.journal.now.and = eles saem do seu diário agora e ficam na lixeira; depois são apagados. você pode recuperar cada um até lá.

journal.window.transcripts.consent.trash.copy.movestays.activities.made.from.them.drop.them = as atividades criadas a partir deles os descartam agora, e os textos gerados dos dias e semanas deles saem da busca. depois o seu diário os escreve de novo com o que restou, usando o pensamento que você escolheu.

journal.window.transcripts.consent.trash.copy.movetotrash.move.to.trash = mover para a lixeira

journal.window.transcripts.consent.trash.copy.none.it.s.the.last.segment.from = é o último segmento da importação dele, por isso a linha dela no seu histórico de importações é apagada junto.

journal.window.transcripts.consent.trash.copy.none.it.s.the.last.segment.from.variant2 = é o último segmento da importação dele, por isso a linha dela no seu histórico de importações vai para a lixeira junto.

journal.window.transcripts.consent.trash.copy.one.it.s.the.last.segment.from = é o último segmento da importação dele, por isso o arquivo que ela guardou e a linha dela no seu histórico de importações são apagados junto.

journal.window.transcripts.consent.trash.copy.one.it.s.the.last.segment.from.variant2 = é o último segmento da importação dele, por isso o arquivo que ela guardou e a linha dela no seu histórico de importações vão para a lixeira junto.

journal.window.transcripts.consent.trash.copy.one.the.file.import.kept.stays.in = o arquivo que 1 importação guardou permanece no seu diário, porque outros segmentos ainda vêm dele. para removê-lo, exclua a importação na tela de importações.

journal.window.transcripts.consent.trash.copy.one.the.file.it.came.from.stays = o arquivo de onde ele veio permanece no seu diário, porque outros segmentos ainda vêm dele. para removê-lo, exclua a importação.

journal.window.transcripts.consent.trash.copy.one.the.import.s.other.segment.in = o outro segmento da importação que está na lixeira é apagado junto.

journal.window.transcripts.consent.trash.copy.one.this.includes.the.last.of.the = isto inclui os últimos segmentos de 1 importação, por isso o arquivo que ela guardou e a linha dela no seu histórico de importações também são apagados.

journal.window.transcripts.consent.trash.copy.one.this.includes.the.last.of.the.variant2 = isto inclui os últimos segmentos de 1 importação, por isso o arquivo que ela guardou e a linha dela no seu histórico de importações também vão para a lixeira.

journal.window.transcripts.consent.trash.copy.onenone.this.includes.the.last.of.the = isto inclui os últimos segmentos de 1 importação, por isso a linha dela no seu histórico de importações também é apagada.

journal.window.transcripts.consent.trash.copy.onenone.this.includes.the.last.of.the.variant2 = isto inclui os últimos segmentos de 1 importação, por isso a linha dela no seu histórico de importações também vai para a lixeira.

journal.window.transcripts.consent.trash.copy.oneone.other.segment.from.that.import.in = 1 outro segmento dessa importação que está na lixeira também é apagado.

journal.window.transcripts.consent.trash.copy.openimport.open.the.import = abrir a importação

journal.window.transcripts.consent.trash.copy.photo.photo = foto

journal.window.transcripts.consent.trash.copy.reach.it.leaves.your.journal.now.and = ele sai do seu diário agora e não pode ser recuperado.

journal.window.transcripts.consent.trash.copy.reach.it.leaves.your.journal.now.and.variant2 = ele sai do seu diário agora e fica na lixeira; depois é apagado. você pode recuperá-lo até lá.

journal.window.transcripts.consent.trash.copy.screen.screen.frames = imagens da tela

journal.window.transcripts.consent.trash.copy.screenshot.screenshot = captura de tela

journal.window.transcripts.consent.trash.copy.stays.activities.made.from.it.drop.it = as atividades criadas a partir dele o descartam agora, e os textos gerados do dia e da semana dele saem da busca. depois o seu diário os escreve de novo com o que restou, usando o pensamento que você escolheu.

journal.window.transcripts.consent.trash.copy.title.delete.segment = excluir segmento?

journal.window.transcripts.consent.trash.copy.title.erase.this.segment.now = apagar este segmento agora?

journal.window.transcripts.consent.trash.copy.transcript.transcript = transcrição

journal.window.transcripts.consent.trash.copy.unknown.any.file.its.import.kept.stays = qualquer arquivo que a importação dele tenha guardado permanece no seu diário, porque outros segmentos ainda vêm dele. para removê-lo, exclua a importação.

journal.window.transcripts.consent.trash.copy.unknown.it.s.the.last.segment.from = é o último segmento da importação dele, por isso qualquer arquivo que ela tenha guardado e a linha dela no seu histórico de importações são apagados junto.

journal.window.transcripts.consent.trash.copy.unknown.it.s.the.last.segment.from.variant2 = é o último segmento da importação dele, por isso qualquer arquivo que ela tenha guardado e a linha dela no seu histórico de importações vão para a lixeira junto.

journal.window.transcripts.consent.trash.import.erase.files.count = { $retained_files_quantity ->
    [one] é o último segmento da importação dele, por isso o { $retained_files } arquivo que ela guardou e a linha dela no seu histórico de importações são apagados junto.
    [many] é o último segmento da importação dele, por isso os { $retained_files } de arquivos que ela guardou e a linha dela no seu histórico de importações são apagados junto.
   *[other] é o último segmento da importação dele, por isso os { $retained_files } arquivos que ela guardou e a linha dela no seu histórico de importações são apagados junto.
}

journal.window.transcripts.consent.trash.import.erase.named = é o último segmento de { $import_name }, por isso esse arquivo e a linha dele no seu histórico de importações são apagados junto.

journal.window.transcripts.consent.trash.import.move.files.count = { $retained_files_quantity ->
    [one] é o último segmento da importação dele, por isso o { $retained_files } arquivo que ela guardou e a linha dela no seu histórico de importações vão para a lixeira junto.
    [many] é o último segmento da importação dele, por isso os { $retained_files } de arquivos que ela guardou e a linha dela no seu histórico de importações vão para a lixeira junto.
   *[other] é o último segmento da importação dele, por isso os { $retained_files } arquivos que ela guardou e a linha dela no seu histórico de importações vão para a lixeira junto.
}

journal.window.transcripts.consent.trash.import.move.named = é o último segmento de { $import_name }, por isso esse arquivo e a linha dele no seu histórico de importações vão para a lixeira junto.

journal.window.transcripts.consent.trash.import.pending.count = { $waiting_segments_quantity ->
    [one] o { $waiting_segments } outro segmento da importação que está na lixeira é apagado junto.
    [many] os { $waiting_segments } de outros segmentos da importação que estão na lixeira são apagados junto.
   *[other] os { $waiting_segments } outros segmentos da importação que estão na lixeira são apagados junto.
}

journal.window.transcripts.consent.trash.import.set.erase.named = isto inclui os últimos segmentos de { $import_name }, por isso esse arquivo e a linha dele no seu histórico de importações também são apagados.

journal.window.transcripts.consent.trash.import.set.move.named = isto inclui os últimos segmentos de { $import_name }, por isso esse arquivo e a linha dele no seu histórico de importações também vão para a lixeira.

journal.window.transcripts.consent.trash.import.set.pending.count = { $waiting_segments_quantity ->
    [one] { $waiting_segments } outro segmento dessa importação que está na lixeira também é apagado.
    [many] { $waiting_segments } de outros segmentos dessa importação que estão na lixeira também são apagados.
   *[other] { $waiting_segments } outros segmentos dessa importação que estão na lixeira também são apagados.
}

journal.window.transcripts.consent.trash.import.stay.named = { $import_name }, o arquivo de onde ele veio, permanece no seu diário, porque outros segmentos ainda vêm dele. para removê-lo, exclua a importação.

journal.window.transcripts.consent.trash.imports.set.erase.count = { $imports_quantity ->
    [one] isto inclui os últimos segmentos de { $imports } importação, por isso os arquivos que ela guardou e a linha dela no seu histórico de importações também são apagados.
    [many] isto inclui os últimos segmentos de { $imports } de importações, por isso os arquivos que elas guardaram e as linhas delas no seu histórico de importações também são apagados.
   *[other] isto inclui os últimos segmentos de { $imports } importações, por isso os arquivos que elas guardaram e as linhas delas no seu histórico de importações também são apagados.
}

journal.window.transcripts.consent.trash.imports.set.erase.without.files.count = { $imports_quantity ->
    [one] isto inclui os últimos segmentos de { $imports } importação, por isso a linha dela no seu histórico de importações também é apagada.
    [many] isto inclui os últimos segmentos de { $imports } de importações, por isso as linhas delas no seu histórico de importações também são apagadas.
   *[other] isto inclui os últimos segmentos de { $imports } importações, por isso as linhas delas no seu histórico de importações também são apagadas.
}

journal.window.transcripts.consent.trash.imports.set.move.count = { $imports_quantity ->
    [one] isto inclui os últimos segmentos de { $imports } importação, por isso os arquivos que ela guardou e a linha dela no seu histórico de importações também vão para a lixeira.
    [many] isto inclui os últimos segmentos de { $imports } de importações, por isso os arquivos que elas guardaram e as linhas delas no seu histórico de importações também vão para a lixeira.
   *[other] isto inclui os últimos segmentos de { $imports } importações, por isso os arquivos que elas guardaram e as linhas delas no seu histórico de importações também vão para a lixeira.
}

journal.window.transcripts.consent.trash.imports.set.move.without.files.count = { $imports_quantity ->
    [one] isto inclui os últimos segmentos de { $imports } importação, por isso a linha dela no seu histórico de importações também vai para a lixeira.
    [many] isto inclui os últimos segmentos de { $imports } de importações, por isso as linhas delas no seu histórico de importações também vão para a lixeira.
   *[other] isto inclui os últimos segmentos de { $imports } importações, por isso as linhas delas no seu histórico de importações também vão para a lixeira.
}

journal.window.transcripts.consent.trash.imports.set.pending.count = { $waiting_segments_quantity ->
    [one] { $waiting_segments } outro segmento dessas importações que está na lixeira também é apagado.
    [many] { $waiting_segments } de outros segmentos dessas importações que estão na lixeira também são apagados.
   *[other] { $waiting_segments } outros segmentos dessas importações que estão na lixeira também são apagados.
}

journal.window.transcripts.consent.trash.imports.stay.count = { $imports_quantity ->
    [one] os arquivos que { $imports } importação guardou permanecem no seu diário, porque outros segmentos ainda vêm dela. para removê-los, exclua a importação na tela de importações.
    [many] os arquivos que { $imports } de importações guardaram permanecem no seu diário, porque outros segmentos ainda vêm delas. para remover um deles, exclua a importação dele na tela de importações.
   *[other] os arquivos que { $imports } importações guardaram permanecem no seu diário, porque outros segmentos ainda vêm delas. para remover um deles, exclua a importação dele na tela de importações.
}

journal.window.transcripts.consent.trash.imports.stay.named = { $import_name } permanece no seu diário, porque outros segmentos ainda vêm dele. para removê-lo, exclua a importação dele na tela de importações.

journal.window.transcripts.consent.trash.media.size = tamanho atual da mídia bruta: { $media_size }

journal.window.transcripts.consent.trash.photo.library.stays = nada muda na sua biblioteca de fotos. fotos excluídas não voltam numa sincronização posterior.

journal.window.transcripts.consent.trash.selection.erase.title = { $segments_quantity ->
    [one] apagar { $segments } segmento agora?
    [many] apagar { $segments } de segmentos agora?
   *[other] apagar { $segments } segmentos agora?
}

journal.window.transcripts.consent.trash.selection.more = { $segments_quantity ->
    [one] e mais { $segments }
    [many] e mais { $segments }
   *[other] e mais { $segments }
}

journal.window.transcripts.consent.trash.selection.move.title = { $segments_quantity ->
    [one] excluir { $segments } segmento?
    [many] excluir { $segments } de segmentos?
   *[other] excluir { $segments } segmentos?
}

journal.window.transcripts.conversation.reason.insufficient.evidence = o arquivo de onde ela veio não mostra se ela foi falada ou escrita.

journal.window.transcripts.conversation.reason.origin.unknown = o seu diário não sabe dizer de qual arquivo ela veio.

journal.window.transcripts.conversation.reason.original.missing = o arquivo de onde ela veio não está no seu diário.

journal.window.transcripts.conversation.unresolved = o seu diário não sabe dizer se esta conversa foi falada ou escrita.

journal.window.transcripts.conversation.why = por quê

journal.window.transcripts.damaged.body.kept = { $valid_quantity ->
    [one] o seu diário manteve { $valid } linha válida. { $damaged_quantity ->
        [one] a linha danificada não foi carregada.
        [many] as linhas danificadas não foram carregadas.
       *[other] as linhas danificadas não foram carregadas.
    }
    [many] o seu diário manteve { $valid } de linhas válidas. { $damaged_quantity ->
        [one] a linha danificada não foi carregada.
        [many] as linhas danificadas não foram carregadas.
       *[other] as linhas danificadas não foram carregadas.
    }
   *[other] o seu diário manteve { $valid } linhas válidas. { $damaged_quantity ->
        [one] a linha danificada não foi carregada.
        [many] as linhas danificadas não foram carregadas.
       *[other] as linhas danificadas não foram carregadas.
    }
}

journal.window.transcripts.damaged.body.kept.tail = { $valid_quantity ->
    [one] o seu diário manteve { $valid } linha válida. { $damaged_quantity ->
        [one] a linha danificada no final não foi carregada.
        [many] as linhas danificadas no final não foram carregadas.
       *[other] as linhas danificadas no final não foram carregadas.
    }
    [many] o seu diário manteve { $valid } de linhas válidas. { $damaged_quantity ->
        [one] a linha danificada no final não foi carregada.
        [many] as linhas danificadas no final não foram carregadas.
       *[other] as linhas danificadas no final não foram carregadas.
    }
   *[other] o seu diário manteve { $valid } linhas válidas. { $damaged_quantity ->
        [one] a linha danificada no final não foi carregada.
        [many] as linhas danificadas no final não foram carregadas.
       *[other] as linhas danificadas no final não foram carregadas.
    }
}

journal.window.transcripts.damaged.body.none = { $damaged_quantity ->
    [one] a linha danificada não foi carregada.
    [many] as linhas danificadas não foram carregadas.
   *[other] as linhas danificadas não foram carregadas.
}

journal.window.transcripts.damaged.body.none.tail = { $damaged_quantity ->
    [one] a linha danificada no final não foi carregada.
    [many] as linhas danificadas no final não foram carregadas.
   *[other] as linhas danificadas no final não foram carregadas.
}

journal.window.transcripts.damaged.details.row = { $damaged_quantity ->
    [one] { $file } · { $damaged } danificada · { $valid_quantity ->
        [one] { $valid } válida mantida
        [many] { $valid } de válidas mantidas
       *[other] { $valid } válidas mantidas
    }
    [many] { $file } · { $damaged } de danificadas · { $valid_quantity ->
        [one] { $valid } válida mantida
        [many] { $valid } de válidas mantidas
       *[other] { $valid } válidas mantidas
    }
   *[other] { $file } · { $damaged } danificadas · { $valid_quantity ->
        [one] { $valid } válida mantida
        [many] { $valid } de válidas mantidas
       *[other] { $valid } válidas mantidas
    }
}

journal.window.transcripts.damaged.details.row.tail = { $damaged_quantity ->
    [one] { $file } · { $damaged } danificada no final · { $valid_quantity ->
        [one] { $valid } válida mantida
        [many] { $valid } de válidas mantidas
       *[other] { $valid } válidas mantidas
    }
    [many] { $file } · { $damaged } de danificadas no final · { $valid_quantity ->
        [one] { $valid } válida mantida
        [many] { $valid } de válidas mantidas
       *[other] { $valid } válidas mantidas
    }
   *[other] { $file } · { $damaged } danificadas no final · { $valid_quantity ->
        [one] { $valid } válida mantida
        [many] { $valid } de válidas mantidas
       *[other] { $valid } válidas mantidas
    }
}

journal.window.transcripts.damaged.details.trigger = detalhes técnicos

journal.window.transcripts.damaged.headline = { $damaged_quantity ->
    [one] não foi possível ler { $damaged } linha danificada
    [many] não foi possível ler { $damaged } de linhas danificadas
   *[other] não foi possível ler { $damaged } linhas danificadas
}

journal.window.transcripts.damaged.set.aside.action = { $damaged_quantity ->
    [one] separar a linha danificada
    [many] separar as linhas danificadas
   *[other] separar as linhas danificadas
}

journal.window.transcripts.damaged.set.aside.busy = separando…

journal.window.transcripts.damaged.set.aside.confirm.action = separar

journal.window.transcripts.damaged.set.aside.confirm.body = { $damaged_quantity ->
    [one] o seu diário vai mover a linha danificada para um arquivo à parte na mesma pasta e manter todas as linhas válidas. nada é excluído.
    [many] o seu diário vai mover as linhas danificadas para um arquivo à parte na mesma pasta e manter todas as linhas válidas. nada é excluído.
   *[other] o seu diário vai mover as linhas danificadas para um arquivo à parte na mesma pasta e manter todas as linhas válidas. nada é excluído.
}

journal.window.transcripts.damaged.set.aside.confirm.title = { $damaged_quantity ->
    [one] separar { $damaged } linha danificada?
    [many] separar { $damaged } de linhas danificadas?
   *[other] separar { $damaged } linhas danificadas?
}

journal.window.transcripts.damaged.set.aside.failed = não foi possível separar. tente novamente.

journal.window.transcripts.date.last.weekday = { $weekday }{ $slot1 }anterior

journal.window.transcripts.date.narrow.friday = S

journal.window.transcripts.date.narrow.monday = S

journal.window.transcripts.date.narrow.saturday = S

journal.window.transcripts.date.narrow.sunday = D

journal.window.transcripts.date.narrow.thursday = Q

journal.window.transcripts.date.narrow.tuesday = T

journal.window.transcripts.date.narrow.wednesday = Q

journal.window.transcripts.date.next.week = próxima semana

journal.window.transcripts.date.previous.week = semana anterior

journal.window.transcripts.date.today = hoje

journal.window.transcripts.date.today.narrow = H

journal.window.transcripts.date.years = Anos

journal.window.transcripts.date.yesterday = ontem

journal.window.transcripts.day.latest = mais recente: { $device } às { $time }

journal.window.transcripts.day.load.error.status = falha nos dados do dia:{ $slot1 }{ $status }

journal.window.transcripts.day.load.retry = Tentar novamente

journal.window.transcripts.desktop.active = computador em uso

journal.window.transcripts.desktop.idle = computador inativo

journal.window.transcripts.desktop.locked = computador bloqueado

journal.window.transcripts.desktop.terminal = terminal

journal.window.transcripts.desktop.unavailable = não foi possível ler parte da atividade da área de trabalho

journal.window.transcripts.disclosure.label.recent.raw.signal.rows = linhas recentes de sinais brutos

journal.window.transcripts.entries.quantity = { $items_quantity ->
    [one] entradas da transcrição, { $items } item
    [many] entradas da transcrição, { $items } de itens
   *[other] entradas da transcrição, { $items } itens
}

journal.window.transcripts.entries.show.remaining = { $remaining_quantity ->
    [one] mostrar o resto deste bloco (mais { $remaining }) →
    [many] mostrar o resto deste bloco (mais { $remaining }) →
   *[other] mostrar o resto deste bloco (mais { $remaining }) →
}

journal.window.transcripts.entries.shown = { $shown_quantity ->
    [one] entradas da transcrição, { $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    } mostrada
    [many] entradas da transcrição, { $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    } mostradas
   *[other] entradas da transcrição, { $shown } de { $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    } mostradas
}

journal.window.transcripts.entry.play.from.time = reproduzir a partir de { $time }

journal.window.transcripts.entry.possible.name = (possível nome: { $entity_name })

journal.window.transcripts.field.label.segments.in.this.range = segmentos neste intervalo

journal.window.transcripts.folder.activity.heading = atividade na pasta

journal.window.transcripts.folder.delete.part = atividade na pasta

journal.window.transcripts.folder.delete.reassurance = nada muda na sua pasta.

journal.window.transcripts.folder.details.only = apenas detalhes

journal.window.transcripts.folder.origin = de { $domain }

journal.window.transcripts.folder.rail.label = pasta

journal.window.transcripts.folder.revision = revisão

journal.window.transcripts.folder.summary.all.content = { $count } arquivos · todos com conteúdo

journal.window.transcripts.folder.summary.all.details = { $count } arquivos · apenas detalhes

journal.window.transcripts.folder.summary.mixed = { $count } arquivos · { $content } com conteúdo · { $details } apenas com detalhes

journal.window.transcripts.folder.summary.one.content = 1 arquivo · com conteúdo

journal.window.transcripts.folder.summary.one.details = 1 arquivo · apenas detalhes

journal.window.transcripts.folder.verb.added = adicionado

journal.window.transcripts.folder.verb.edited = editado

journal.window.transcripts.folder.verb.removed = removido

journal.window.transcripts.folder.verb.renamed = renomeado

journal.window.transcripts.folder.verb.revised = revisado

journal.window.transcripts.glow.audio.clip.at = clipe de voz · { $time }

journal.window.transcripts.glow.audio.expired = o áudio original não está disponível

journal.window.transcripts.glow.delete.erase.learning.note.both = apagar este glow também remove o que ele ensinou ao seu diário sobre a sua voz e o seu rosto.

journal.window.transcripts.glow.delete.erase.learning.note.face = apagar este glow também remove o que ele ensinou ao seu diário sobre o seu rosto.

journal.window.transcripts.glow.delete.erase.learning.note.voice = apagar este glow também remove o que ele ensinou ao seu diário sobre a sua voz.

journal.window.transcripts.glow.delete.erase.title = apagar este glow agora

journal.window.transcripts.glow.delete.learning.note.both = mover este glow para a lixeira também remove o que ele ensinou ao seu diário sobre a sua voz e o seu rosto. restaurá-lo traz tudo de volta.

journal.window.transcripts.glow.delete.learning.note.face = mover este glow para a lixeira também remove o que ele ensinou ao seu diário sobre o seu rosto. restaurá-lo traz tudo de volta.

journal.window.transcripts.glow.delete.learning.note.voice = mover este glow para a lixeira também remove o que ele ensinou ao seu diário sobre a sua voz. restaurá-lo traz tudo de volta.

journal.window.transcripts.glow.delete.part.frames = quadros da câmera

journal.window.transcripts.glow.delete.part.tapped = notas por toque

journal.window.transcripts.glow.delete.part.typed = palavras digitadas

journal.window.transcripts.glow.delete.title = excluir glow

journal.window.transcripts.glow.frame.empty = nenhum detalhe descrito neste quadro

journal.window.transcripts.glow.frame.failed = não foi possível descrever este quadro da câmera

journal.window.transcripts.glow.frame.front = câmera frontal

journal.window.transcripts.glow.frame.group = { $frames_quantity ->
    [one] { $lens } · { $frames } quadro
    [many] { $lens } · { $frames } de quadros
   *[other] { $lens } · { $frames } quadros
}

journal.window.transcripts.glow.frame.group.both = { $frames_quantity ->
    [one] câmeras frontal e traseira · { $frames } quadro
    [many] câmeras frontal e traseira · { $frames } de quadros
   *[other] câmeras frontal e traseira · { $frames } quadros
}

journal.window.transcripts.glow.frame.pending = quadro da câmera ainda não descrito

journal.window.transcripts.glow.frame.rear = câmera traseira

journal.window.transcripts.glow.frame.viewer.label = visualizador de quadros da câmera

journal.window.transcripts.glow.frames.expired = { $frames_quantity ->
    [one] o quadro original da câmera não está disponível
    [many] os quadros originais da câmera não estão disponíveis
   *[other] os quadros originais da câmera não estão disponíveis
}

journal.window.transcripts.glow.heading = glow · { $device }

journal.window.transcripts.glow.label = glow

journal.window.transcripts.glow.speaker.you = você

journal.window.transcripts.glow.tab.frames = quadros da câmera

journal.window.transcripts.glow.tapped.label = por toque

journal.window.transcripts.glow.typed.label = digitado

journal.window.transcripts.glow.voice.empty = nenhuma fala encontrada neste clipe

journal.window.transcripts.glow.voice.failed = não foi possível transcrever este clipe

journal.window.transcripts.glow.voice.pending = clipe de voz ainda não transcrito

journal.window.transcripts.granola.copy.attendees.attendees = participantes

journal.window.transcripts.granola.copy.calendar.calendar.event = evento de calendário

journal.window.transcripts.granola.copy.heading.granola.s.notes.on.this.meeting = notas do { $slot1 } sobre esta reunião

journal.window.transcripts.granola.copy.notranscript.granola.has.no.transcript.for.this = o { $slot1 } não tem transcrição desta reunião.

journal.window.transcripts.granola.copy.open.open.in.granola = abrir no { $slot1 }

journal.window.transcripts.granola.copy.privatenotes.your.notes = as suas notas

journal.window.transcripts.granola.copy.speakerassistive.as.granola.labelled.the.speaker = como o { $slot1 } identificou quem falou

journal.window.transcripts.granola.copy.summary.summary = resumo

journal.window.transcripts.kind.audio.and.screen = áudio e tela

journal.window.transcripts.kind.audio.plus.screen = áudio + tela

journal.window.transcripts.kind.desktop.activity = atividade da área de trabalho

journal.window.transcripts.kind.location = localização

journal.window.transcripts.kind.pages = páginas

journal.window.transcripts.kind.photos = fotos

journal.window.transcripts.legend.failed = não foi possível processar

journal.window.transcripts.link.label.open.full.body.day = abrir o dia completo do corpo

journal.window.transcripts.link.label.open.in.map = abrir no mapa

journal.window.transcripts.location.only.readings = { $readings_quantity ->
    [one] este segmento guarda apenas localização: { $readings } leitura.
    [many] este segmento guarda apenas localização: { $readings } de leituras.
   *[other] este segmento guarda apenas localização: { $readings } leituras.
}

journal.window.transcripts.location.show.count = { $segments_quantity ->
    [one] mostrar { $segments } segmento de localização
    [many] mostrar { $segments } de segmentos de localização
   *[other] mostrar { $segments } segmentos de localização
}

journal.window.transcripts.media.audio.duration = áudio do segmento ·{ $slot1 }{ $duration }

journal.window.transcripts.media.audio.format.unsupported = Formato não compatível

journal.window.transcripts.media.audio.label = áudio do segmento

journal.window.transcripts.media.frame.count = { $frames_quantity ->
    [one] { $frames } quadro
    [many] { $frames } de quadros
   *[other] { $frames } quadros
}

journal.window.transcripts.media.frames.decoding = { $decoded_quantity ->
    [one] Decodificando quadros-chave { $decoded }/{ $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    } ({ $percent }%)…
    [many] Decodificando quadros-chave { $decoded }/{ $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    } ({ $percent }%)…
   *[other] Decodificando quadros-chave { $decoded }/{ $total_quantity ->
        [one] { $total }
        [many] { $total }
       *[other] { $total }
    } ({ $percent }%)…
}

journal.window.transcripts.media.original.audio = o áudio original deste segmento

journal.window.transcripts.media.original.audio.waiting = o áudio original deste segmento está na lixeira

journal.window.transcripts.media.original.screen = a mídia de tela original deste segmento

journal.window.transcripts.media.original.screen.waiting = a mídia de tela original deste segmento está na lixeira

journal.window.transcripts.media.pending.duration = duração{ $slot1 }{ $value }

journal.window.transcripts.media.pending.raw.media = mídia bruta{ $slot1 }{ $value }

journal.window.transcripts.media.removal.import = a gravação não foi guardada quando você a importou

journal.window.transcripts.media.removal.missing.unrecorded.audio = o áudio original deste segmento está faltando, sem nenhum registro de exclusão.

journal.window.transcripts.media.removal.missing.unrecorded.screen = a mídia de tela original deste segmento está faltando, sem nenhum registro de exclusão.

journal.window.transcripts.media.removal.offload = você excluiu{ $slot1 }{ $what }{ $slot2 }depois que o seu backup fez a cópia

journal.window.transcripts.media.removal.owner = você excluiu{ $slot1 }{ $what }

journal.window.transcripts.media.removal.owner.voice = o seu diário excluiu{ $slot1 }{ $what }{ $slot2 }depois de salvar as suas palavras

journal.window.transcripts.media.removal.policy = você excluiu{ $slot1 }{ $what }{ $slot2 }depois que as suas configurações de retenção fizeram a marcação

journal.window.transcripts.media.removal.unavailable = { $what }{ $slot1 }não está mais no seu diário

journal.window.transcripts.media.screen.activity = atividade da tela

journal.window.transcripts.media.screen.image = imagem da tela

journal.window.transcripts.media.size.audio = áudio{ $slot1 }{ $size }

journal.window.transcripts.media.size.photo = foto{ $slot1 }{ $size }

journal.window.transcripts.media.size.screen = tela{ $slot1 }{ $size }

journal.window.transcripts.media.trash.copy.desc.you.can.recover.it.there.until = você pode recuperá-lo lá até ele ser apagado.

journal.window.transcripts.media.trash.copy.link.open.trash = abrir a lixeira

journal.window.transcripts.media.video.error.code = código{ $slot1 }{ $code }

journal.window.transcripts.message.assistant = Assistente

journal.window.transcripts.message.attached = anexo: { $name }

journal.window.transcripts.message.cc.only = cc { $cc }

journal.window.transcripts.message.forwarded.from = encaminhada de { $author }

journal.window.transcripts.message.forwarded.heading = mensagem encaminhada

journal.window.transcripts.message.open.document = abrir o documento

journal.window.transcripts.message.possible.quote = possível citação

journal.window.transcripts.message.reply.to = em resposta a { $author } · { $date }

journal.window.transcripts.message.reply.to.undated = em resposta a { $author }

journal.window.transcripts.message.show.from.start = mostrar desde o início

journal.window.transcripts.message.to = para { $recipients }

journal.window.transcripts.message.to.cc = para { $recipients } · cc { $cc }

journal.window.transcripts.message.to.everyone = para todos

journal.window.transcripts.message.to.only = apenas para { $recipient }

journal.window.transcripts.message.truncated = o resto desta mensagem não foi guardado.

journal.window.transcripts.message.truncated.chars = { $chars_quantity ->
    [one] o resto desta mensagem não foi guardado ({ $chars } caractere cortado).
    [many] o resto desta mensagem não foi guardado ({ $chars } de caracteres cortados).
   *[other] o resto desta mensagem não foi guardado ({ $chars } caracteres cortados).
}

journal.window.transcripts.message.unknown = Desconhecido

journal.window.transcripts.message.words.before = { $words_quantity ->
    [one] { $words } palavra antes deste trecho
    [many] { $words } de palavras antes deste trecho
   *[other] { $words } palavras antes deste trecho
}

journal.window.transcripts.message.you = você

journal.window.transcripts.moment.nav.label = itens neste horário

journal.window.transcripts.moment.nav.position = { $current } de { $total }

journal.window.transcripts.moment.stack.accessible = { $summary }, { $details }

journal.window.transcripts.moment.stack.items = { $count_quantity ->
    [one] { $count } item
    [many] { $count } de itens
   *[other] { $count } itens
}

journal.window.transcripts.moment.stack.photos = { $count_quantity ->
    [one] { $count } foto
    [many] { $count } de fotos
   *[other] { $count } fotos
}

journal.window.transcripts.moment.stack.screenshots = { $count_quantity ->
    [one] { $count } captura de tela
    [many] { $count } de capturas de tela
   *[other] { $count } capturas de tela
}

journal.window.transcripts.notice.age.days = { $count } d

journal.window.transcripts.notice.age.hours = { $count } h

journal.window.transcripts.notice.age.minutes = { $count } min

journal.window.transcripts.option.label.choose.a.segment = escolha um segmento

journal.window.transcripts.owner.desc.no.observations.were.found.for.this = nenhuma observação foi encontrada para este dia

journal.window.transcripts.owner.desc.now.pick.a.block.in.the = agora escolha um bloco na coluna de detalhes para lê-lo

journal.window.transcripts.owner.desc.pick.part.of.the.day.on = escolha uma parte do dia à esquerda e depois um bloco nos detalhes para lê-lo

journal.window.transcripts.owner.desc.reload.to.try.again = recarregue para tentar novamente.

journal.window.transcripts.owner.desc.something.went.wrong.decoding.the.screen = algo deu errado ao decodificar os dados da tela. tente selecionar o segmento de novo.

journal.window.transcripts.owner.desc.something.went.wrong.loading.the.transcript = algo deu errado ao carregar a transcrição. tente selecionar o segmento de novo ou atualize a página.

journal.window.transcripts.owner.desc.this.segment.has.no.audio.content = este segmento não tem conteúdo de áudio

journal.window.transcripts.owner.desc.this.segment.has.no.imported.mentra = este segmento não tem telemetria { $slot1 } importada

journal.window.transcripts.owner.desc.this.segment.has.no.page.content = este segmento não tem conteúdo de página

journal.window.transcripts.owner.desc.this.segment.has.no.photos = este segmento não tem fotos

journal.window.transcripts.owner.desc.this.segment.has.no.screen.observations = este segmento não tem observações de tela

journal.window.transcripts.owner.desc.this.segment.has.no.transcript.content = este segmento não tem conteúdo de transcrição

journal.window.transcripts.owner.desc.try.again.in.a.moment = tente novamente daqui a pouco

journal.window.transcripts.owner.heading.couldn.t.load.body.context = não foi possível carregar os dados do corpo relacionados

journal.window.transcripts.owner.heading.couldn.t.load.screen.entries = não foi possível carregar as entradas de tela

journal.window.transcripts.owner.heading.couldn.t.load.this.segment = não foi possível carregar este segmento

journal.window.transcripts.owner.heading.no.audio.entries = nenhuma entrada de áudio

journal.window.transcripts.owner.heading.no.page.entries = nenhuma entrada de página

journal.window.transcripts.owner.heading.no.photos = nenhuma foto

journal.window.transcripts.owner.heading.no.screen.entries = nenhuma entrada de tela

journal.window.transcripts.owner.heading.no.signal.context = nenhum contexto de sinais

journal.window.transcripts.owner.heading.no.transcript.entries = nenhuma entrada de transcrição

journal.window.transcripts.owner.heading.nothing.here = nada aqui

journal.window.transcripts.owner.heading.transcripts.couldn.t.be.loaded = não foi possível carregar as transcrições.

journal.window.transcripts.owner.heading.your.day.at.a.glance = o seu dia em um relance

journal.window.transcripts.owner.status.or.action.couldn.t.copy.stream.id = não foi possível copiar o id do fluxo

journal.window.transcripts.owner.status.or.action.stream.id.copied = id do fluxo copiado

journal.window.transcripts.photo.copy.captionlabel.your.note = a sua nota

journal.window.transcripts.photo.copy.descriptionlabel.generated.description = descrição gerada

journal.window.transcripts.photo.copy.label.photo = foto

journal.window.transcripts.photo.copy.noprocessing.thinking.isn.t.set.up.yet = o pensamento ainda não está configurado, por isso esta foto não foi descrita.

journal.window.transcripts.photo.copy.noprocessingaction.set.up.thinking = configurar o pensamento

journal.window.transcripts.photo.copy.pending = esta foto ainda não foi descrita. as fotos de hoje vêm primeiro, depois as anteriores.

journal.window.transcripts.photo.copy.unavailable.this.photo.couldn.t.be.described = não foi possível descrever esta foto. a foto permanece no seu diário.

journal.window.transcripts.photo.copy.uploadfallback.no.date.in.photo.placed.at = sem data na foto · colocada no horário da importação

journal.window.transcripts.photo.copy.viewerlabel.photo.viewer = visualizador de fotos

journal.window.transcripts.raw.json.summary = { $json_label } bruto, { $summary }

journal.window.transcripts.response.detail.day.not.found = Dia não encontrado

journal.window.transcripts.response.detail.day.stream.and.segment.name.one = dia, fluxo e segmento identificam um único segmento

journal.window.transcripts.response.detail.failed.to.create.analysis.marker.detail = Falha ao criar o marcador de análise:{ $slot1 }{ $detail }

journal.window.transcripts.response.detail.failed.to.start.analysis.detail = Falha ao iniciar a análise:{ $slot1 }{ $detail }

journal.window.transcripts.response.detail.file.not.found = Arquivo não encontrado

journal.window.transcripts.response.detail.invalid.day.format = Formato de dia inválido

journal.window.transcripts.response.detail.invalid.delete.body = Corpo de exclusão inválido

journal.window.transcripts.response.detail.invalid.month.format = Formato de mês inválido

journal.window.transcripts.response.detail.invalid.segment.in.the.set = Segmento inválido no conjunto

journal.window.transcripts.response.detail.invalid.segment.key.format = Formato de chave de segmento inválido

journal.window.transcripts.response.detail.invalid.segment.path = Caminho de segmento inválido

journal.window.transcripts.response.detail.invalid.stream.format = Formato de fluxo inválido

journal.window.transcripts.response.detail.invalid.stretch.body = Corpo de período inválido

journal.window.transcripts.response.detail.modality.must.be.audio.screen.or = modality precisa ser { $slot1 }

journal.window.transcripts.response.detail.raw.media.is.no.longer.available = A mídia bruta não está mais disponível

journal.window.transcripts.response.detail.saying.who.said.a.line.needs = só o titular pode indicar quem disse uma fala

journal.window.transcripts.response.detail.segment.directory.not.found = Diretório do segmento não encontrado

journal.window.transcripts.response.detail.segment.modality.is.already.analyzed = A modalidade do segmento já foi analisada

journal.window.transcripts.response.detail.segment.not.found = Segmento não encontrado

journal.window.transcripts.response.detail.source.and.sentence.id.name.the = source e { $slot1 } identificam a fala

journal.window.transcripts.response.detail.speaker.is.kind.owner.kind.person = speaker é { $slot1 }, { $slot2 } ou { $slot3 }

journal.window.transcripts.response.detail.the.delete.task.stopped = a tarefa de exclusão parou

journal.window.transcripts.response.detail.the.preview.task.stopped = a tarefa de prévia parou

journal.window.transcripts.response.detail.the.stretch.holds.no.segment = o período não tem nenhum segmento

journal.window.transcripts.response.detail.the.stretch.task.stopped = a tarefa do período parou

journal.window.transcripts.response.detail.unregistered.media.extension = Extensão de mídia não registrada

journal.window.transcripts.response.detail.workout.not.found = Treino não encontrado

journal.window.transcripts.response.error.analysis.couldn.t.run.because.the = não foi possível executar a análise porque a mídia bruta não está mais disponível.

journal.window.transcripts.response.error.choose.days.or.less = escolha 31 dias ou menos.

journal.window.transcripts.response.error.nothing.from.that.time.could.go = não foi possível mover nada daquele período para a lixeira.

journal.window.transcripts.response.error.one.of.those.values.couldn.t = não foi possível usar um desses valores.

journal.window.transcripts.response.error.only.you.can.say.who.said = só você pode dizer quem disse uma fala.

journal.window.transcripts.response.error.reason.nothing.was.deleted = { $reason }. nada foi excluído.

journal.window.transcripts.response.error.that.action.isn.t.available.in = essa ação não está disponível no estado atual.

journal.window.transcripts.response.error.that.day.couldn.t.be.used = não foi possível usar esse dia.

journal.window.transcripts.response.error.that.delete.couldn.t.be.read = não foi possível ler essa exclusão, por isso nada foi excluído.

journal.window.transcripts.response.error.that.file.couldn.t.be.read = não foi possível ler esse arquivo.

journal.window.transcripts.response.error.that.file.isn.t.available = esse arquivo não está disponível.

journal.window.transcripts.response.error.that.month.couldn.t.be.used = não foi possível usar esse mês.

journal.window.transcripts.response.error.that.path.couldn.t.be.used = não foi possível usar esse caminho.

journal.window.transcripts.response.error.that.request.didn.t.finish = essa solicitação não terminou.

journal.window.transcripts.response.error.that.segment.or.stream.couldn.t = não foi possível usar esse segmento ou fluxo.

journal.window.transcripts.response.error.that.stretch.couldn.t.be.read = não foi possível ler esse período, por isso nada foi excluído.

journal.window.transcripts.response.error.that.workout.isn.t.in.your = esse treino não está no seu diário.

journal.window.transcripts.response.error.the.end.has.to.be.after = o fim precisa ser depois do início.

journal.window.transcripts.response.error.who.said.that.line.couldn.t = não foi possível salvar quem disse essa fala.

journal.window.transcripts.response.error.your.journal.couldn.t.finish.that = seu diário não conseguiu concluir essa exclusão. recarregue para verificar.

journal.window.transcripts.response.error.your.journal.couldn.t.move.that = seu diário não conseguiu mover isso para a lixeira, por isso nada foi excluído.

journal.window.transcripts.response.error.your.journal.couldn.t.move.that.variant2 = o seu diário não conseguiu mover isso para a lixeira.

journal.window.transcripts.response.error.your.journal.couldn.t.read.what = o seu diário não conseguiu ler o que essa exclusão levaria.

journal.window.transcripts.response.set.member.failed = seu diário não conseguiu movê-lo para a lixeira.

journal.window.transcripts.response.set.member.held = { $reason }.

journal.window.transcripts.response.set.member.missing = esse segmento não está no seu diário.

journal.window.transcripts.screenshot.copy.j1.screenshot = captura de tela

journal.window.transcripts.screenshot.copy.j3.the.text.in.this.screenshot.isn = o texto desta captura de tela ainda não está disponível na busca. as capturas de tela de hoje vêm primeiro, depois as anteriores.

journal.window.transcripts.screenshot.copy.j4.screenshots = capturas de tela

journal.window.transcripts.screenshot.copy.j5.screenshot = captura de tela

journal.window.transcripts.screenshot.copy.j6.action.set.up.thinking = configurar o pensamento

journal.window.transcripts.screenshot.copy.j6.thinking.isn.t.set.up.yet = o pensamento ainda não está configurado, por isso o texto desta captura de tela não pode entrar na busca.

journal.window.transcripts.screenshot.copy.j7.the.text.in.this.screenshot.couldn = não foi possível deixar o texto desta captura de tela disponível na busca. a captura de tela permanece no seu diário.

journal.window.transcripts.section.heading.body.context = dados do corpo relacionados

journal.window.transcripts.section.heading.location = localização

journal.window.transcripts.section.heading.transcripts = transcrições

journal.window.transcripts.segment.range.entries = { $entries_quantity ->
    [one] { $range } · { $entries } item
    [many] { $range } · { $entries } de itens
   *[other] { $range } · { $entries } itens
}

journal.window.transcripts.show.everything = tudo

journal.window.transcripts.show.label = mostrar

journal.window.transcripts.show.left.out = { $conversations_quantity ->
    [one] { $conversations } conversa aparece apenas em { $everything_start }tudo{ $everything_end }: o seu diário não sabe dizer se ela foi falada ou escrita.
    [many] { $conversations } de conversas aparecem apenas em { $everything_start }tudo{ $everything_end }: o seu diário não sabe dizer se elas foram faladas ou escritas.
   *[other] { $conversations } conversas aparecem apenas em { $everything_start }tudo{ $everything_end }: o seu diário não sabe dizer se elas foram faladas ou escritas.
}

journal.window.transcripts.show.messages = mensagens

journal.window.transcripts.show.transcripts = transcrições

journal.window.transcripts.signals.calendar.hidden.count = { $quantity ->
    [one] mais { $count } evento de calendário, já sem duplicatas, oculto nesta visualização compacta
    [many] mais { $count } de eventos de calendário, já sem duplicatas, ocultos nesta visualização compacta
   *[other] mais { $count } eventos de calendário, já sem duplicatas, ocultos nesta visualização compacta
}

journal.window.transcripts.signals.calendar.repeated = { $visits_quantity ->
    [one] { $range } · visto { $visits }x
    [many] { $range } · visto { $visits }x
   *[other] { $range } · visto { $visits }x
}

journal.window.transcripts.signals.no = não

journal.window.transcripts.signals.row.accuracy = precisão

journal.window.transcripts.signals.row.button = botão

journal.window.transcripts.signals.row.camera = câmera

journal.window.transcripts.signals.row.camera.resolution = resolução da câmera

journal.window.transcripts.signals.row.charging = carregando

journal.window.transcripts.signals.row.latest = mais recente

journal.window.transcripts.signals.row.latitude = latitude

journal.window.transcripts.signals.row.level = nível

journal.window.transcripts.signals.row.longitude = longitude

journal.window.transcripts.signals.row.microphone = microfone

journal.window.transcripts.signals.row.raw.rows = linhas brutas

journal.window.transcripts.signals.row.speaker = alto-falante

journal.window.transcripts.signals.row.unique.events = eventos únicos

journal.window.transcripts.signals.row.updates = atualizações

journal.window.transcripts.signals.row.video.recording = gravação de vídeo

journal.window.transcripts.signals.row.wifi = Wi-Fi

journal.window.transcripts.signals.section.calendar.snapshot = instantâneo do calendário

journal.window.transcripts.signals.section.device.capabilities = recursos do dispositivo

journal.window.transcripts.signals.section.glasses.battery = bateria dos óculos

journal.window.transcripts.signals.section.location = localização

journal.window.transcripts.signals.yes = sim

journal.window.transcripts.social.alt.none = nenhum texto alternativo fornecido

journal.window.transcripts.social.alt.prefix = alt: { $alt }

journal.window.transcripts.social.article.meta.only = só o título e os detalhes do artigo estavam no registro público. o texto completo do artigo não foi fornecido.

journal.window.transcripts.social.article.rich.unsupported = o texto deste artigo está em um formato que o seu diário ainda não consegue ler; só o título e os detalhes foram trazidos.

journal.window.transcripts.social.att.missing = anexo indisponível no servidor da conta

journal.window.transcripts.social.att.pending = anexo ainda chegando

journal.window.transcripts.social.att.unsupported = tipo de anexo não compatível

journal.window.transcripts.social.cw.hide = ocultar

journal.window.transcripts.social.cw.note = nota de conteúdo: { $labels }

journal.window.transcripts.social.cw.show = mostrar

journal.window.transcripts.social.edited = atualizado: { $when }

journal.window.transcripts.social.filter.all = tudo

journal.window.transcripts.social.filter.label = Bluesky e Atmosphere

journal.window.transcripts.social.filter.reactions = reações

journal.window.transcripts.social.filter.writing = apenas textos

journal.window.transcripts.social.kind.article = artigo do Standard.site

journal.window.transcripts.social.kind.like = curtida

journal.window.transcripts.social.kind.post = post do Bluesky

journal.window.transcripts.social.kind.quote = citação do Bluesky

journal.window.transcripts.social.kind.reply = resposta do Bluesky

journal.window.transcripts.social.kind.repost = repost

journal.window.transcripts.social.liked.by = curtido por { $account }

journal.window.transcripts.social.no.text = post sem texto

journal.window.transcripts.social.open.article = abrir o artigo original

journal.window.transcripts.social.open.bluesky = abrir no Bluesky

journal.window.transcripts.social.open.current = abrir o post atual

journal.window.transcripts.social.open.local = ver no seu diário

journal.window.transcripts.social.open.original = abrir o original

journal.window.transcripts.social.open.parent = abrir o post respondido no Bluesky

journal.window.transcripts.social.originally.by = originalmente de { $author }

journal.window.transcripts.social.parent.missing = resposta a um post que não está no seu diário

journal.window.transcripts.social.published.by = publicado por { $account }

journal.window.transcripts.social.removed.upstream = o original depois foi removido da sua conta; o seu diário guardou esta cópia.

journal.window.transcripts.social.reposted.by = repostado por { $account }

journal.window.transcripts.social.row.like = você curtiu um post

journal.window.transcripts.social.row.like.author = você curtiu um post de { $author }

journal.window.transcripts.social.row.repost = você repostou um post

journal.window.transcripts.social.row.repost.author = você repostou um post de { $author }

journal.window.transcripts.social.target.newer = há uma versão mais recente deste post no seu diário; a versão original citada aqui não está disponível.

journal.window.transcripts.social.target.redacted = o post citado não está incluído nesta visualização.

journal.window.transcripts.social.target.unavailable = o post citado não está no seu diário.

journal.window.transcripts.social.thread.heading = thread ({ $count } posts no seu diário)

journal.window.transcripts.social.trash.note = nada muda no Bluesky nem na sua conta. itens removidos não voltam numa sincronização posterior, mesmo depois de apagados.

journal.window.transcripts.social.unliked.upstream = a curtida foi desfeita depois no Bluesky; o seu diário guardou este item.

journal.window.transcripts.social.unreposted.upstream = o repost foi removido depois no Bluesky; o seu diário guardou este item.

journal.window.transcripts.social.written.by = escrito por { $byline }

journal.window.transcripts.speaker.chip.maybe.name = talvez { $speaker_name }?

journal.window.transcripts.speaker.chip.maybe.owner = talvez você?

journal.window.transcripts.speaker.chip.probable.name = provavelmente { $speaker_name }

journal.window.transcripts.speaker.chip.probable.owner = provavelmente você

journal.window.transcripts.speaker.chip.voice.number = voz { $voice_number }

journal.window.transcripts.speaker.copy.action.unavailable = alteração de quem falou indisponível

journal.window.transcripts.speaker.copy.already.correct = já definido

journal.window.transcripts.speaker.copy.assign.label = adicionar quem falou

journal.window.transcripts.speaker.copy.change.label = alterar quem falou

journal.window.transcripts.speaker.copy.confidence.high = confiança alta

journal.window.transcripts.speaker.copy.confidence.unknown = confiança indisponível

journal.window.transcripts.speaker.copy.correct.busy = os arquivos de quem falou estão ocupados

journal.window.transcripts.speaker.copy.correct.retry = tentar alterar quem falou novamente

journal.window.transcripts.speaker.copy.hedge.maybe = talvez { $slot1 }?

journal.window.transcripts.speaker.copy.hedge.probable = provavelmente { $slot1 }

journal.window.transcripts.speaker.copy.line.changed = esta fala mudou desde que foi mostrada. recarregue para vê-la como está agora.

journal.window.transcripts.speaker.copy.line.only = apenas esta fala

journal.window.transcripts.speaker.copy.line.only.body = a sua resposta vale para esta fala, não para a voz dela. para ensinar o seu diário a reconhecer uma voz, ou organizar as vozes que ele conhece, vá para { $slot1 }.

journal.window.transcripts.speaker.copy.line.only.link = quem falou

journal.window.transcripts.speaker.copy.line.owner = seu diário ainda não sabe qual pessoa é você, por isso não pode marcar falas como suas.

journal.window.transcripts.speaker.copy.line.person = não é possível escolher essa pessoa. escolha outra, ou alguém que você não conhece.

journal.window.transcripts.speaker.copy.line.refused = não foi possível salvar essa resposta

journal.window.transcripts.speaker.copy.line.source = esta fala não aceita uma resposta sobre quem a disse

journal.window.transcripts.speaker.copy.line.unreadable = não é possível ler as suas respostas anteriores sobre quem falou aqui, por isso esta não foi salva

journal.window.transcripts.speaker.copy.margin.acoustic = correspondência de voz próxima

journal.window.transcripts.speaker.copy.margin.owner = correspondência próxima com a sua voz

journal.window.transcripts.speaker.copy.no.embedding = amostra de voz indisponível

journal.window.transcripts.speaker.copy.owner.identity.required = defina a sua identidade antes de se marcar

journal.window.transcripts.speaker.copy.owner.name = você

journal.window.transcripts.speaker.copy.owner.set = a sua resposta

journal.window.transcripts.speaker.copy.owner.too.close = essa voz é parecida demais com a sua para salvar ali

journal.window.transcripts.speaker.copy.owner.unknown.chip = alguém que você não conhece

journal.window.transcripts.speaker.copy.picker.empty = ainda não há pessoas no seu diário

journal.window.transcripts.speaker.copy.picker.guess = voltar ao palpite do seu diário

journal.window.transcripts.speaker.copy.picker.no.results = nenhuma pessoa correspondente

journal.window.transcripts.speaker.copy.picker.owner = eu

journal.window.transcripts.speaker.copy.picker.search.placeholder = buscar uma pessoa

journal.window.transcripts.speaker.copy.picker.title = escolher quem falou

journal.window.transcripts.speaker.copy.picker.unknown = alguém que não conheço

journal.window.transcripts.speaker.copy.propagation.dismiss = dispensar

journal.window.transcripts.speaker.copy.someone.else = ensinar esta voz…

journal.window.transcripts.speaker.copy.unknown.chip = voz desconhecida

journal.window.transcripts.speaker.copy.voice.assistive = uma voz sem nome onde quer que este número apareça

journal.window.transcripts.speaker.copy.voice.chip = voz { $slot1 }

journal.window.transcripts.speaker.copy.voice.named.assistive = corresponde a uma voz que você nomeou

journal.window.transcripts.speaker.copy.voice.named.count = { $slot1 } frases agora mostram este nome

journal.window.transcripts.speaker.copy.voice.named.one = 1 frase agora mostra este nome

journal.window.transcripts.speaker.copy.voice.scope = em todo lugar onde esta voz aparece

journal.window.transcripts.speaker.copy.voice.scope.note = não há como desfazer

journal.window.transcripts.speaker.line.only.help = a sua resposta vale para esta fala, não para a voz dela. para ensinar o seu diário a reconhecer uma voz, ou organizar as vozes que ele conhece, vá para { $link_start }quem falou{ $link_end }.

journal.window.transcripts.speaker.named.sentences = { $sentences_quantity ->
    [one] { $sentences } frase agora mostra este nome
    [many] { $sentences } de frases agora mostram este nome
   *[other] { $sentences } frases agora mostram este nome
}

journal.window.transcripts.speaker.offer.action.counted = nomear todas as { $count } como "{ $person_name }"

journal.window.transcripts.speaker.offer.action.one = nomear como "{ $person_name }"

journal.window.transcripts.speaker.offer.action.uncounted = nomear as falas correspondentes como "{ $person_name }"

journal.window.transcripts.speaker.offer.body.many.lines = { $recordings_quantity ->
    [one] mais { $lines_count } falas sem nome nesta gravação soam como esta voz. nomear todas não pode ser desfeito e salva esta voz para gravações futuras.
    [many] mais { $lines_count } falas sem nome em { $recordings_count } de gravações soam como esta voz. nomear todas não pode ser desfeito e salva esta voz para gravações futuras.
   *[other] mais { $lines_count } falas sem nome em { $recordings_count } gravações soam como esta voz. nomear todas não pode ser desfeito e salva esta voz para gravações futuras.
}

journal.window.transcripts.speaker.offer.body.one.line = mais 1 fala sem nome soa como esta voz. nomeá-la não pode ser desfeito e salva esta voz para gravações futuras.

journal.window.transcripts.speaker.offer.body.uncounted = outras falas sem nome no seu diário soam como esta voz. nomear todas não pode ser desfeito e salva esta voz para gravações futuras.

journal.window.transcripts.speaker.offer.dismiss = apenas esta fala

journal.window.transcripts.speaker.offer.fold.body = os textos gerados das atividades de hoje e dos últimos 7 dias são atualizados para corresponder; os mais antigos continuam como foram escritos.

journal.window.transcripts.speaker.offer.fold.summary = o que acontece com os textos gerados das atividades

journal.window.transcripts.speaker.offer.title = esta fala foi marcada como "{ $person_name }"

journal.window.transcripts.speaker.voice.named.receipt = { $quantity ->
    [one] { $count } fala nomeada como "{ $person_name }", e esta voz foi salva. as atividades dos últimos 7 dias estão sendo atualizadas.
    [many] { $count } de falas nomeadas como "{ $person_name }", e esta voz foi salva. as atividades dos últimos 7 dias estão sendo atualizadas.
   *[other] { $count } falas nomeadas como "{ $person_name }", e esta voz foi salva. as atividades dos últimos 7 dias estão sendo atualizadas.
}

journal.window.transcripts.speaker.voice.only.action.counted = { $quantity ->
    [one] nomear { $count } fala
    [many] nomear { $count } de falas
   *[other] nomear { $count } falas
}

journal.window.transcripts.speaker.voice.only.action.uncounted = nomear as falas correspondentes

journal.window.transcripts.speaker.voice.only.body.counted = { $recordings_quantity ->
    [one] isto não pode ser desfeito. { $lines_count } falas sem nome são marcadas como "{ $person_name }", e esta voz é salva para gravações futuras.
    [many] isto não pode ser desfeito. { $lines_count } falas sem nome em { $recordings_count } de gravações são marcadas como "{ $person_name }", e esta voz é salva para gravações futuras.
   *[other] isto não pode ser desfeito. { $lines_count } falas sem nome em { $recordings_count } gravações são marcadas como "{ $person_name }", e esta voz é salva para gravações futuras.
}

journal.window.transcripts.speaker.voice.only.body.one.line = isto não pode ser desfeito. 1 fala sem nome é marcada como "{ $person_name }", e esta voz é salva para gravações futuras.

journal.window.transcripts.speaker.voice.only.body.uncounted = isto não pode ser desfeito. as falas sem nome que correspondem a esta voz são marcadas como "{ $person_name }", e esta voz é salva para gravações futuras.

journal.window.transcripts.speaker.voice.only.cancel = cancelar

journal.window.transcripts.speaker.voice.only.title.counted = { $quantity ->
    [one] nomear { $count } fala correspondente como "{ $person_name }"?
    [many] nomear todas as { $count } de falas correspondentes como "{ $person_name }"?
   *[other] nomear todas as { $count } falas correspondentes como "{ $person_name }"?
}

journal.window.transcripts.speaker.voice.only.title.uncounted = nomear as falas correspondentes como "{ $person_name }"?

journal.window.transcripts.speaker.warning.ambiguous = a origem do rótulo de quem falou está ambígua neste segmento

journal.window.transcripts.speaker.warning.unavailable = o rótulo de quem falou está indisponível neste segmento

journal.window.transcripts.speaker.warning.unreadable = não é possível ler as suas respostas sobre quem falou, por isso ninguém é nomeado neste segmento

journal.window.transcripts.speech.bound.language = idioma falado: { $language }

journal.window.transcripts.speech.origin.override = alterado para esta gravação

journal.window.transcripts.speech.provenance.hindi.script.note = palavras em inglês na fala em { $language } aparecem em devanágari conforme soam.

journal.window.transcripts.speech.provenance.language = idioma falado: { $language }

journal.window.transcripts.speech.provenance.summary = detalhes da transcrição

journal.window.transcripts.speech.provenance.timing.segment = a reprodução pula para o início desta gravação.

journal.window.transcripts.speech.provenance.timing.token.starts = a reprodução pula para o início de cada fala.

journal.window.transcripts.speech.provenance.timing.word.bounds = a reprodução pula para cada fala, com o tempo de cada palavra salvo.

journal.window.transcripts.speech.retarget.cancel = manter { $current_language }

journal.window.transcripts.speech.retarget.error.already.analyzed = a transcrição desta gravação terminou antes de a sua alteração chegar, por isso o texto ficou como foi escrito.

journal.window.transcripts.speech.retarget.error.changed = esta gravação mudou enquanto você a editava. atualizada com o estado mais recente.

journal.window.transcripts.speech.retarget.error.missing.original = o áudio original não está mais disponível, por isso não é possível atualizar esta gravação.

journal.window.transcripts.speech.retarget.error.refresh.failed = não foi possível atualizar o estado mais recente desta gravação. tente novamente daqui a pouco.

journal.window.transcripts.speech.retarget.lane.confidential = a transcrição de áudio está definida para processamento confidencial. o áudio original está disponível.

journal.window.transcripts.speech.retarget.lane.disabled = o áudio original está disponível. a transcrição de fala não está ativa agora, por isso esta gravação vai aguardar até que ela seja ativada.

journal.window.transcripts.speech.retarget.lane.local = a transcrição de áudio está definida para o computador do seu diário. o áudio original está disponível.

journal.window.transcripts.speech.retarget.language.label = idioma desta gravação

journal.window.transcripts.speech.retarget.saved = gravação atualizada para { $language }. o padrão do seu diário não mudou.

journal.window.transcripts.speech.retarget.scope = altera apenas esta gravação. o padrão do seu diário continua { $default_language }.

journal.window.transcripts.speech.retarget.scope.generic = altera apenas esta gravação. o padrão do seu diário não muda.

journal.window.transcripts.speech.retarget.size.note.model.only = se { $language } ainda não estiver instalado e os downloads automáticos forem permitidos para { $language }, o computador do seu diário baixa cerca de { $model_size } de arquivos de modelo, mais o auxiliar de fala local.

journal.window.transcripts.speech.retarget.size.note.total = se { $language } ainda não estiver instalado e os downloads automáticos forem permitidos para { $language }, o computador do seu diário baixa cerca de { $total_size } de arquivos de fala.

journal.window.transcripts.speech.retarget.size.note.zero.extra = { $language } usa arquivos de fala que já estão no computador do seu diário, sem download extra.

journal.window.transcripts.speech.retarget.source.label = fonte de áudio

journal.window.transcripts.speech.retarget.submit = usar { $language } nesta gravação

journal.window.transcripts.speech.retarget.trigger = alterar o idioma desta gravação

journal.window.transcripts.speech.wait.downloading.body = o computador do seu diário está baixando os arquivos de fala em { $language } ({ $received } de { $total }). você pode reproduzir a gravação acima, e ela será transcrita automaticamente quando tudo estiver pronto.

journal.window.transcripts.speech.wait.downloading.heading = aguardando os arquivos de fala em { $language }

journal.window.transcripts.speech.wait.downloading.preparing = o computador do seu diário está preparando os arquivos de fala em { $language }. você pode reproduzir a gravação acima, e ela será transcrita automaticamente quando tudo estiver pronto.

journal.window.transcripts.speech.wait.downloading.received.only = o computador do seu diário está baixando os arquivos de fala em { $language } ({ $received } baixados). você pode reproduzir a gravação acima, e ela será transcrita automaticamente quando tudo estiver pronto.

journal.window.transcripts.speech.wait.failed.body = algo interrompeu a configuração de { $language } no computador do seu diário. abra as configurações de transcrição para tentar novamente.

journal.window.transcripts.speech.wait.failed.heading = não foi possível preparar os arquivos de fala em { $language }

journal.window.transcripts.speech.wait.hosted.unavailable.body.can.local = esta gravação fica no seu diário e não é enviada para fora. para transcrever { $language } no computador do seu diário, desative "transcrever áudio no serviço" na página de pensamento.

journal.window.transcripts.speech.wait.hosted.unavailable.body.no.local = o processamento confidencial não consegue transcrever { $language }, por isso esta gravação fica no seu diário e não é enviada para fora.

journal.window.transcripts.speech.wait.hosted.unavailable.heading = o processamento confidencial não transcreve { $language }

journal.window.transcripts.speech.wait.lane.disabled.body = esta gravação fica no seu diário. verifique as configurações de transcrição ou o pensamento para escolher como o áudio é transcrito.

journal.window.transcripts.speech.wait.lane.disabled.heading = a transcrição de fala não está ativa

journal.window.transcripts.speech.wait.low.disk.body = são necessários cerca de { $required } livres para instalar os arquivos de fala em { $language } ({ $free } livres agora). libere espaço nesse computador e depois tente novamente nas configurações de transcrição.

journal.window.transcripts.speech.wait.low.disk.heading = não há espaço suficiente no computador do seu diário

journal.window.transcripts.speech.wait.manual.body = os downloads automáticos de pacotes de fala estão desativados neste diário. instale { $language } nas configurações de transcrição para transcrever esta gravação.

journal.window.transcripts.speech.wait.manual.heading = aguardando os arquivos de fala em { $language }

journal.window.transcripts.speech.wait.metered.body = o computador do seu diário está em uma conexão limitada, por isso o download de { $language } está em pausa. ele vai começar em uma rede sem limite de dados, ou você pode iniciá-lo nas configurações de transcrição.

journal.window.transcripts.speech.wait.metered.heading = aguardando uma conexão sem limite de dados

journal.window.transcripts.speech.wait.missing.original.purged = o áudio original não está disponível no seu diário, por isso não é possível transcrever esta gravação.

journal.window.transcripts.speech.wait.missing.original.purged.heading = o áudio original não está disponível

journal.window.transcripts.speech.wait.missing.original.trash = o áudio original desta gravação está na lixeira. recupere-o da lixeira para que ele possa ser transcrito.

journal.window.transcripts.speech.wait.missing.original.trash.heading = o áudio original está na lixeira

journal.window.transcripts.speech.wait.offline.body = o download de { $language } está em pausa porque o computador do seu diário não conseguiu se conectar a updates.solstone.app ({ $saved } salvos). ele vai tentar novamente automaticamente.

journal.window.transcripts.speech.wait.offline.body.zero.saved = o download de { $language } está em pausa porque o computador do seu diário não conseguiu se conectar a updates.solstone.app. ele vai tentar novamente automaticamente.

journal.window.transcripts.speech.wait.offline.heading = aguardando para tentar novamente o download de { $language }

journal.window.transcripts.speech.wait.suppressed.body = { $language } foi removido ou cancelado neste diário. instale esse idioma nas configurações de transcrição para transcrever esta gravação, ou escolha abaixo outro idioma para ela.

journal.window.transcripts.speech.wait.suppressed.heading = os arquivos de fala em { $language } estão desativados neste diário

journal.window.transcripts.speech.wait.target.unsupported.body = esta gravação fica no seu diário. você pode escolher abaixo outro idioma para ela ou mudar o seu diário para um computador compatível.

journal.window.transcripts.speech.wait.target.unsupported.heading = o computador do seu diário não consegue transcrever { $language } localmente

journal.window.transcripts.speech.wait.unknown.body = não foi possível ler o estado local de { $language } no computador do seu diário agora. esta gravação fica no seu diário até que o estado possa ser verificado.

journal.window.transcripts.speech.wait.unknown.heading = não foi possível verificar os arquivos de fala em { $language }

journal.window.transcripts.speech.wait.unsupported.language.body = esta gravação fica no seu diário e não é enviada para fora. você pode escolher abaixo outro idioma para ela.

journal.window.transcripts.speech.wait.unsupported.language.heading = a transcrição em { $language } não está disponível

journal.window.transcripts.speech.wait.verifying.body = o computador do seu diário está verificando o download antes de transcrever esta gravação.

journal.window.transcripts.speech.wait.verifying.heading = verificando os arquivos de fala em { $language }

journal.window.transcripts.state.action.move.to.trash = mover segmento para a lixeira

journal.window.transcripts.state.action.open.backup = abrir o estado do backup

journal.window.transcripts.state.empty.image.desc = o seu diário verificou esta foto e não encontrou detalhes para acrescentar.

journal.window.transcripts.state.empty.no.audio.desc = este arquivo de áudio não tem som reproduzível, por isso tentar novamente não vai funcionar.

journal.window.transcripts.state.empty.no.frames.desc = esta mídia de tela não tem quadros legíveis, por isso tentar novamente não vai funcionar.

journal.window.transcripts.state.empty.no.speech.desc = o seu diário verificou esta gravação e não encontrou palavras faladas.

journal.window.transcripts.state.empty.other.desc = o seu diário verificou este segmento e não encontrou nada para acrescentar.

journal.window.transcripts.state.empty.screen.desc = o seu diário verificou esta mídia de tela e não encontrou nada para descrever.

journal.window.transcripts.state.failed.final.audio.desc = o arquivo de áudio está danificado, por isso tentar novamente não vai funcionar.

journal.window.transcripts.state.failed.final.exhausted.desc = não foi possível processar este segmento depois de várias tentativas.

journal.window.transcripts.state.failed.final.no.audio.stream.desc = este arquivo não tem faixa de áudio, por isso tentar novamente não vai funcionar.

journal.window.transcripts.state.failed.final.other.desc = este arquivo está danificado, por isso tentar novamente não vai funcionar.

journal.window.transcripts.state.failed.final.screen.desc = o arquivo de mídia de tela está danificado, por isso tentar novamente não vai funcionar.

journal.window.transcripts.status.text.hide.location.segments = ocultar segmentos de localização

journal.window.transcripts.status.text.raw.json = { $slot1 } bruto

journal.window.transcripts.status.text.screen.image = imagem da tela

journal.window.transcripts.status.text.untitled.event = Evento sem título

journal.window.transcripts.stretch.copy.backwards.the.end.has.to.be.after = o fim precisa ser depois do início.

journal.window.transcripts.stretch.copy.button.delete.a.stretch.of.time = excluir um período

journal.window.transcripts.stretch.copy.checking.checking.what.s.in.your.journal = verificando o que há no seu diário daquele período…

journal.window.transcripts.stretch.copy.emptyleft.nothing.from.that.time.can.go = nada daquele período pode ir para a lixeira.

journal.window.transcripts.stretch.copy.emptynone.your.journal.has.nothing.from.that = o seu diário não tem nada daquele período.

journal.window.transcripts.stretch.copy.failed.couldn.t.check.what.s.in = não foi possível verificar o que há no seu diário daquele período.

journal.window.transcripts.stretch.copy.from.from = de

journal.window.transcripts.stretch.copy.heading.this.segment.is.in.the.trash = este segmento está na lixeira

journal.window.transcripts.stretch.copy.message.it.s.back.in.your.journal = voltou para o seu diário.

journal.window.transcripts.stretch.copy.message.it.s.still.moving.into.the = ele ainda está indo para a lixeira. tente novamente por lá quando terminar.

journal.window.transcripts.stretch.copy.message.nothing.from.that.time.could.go = não foi possível mover nada daquele período para a lixeira.

journal.window.transcripts.stretch.copy.message.part.of.it.comes.from.an = parte disso vem de uma importação que está na lixeira. recupere a importação primeiro.

journal.window.transcripts.stretch.copy.message.some.of.it.couldn.t.be = não foi possível mover uma parte, que continua no seu diário. exclua este período de novo para mover o resto.

journal.window.transcripts.stretch.copy.retry.try.again = tentar novamente

journal.window.transcripts.stretch.copy.title.couldn.t.recover.that = não foi possível recuperar isso

journal.window.transcripts.stretch.copy.title.couldn.t.recover.that.yet = ainda não foi possível recuperar isso

journal.window.transcripts.stretch.copy.title.nothing.was.moved = nada foi movido

journal.window.transcripts.stretch.copy.to.to = até

journal.window.transcripts.stretch.copy.toolong.choose.days.or.less = escolha 31 dias ou menos.

journal.window.transcripts.stretch.delete.start.label = excluir um período (início: { $day })

journal.window.transcripts.stretch.receipt.erase.range = apagado do seu diário: { $date_range }

journal.window.transcripts.stretch.receipt.move.range = movido para a lixeira: { $date_range }

journal.window.transcripts.stretch.receipt.recover.range = recuperado: { $date_range }

journal.window.transcripts.tab.names = nomes

journal.window.transcripts.tab.screen.text = texto da tela

journal.window.transcripts.tab.signals = sinais

journal.window.transcripts.tab.transcript = transcrição

journal.window.transcripts.text.loading.body.context = carregando os dados do corpo relacionados…

journal.window.transcripts.text.loading.screen.entries = carregando as entradas de tela…

journal.window.transcripts.text.loading.segment = carregando o segmento…

journal.window.transcripts.text.loading.this.day = carregando este dia…

journal.window.transcripts.timeline.day.range = linha do tempo do dia ({ $start_time }–{ $end_time })

journal.window.transcripts.timeline.detail.range = linha do tempo detalhada ({ $start_time }–{ $end_time })

journal.window.transcripts.timeline.duration.minute = { $quantity ->
    [one] { $minutes } min
    [many] { $minutes } min
   *[other] { $minutes } min
}

journal.window.transcripts.timeline.midnight = meia-noite

journal.window.transcripts.timeline.segment.accessible = segmento { $details }

journal.window.transcripts.timeline.segment.start = segmento{ $slot1 }{ $time }

journal.window.transcripts.tooltip.close.esc = fechar (esc)

journal.window.transcripts.tooltip.delete.segment = excluir segmento

journal.window.transcripts.tooltip.drag.to.adjust.end = arraste para ajustar o fim

journal.window.transcripts.tooltip.drag.to.adjust.start = arraste para ajustar o início

journal.window.transcripts.tooltip.next.frame.right.arrow = próximo quadro (seta para a direita)

journal.window.transcripts.tooltip.previous.frame.left.arrow = quadro anterior (seta para a esquerda)

journal.window.transcripts.transaction.failed = o seu diário não conseguiu resumir esses lançamentos.

journal.window.transcripts.transaction.mixed = horário desconhecido em alguns lançamentos

journal.window.transcripts.transaction.retry = não foi possível carregar esses lançamentos. feche e abra os detalhes de novo para tentar novamente.

journal.window.transcripts.transaction.rows = detalhes dos lançamentos

journal.window.transcripts.transaction.source = Lunch Money

journal.window.transcripts.transaction.summary = resumo gerado

journal.window.transcripts.transaction.waiting = o seu diário ainda não resumiu esses lançamentos.

journal.window.transcripts.trash.copy.back.back = voltar

journal.window.transcripts.trash.copy.busy.this.is.already.being.moved.or = isto já está sendo movido ou apagado. recarregue em um minuto para verificar.

journal.window.transcripts.trash.copy.cancel.cancel = cancelar

journal.window.transcripts.trash.copy.delete.delete = excluir

journal.window.transcripts.trash.copy.done.done = concluído

journal.window.transcripts.trash.copy.eraseimporting.this.wasn.t.erased.because.it = isto não foi apagado porque ainda está sendo importado. tente novamente quando terminar.

journal.window.transcripts.trash.copy.eraseother.this.wasn.t.erased.try.again = isto não foi apagado. tente novamente.

journal.window.transcripts.trash.copy.importing.this.wasn.t.moved.because.it = isto não foi movido porque ainda está sendo importado. tente novamente quando terminar.

journal.window.transcripts.trash.copy.message.it.may.already.be.back.in = talvez já tenha voltado para o seu diário. recarregue para verificar.

journal.window.transcripts.trash.copy.message.it.may.already.be.erased.reload = talvez já tenha sido apagado. recarregue para verificar.

journal.window.transcripts.trash.copy.message.it.may.already.be.in.the = talvez já esteja na lixeira. recarregue para verificar.

journal.window.transcripts.trash.copy.message.it.s.back.in.your.journal = voltou para o seu diário.

journal.window.transcripts.trash.copy.message.it.s.in.the.trash.you = está na lixeira. de lá você pode tentar novamente.

journal.window.transcripts.trash.copy.message.it.s.still.in.the.trash = continua na lixeira. de lá você pode tentar novamente.

journal.window.transcripts.trash.copy.message.it.s.still.in.your.journal = continua no seu diário.

journal.window.transcripts.trash.copy.message.they.may.already.be.back.in = talvez já tenham voltado para o seu diário. recarregue para verificar.

journal.window.transcripts.trash.copy.message.they.may.already.be.erased.reload = talvez já tenham sido apagados. recarregue para verificar.

journal.window.transcripts.trash.copy.message.they.may.already.be.in.the = talvez já estejam na lixeira. recarregue para verificar.

journal.window.transcripts.trash.copy.message.they.re.back.in.your.journal = voltaram para o seu diário.

journal.window.transcripts.trash.copy.message.they.re.still.in.the.trash = continuam na lixeira. de lá você pode tentar novamente.

journal.window.transcripts.trash.copy.opentrash.open.trash = abrir a lixeira

journal.window.transcripts.trash.copy.other.this.wasn.t.moved.try.again = isto não foi movido. tente novamente.

journal.window.transcripts.trash.copy.recover.recover = recuperar

journal.window.transcripts.trash.copy.select.select = selecionar

journal.window.transcripts.trash.copy.selectall.select.all = selecionar tudo

journal.window.transcripts.trash.copy.title.couldn.t.erase.those = não foi possível apagar esses itens

journal.window.transcripts.trash.copy.title.couldn.t.move.that.to.the = não foi possível mover isso para a lixeira

journal.window.transcripts.trash.copy.title.couldn.t.move.those.to.the = não foi possível mover esses itens para a lixeira

journal.window.transcripts.trash.copy.title.couldn.t.recover.those = não foi possível recuperar esses itens

journal.window.transcripts.trash.copy.title.moved.to.the.trash = movido para a lixeira

journal.window.transcripts.trash.copy.title.your.journal.didn.t.answer = seu diário não respondeu

journal.window.transcripts.trash.receipt.erase.none.help = { $remaining_quantity ->
    [one] procure por ele abaixo ou na lixeira.
    [many] procure por eles abaixo ou na lixeira.
   *[other] procure por eles abaixo ou na lixeira.
}

journal.window.transcripts.trash.receipt.erase.partial.help = { $remaining_quantity ->
    [one] o outro não foi apagado. procure por ele abaixo ou na lixeira.
    [many] os outros não foram apagados. procure por eles abaixo ou na lixeira.
   *[other] os outros não foram apagados. procure por eles abaixo ou na lixeira.
}

journal.window.transcripts.trash.receipt.keep.remaining = { $remaining_quantity ->
    [one] { $remaining } continua no seu diário, marcado abaixo.
    [many] { $remaining } de segmentos continuam no seu diário, marcados abaixo.
   *[other] { $remaining } continuam no seu diário, marcados abaixo.
}

journal.window.transcripts.trash.receipt.marked.remaining = { $remaining_quantity ->
    [one] não foi possível mover { $remaining }, que continua no seu diário, marcado abaixo.
    [many] não foi possível mover { $remaining } de segmentos, que continuam no seu diário, marcados abaixo.
   *[other] não foi possível mover { $remaining }, que continuam no seu diário, marcados abaixo.
}

journal.window.transcripts.trash.receipt.partial.erase = { $processed_quantity ->
    [one] { $processed } de { $segments_quantity ->
        [one] { $segments }
        [many] { $segments }
       *[other] { $segments }
    } apagado
    [many] { $processed } de { $segments_quantity ->
        [one] { $segments }
        [many] { $segments }
       *[other] { $segments }
    } apagados
   *[other] { $processed } de { $segments_quantity ->
        [one] { $segments }
        [many] { $segments }
       *[other] { $segments }
    } apagados
}

journal.window.transcripts.trash.receipt.partial.move = { $processed_quantity ->
    [one] { $processed } de { $segments_quantity ->
        [one] { $segments }
        [many] { $segments }
       *[other] { $segments }
    } movido para a lixeira
    [many] { $processed } de { $segments_quantity ->
        [one] { $segments }
        [many] { $segments }
       *[other] { $segments }
    } movidos para a lixeira
   *[other] { $processed } de { $segments_quantity ->
        [one] { $segments }
        [many] { $segments }
       *[other] { $segments }
    } movidos para a lixeira
}

journal.window.transcripts.trash.receipt.partial.recovery = { $processed_quantity ->
    [one] { $processed } de { $segments_quantity ->
        [one] { $segments }
        [many] { $segments }
       *[other] { $segments }
    } recuperado
    [many] { $processed } de { $segments_quantity ->
        [one] { $segments }
        [many] { $segments }
       *[other] { $segments }
    } recuperados
   *[other] { $processed } de { $segments_quantity ->
        [one] { $segments }
        [many] { $segments }
       *[other] { $segments }
    } recuperados
}

journal.window.transcripts.trash.receipt.recovery.partial.help = { $remaining_quantity ->
    [one] o outro continua na lixeira. de lá você pode tentar novamente.
    [many] os outros continuam na lixeira. de lá você pode tentar novamente.
   *[other] os outros continuam na lixeira. de lá você pode tentar novamente.
}

journal.window.transcripts.trash.receipt.segment.erase.failed = não foi possível apagar esse segmento

journal.window.transcripts.trash.receipt.segment.erased = segmento apagado do seu diário

journal.window.transcripts.trash.receipt.segment.recovered = segmento recuperado

journal.window.transcripts.trash.receipt.segment.recovery.failed = não foi possível recuperar esse segmento

journal.window.transcripts.trash.receipt.segments.erased = { $segments_quantity ->
    [one] { $segments } segmento apagado do seu diário
    [many] { $segments } de segmentos apagados do seu diário
   *[other] { $segments } segmentos apagados do seu diário
}

journal.window.transcripts.trash.receipt.segments.moved = { $segments_quantity ->
    [one] { $segments } segmento movido para a lixeira
    [many] { $segments } de segmentos movidos para a lixeira
   *[other] { $segments } segmentos movidos para a lixeira
}

journal.window.transcripts.trash.receipt.segments.recovered = { $segments_quantity ->
    [one] { $segments } segmento recuperado
    [many] { $segments } de segmentos recuperados
   *[other] { $segments } segmentos recuperados
}

journal.window.transcripts.trash.selection.count = { $segments_quantity ->
    [one] { $segments } selecionado
    [many] { $segments } de segmentos selecionados
   *[other] { $segments } selecionados
}

journal.window.transcripts.trash.selection.range = { $start_time } – { $end_time }

journal.window.transcripts.visible.text.an.earlier.audio.copy.attempt.had = uma tentativa anterior de copiar o áudio teve um problema.

journal.window.transcripts.visible.text.analysis.errored.for.this.segment = a análise deste segmento deu erro

journal.window.transcripts.visible.text.analysis.request.failed = a solicitação de análise falhou

journal.window.transcripts.visible.text.audio = áudio

journal.window.transcripts.visible.text.audio.may.be.incomplete.for.this = o áudio deste segmento pode estar incompleto.

journal.window.transcripts.visible.text.audio.variant2 = áudio:

journal.window.transcripts.visible.text.body.context = dados do corpo relacionados

journal.window.transcripts.visible.text.body.data.present = há dados do corpo.

journal.window.transcripts.visible.text.day = dia

journal.window.transcripts.visible.text.day.rhythm = ritmo do dia

journal.window.transcripts.visible.text.detail = detalhe

journal.window.transcripts.visible.text.import = importação

journal.window.transcripts.visible.text.loading.screen.entries = carregando as entradas de tela…

journal.window.transcripts.visible.text.loading.this.day = carregando este dia…

journal.window.transcripts.visible.text.location.for.this.day.couldn.t = não foi possível carregar a localização deste dia.

journal.window.transcripts.visible.text.no.body.context.in.this.window = nenhum dado do corpo relacionado nesta janela.

journal.window.transcripts.visible.text.nothing.in.this.range = nada neste intervalo

journal.window.transcripts.visible.text.now = agora

journal.window.transcripts.visible.text.pages = páginas:

journal.window.transcripts.visible.text.rendering.screen.entries = Renderizando as entradas de tela…

journal.window.transcripts.visible.text.screen = tela

journal.window.transcripts.visible.text.screen.variant2 = tela:

journal.window.transcripts.visible.text.show.fewer.entries = mostrar menos entradas

journal.window.transcripts.visible.text.show.full.output = mostrar a saída completa

journal.window.transcripts.visible.text.show.less.output = mostrar menos da saída

journal.window.transcripts.visible.text.sleep = sono

journal.window.transcripts.visible.text.still.working = ainda em andamento…

journal.window.transcripts.visible.text.transcripts = transcrições

journal.window.transcripts.visible.text.warning.details.unavailable = detalhes do aviso indisponíveis

journal.window.transcripts.visible.text.workout = treino

journal.window.transcripts.visible.text.your.browser.does.not.support.audio = O seu navegador não é compatível com áudio.

journal.window.transcripts.warning.audio.source = { $detail } fonte: { $source_file }

journal.window.transcripts.warning.detail.label = aviso

journal.window.transcripts.warning.file.unknown = arquivo desconhecido

journal.window.transcripts.warning.processing.count = { $warnings_quantity ->
    [one] { $warnings } aviso durante o processamento
    [many] { $warnings } de avisos durante o processamento
   *[other] { $warnings } avisos durante o processamento
}

journal.window.transcripts.warning.time.unknown = horário desconhecido

journal.window.transcripts.window.explanation.audio.may.be.incomplete.for.this = o áudio deste segmento pode estar incompleto.

journal.window.transcripts.window.explanation.body.context.unavailable.for.this.day = dados do corpo relacionados indisponíveis para esta janela do dia.

journal.window.transcripts.window.explanation.body.data.present.for.this.day = há dados do corpo neste dia.

journal.window.transcripts.window.explanation.body.during.this.hour = corpo durante esta hora

journal.window.transcripts.window.explanation.body.during.this.segment = corpo durante este segmento

journal.window.transcripts.window.explanation.failed.to.fetch.ranges = Falha ao buscar os intervalos

journal.window.transcripts.window.explanation.no.compact.body.context.in.this = nenhum dado compacto do corpo relacionado nesta janela do dia.

journal.window.transcripts.window.explanation.photos.and.button.presses = fotos e toques no botão

journal.window.transcripts.window.explanation.this.segment.holds.location.only = este segmento guarda apenas localização.

journal.window.map.disclosure.label.how.nights.are.counted = como as noites são contadas

journal.window.map.place.recorded.range = { $first } a { $last }

journal.window.map.place.recorded.range.today = { $first } a hoje

journal.window.map.visible.text.a.night.counts = uma noite conta quando uma visita ou estadia em um lugar cobre pelo menos duas horas entre { $from } e { $to }.

journal.window.map.month.choice.trip.dates = na viagem ({ $date })

journal.window.map.month.live.zoomed.in = zoom aumentado

journal.window.map.month.live.zoomed.out = zoom afastado

journal.window.map.time.since.day = desde { $start }

journal.window.map.time.until.day = até { $end }

journal.window.transcripts.browse.absent = nada desta fonte neste dia

journal.window.transcripts.stretch.receipt.erase.when = { $when ->
    [today] será apagado hoje a menos que você o recupere.
    [tomorrow] será apagado amanhã a menos que você o recupere.
   *[date] será apagado em { $erase_day } a menos que você o recupere.
    }

journal.window.transcripts.stretch.removed.erase.when = { $when ->
    [today] ele será apagado hoje a menos que você o recupere.
    [tomorrow] ele será apagado amanhã a menos que você o recupere.
   *[date] ele será apagado em { $erase_day } a menos que você o recupere.
    }

journal.window.transcripts.stretch.removed.range.and.when = { $when ->
    [today] ele foi junto com tudo de { $date_range }, e só volta junto com tudo isso. ele será apagado hoje a menos que você o recupere.
    [tomorrow] ele foi junto com tudo de { $date_range }, e só volta junto com tudo isso. ele será apagado amanhã a menos que você o recupere.
   *[date] ele foi junto com tudo de { $date_range }, e só volta junto com tudo isso. ele será apagado em { $erase_day } a menos que você o recupere.
    }

journal.window.transcripts.terminal.empty = esta entrada de terminal não tem texto.

journal.window.transcripts.trash.receipt.segment.erase.when = { $when ->
    [today] será apagado hoje a menos que você o recupere.
    [tomorrow] será apagado amanhã a menos que você o recupere.
   *[date] será apagado em { $erase_day } a menos que você o recupere.
    }

journal.window.transcripts.trash.receipt.segments.erase.when = { $when ->
    [today] serão apagados hoje a menos que você os recupere.
    [tomorrow] serão apagados amanhã a menos que você os recupere.
   *[date] serão apagados em { $erase_day } a menos que você os recupere.
    }

journal.window.search.response.segment.several.folders = mais de um segmento corresponde a { $segment }: { $folders }. leia um arquivo em um deles pelo seu { $slot1 }.

journal.window.search.response.segment.several.streams = mais de um segmento corresponde a { $segment }: { $folders }. escolha um com { $slot1 } ({ $streams }), ou leia um arquivo em um deles pelo seu { $slot2 }.

journal.window.search.response.stream.misplaced = { $slot1 } exige { $slot2 } e não pode ser combinado com { $slot3 }

journal.window.transcripts.browse.dayerror = não foi possível carregar este dia.

journal.window.transcripts.browse.entry.absent = a entrada para a qual este link aponta não está no seu diário.

journal.window.transcripts.browse.entry.error = não foi possível carregar esta entrada.

journal.window.transcripts.browse.entry.loading = carregando entrada…

journal.window.transcripts.browse.start.heading = nada aqui ainda.

journal.window.transcripts.browse.start.invite = configure o app solstone em um dispositivo e ele recebe o que você compartilha com ele. tudo vai para o seu diário.

journal.window.transcripts.browse.start.waiting = o app solstone está pareado. o que ele recebe vai para o seu diário, e você vai ver aqui.

journal.window.transcripts.consent.trash.copy.imported.content = conteúdo importado

journal.window.transcripts.stretch.copy.waits.rest = parte disso ainda está no seu diário porque uma importação ou outra exclusão está em andamento. exclua este período de novo quando ela terminar.

journal.window.transcripts.trash.copy.waits.erase = isto não foi apagado porque uma importação ou outra exclusão ainda está em andamento. tente novamente quando ela terminar.

journal.window.transcripts.trash.copy.waits.move = isto não foi movido porque uma importação ou outra exclusão ainda está em andamento. tente novamente quando ela terminar.

journal.window.map.count.photo = { $quantity ->
    [one] { $count } foto
    [many] { $count } de fotos
   *[other] { $count } fotos
}
journal.window.map.count.photo.over = { $quantity ->
    [one] { $count } foto ao longo de { $duration }
    [many] { $count } de fotos ao longo de { $duration }
   *[other] { $count } fotos ao longo de { $duration }
}
journal.window.transcripts.consent.stretch.copy.in.trash.any.other.segments.from.then.that = quaisquer outros segmentos desse período que permanecem na lixeira até as datas em que serão apagados

journal.window.transcripts.attachment.sender = de { $sender }

journal.window.transcripts.state.failed.final.audio.part = não foi possível transformar em palavras parte do áudio desta gravação. seu diário não vai tentar novamente.

journal.window.transcripts.state.failed.final.screen.part = não foi possível descrever parte do que estava na tela nesta gravação. seu diário não vai tentar novamente.

journal.window.dashboard.lock.other = o diário que respondeu pode não ser o seu. tudo o que estava aberto está oculto, não perdido. tente novamente. se você ainda vir isto, escolha "ir para hoje" para começar do zero no diário que respondeu.

journal.window.dashboard.lock.unsure = não dá para saber se este é o seu diário

journal.window.search.status.changed = esta busca foi por "{ $query }". você a alterou depois disso, então busque de novo.

journal.window.search.status.changed.no.words = você alterou esta busca desde que ela foi executada, então busque de novo.

journal.window.transcripts.analysis.state.waiting.language = aguardando transcrição

journal.window.transcripts.browse.dayerror.remedy = tente novamente. se isso continuar, procure ajuda.

journal.window.transcripts.browse.entry.ambiguous = este link pode apontar para uma entrada que não pôde ser lida, então ele não foi aberto.

journal.window.transcripts.browse.entry.unreadable = não foi possível ler a entrada para a qual este link aponta.

journal.window.transcripts.browse.partial = { $quantity ->
        [one] { $count } entrada deste dia não pôde ser lida, então este dia não está completo. verifique as permissões da pasta ou o acesso ao disco no computador do seu diário e tente novamente. se isso continuar, procure ajuda.
        [many] { $count } de entradas deste dia não puderam ser lidas, então este dia não está completo. verifique as permissões da pasta ou o acesso ao disco no computador do seu diário e tente novamente. se isso continuar, procure ajuda.
       *[other] { $count } entradas deste dia não puderam ser lidas, então este dia não está completo. verifique as permissões da pasta ou o acesso ao disco no computador do seu diário e tente novamente. se isso continuar, procure ajuda.
    }

journal.window.transcripts.browse.partial.heading = não foi possível ler parte deste dia.

journal.window.transcripts.browse.partial.region = aviso de dia incompleto

journal.window.transcripts.browse.partial.resolved = todas as entradas deste dia foram carregadas.

journal.window.transcripts.speech.wait.not.offered.yet.body = esta gravação de áudio continua no seu diário. enquanto aguarda, ela não é enviada para transcrição. assim que a transcrição em { $language } estiver pronta para o seu diário, ela é transcrita automaticamente. se outro idioma for falado nela, escolha-o abaixo.

journal.window.transcripts.speech.wait.not.offered.yet.heading = aguardando transcrição em { $language }

journal.window.map.place.reload = recarregar este lugar

journal.window.map.place.saved.unavailable = salvo. seu diário não conseguiu reabrir este lugar.

journal.window.map.response.places.unavailable = seu diário não conseguiu ler sua lista de lugares, então o mapa não consegue saber quais você ocultou.

journal.window.search.hit.also = também { $times }

journal.window.search.hit.also.more = { $quantity ->
    [one] mais { $count }
    [many] mais { $count }
   *[other] mais { $count }
}

journal.window.search.status.none.transactions = nenhum lançamento correspondeu.

journal.window.search.transactions.everything = buscar em tudo

journal.window.transcripts.folder.group.all = todos em { $extensions }

journal.window.transcripts.folder.group.files = { $files_quantity ->
    [one] { $files } arquivo
    [many] { $files } de arquivos
   *[other] { $files } arquivos
}

journal.window.transcripts.folder.group.mostly = a maioria em { $extensions }

journal.window.transcripts.folder.group.moved = { $files_quantity ->
    [one] { $files } arquivo de { $from } para { $folder }
    [many] { $files } de arquivos de { $from } para { $folder }
   *[other] { $files } arquivos de { $from } para { $folder }
}

journal.window.transcripts.folder.group.place = { $files_quantity ->
    [one] { $files } arquivo em { $folder }
    [many] { $files } de arquivos em { $folder }
   *[other] { $files } arquivos em { $folder }
}

journal.window.transcripts.folder.group.show = mostrar arquivos

journal.window.transcripts.folder.group.subfolders = { $more_quantity ->
    [one] { $folders } e mais { $more } pasta
    [many] { $folders } e mais { $more } de pastas
   *[other] { $folders } e mais { $more } pastas
}

journal.window.transcripts.folder.verb.lastchanged = última alteração

journal.window.transcripts.folder.verb.moved = movido

journal.window.transcripts.social.kind.whitewind.article = artigo do WhiteWind

journal.window.search.hit.also.matched = também correspondeu aqui: { $kinds }

journal.window.transcripts.browse.gap.source = nada desta fonte { $span }

journal.window.transcripts.browse.gap.span = nada { $span }

journal.window.map.search.unmatched = seu diário não conseguiu associar esse resultado de busca a um único ponto no mapa. aqui está o dia inteiro.
