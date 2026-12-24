journal.setup.fits.app = roda em cada dispositivo que você escolher e recebe o que você compartilha com ele. tudo isso vai para o seu diário.

journal.setup.fits.app.term = o app { $platform_name }

journal.setup.fits.journal.computer = fica no computador do seu diário e guarda tudo o que entra nele.

journal.setup.fits.journal.phone = fica neste celular e guarda tudo o que entra nele.

journal.setup.fits.thinking = ajuda o seu diário a entender o que ele guarda. escolha abaixo onde isso acontece, ou mais tarde.

journal.setup.fits.thinking.term = pensamento

journal.setup.fits.title = como tudo se encaixa

journal.setup.footer.computer = seu diário fica guardado no computador do seu diário. o pensamento usa a opção que você escolher.

journal.setup.footer.phone = seu diário fica guardado neste celular. o pensamento usa a opção que você escolher.

journal.window.automatic.update.notice.paused.body = seu diário não conseguiu instalar uma atualização duas vezes seguidas, então parou de tentar. a versão que você tem continua em execução.

journal.window.automatic.update.notice.paused.title = as atualizações automáticas pararam

journal.window.briefing.coverage.activities = { $count ->
        [one] { $count } atividade
        [many] { $count } de atividades
       *[other] { $count } atividades
    }

journal.window.briefing.coverage.list = { $items }; { $item }

journal.window.briefing.coverage.location = { $count ->
        [one] { $count } entrada de localização
        [many] { $count } de entradas de localização
       *[other] { $count } entradas de localização
    }

journal.window.briefing.coverage.note = Não está neste resumo: { $items }.

journal.window.briefing.coverage.pulse = o resumo em andamento mais recente

journal.window.briefing.coverage.stories = { $count ->
        [one] o relato de { $count } atividade
        [many] os relatos de { $count } de atividades
       *[other] os relatos de { $count } atividades
    }

journal.window.briefing.gap.activities = { $count ->
        [one] atividades omitidas: { $count }.
        [many] atividades omitidas: { $count }.
       *[other] atividades omitidas: { $count }.
    }

journal.window.briefing.gap.facets = facetas ativas

journal.window.briefing.gap.file = atividades de { $facet }, que não puderam ser lidas

journal.window.briefing.gap.id = as atividades de { $facet } incluem um item sem ID de atividade

journal.window.briefing.gap.line = as atividades de { $facet } incluem uma linha que não pôde ser lida

journal.window.briefing.gap.location = { $count ->
        [one] entradas de localização omitidas: { $count }.
        [many] entradas de localização omitidas: { $count }.
       *[other] entradas de localização omitidas: { $count }.
    }

journal.window.briefing.gap.pulse = o pulso mais recente

journal.window.briefing.gap.stories = { $count ->
        [one] relatos de atividades omitidos: { $count }.
        [many] relatos de atividades omitidos: { $count }.
       *[other] relatos de atividades omitidos: { $count }.
    }

journal.window.briefing.section.attention = Precisa de Atenção

journal.window.briefing.section.empty = Nada a relatar.

journal.window.briefing.section.yesterday = Ontem

journal.window.chrome.connection.connecting = conectando…

journal.window.chrome.connection.delayed = alguns recursos podem sofrer atrasos

journal.window.chrome.connection.reconnecting = conexão perdida. reconectando

journal.window.chrome.console.action.clear = limpar

journal.window.chrome.console.action.close = fechar

journal.window.chrome.console.action.send = enviar

journal.window.chrome.console.action.send.all = enviar para o suporte

journal.window.chrome.console.action.show.details = mostrar detalhes

journal.window.chrome.console.detail.location.label = local

journal.window.chrome.console.detail.message.label = mensagem

journal.window.chrome.console.detail.stack.label = pilha

journal.window.chrome.console.empty = nenhuma mensagem do sistema nesta sessão.

journal.window.chrome.console.heading = mensagens do sistema

journal.window.chrome.console.link.label = mensagens do sistema

journal.window.chrome.console.reporting.off = o envio de relatos está desativado.

journal.window.chrome.console.summary.load.failed = não foi possível carregar parte desta página.

journal.window.chrome.console.summary.request.failed = não foi possível concluir essa solicitação.

journal.window.chrome.console.summary.unexpected = algo nesta página não funcionou.

journal.window.chrome.console.tab.all = todas

journal.window.chrome.console.tab.errors = erros

journal.window.chrome.console.tab.info = informações

journal.window.chrome.console.tab.warnings = avisos

journal.window.chrome.day.zones.all = os horários deste dia estão no { $zones }

journal.window.chrome.day.zones.part = alguns horários deste dia estão no { $zones }

journal.window.chrome.log.read.failed = não foi possível ler esse registro. recarregue para tentar novamente.

journal.window.chrome.portal.english.notice = os termos e as etapas do contrato no portal de serviços estão em inglês. se tiver dúvidas, pergunte em support.solstone.app.

journal.window.chrome.reload.hint = recarregue para tentar novamente.

journal.window.chrome.report.action.cancel = cancelar

journal.window.chrome.report.action.send = continuar para o suporte

journal.window.chrome.report.app.label = app

journal.window.chrome.report.button.label = relatar isto

journal.window.chrome.report.default.subject = erro no painel

journal.window.chrome.report.error.code.label = código de erro

journal.window.chrome.report.privacy.note = nada sai deste diário até você enviar o formulário no site de suporte.

journal.window.chrome.report.recent.label = linhas de erro recentes

journal.window.chrome.report.route.label = rota

journal.window.chrome.report.title = revise este relato

journal.window.chrome.retry = tentar novamente

journal.window.chrome.section.error = não foi possível carregar esta seção

journal.window.chrome.still.working = ainda em andamento…

journal.window.chrome.unknown.error = algo deu errado. recarregue para tentar novamente.

journal.window.chrome.view.status.document.title = { $view ->
        [agents] agentes - journal
        [activities] atividades - journal
        [backup] backup - journal
        [body] corpo - journal
        [curation] sugestões - journal
        [entities] entidades - journal
        [health] estado - journal
        [home] hoje - journal
        [import] importação - journal
        [map] mapa - journal
        [more] mais - journal
        [network] rede - journal
        [search] busca - journal
        [settings] configurações - journal
        [sources] fontes - journal
        [speakers] quem falou - journal
        [stats] estatísticas - journal
        [support] suporte - journal
        [thinking] pensamento - journal
        [transcripts] transcrições - journal
        [year] ano - journal
       *[other] { $fallback_label } - journal
    }

journal.window.chrome.zone.time = horário de { $label }

journal.window.entities.accessible.label.dismiss = dispensar

journal.window.entities.accessible.name.close = fechar

journal.window.entities.accessible.name.entity.folders = pastas de entidades

journal.window.entities.accessible.name.search.detected.entities = buscar entidades detectadas

journal.window.entities.accessible.name.search.entities = buscar entidades

journal.window.entities.accessible.name.search.entity.cards = buscar cartões de entidades

journal.window.entities.accessible.name.sort.entities = ordenar entidades

journal.window.entities.button.detail.reattach = reassociar

journal.window.entities.button.label.attach.to.facet = associar à faceta

journal.window.entities.button.label.cancel = cancelar

journal.window.entities.button.label.detach = desassociar

journal.window.entities.button.label.hide = ocultar

journal.window.entities.button.label.next = avançar

journal.window.entities.button.label.previous = anterior

journal.window.entities.button.label.save.changes = salvar alterações

journal.window.entities.column.heading.description = descrição

journal.window.entities.column.heading.name = nome

journal.window.entities.connections.calendar.heading = só do seu calendário ({ $count })

journal.window.entities.connections.calendar.last.day = { $day }

journal.window.entities.connections.direct.heading = indícios diretos ({ $count })

journal.window.entities.connections.events.disclosure = { $events_quantity ->
        [one] { $events } só de eventos em comum
        [many] { $events } só de eventos em comum
       *[other] { $events } só de eventos em comum
    }

journal.window.entities.connections.evidence.show.more = { $shown_quantity ->
        [one] mostrando { $shown } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }. mostrar mais
        [many] mostrando { $shown } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }. mostrar mais
       *[other] mostrando { $shown } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }. mostrar mais
    }

journal.window.entities.connections.row.attendance = { $total_quantity ->
        [one] { $total } evento em comum · { $day }
        [many] { $total } de eventos em comum · { $day }
       *[other] { $total } eventos em comum · { $day }
    }

journal.window.entities.connections.row.direct = { $total_quantity ->
        [one] { $total } momento · { $day }
        [many] { $total } de momentos · { $day }
       *[other] { $total } momentos · { $day }
    }

journal.window.entities.connections.showing.count = { $shown_quantity ->
        [one] mostrando { $shown } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
        [many] mostrando { $shown } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
       *[other] mostrando { $shown } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
    }

journal.window.entities.connections.summary = { $direct_quantity ->
        [one] { $direct } com indícios diretos · { $shared_quantity ->
                [one] { $shared }
                [many] { $shared }
               *[other] { $shared }
            } só de eventos em comum
        [many] { $direct } com indícios diretos · { $shared_quantity ->
                [one] { $shared }
                [many] { $shared }
               *[other] { $shared }
            } só de eventos em comum
       *[other] { $direct } com indícios diretos · { $shared_quantity ->
                [one] { $shared }
                [many] { $shared }
               *[other] { $shared }
            } só de eventos em comum
    }

journal.window.entities.connections.summary.with.calendar = { $direct_quantity ->
        [one] { $direct } com indícios diretos · { $shared_quantity ->
                [one] { $shared }
                [many] { $shared }
               *[other] { $shared }
            } só de eventos em comum · { $calendar_quantity ->
                [one] { $calendar }
                [many] { $calendar }
               *[other] { $calendar }
            } só do seu calendário
        [many] { $direct } com indícios diretos · { $shared_quantity ->
                [one] { $shared }
                [many] { $shared }
               *[other] { $shared }
            } só de eventos em comum · { $calendar_quantity ->
                [one] { $calendar }
                [many] { $calendar }
               *[other] { $calendar }
            } só do seu calendário
       *[other] { $direct } com indícios diretos · { $shared_quantity ->
                [one] { $shared }
                [many] { $shared }
               *[other] { $shared }
            } só de eventos em comum · { $calendar_quantity ->
                [one] { $calendar }
                [many] { $calendar }
               *[other] { $calendar }
            } só do seu calendário
    }

journal.window.entities.connections.you.calendar.latest = só no seu calendário · mais recente: { $day }

journal.window.entities.connections.you.latest.attended.with = { $moments_quantity ->
        [one] { $moments } momento em comum · mais recente: eventos ({ $day })
        [many] { $moments } de momentos em comum · mais recente: eventos ({ $day })
       *[other] { $moments } momentos em comum · mais recente: eventos ({ $day })
    }

journal.window.entities.connections.you.latest.co.present = { $moments_quantity ->
        [one] { $moments } momento em comum · mais recente: por perto ({ $day })
        [many] { $moments } de momentos em comum · mais recente: por perto ({ $day })
       *[other] { $moments } momentos em comum · mais recente: por perto ({ $day })
    }

journal.window.entities.connections.you.latest.created = { $moments_quantity ->
        [one] { $moments } momento em comum · mais recente: criação ({ $day })
        [many] { $moments } de momentos em comum · mais recente: criação ({ $day })
       *[other] { $moments } momentos em comum · mais recente: criação ({ $day })
    }

journal.window.entities.connections.you.latest.fallback = { $moments_quantity ->
        [one] { $moments } momento em comum · mais recente: { $evidence_name } ({ $day })
        [many] { $moments } de momentos em comum · mais recente: { $evidence_name } ({ $day })
       *[other] { $moments } momentos em comum · mais recente: { $evidence_name } ({ $day })
    }

journal.window.entities.connections.you.latest.family.of = { $moments_quantity ->
        [one] { $moments } momento em comum · mais recente: família ({ $day })
        [many] { $moments } de momentos em comum · mais recente: família ({ $day })
       *[other] { $moments } momentos em comum · mais recente: família ({ $day })
    }

journal.window.entities.connections.you.latest.knows = { $moments_quantity ->
        [one] { $moments } momento em comum · mais recente: conhece ({ $day })
        [many] { $moments } de momentos em comum · mais recente: conhece ({ $day })
       *[other] { $moments } momentos em comum · mais recente: conhece ({ $day })
    }

journal.window.entities.connections.you.latest.mentioned = { $moments_quantity ->
        [one] { $moments } momento em comum · mais recente: menção ({ $day })
        [many] { $moments } de momentos em comum · mais recente: menção ({ $day })
       *[other] { $moments } momentos em comum · mais recente: menção ({ $day })
    }

journal.window.entities.connections.you.latest.messaged.with = { $moments_quantity ->
        [one] { $moments } momento em comum · mais recente: mensagens ({ $day })
        [many] { $moments } de momentos em comum · mais recente: mensagens ({ $day })
       *[other] { $moments } momentos em comum · mais recente: mensagens ({ $day })
    }

journal.window.entities.connections.you.latest.other = { $moments_quantity ->
        [one] { $moments } momento em comum · mais recente: relacionado ({ $day })
        [many] { $moments } de momentos em comum · mais recente: relacionado ({ $day })
       *[other] { $moments } momentos em comum · mais recente: relacionado ({ $day })
    }

journal.window.entities.connections.you.latest.party.of = { $moments_quantity ->
        [one] { $moments } momento em comum · mais recente: participa de ({ $day })
        [many] { $moments } de momentos em comum · mais recente: participa de ({ $day })
       *[other] { $moments } momentos em comum · mais recente: participa de ({ $day })
    }

journal.window.entities.connections.you.latest.reports.to = { $moments_quantity ->
        [one] { $moments } momento em comum · mais recente: responde a ({ $day })
        [many] { $moments } de momentos em comum · mais recente: responde a ({ $day })
       *[other] { $moments } momentos em comum · mais recente: responde a ({ $day })
    }

journal.window.entities.connections.you.latest.scheduled.with = { $moments_quantity ->
        [one] { $moments } momento em comum · mais recente: agendado ({ $day })
        [many] { $moments } de momentos em comum · mais recente: agendado ({ $day })
       *[other] { $moments } momentos em comum · mais recente: agendado ({ $day })
    }

journal.window.entities.connections.you.latest.spoke.with = { $moments_quantity ->
        [one] { $moments } momento em comum · mais recente: conversa ({ $day })
        [many] { $moments } de momentos em comum · mais recente: conversa ({ $day })
       *[other] { $moments } momentos em comum · mais recente: conversa ({ $day })
    }

journal.window.entities.connections.you.latest.uses = { $moments_quantity ->
        [one] { $moments } momento em comum · mais recente: usa ({ $day })
        [many] { $moments } de momentos em comum · mais recente: usa ({ $day })
       *[other] { $moments } momentos em comum · mais recente: usa ({ $day })
    }

journal.window.entities.connections.you.latest.works.at = { $moments_quantity ->
        [one] { $moments } momento em comum · mais recente: trabalha em ({ $day })
        [many] { $moments } de momentos em comum · mais recente: trabalha em ({ $day })
       *[other] { $moments } momentos em comum · mais recente: trabalha em ({ $day })
    }

journal.window.entities.connections.you.latest.works.with = { $moments_quantity ->
        [one] { $moments } momento em comum · mais recente: trabalha com ({ $day })
        [many] { $moments } de momentos em comum · mais recente: trabalha com ({ $day })
       *[other] { $moments } momentos em comum · mais recente: trabalha com ({ $day })
    }

journal.window.entities.copy.cards.empty = nenhuma entidade nesta faceta ainda. marque com estrela abaixo o que quiser manter, ou adicione uma por conta própria.

journal.window.entities.copy.conn.ambiguous = isto pode corresponder a mais de uma entidade.

journal.window.entities.copy.conn.calendar.only = só do calendário

journal.window.entities.copy.conn.empty = nenhum vínculo registrado ainda. eles aparecem quando esta entidade surge junto de alguém ou de algo.

journal.window.entities.copy.conn.events.only = só eventos

journal.window.entities.copy.conn.evidence.caption = os momentos por trás disto: indícios, não uma conclusão

journal.window.entities.copy.conn.evidence.failed = não foi possível carregar estes momentos. tente novamente.

journal.window.entities.copy.conn.evidence.more = mostrando { $slot1 } de { $slot2 }. mostrar mais

journal.window.entities.copy.conn.evidence.view.entity = ver entidade →

journal.window.entities.copy.conn.horizon = os vínculos por tempo no mesmo lugar só vão até { $slot1 }. os { $slot2 } dias anteriores continuam no seu diário; esses vínculos ainda não foram criados.

journal.window.entities.copy.conn.horizon.one = os vínculos por tempo no mesmo lugar só vão até { $slot1 }. um dia anterior continua no seu diário; esses vínculos ainda não foram criados.

journal.window.entities.copy.conn.index.action = verificar o estado do sistema →

journal.window.entities.copy.conn.index.status.action = verificar o estado do diário →

journal.window.entities.copy.conn.index.unavailable = os vínculos não estão disponíveis agora.

journal.window.entities.copy.conn.kind.chip.words.mentioned = menções

journal.window.entities.copy.conn.kind.words.attended.with = eventos

journal.window.entities.copy.conn.kind.words.co.present = juntos por perto

journal.window.entities.copy.conn.kind.words.created = criação

journal.window.entities.copy.conn.kind.words.family.of = família

journal.window.entities.copy.conn.kind.words.knows = conhece

journal.window.entities.copy.conn.kind.words.mentioned = menção

journal.window.entities.copy.conn.kind.words.messaged.with = mensagens

journal.window.entities.copy.conn.kind.words.other = relacionado

journal.window.entities.copy.conn.kind.words.party.of = participa de

journal.window.entities.copy.conn.kind.words.reports.to = responde a

journal.window.entities.copy.conn.kind.words.scheduled.with = agendado

journal.window.entities.copy.conn.kind.words.spoke.with = conversa

journal.window.entities.copy.conn.kind.words.uses = usa

journal.window.entities.copy.conn.kind.words.works.at = trabalha em

journal.window.entities.copy.conn.kind.words.works.with = trabalha com

journal.window.entities.copy.conn.label.fallbacks.co.present = tempo no mesmo lugar

journal.window.entities.copy.conn.label.fallbacks.mentioned = surgiu em uma conversa

journal.window.entities.copy.conn.label.fallbacks.spoke.with = uma conversa

journal.window.entities.copy.conn.load.failed = não foi possível carregar os vínculos. tente novamente.

journal.window.entities.copy.conn.row.meta = { $slot1 } momentos · { $slot2 }

journal.window.entities.copy.conn.row.meta.attendance = { $slot1 } eventos em comum · { $slot2 }

journal.window.entities.copy.conn.row.meta.one = 1 momento · { $slot1 }

journal.window.entities.copy.conn.row.meta.one.attendance = 1 evento em comum · { $slot1 }

journal.window.entities.copy.conn.row.meta.scheduled = { $slot1 }

journal.window.entities.copy.conn.source.word.fallback = o que o seu diário guarda

journal.window.entities.copy.conn.source.words.calendar = eventos de calendário

journal.window.entities.copy.conn.source.words.co.presence = momentos em comum

journal.window.entities.copy.conn.source.words.document = documentos

journal.window.entities.copy.conn.source.words.event.legacy = eventos de calendário antigos

journal.window.entities.copy.conn.source.words.mention = conversa

journal.window.entities.copy.conn.source.words.messaging = mensagens

journal.window.entities.copy.conn.source.words.observation = o que o seu diário guarda

journal.window.entities.copy.conn.source.words.participation = itens de atividade

journal.window.entities.copy.conn.source.words.relation = o que o seu diário guarda

journal.window.entities.copy.conn.source.words.speaker = conversa

journal.window.entities.copy.conn.summary = { $slot1 } com indícios diretos · { $slot2 } só de eventos em comum

journal.window.entities.copy.conn.summary.calendar = { $slot1 } só do seu calendário

journal.window.entities.copy.conn.with.you.eyebrow = com você

journal.window.entities.copy.conn.with.you.failed = não foi possível verificar agora o seu próprio histórico com esta entidade.

journal.window.entities.copy.conn.with.you.summary = { $slot1 } momentos em comum · mais recente: { $slot2 } ({ $slot3 })

journal.window.entities.copy.conn.with.you.summary.one = 1 momento em comum · mais recente: { $slot1 } ({ $slot2 })

journal.window.entities.copy.conn.with.you.summary.scheduled = só no seu calendário · mais recente: { $slot1 }

journal.window.entities.copy.conn.with.you.toggle = os momentos por trás disto ›

journal.window.entities.copy.detach.confirm = desassociar { $slot1 } de { $slot2 }? continua no seu diário e você pode reassociar a qualquer momento.

journal.window.entities.copy.detach.done = desassociação de { $slot1 } concluída. { $slot2 } continua no seu diário.

journal.window.entities.copy.detach.find.action = encontrar no seu diário →

journal.window.entities.copy.detach.reattach.action = reassociar →

journal.window.entities.copy.detected.all.hidden = tudo o que foi detectado aqui ultimamente está oculto.

journal.window.entities.copy.detected.empty = nada aqui ainda. conforme você adiciona ao seu diário, pessoas, lugares e coisas aparecem aqui.

journal.window.entities.copy.detected.hidden.badge = oculto

journal.window.entities.copy.detected.hidden.count = { $slot1 } nomes ocultos em { $slot2 }

journal.window.entities.copy.detected.hidden.count.one = 1 nome oculto em { $slot1 }

journal.window.entities.copy.detected.hidden.heading = ocultos em { $slot1 }

journal.window.entities.copy.detected.hidden.last = última detecção: { $slot1 }

journal.window.entities.copy.detected.hidden.lede = um nome oculto continua no seu diário e segue oculto por mais que seja detectado de novo. as detecções dele aqui ficam fora da busca, os agentes conectados não conseguem acessá-las e o seu diário não vai adicioná-lo a esta faceta.

journal.window.entities.copy.detected.hidden.show = mostrar ocultos

journal.window.entities.copy.detected.hidden.stop.show = parar de mostrar ocultos

journal.window.entities.copy.detected.hide.action = ocultar { $slot1 } em { $slot2 }

journal.window.entities.copy.detected.hide.done = { $slot1 } está nos ocultos de { $slot2 }.

journal.window.entities.copy.detected.hide.done.detail = continua oculto por mais que seja detectado de novo.

journal.window.entities.copy.detected.hide.failed = não foi possível ocultar { $slot1 }. nada mudou.

journal.window.entities.copy.detected.hide.no.search = a busca e os agentes conectados ainda podem encontrar as detecções dele aqui.

journal.window.entities.copy.detected.hide.try.again = tentar novamente

journal.window.entities.copy.detected.still.hidden = { $slot1 } ainda corresponde a { $slot2 }, uma entidade oculta.

journal.window.entities.copy.detected.still.hidden.open = abrir { $slot1 }

journal.window.entities.copy.detected.unhide = mostrar de novo

journal.window.entities.copy.detected.unhide.failed = não foi possível mostrar { $slot1 } de novo. nada mudou.

journal.window.entities.copy.detected.unreadable = não é possível mostrar as detecções aqui. o seu diário não conseguiu ler quais nomes você ocultou nesta faceta.

journal.window.entities.copy.faces.busy = o seu diário está ocupado com dados de rosto agora, então nada mudou.

journal.window.entities.copy.faces.change = alterar foto de perfil

journal.window.entities.copy.faces.changed = isto mudou desde que a página foi carregada, então não foi desfeito.

journal.window.entities.copy.faces.chosen.alt = foto de perfil de { $slot1 }

journal.window.entities.copy.faces.confirmed.lede = você escolheu esta foto de perfil para { $slot1 }.

journal.window.entities.copy.faces.disabled = as sugestões de foto de perfil estão desativadas, então nada mudou.

journal.window.entities.copy.faces.dismissed.lede = você escolheu deixar { $slot1 } sem foto de perfil. se surgirem outros rostos que possam ser de { $slot2 }, eles podem aparecer aqui.

journal.window.entities.copy.faces.done.chosen = foto de perfil salva para { $slot1 }.

journal.window.entities.copy.faces.done.dismissed = sem foto de perfil para { $slot1 }.

journal.window.entities.copy.faces.done.rejected = ok, esse rosto não é de { $slot1 }.

journal.window.entities.copy.faces.face.alt = um rosto de uma reunião em { $slot1 } que pode ser de { $slot2 }

journal.window.entities.copy.faces.facet.hint = escolha uma foto de perfil para { $slot1 }

journal.window.entities.copy.faces.failed = isso não foi salvo.

journal.window.entities.copy.faces.from.day = de uma reunião em { $slot1 }

journal.window.entities.copy.faces.gone = esse rosto não está mais disponível.

journal.window.entities.copy.faces.heading = foto de perfil

journal.window.entities.copy.faces.load.failed = não foi possível carregar estes rostos.

journal.window.entities.copy.faces.merge.reason = rostos das suas reuniões sugerem que podem ser a mesma pessoa.

journal.window.entities.copy.faces.none = nenhum destes

journal.window.entities.copy.faces.not.them = não é { $slot1 }

journal.window.entities.copy.faces.possible.lede = estes rostos das suas reuniões podem ser de { $slot1 }. nenhum é usado até você escolher um.

journal.window.entities.copy.faces.possible.title = escolha uma foto de perfil para { $slot1 }

journal.window.entities.copy.faces.refresh = atualizar

journal.window.entities.copy.faces.remove = não usar foto de perfil

journal.window.entities.copy.faces.retry = tentar novamente

journal.window.entities.copy.faces.see.others = escolher outra foto

journal.window.entities.copy.faces.settings.link = ativar nas configurações

journal.window.entities.copy.faces.show.again = desfazer

journal.window.entities.copy.faces.source.anchored = ao lado do nome da pessoa

journal.window.entities.copy.faces.source.box = no tile de vídeo da pessoa

journal.window.entities.copy.faces.stale = isto mudou desde que a página foi carregada, então nada foi salvo.

journal.window.entities.copy.faces.suggested.badge = sugerida

journal.window.entities.copy.faces.suggested.lede = o seu diário escolheu este rosto nas gravações das suas reuniões. é só uma sugestão até você dizer sim.

journal.window.entities.copy.faces.suggested.lede.photos = o seu diário escolheu esta foto de perfil nas suas reuniões. é só uma sugestão até você dizer sim.

journal.window.entities.copy.faces.suggested.title = esta pessoa é { $slot1 }?

journal.window.entities.copy.faces.unconfirmed.alt = um rosto de uma reunião que pode ser de { $slot1 }, não confirmado

journal.window.entities.copy.faces.unconfirmed.badge = não confirmado

journal.window.entities.copy.faces.undo = desfazer

journal.window.entities.copy.faces.undone = desfeito.

journal.window.entities.copy.faces.use = usar esta foto de perfil

journal.window.entities.copy.faces.yes = sim, usar esta foto de perfil

journal.window.entities.copy.grid.clear.range = limpar intervalo

journal.window.entities.copy.grid.day.one = dia

journal.window.entities.copy.grid.day.other = dias

journal.window.entities.copy.grid.default.day = dia mais recente: { $slot1 }

journal.window.entities.copy.grid.lede = { $slot1 } { $slot2 } em { $slot3 } { $slot4 }

journal.window.entities.copy.grid.range = { $slot1 } – { $slot2 }

journal.window.entities.copy.grid.show.all = mostrar todas as { $slot1 } { $slot2 }

journal.window.entities.copy.grid.title = notas ao longo do tempo

journal.window.entities.copy.grid.unit.none = nada ainda

journal.window.entities.copy.grid.unit.one = nota

journal.window.entities.copy.grid.unit.other = notas

journal.window.entities.copy.hide.pane.help = move a entidade para os ocultos, onde você pode mostrá-la de novo. as notas e as detecções dela nas facetas saem da busca, e os agentes conectados não conseguem acessá-las.

journal.window.entities.copy.obs.disclosure = mostrando os { $slot1 } momentos mais recentes de { $slot2 }

journal.window.entities.copy.obs.empty = nada com { $slot1 } ainda.

journal.window.entities.copy.obs.heading = notas

journal.window.entities.copy.obs.load.failed = não foi possível carregar estas notas. tentar novamente →

journal.window.entities.copy.obs.source.link.title = ver este dia

journal.window.entities.copy.scope.empty.action = mostrar todo o seu diário

journal.window.entities.copy.scope.empty.body = as entidades aparecem aqui conforme o seu diário guarda pessoas, lugares e projetos nesta faceta.

journal.window.entities.copy.scope.empty.title = nada em { $slot1 } ainda.

journal.window.entities.copy.scope.facet.missing = essa faceta não está mais no seu diário, então este é o seu diário inteiro.

journal.window.entities.copy.scope.showing = mostrando

journal.window.entities.copy.scope.whole.journal = todo o seu diário

journal.window.entities.copy.trust.action.failed = essa alteração de entidade não foi concluída.

journal.window.entities.copy.trust.heading = mesclagem e outros nomes

journal.window.entities.copy.trust.history.change = { $slot1 } → { $slot2 }

journal.window.entities.copy.trust.history.empty = nenhum histórico de identidade disponível ainda.

journal.window.entities.copy.trust.history.heading = histórico de versões

journal.window.entities.copy.trust.history.suggested.by = sugestão de { $slot1 }

journal.window.entities.copy.trust.history.summary = { $slot1 } · { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.identity.none = nenhuma identidade anterior

journal.window.entities.copy.trust.identity.summary = { $slot1 } · { $slot2 } · outros nomes: { $slot3 }

journal.window.entities.copy.trust.load.failed = não foi possível carregar os detalhes da mesclagem. tente novamente.

journal.window.entities.copy.trust.merge.action = ver prévia da mesclagem

journal.window.entities.copy.trust.merge.confirm = mesclar { $slot1 } em { $slot2 }? não é possível desfazer uma mesclagem.

journal.window.entities.copy.trust.merge.confirm.action = confirmar mesclagem

journal.window.entities.copy.trust.merge.done = mesclagem concluída.

journal.window.entities.copy.trust.merge.label = mesclar em

journal.window.entities.copy.trust.preview.counts = amostras de voz adicionadas: { $slot1 } · amostras após a mesclagem: { $slot2 } · notas no nome que está sendo mesclado: { $slot3 } · rótulos de falante alterados: { $slot4 } · itens de atividade alterados: { $slot5 }

journal.window.entities.copy.trust.preview.summary = aliases adicionados: { $slot1 } · e-mails adicionados: { $slot2 }

journal.window.entities.copy.trust.restore.action = restaurar esta versão

journal.window.entities.copy.trust.restore.confirm = restaurar a identidade desta versão? a identidade atual continua no histórico.

journal.window.entities.copy.trust.suggestion.summary = { $slot1 } → { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.suggestions.empty = nenhuma sugestão de mesclagem em aberto envolve esta entidade.

journal.window.entities.copy.trust.suggestions.heading = sugestões de mesclagem em aberto

journal.window.entities.copy.voice.changed = essa amostra mudou. atualize a lista antes de removê-la.

journal.window.entities.copy.voice.empty = nenhuma amostra de voz salva para esta pessoa.

journal.window.entities.copy.voice.error = não foi possível ler ou alterar essas amostras de voz. tente novamente.

journal.window.entities.copy.voice.heading = amostras de voz

journal.window.entities.copy.voice.loading = carregando amostras de voz…

journal.window.entities.copy.voice.more = mostrar mais

journal.window.entities.copy.voice.open = abrir a gravação

journal.window.entities.copy.voice.owner.notice = a sua voz é gerenciada na página de quem falou, separada das amostras de voz de outras pessoas.

journal.window.entities.copy.voice.owner.open.speakers = abrir quem falou

journal.window.entities.copy.voice.remove = remover

journal.window.entities.copy.voice.remove.cancel = manter amostra

journal.window.entities.copy.voice.remove.confirm = remover amostra

journal.window.entities.copy.voice.remove.last.confirm = remover a última amostra

journal.window.entities.copy.voice.remove.title = remover esta amostra de voz?

journal.window.entities.copy.voice.retry = tentar novamente

journal.window.entities.copy.voice.sentence = frase { $slot1 }

journal.window.entities.curation.browse.bridge.add = adicionar pistas

journal.window.entities.curation.browse.bridge.empty = nenhum nome em { $facet_name } ainda.

journal.window.entities.curation.browse.bridge.listed = { $quantity ->
        [one] { $count } destes nomes é uma pista que ajuda a situar momentos em { $facet_name }.
        [many] { $count } destes nomes são pistas que ajudam a situar momentos em { $facet_name }.
       *[other] { $count } destes nomes são pistas que ajudam a situar momentos em { $facet_name }.
    }

journal.window.entities.curation.browse.bridge.review = revisar pistas

journal.window.entities.curation.browse.bridge.shared = nenhum nome de { $facet_name } é usado como pista ainda.

journal.window.entities.curation.browse.bridge.why = ver por quê

journal.window.entities.curation.facets.add.back = adicionar de volta

journal.window.entities.curation.facets.add.back.tip.none = adiciona { $entity_name } de volta a { $facet_name }

journal.window.entities.curation.facets.add.back.tip.notes = { $quantity ->
        [one] restaura { $count } nota salva de { $facet_name }
        [many] restaura { $count } de notas salvas de { $facet_name }
       *[other] restaura { $count } notas salvas de { $facet_name }
    }

journal.window.entities.curation.facets.add.context = adicionar contexto

journal.window.entities.curation.facets.add.submit = adicionar

journal.window.entities.curation.facets.add.trigger = + adicionar a uma faceta

journal.window.entities.curation.facets.clue.pill = pista para { $facet_name }

journal.window.entities.curation.facets.clues.link = lista de pistas

journal.window.entities.curation.facets.context.placeholder = nota opcional sobre como { $entity_name } se relaciona com esta faceta

journal.window.entities.curation.facets.edit.context = editar contexto

journal.window.entities.curation.facets.keep.out = deixar de fora

journal.window.entities.curation.facets.kept.out.label = mantida fora de:

journal.window.entities.curation.facets.move = mover para…

journal.window.entities.curation.facets.none.active = não está em nenhuma faceta no momento.

journal.window.entities.curation.facets.subtitle = onde { $entity_name } se encaixa no seu diário. se uma faceta usa { $entity_name } como uma das 20 principais pistas, isso está marcado abaixo.

journal.window.entities.curation.lifecycle.delete.button = excluir

journal.window.entities.curation.lifecycle.delete.desc = move { $entity_name } e as notas salvas para a lixeira, onde você pode recuperar tudo até que seja apagado. se { $entity_name } aparecer em dias futuros, o seu diário pode detectar de novo. em vez disso, use ocultar para manter fora do seu diário.

journal.window.entities.curation.lifecycle.delete.hide.instead = ocultar em vez disso

journal.window.entities.curation.lifecycle.delete.title = excluir para a lixeira

journal.window.entities.curation.lifecycle.heading = ocultar ou excluir

journal.window.entities.curation.lifecycle.hidden.banner = { $entity_name } está em ocultos. as notas e as detecções dela nas facetas ficam fora da busca, das pistas e dos agentes conectados até você mostrar de novo.

journal.window.entities.curation.lifecycle.hide.button = ocultar

journal.window.entities.curation.lifecycle.hide.desc = tira { $entity_name } de todas as facetas e pistas. as notas e as detecções dela nas facetas saem da busca e do alcance dos agentes conectados, e o seu diário não vai trazer de volta nem mostrar nessas facetas. você pode mostrar de novo quando quiser em ocultos.

journal.window.entities.curation.lifecycle.hide.title = ocultar do seu diário

journal.window.entities.curation.lifecycle.unhide.button = mostrar de novo

journal.window.entities.curation.notes.add.facet.label = em

journal.window.entities.curation.notes.add.placeholder = escreva uma nota para o seu diário lembrar sobre { $entity_name }

journal.window.entities.curation.notes.add.submit = salvar nota

journal.window.entities.curation.notes.add.trigger = + adicionar nota

journal.window.entities.curation.notes.edit.cancel = cancelar

journal.window.entities.curation.notes.edit.helper = atualizações diárias não sobrescrevem uma nota que você editou, e reler dias antigos não traz de volta o texto anterior.

journal.window.entities.curation.notes.edit.helper.multi = atualiza esta nota em { $facets }. atualizações diárias não sobrescrevem uma nota que você editou, e reler dias antigos não traz de volta o texto anterior.

journal.window.entities.curation.notes.edit.save = salvar

journal.window.entities.curation.notes.edited.tag = editada

journal.window.entities.curation.notes.error.hide = não foi possível ocultar a nota. tente novamente.

journal.window.entities.curation.notes.error.move = não foi possível mover a nota. tente novamente.

journal.window.entities.curation.notes.error.restore = não foi possível restaurar a nota. tente novamente.

journal.window.entities.curation.notes.error.save = não foi possível salvar a nota. tente novamente.

journal.window.entities.curation.notes.filter.all = todas ({ $count })

journal.window.entities.curation.notes.hidden.restore = restaurar

journal.window.entities.curation.notes.hidden.summary = { $quantity ->
        [one] { $count } nota oculta
        [many] { $count } de notas ocultas
       *[other] { $count } notas ocultas
    }

journal.window.entities.curation.notes.hide.toast = nota ocultada das notas, da busca e das pistas.

journal.window.entities.curation.notes.hide.toast.multi = nota ocultada de { $facets }.

journal.window.entities.curation.notes.hide.undo = desfazer

journal.window.entities.curation.notes.keep.effect = mantém esta nota em { $keep_facet } e a oculta de { $other_facets }.

journal.window.entities.curation.notes.keep.heading = manter esta nota em uma faceta só

journal.window.entities.curation.notes.keep.submit = manter em { $keep_facet }

journal.window.entities.curation.notes.keep.toast = mantida em { $keep_facet }; oculta de { $other_facets }.

journal.window.entities.curation.notes.menu.edit = editar

journal.window.entities.curation.notes.menu.hide = ocultar nota

journal.window.entities.curation.notes.menu.keep = manter em uma faceta…

journal.window.entities.curation.notes.menu.label = ações da nota

journal.window.entities.curation.notes.menu.move = mover para…

journal.window.entities.curation.notes.move.effect = move esta nota para { $to_facet }. se { $entity_name } ainda não estiver em { $to_facet }, a entidade também é adicionada lá.

journal.window.entities.curation.notes.move.heading = mover esta nota para

journal.window.entities.delete.all.items.gone = { $removed_quantity ->
        [one] ela não aparece mais aqui.
        [many] elas não aparecem mais aqui.
       *[other] elas não aparecem mais aqui.
    }

journal.window.entities.delete.couldn.t.erase.that = não foi possível apagar essa entidade

journal.window.entities.delete.couldn.t.recover.that = não foi possível recuperar essa entidade

journal.window.entities.delete.detail.action.help = { $action_start }excluir{ $action_end } { $description_start }move a entidade para a lixeira, onde você pode recuperá-la até que seja apagada.{ $description_end }

journal.window.entities.delete.erased.from.your.journal = { $total_quantity ->
        [one] { $total } entidade apagada do seu diário
        [many] { $total } de entidades apagadas do seu diário
       *[other] { $total } entidades apagadas do seu diário
    }

journal.window.entities.delete.erased.of = { $processed_quantity ->
        [one] apagadas: { $processed } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
        [many] apagadas: { $processed } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
       *[other] apagadas: { $processed } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
    }

journal.window.entities.delete.facet.many.its.place.and.notes.in = { $facets_quantity ->
        [one] o lugar dela e as notas em { $facets } faceta
        [many] o lugar dela e as notas em { $facets } de facetas
       *[other] o lugar dela e as notas em { $facets } facetas
    }

journal.window.entities.delete.gone.more.many.more.are.no.longer.listed = { $gone_quantity ->
        [one] mais { $gone } não aparece mais na lista.
        [many] mais { $gone } não aparecem mais na lista.
       *[other] mais { $gone } não aparecem mais na lista.
    }

journal.window.entities.delete.items.find.after.failed.erase = { $remaining_quantity ->
        [one] procure por ela abaixo ou na lixeira.
        [many] procure por elas abaixo ou na lixeira.
       *[other] procure por elas abaixo ou na lixeira.
    }

journal.window.entities.delete.many.delete.entities = { $total_quantity ->
        [one] excluir { $total } entidade?
        [many] excluir { $total } de entidades?
       *[other] excluir { $total } entidades?
    }

journal.window.entities.delete.many.erase.entities.now = { $total_quantity ->
        [one] apagar { $total } entidade agora?
        [many] apagar { $total } de entidades agora?
       *[other] apagar { $total } entidades agora?
    }

journal.window.entities.delete.marked.many.couldn.t.be.moved.and = { $remaining_quantity ->
        [one] { $remaining } não pôde ser movida e está marcada abaixo.
        [many] { $remaining } não puderam ser movidas e estão marcadas abaixo.
       *[other] { $remaining } não puderam ser movidas e estão marcadas abaixo.
    }

journal.window.entities.delete.more.and.more = { $more_quantity ->
        [one] e mais { $more }
        [many] e mais { $more }
       *[other] e mais { $more }
    }

journal.window.entities.delete.moved.of.to.the = { $processed_quantity ->
        [one] movidas para a lixeira: { $processed } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
        [many] movidas para a lixeira: { $processed } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
       *[other] movidas para a lixeira: { $processed } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
    }

journal.window.entities.delete.moved.to.the.trash = { $total_quantity ->
        [one] { $total } entidade movida para a lixeira
        [many] { $total } de entidades movidas para a lixeira
       *[other] { $total } entidades movidas para a lixeira
    }

journal.window.entities.delete.none.still.many.are.still.in.your.journal = { $remaining_quantity ->
        [one] { $remaining } continua no seu diário, marcada abaixo.
        [many] { $remaining } continuam no seu diário, marcadas abaixo.
       *[other] { $remaining } continuam no seu diário, marcadas abaixo.
    }

journal.window.entities.delete.noun.erased.from.your.journal = entidade apagada do seu diário

journal.window.entities.delete.other.items.gone = { $other_quantity ->
        [one] a outra não aparece mais aqui.
        [many] as outras não aparecem mais aqui.
       *[other] as outras não aparecem mais aqui.
    }

journal.window.entities.delete.partial.items.not.erased = { $remaining_quantity ->
        [one] a outra não foi apagada. procure por ela abaixo ou na lixeira.
        [many] as outras não foram apagadas. procure por elas abaixo ou na lixeira.
       *[other] as outras não foram apagadas. procure por elas abaixo ou na lixeira.
    }

journal.window.entities.delete.partial.items.not.recovered = { $remaining_quantity ->
        [one] a outra continua na lixeira. de lá você pode tentar novamente.
        [many] as outras continuam na lixeira. de lá você pode tentar novamente.
       *[other] as outras continuam na lixeira. de lá você pode tentar novamente.
    }

journal.window.entities.delete.pick.label.select.name = selecionar { $entity_name }

journal.window.entities.delete.recovered.count = { $total_quantity ->
        [one] { $total } entidade recuperada
        [many] { $total } de entidades recuperadas
       *[other] { $total } entidades recuperadas
    }

journal.window.entities.delete.recovered.of = { $processed_quantity ->
        [one] recuperadas: { $processed } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
        [many] recuperadas: { $processed } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
       *[other] recuperadas: { $processed } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
    }

journal.window.entities.delete.recovered.one = entidade recuperada

journal.window.entities.delete.selected.selected = { $selected_quantity ->
        [one] { $selected } selecionada
        [many] { $selected } selecionadas
       *[other] { $selected } selecionadas
    }

journal.window.entities.delete.still.many.couldn.t.be.moved.and = { $remaining_quantity ->
        [one] não foi possível mover { $remaining }, que continua no seu diário, marcada abaixo.
        [many] não foi possível mover { $remaining }, que continuam no seu diário, marcadas abaixo.
       *[other] não foi possível mover { $remaining }, que continuam no seu diário, marcadas abaixo.
    }

journal.window.entities.detail.aliases.more = { $more_quantity ->
        [one] e mais { $more }
        [many] e mais { $more }
       *[other] e mais { $more }
    }

journal.window.entities.detail.aliases.other.names = outros nomes: { $aliases }

journal.window.entities.detail.aliases.show.fewer = mostrar menos

journal.window.entities.detail.facets.count = { $facets_quantity ->
        [one] { $facets } faceta
        [many] { $facets } de facetas
       *[other] { $facets } facetas
    }

journal.window.entities.detail.hero.clue.badge = pista de faceta

journal.window.entities.detail.hero.clue.title = este nome ajuda a organizar momentos em { $facet }.

journal.window.entities.detail.hero.duplicate.review = revisar mesclagem

journal.window.entities.detail.hero.duplicate.title = possível duplicata: { $other_name }

journal.window.entities.detail.hero.hidden.body = as notas e as detecções dela nas facetas ficam fora da busca, e os agentes conectados não conseguem acessá-las. mostrar de novo traz tudo de volta.

journal.window.entities.detail.hero.hidden.title = { $entity_name } está em ocultos

journal.window.entities.detail.hero.id.body = ainda não há notas. você pode ocultar, ou

journal.window.entities.detail.hero.id.title = este nome parece um ID

journal.window.entities.detail.id.description = este nome parece um ID.

journal.window.entities.detail.last.mentioned.date = última menção: { $day }

journal.window.entities.detail.last.mentioned.full.day = última menção: { $day }

journal.window.entities.detail.last.message.date = última mensagem: { $day }

journal.window.entities.detail.last.spoke.or.met.date = última conversa ou encontro: { $day }

journal.window.entities.detail.loading.named = carregando { $entity_name }…

journal.window.entities.detail.moments.hidden.notice = as notas ficam ocultas enquanto { $entity_name } está em ocultos. mostre de novo acima para trazê-las de volta.

journal.window.entities.detail.tab.manage = gerenciar

journal.window.entities.detail.tab.voice = voz

journal.window.entities.detail.tabs.label = seções da entidade

journal.window.entities.detected.hidden.heading = ocultos em { $facet_name }

journal.window.entities.detected.hidden.in.facet = { $hidden_quantity ->
        [one] { $hidden } nome oculto em { $facet_name }
        [many] { $hidden } de nomes ocultos em { $facet_name }
       *[other] { $hidden } nomes ocultos em { $facet_name }
    }

journal.window.entities.detected.hidden.last.detected = última detecção: { $day }

journal.window.entities.detected.hidden.reappeared = { $entity_name } ainda corresponde a { $matched_name }, uma entidade oculta.

journal.window.entities.detected.hidden.reappeared.open = abrir { $matched_name }

journal.window.entities.detected.hide.action = ocultar { $entity_name } em { $facet_name }

journal.window.entities.detected.hide.done = { $entity_name } está nos ocultos de { $facet_name }.

journal.window.entities.detected.hide.failed = não foi possível ocultar { $entity_name }. nada mudou.

journal.window.entities.detected.page.range = { $total_quantity ->
        [one] mostrando { $first }–{ $last } de { $total } entidade detectada
        [many] mostrando { $first }–{ $last } de { $total } de entidades detectadas
       *[other] mostrando { $first }–{ $last } de { $total } entidades detectadas
    }

journal.window.entities.detected.unhide.failed = não foi possível mostrar { $entity_name } de novo. nada mudou.

journal.window.entities.edit.type.leave.person.warning = deixar de ser pessoa desativa a correspondência automática de quem falou e a correspondência de rostos para fotos de perfil nesta entrada. as amostras salvas continuam no seu diário se você voltar atrás.

journal.window.entities.entity.delete.copy.again.if.your.journal.finds.it.again = se o seu diário encontrar de novo mais tarde, é adicionada como uma nova entidade.

journal.window.entities.entity.delete.copy.again.many.any.of.them.your.journal.finds = qualquer uma delas que o seu diário encontrar de novo depois é adicionada como uma nova entidade.

journal.window.entities.entity.delete.copy.back.back = voltar

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.it.right = outra coisa está alterando isso agora. tente novamente daqui a um minuto.

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right = outra coisa está alterando isto agora, então não foi movido. tente novamente em um minuto.

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right.variant2 = outra coisa está alterando isto agora, então não foi apagado. tente novamente em um minuto.

journal.window.entities.entity.delete.copy.button.delete = excluir

journal.window.entities.entity.delete.copy.cancel.cancel = cancelar

journal.window.entities.entity.delete.copy.delete.delete = excluir

journal.window.entities.entity.delete.copy.details.its.details.and.version.history = os detalhes e o histórico de versões

journal.window.entities.entity.delete.copy.done.done = concluído

journal.window.entities.entity.delete.copy.erase.now.erase.now = apagar agora

journal.window.entities.entity.delete.copy.facet.one.its.place.and.notes.in.facet = o lugar dela e as notas em 1 faceta

journal.window.entities.entity.delete.copy.facet.unknown.its.place.and.notes.in.each = o lugar dela e as notas em cada faceta em que está

journal.window.entities.entity.delete.copy.gone.it.s.no.longer.in.your = não está mais no seu diário.

journal.window.entities.entity.delete.copy.last.facet.your.journal.needs.at.least.one = seu diário precisa de pelo menos uma faceta que não esteja em pausa.

journal.window.entities.entity.delete.copy.lead.this.erases.the.entity.s.own = isto apaga, da própria entidade:

journal.window.entities.entity.delete.copy.lead.this.moves.the.entity.s.own = isto move, da própria entidade:

journal.window.entities.entity.delete.copy.move.to.trash.move.to.trash = mover para a lixeira

journal.window.entities.entity.delete.copy.open.trash.open.trash = abrir a lixeira

journal.window.entities.entity.delete.copy.other.this.wasn.t.erased.try.again = isto não foi apagado. tente novamente.

journal.window.entities.entity.delete.copy.other.this.wasn.t.moved.try.again = isto não foi movido. tente novamente.

journal.window.entities.entity.delete.copy.own.many.this.erases.each.one.s.own = isto apaga, de cada uma, os detalhes, o histórico de versões, o lugar e as notas em cada faceta e o que o seu diário guarda sobre a voz, se houver.

journal.window.entities.entity.delete.copy.own.many.this.moves.each.one.s.own = isto move, de cada uma, os detalhes, o histórico de versões, o lugar e as notas em cada faceta e o que o seu diário guarda sobre a voz, se houver.

journal.window.entities.entity.delete.copy.principal.this.is.you.so.it.can = é você, então não é possível excluir.

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and = ela sai do seu diário agora e não pode ser recuperada.

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and.variant2 = ela sai do seu diário agora e fica na lixeira; depois é apagada. você pode recuperá-la até lá.

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and = elas saem do seu diário agora e não podem ser recuperadas.

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and.variant2 = elas saem do seu diário agora e ficam na lixeira; depois são apagadas. você pode recuperar cada uma até lá.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its = o seu diário não conseguiu atualizar o registro de entidades. nada foi movido.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant2 = o seu diário não conseguiu atualizar o registro de entidades. nada foi apagado.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant3 = o seu diário não conseguiu atualizar o registro de entidades, então isto não foi movido.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant4 = o seu diário não conseguiu atualizar o registro de entidades, então isto não foi apagado.

journal.window.entities.entity.delete.copy.recover.recover = recuperar

journal.window.entities.entity.delete.copy.select.all.page.select.all.on.this.page = selecionar tudo nesta página

journal.window.entities.entity.delete.copy.select.all.select.all = selecionar tudo

journal.window.entities.entity.delete.copy.select.select = selecionar

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in = transcrições, resumos e atividades em outras partes do seu diário não são apagados e podem ainda mencioná-las.

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in.variant2 = transcrições, resumos e atividades em outras partes do seu diário ficam onde estão e podem ainda mencioná-las.

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in = transcrições, resumos e atividades em outras partes do seu diário não são apagados e podem ainda mencioná-la.

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in.variant2 = transcrições, resumos e atividades em outras partes do seu diário ficam onde estão e podem ainda mencioná-la.

journal.window.entities.entity.delete.copy.voice.unknown.what.your.journal.keeps.about.its = o que o seu diário guarda sobre a voz dela, se houver

journal.window.entities.entity.delete.copy.voice.what.your.journal.keeps.about.its = o que o seu diário guarda sobre a voz dela

journal.window.entities.examples.first.and.second = ex.: { $first_name } e { $second_name }

journal.window.entities.examples.names = ex.: { $names }

journal.window.entities.faces.chosen.alt = foto de perfil de { $entity_name }

journal.window.entities.faces.confirmed.lede = você escolheu esta foto de perfil para { $entity_name }.

journal.window.entities.faces.dismissed.lede = você escolheu deixar { $entity_name } sem foto de perfil. se surgirem outros rostos que possam ser de { $entity_name }, eles podem aparecer aqui.

journal.window.entities.faces.done.chosen = foto de perfil salva para { $entity_name }.

journal.window.entities.faces.done.dismissed = sem foto de perfil para { $entity_name }.

journal.window.entities.faces.done.rejected = ok, esse rosto não é de { $entity_name }.

journal.window.entities.faces.face.alt = um rosto de uma reunião em { $day } que pode ser de { $entity_name }

journal.window.entities.faces.facet.hint = escolha uma foto de perfil para { $entity_name }

journal.window.entities.faces.from.day = de uma reunião em { $day }

journal.window.entities.faces.from.photo.day = de uma foto em { $day }

journal.window.entities.faces.meeting.alt.photos = uma foto de perfil de uma reunião em { $day } que pode ser de { $entity_name }

journal.window.entities.faces.not.them = não é { $entity_name }

journal.window.entities.faces.photo.alt = uma foto de perfil vinda de uma foto em { $day } que pode ser de { $entity_name }

journal.window.entities.faces.possible.lede = estes rostos das suas reuniões podem ser de { $entity_name }. nenhum é usado até você escolher um.

journal.window.entities.faces.possible.lede.photos = estas fotos de perfil das suas reuniões ou fotos podem ser de { $entity_name }. nenhuma é usada até você escolher uma.

journal.window.entities.faces.possible.title = escolha uma foto de perfil para { $entity_name }

journal.window.entities.faces.suggested.title = esta pessoa é { $entity_name }?

journal.window.entities.faces.unconfirmed.alt = um rosto de uma reunião que pode ser de { $entity_name }, não confirmado

journal.window.entities.faces.unconfirmed.alt.photos = uma foto de perfil de uma reunião ou foto que pode ser de { $entity_name }, não confirmada

journal.window.entities.facet.detach.confirm = desassociar { $entity_name } de { $facet_name }? continua no seu diário e você pode reassociar a qualquer momento.

journal.window.entities.facet.detach.confirm.many = { $total_quantity ->
        [one] desassociar { $total } entidade de { $facet_name }? ela continua no seu diário e você pode reassociá-la a qualquer momento.
        [many] desassociar { $total } de entidades de { $facet_name }? elas continuam no seu diário e você pode reassociá-las a qualquer momento.
       *[other] desassociar { $total } entidades de { $facet_name }? elas continuam no seu diário e você pode reassociá-las a qualquer momento.
    }

journal.window.entities.facet.detach.done = desassociação de { $facet_name } concluída. { $entity_name } continua no seu diário.

journal.window.entities.facet.detach.set.done = { $total_quantity ->
        [one] { $total } entidade desassociada de { $facet_name }. ela continua no seu diário.
        [many] { $total } de entidades desassociadas de { $facet_name }. elas continuam no seu diário.
       *[other] { $total } entidades desassociadas de { $facet_name }. elas continuam no seu diário.
    }

journal.window.entities.facet.detach.set.none = não foi possível desassociar nada de { $facet_name }.

journal.window.entities.facet.detach.set.part = { $total_quantity ->
        [one] desassociada { $done } de { $total } entidade de { $facet_name }.
        [many] desassociadas { $done } de { $total } de entidades de { $facet_name }.
       *[other] desassociadas { $done } de { $total } entidades de { $facet_name }.
    }

journal.window.entities.facet.detach.set.still = { $remaining_quantity ->
        [one] { $remaining } não pôde ser desassociada e continua selecionada, então você pode tentar novamente.
        [many] { $remaining } não puderam ser desassociadas e continuam selecionadas, então você pode tentar novamente.
       *[other] { $remaining } não puderam ser desassociadas e continuam selecionadas, então você pode tentar novamente.
    }

journal.window.entities.facet.empty.heading = nada em { $facet_name } ainda.

journal.window.entities.facet.membership.list = em { $leading_facets } e { $final_facet }

journal.window.entities.facet.membership.single = em { $facet_name }

journal.window.entities.field.label.alternative.names.akas = outros nomes (aliases)

journal.window.entities.field.label.description = descrição

journal.window.entities.field.label.name = nome

journal.window.entities.field.label.type = tipo

journal.window.entities.field.placeholder.alias1.alias2.alias3 = alias1, alias2, alias3

journal.window.entities.field.placeholder.e.g.lead.engineer.on.the = ex.: liderança de engenharia no projeto, principal contato de vendas…

journal.window.entities.field.placeholder.enter.description = digite a descrição…

journal.window.entities.field.placeholder.search.entities = buscar entidades…

journal.window.entities.field.placeholder.type.a.name.to.find.it = digite um nome para encontrar

journal.window.entities.folder.all = todas

journal.window.entities.folder.companies = empresas

journal.window.entities.folder.duplicates = possíveis duplicatas

journal.window.entities.folder.hidden = ocultos

journal.window.entities.folder.other = outros

journal.window.entities.folder.people = pessoas

journal.window.entities.folder.projects = projetos

journal.window.entities.folder.tools = ferramentas

journal.window.entities.heading.couldn.t.load.entities = Não foi possível carregar as entidades

journal.window.entities.heading.that.search.couldn.t.be.run = não foi possível fazer essa busca

journal.window.entities.heading.this.entity.couldn.t.be.loaded = não foi possível carregar esta entidade

journal.window.entities.hide.already.absent.count = { $existing_quantity ->
        [one] { $existing } já estava oculta ou não existia mais.
        [many] { $existing } já estavam ocultas ou não existiam mais.
       *[other] { $existing } já estavam ocultas ou não existiam mais.
    }

journal.window.entities.hide.detail.action.help = { $action_start }ocultar{ $action_end } { $description_start }move a entidade para os ocultos, onde você pode mostrá-la de novo. as notas e as detecções dela nas facetas saem da busca, e os agentes conectados não conseguem acessá-las.{ $description_end }

journal.window.entities.hide.done.count = { $hidden_quantity ->
        [one] { $hidden } entidade ocultada.
        [many] { $hidden } de entidades ocultadas.
       *[other] { $hidden } entidades ocultadas.
    }

journal.window.entities.hide.partial = { $remaining_quantity ->
        [one] ocultadas: { $hidden_quantity ->
                [one] { $hidden }
                [many] { $hidden }
               *[other] { $hidden }
            } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }. a restante não foi ocultada.
        [many] ocultadas: { $hidden_quantity ->
                [one] { $hidden }
                [many] { $hidden }
               *[other] { $hidden }
            } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }. as restantes não foram ocultadas.
       *[other] ocultadas: { $hidden_quantity ->
                [one] { $hidden }
                [many] { $hidden }
               *[other] { $hidden }
            } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }. as restantes não foram ocultadas.
    }

journal.window.entities.hide.paused.records = { $records_quantity ->
        [one] a ocultação está em pausa: { $records } item no seu diário não pode ser lido ({ $paths }).
        [many] a ocultação está em pausa: { $records } de itens no seu diário não podem ser lidos ({ $paths }).
       *[other] a ocultação está em pausa: { $records } itens no seu diário não podem ser lidos ({ $paths }).
    }

journal.window.entities.hide.progress = { $done_quantity ->
        [one] ocultando… { $done } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
        [many] ocultando… { $done } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
       *[other] ocultando… { $done } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
    }

journal.window.entities.hide.record.error = não foi possível ocultá-las: um item no seu diário não pode ser lido ({ $record_detail }).

journal.window.entities.hide.selection.count = { $selected_quantity ->
        [one] ocultar { $selected }
        [many] ocultar { $selected }
       *[other] ocultar { $selected }
    }

journal.window.entities.hide.selection.progress = { $done_quantity ->
        [one] ocultando… { $done } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
        [many] ocultando… { $done } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
       *[other] ocultando… { $done } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
    }

journal.window.entities.hide.undo.done = { $restored_quantity ->
        [one] { $restored } entidade restaurada.
        [many] { $restored } de entidades restauradas.
       *[other] { $restored } entidades restauradas.
    }

journal.window.entities.hide.undo.help = { $hidden_quantity ->
        [one] desfazer restaura a entidade, facetas incluídas. ela também fica em ocultos, para quando você quiser.
        [many] desfazer restaura as entidades, facetas incluídas. elas também ficam em ocultos, para quando você quiser.
       *[other] desfazer restaura as entidades, facetas incluídas. elas também ficam em ocultos, para quando você quiser.
    }

journal.window.entities.hide.undo.partial = { $failed_quantity ->
        [one] restauradas: { $restored_quantity ->
                [one] { $restored }
                [many] { $restored }
               *[other] { $restored }
            } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }. { $failed } não pôde ser restaurada; continua em ocultos.
        [many] restauradas: { $restored_quantity ->
                [one] { $restored }
                [many] { $restored }
               *[other] { $restored }
            } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }. { $failed } não puderam ser restauradas; continuam em ocultos.
       *[other] restauradas: { $restored_quantity ->
                [one] { $restored }
                [many] { $restored }
               *[other] { $restored }
            } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }. { $failed } não puderam ser restauradas; continuam em ocultos.
    }

journal.window.entities.hide.undo.progress = { $restored_quantity ->
        [one] restaurando… { $restored } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
        [many] restaurando… { $restored } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
       *[other] restaurando… { $restored } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
    }

journal.window.entities.hide.undo.records.missing.one.entity = { $records_quantity ->
        [one] pode ter voltado sem todas as facetas: { $records } item no seu diário não pode ser lido ({ $paths }).
        [many] pode ter voltado sem todas as facetas: { $records } de itens no seu diário não podem ser lidos ({ $paths }).
       *[other] pode ter voltado sem todas as facetas: { $records } itens no seu diário não podem ser lidos ({ $paths }).
    }

journal.window.entities.hide.undo.records.missing.several.entities = { $records_quantity ->
        [one] algumas podem ter voltado sem todas as facetas: { $records } item no seu diário não pode ser lido ({ $paths }).
        [many] algumas podem ter voltado sem todas as facetas: { $records } de itens no seu diário não podem ser lidos ({ $paths }).
       *[other] algumas podem ter voltado sem todas as facetas: { $records } itens no seu diário não podem ser lidos ({ $paths }).
    }

journal.window.entities.hide.undo.stopped = { $restored_quantity ->
        [one] o desfazer parou depois de restaurar { $restored } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }. as restantes continuam em ocultos.
        [many] o desfazer parou depois de restaurar { $restored } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }. as restantes continuam em ocultos.
       *[other] o desfazer parou depois de restaurar { $restored } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }. as restantes continuam em ocultos.
    }

journal.window.entities.link.label.back.to.entities = ← voltar às entidades

journal.window.entities.link.label.edit = editar

journal.window.entities.link.label.in.all.facets = em todas as facetas →

journal.window.entities.linkedin.connected = conexão no LinkedIn em { $day }

journal.window.entities.linkedin.failed = não foi possível alterar isso. tente novamente.

journal.window.entities.linkedin.heading = da sua importação do LinkedIn

journal.window.entities.linkedin.listed.both = em { $day }, o LinkedIn listava { $title } em { $company }

journal.window.entities.linkedin.listed.one = em { $day }, o LinkedIn listava { $value }

journal.window.entities.linkedin.not.them = não é essa pessoa

journal.window.entities.linkedin.open = abrir o dia em que vocês se conectaram

journal.window.entities.linkedin.removed = você disse que a conexão do LinkedIn com este nome é de outra pessoa.

journal.window.entities.linkedin.undo = desfazer

journal.window.entities.list.heading.facet = entidades em { $facet_name }

journal.window.entities.list.last.mentioned.short.day = última menção { $day }

journal.window.entities.list.page.range = { $first }–{ $last } de { $total }

journal.window.entities.list.results.count = { $matched_quantity ->
        [one] { $matched } de { $total_quantity ->
                [one] { $total } entidade
                [many] { $total } de entidades
               *[other] { $total } entidades
            }
        [many] { $matched } de { $total_quantity ->
                [one] { $total } entidade
                [many] { $total } de entidades
               *[other] { $total } entidades
            }
       *[other] { $matched } de { $total_quantity ->
                [one] { $total } entidade
                [many] { $total } de entidades
               *[other] { $total } entidades
            }
    }

journal.window.entities.list.select.all.count = { $total_quantity ->
        [one] selecionar todas ({ $total })
        [many] selecionar todas ({ $total })
       *[other] selecionar todas ({ $total })
    }

journal.window.entities.list.select.page.count = { $total_quantity ->
        [one] selecionar { $total } nesta página
        [many] selecionar { $total } nesta página
       *[other] selecionar { $total } nesta página
    }

journal.window.entities.list.selected.count = { $selected_quantity ->
        [one] { $selected } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            } selecionada
        [many] { $selected } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            } selecionadas
       *[other] { $selected } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            } selecionadas
    }

journal.window.entities.list.sort.name = por nome

journal.window.entities.list.sort.recent = recentes

journal.window.entities.list.sort.type = por tipo

journal.window.entities.merge.confirm.none = mesclar

journal.window.entities.merge.confirm.selection = { $selected_quantity ->
        [one] mesclar { $selected }
        [many] mesclar { $selected }
       *[other] mesclar { $selected }
    }

journal.window.entities.merge.evidence.meeting.photos = fotos de reuniões sugerem que podem ser a mesma pessoa.

journal.window.entities.merge.evidence.name.variant = os dois nomes são parecidos

journal.window.entities.merge.evidence.same.email = as duas têm o mesmo endereço de e-mail

journal.window.entities.merge.evidence.shared.alias = as duas são conhecidas pelo mesmo nome

journal.window.entities.merge.keep.done = { $total_quantity ->
        [one] { $total } par mantido separado.
        [many] { $total } de pares mantidos separados.
       *[other] { $total } pares mantidos separados.
    }

journal.window.entities.merge.keep.none = manter separadas

journal.window.entities.merge.keep.partial = { $failed_quantity ->
        [one] mantidos separados: { $processed_quantity ->
                [one] { $processed }
                [many] { $processed }
               *[other] { $processed }
            } de { $total_quantity ->
                [one] { $total } par
                [many] { $total } de pares
               *[other] { $total } pares
            }. { $failed } ainda está na lista.
        [many] mantidos separados: { $processed_quantity ->
                [one] { $processed }
                [many] { $processed }
               *[other] { $processed }
            } de { $total_quantity ->
                [one] { $total } par
                [many] { $total } de pares
               *[other] { $total } pares
            }. { $failed } ainda estão na lista.
       *[other] mantidos separados: { $processed_quantity ->
                [one] { $processed }
                [many] { $processed }
               *[other] { $processed }
            } de { $total_quantity ->
                [one] { $total } par
                [many] { $total } de pares
               *[other] { $total } pares
            }. { $failed } ainda estão na lista.
    }

journal.window.entities.merge.keep.progress = { $total_quantity ->
        [one] mantendo { $total } par separado…
        [many] mantendo { $total } de pares separados…
       *[other] mantendo { $total } pares separados…
    }

journal.window.entities.merge.keep.selection = { $selected_quantity ->
        [one] manter { $selected } separado
        [many] manter { $selected } separados
       *[other] manter { $selected } separados
    }

journal.window.entities.merge.merge.done = { $total_quantity ->
        [one] { $total } par mesclado.
        [many] { $total } de pares mesclados.
       *[other] { $total } pares mesclados.
    }

journal.window.entities.merge.merge.partial = { $failed_quantity ->
        [one] mesclados: { $processed_quantity ->
                [one] { $processed }
                [many] { $processed }
               *[other] { $processed }
            } de { $total_quantity ->
                [one] { $total } par
                [many] { $total } de pares
               *[other] { $total } pares
            }. { $failed } não pôde ser mesclado.
        [many] mesclados: { $processed_quantity ->
                [one] { $processed }
                [many] { $processed }
               *[other] { $processed }
            } de { $total_quantity ->
                [one] { $total } par
                [many] { $total } de pares
               *[other] { $total } pares
            }. { $failed } não puderam ser mesclados.
       *[other] mesclados: { $processed_quantity ->
                [one] { $processed }
                [many] { $processed }
               *[other] { $processed }
            } de { $total_quantity ->
                [one] { $total } par
                [many] { $total } de pares
               *[other] { $total } pares
            }. { $failed } não puderam ser mesclados.
    }

journal.window.entities.merge.pair.confirm.aria = { $pairs_quantity ->
        [one] mesclar { $pairs } par?
        [many] mesclar { $pairs } de pares?
       *[other] mesclar { $pairs } pares?
    }

journal.window.entities.merge.pair.confirm.heading = { $pairs_quantity ->
        [one] mesclar { $pairs } par?
        [many] mesclar { $pairs } de pares?
       *[other] mesclar { $pairs } pares?
    }

journal.window.entities.merge.preview.direction = mesclagem de { $source_name } em { $target_name }

journal.window.entities.merge.preview.direction.keep.aka = mesclagem de { $source_name } em { $target_name } · mantém "{ $source_name }" como outro nome

journal.window.entities.merge.preview.failed = não foi possível carregar a prévia da mesclagem. nada foi alterado.

journal.window.entities.merge.progress = { $done_quantity ->
        [one] mesclando… { $done } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
        [many] mesclando… { $done } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
       *[other] mesclando… { $done } de { $total_quantity ->
                [one] { $total }
                [many] { $total }
               *[other] { $total }
            }
    }

journal.window.entities.merge.progress.initial = { $total_quantity ->
        [one] mesclando… 0 de { $total }
        [many] mesclando… 0 de { $total }
       *[other] mesclando… 0 de { $total }
    }

journal.window.entities.merge.suggestion.facets = em { $facets }

journal.window.entities.merge.unmerged.pair.count = { $pairs_quantity ->
        [one] mais { $pairs } par sai da lista sem mesclar: ele inclui uma entidade já mesclada acima.
        [many] mais { $pairs } de pares saem da lista sem mesclar: cada um inclui uma entidade já mesclada acima.
       *[other] mais { $pairs } pares saem da lista sem mesclar: cada um inclui uma entidade já mesclada acima.
    }

journal.window.entities.message.it.may.already.be.back.in = talvez já tenha voltado para o seu diário. recarregue para verificar.

journal.window.entities.message.it.may.already.be.erased.reload = talvez já tenha sido apagada. recarregue para verificar.

journal.window.entities.message.it.may.already.be.in.the = talvez já esteja na lixeira. recarregue para verificar.

journal.window.entities.message.it.s.back.in.your.journal = voltou para o seu diário.

journal.window.entities.message.it.s.in.the.trash.you = está na lixeira. de lá você pode tentar novamente.

journal.window.entities.message.it.s.still.in.the.trash = continua na lixeira. de lá você pode tentar novamente.

journal.window.entities.message.it.s.still.in.your.journal = continua no seu diário.

journal.window.entities.message.they.may.already.be.back.in = talvez já tenham voltado para o seu diário. recarregue para verificar.

journal.window.entities.message.they.may.already.be.erased.reload = talvez já tenham sido apagadas. recarregue para verificar.

journal.window.entities.message.they.may.already.be.in.the = talvez já estejam na lixeira. recarregue para verificar.

journal.window.entities.message.they.re.back.in.your.journal = voltaram para o seu diário.

journal.window.entities.message.they.re.still.in.the.trash = continuam na lixeira. de lá você pode tentar novamente.

journal.window.entities.notes.count = { $notes_quantity ->
        [one] { $notes } nota
        [many] { $notes } de notas
       *[other] { $notes } notas
    }

journal.window.entities.notes.none = sem notas

journal.window.entities.observation.coverage = { $observations_quantity ->
        [one] { $observations } nota em { $days_quantity ->
                [one] { $days } dia
                [many] { $days } de dias
               *[other] { $days } dias
            }
        [many] { $observations } de notas em { $days_quantity ->
                [one] { $days } dia
                [many] { $days } de dias
               *[other] { $days } dias
            }
       *[other] { $observations } notas em { $days_quantity ->
                [one] { $days } dia
                [many] { $days } de dias
               *[other] { $days } dias
            }
    }

journal.window.entities.observation.disclosure = { $visible_quantity ->
        [one] mostrando a { $visible } mais recente de { $total_quantity ->
                [one] { $total } nota
                [many] { $total } de notas
               *[other] { $total } notas
            }
        [many] mostrando as { $visible } mais recentes de { $total_quantity ->
                [one] { $total } nota
                [many] { $total } de notas
               *[other] { $total } notas
            }
       *[other] mostrando as { $visible } mais recentes de { $total_quantity ->
                [one] { $total } nota
                [many] { $total } de notas
               *[other] { $total } notas
            }
    }

journal.window.entities.observation.grid.count = { $quantity ->
        [one] { $count } nota
        [many] { $count } de notas
       *[other] { $count } notas
    }

journal.window.entities.observation.latest.day = dia mais recente: { $day }

journal.window.entities.observation.none.with.entity = nada com { $entity_name } ainda.

journal.window.entities.observation.none.with.entity.shared = nenhuma nota sobre { $entity_name } aqui ainda. os vínculos acima vêm de eventos em comum.

journal.window.entities.observation.range = { $start_day } – { $end_day }

journal.window.entities.observation.show.all = { $observations_quantity ->
        [one] mostrar { $observations } nota
        [many] mostrar todas as { $observations } de notas
       *[other] mostrar todas as { $observations } notas
    }

journal.window.entities.response.alias.conflict = O alias '{ $alias }' entra em conflito com a entidade '{ $conflicting_name }'.

journal.window.entities.response.alias.conflict.rename = O alias '{ $alias }' entra em conflito com a entidade '{ $conflicting_name }'

journal.window.entities.response.ambiguity.dismiss.status = não é possível dispensar uma ambiguidade com o estado { $ambiguity_status }

journal.window.entities.response.ambiguity.file.corrupt = o arquivo de ambiguidade { $file_path } contém uma linha corrompida

journal.window.entities.response.candidate.facet.already.exists = A faceta '{ $facet }' já existe

journal.window.entities.response.candidate.facet.candidate.accept.failed = falha ao aceitar o candidato

journal.window.entities.response.candidate.facet.candidate.dismiss.failed = falha ao dispensar o candidato

journal.window.entities.response.candidate.facet.candidate.read.failed = falha ao ler o candidato

journal.window.entities.response.candidate.facet.facet.creation.failed = falha ao criar a faceta

journal.window.entities.response.candidate.facet.facet.lookup.failed = falha ao consultar a faceta

journal.window.entities.response.candidate.facet.slug.invalid = Nome de faceta inválido '{ $facet }': deve estar em minúsculas, começar com uma letra e conter apenas letras, dígitos, hífens ou sublinhados

journal.window.entities.response.candidate.not.found = candidato não encontrado

journal.window.entities.response.candidate.record.missing = a mesclagem candidata não tem um item ativo correspondente

journal.window.entities.response.candidate.status.accept = não é possível aceitar um candidato com o estado{ $slot1 }{ $status }

journal.window.entities.response.candidate.status.dismiss = não é possível dispensar um candidato com o estado{ $slot1 }{ $status }

journal.window.entities.response.candidate.status.preview = não é possível ver a prévia de um candidato com o estado{ $slot1 }{ $status }

journal.window.entities.response.delete.refusal.ambiguities.unreadable = não foi possível ler os itens de ambiguidade do seu diário

journal.window.entities.response.delete.refusal.bad.request = não foi possível ler essa solicitação de exclusão

journal.window.entities.response.delete.refusal.busy = o seu diário está ocupado; tente novamente daqui a pouco

journal.window.entities.response.delete.refusal.failed = o seu diário não conseguiu mover para a lixeira

journal.window.entities.response.delete.refusal.gone = essa entidade não está no seu diário

journal.window.entities.response.delete.refusal.link.unreadable = não foi possível ler um vínculo de faceta

journal.window.entities.response.delete.refusal.principal = não é possível excluir a entidade que representa você

journal.window.entities.response.delete.refusal.record.damaged = não foi possível atualizar o registro de entidades excluídas do seu diário

journal.window.entities.response.detail.access.denied = acesso negado

journal.window.entities.response.detail.after.id.and.offset.cannot.be.used.together = { $slot1 } e offset não podem ser usados juntos

journal.window.entities.response.detail.after.id.must.be.a.non.negative.integer = { $slot1 } deve ser um inteiro não negativo

journal.window.entities.response.detail.aka.is.required = aka é obrigatório

journal.window.entities.response.detail.ambiguity.dismiss.failed = falha ao dispensar a ambiguidade

journal.window.entities.response.detail.ambiguity.id.is.required = { $slot1 } é obrigatório

journal.window.entities.response.detail.ambiguity.not.found = ambiguidade não encontrada

journal.window.entities.response.detail.ambiguity.read.failed = falha ao ler a ambiguidade

journal.window.entities.response.detail.ambiguity.resolve.failed = falha ao resolver a ambiguidade

journal.window.entities.response.detail.batch.block.failed = falha no bloqueio em lote

journal.window.entities.response.detail.batch.unblock.failed = falha no desbloqueio em lote

journal.window.entities.response.detail.body.is.not.valid.json = o corpo não é um { $slot1 } válido

journal.window.entities.response.detail.body.must.be.a.json.object = o corpo deve ser um objeto { $slot1 }

journal.window.entities.response.detail.candidate.read.failed = falha ao ler o candidato

journal.window.entities.response.detail.content.is.required = o conteúdo é obrigatório

journal.window.entities.response.detail.couldn.t.hide.entity = não foi possível ocultar a entidade

journal.window.entities.response.detail.couldn.t.unhide.entity = não foi possível mostrar a entidade de novo

journal.window.entities.response.detail.day.is.required = o dia é obrigatório

journal.window.entities.response.detail.description.is.required = a descrição é obrigatória

journal.window.entities.response.detail.detected.entity.activity.is.unavailable = a atividade da entidade detectada está indisponível

journal.window.entities.response.detail.detected.entity.not.found = entidade detectada não encontrada

journal.window.entities.response.detail.detected.entity.save.failed = falha ao salvar a entidade detectada

journal.window.entities.response.detail.detected.entity.update.failed = falha ao atualizar a entidade detectada

journal.window.entities.response.detail.detected.read.failed = falha ao ler as detecções

journal.window.entities.response.detail.detections.can.t.be.shown.here.which.names.are = não é possível mostrar as detecções aqui: não foi possível ler quais nomes estão ocultos

journal.window.entities.response.detail.entity.alias.update.failed = falha ao atualizar o alias da entidade

journal.window.entities.response.detail.entity.already.exists = a entidade já existe

journal.window.entities.response.detail.entity.already.exists.in.destination.facet.use.merge.to = A entidade já existe na faceta de destino. Use { $slot1 } para mesclar.

journal.window.entities.response.detail.entity.busy = entidade ocupada

journal.window.entities.response.detail.entity.create.failed = falha ao criar a entidade

journal.window.entities.response.detail.entity.data.directory.not.found.in.source.facet = Diretório de dados da entidade não encontrado na faceta de origem.

journal.window.entities.response.detail.entity.description.update.failed = falha ao atualizar a descrição da entidade

journal.window.entities.response.detail.entity.detach.failed = falha ao desassociar a entidade

journal.window.entities.response.detail.entity.hidden = entidade oculta

journal.window.entities.response.detail.entity.id.is.required = { $slot1 } é obrigatório

journal.window.entities.response.detail.entity.is.required = a entidade é obrigatória

journal.window.entities.response.detail.entity.move.failed = falha ao mover a entidade

journal.window.entities.response.detail.entity.name.is.invalid = o nome da entidade é inválido

journal.window.entities.response.detail.entity.not.found = entidade não encontrada

journal.window.entities.response.detail.entity.not.found.in.facet = Entidade não encontrada na faceta

journal.window.entities.response.detail.entity.not.found.variant2 = Entidade não encontrada

journal.window.entities.response.detail.entity.read.failed = falha ao ler a entidade

journal.window.entities.response.detail.entity.restore.failed = falha ao restaurar a entidade

journal.window.entities.response.detail.entity.search.index.is.busy = o índice de busca de entidades está ocupado

journal.window.entities.response.detail.entity.search.index.is.stale = o índice de busca de entidades está desatualizado

journal.window.entities.response.detail.entity.search.index.is.unavailable = o índice de busca de entidades está indisponível

journal.window.entities.response.detail.entity.update.failed = falha ao atualizar a entidade

journal.window.entities.response.detail.entity.with.this.name.already.exists.in.facet = Já existe uma entidade com este nome na faceta

journal.window.entities.response.detail.evidence.is.required = o indício é obrigatório

journal.window.entities.response.detail.exclude.name.is.required = { $slot1 } é obrigatório

journal.window.entities.response.detail.facet.is.required = a faceta é obrigatória

journal.window.entities.response.detail.facet.not.found = faceta não encontrada

journal.window.entities.response.detail.facet.read.failed = falha ao ler a faceta

journal.window.entities.response.detail.from.facet.is.required = { $slot1 } é obrigatório

journal.window.entities.response.detail.grid.read.failed = falha ao ler a grade

journal.window.entities.response.detail.group.resolve.failed = falha ao resolver o grupo

journal.window.entities.response.detail.hidden.must.be.include.exclude.or.only = { $slot1 } deve ser { $slot2 }, { $slot3 } ou { $slot4 }

journal.window.entities.response.detail.history.read.failed = falha ao ler o histórico

journal.window.entities.response.detail.history.version.was.not.found = versão do histórico não encontrada

journal.window.entities.response.detail.ids.elements.must.be.strings = os elementos de ids devem ser strings

journal.window.entities.response.detail.ids.is.required = ids é obrigatório

journal.window.entities.response.detail.ids.must.be.an.array = ids deve ser um array

journal.window.entities.response.detail.index.plate.task.failed = falha na tarefa do índice

journal.window.entities.response.detail.invalid.detected.entity = entidade detectada inválida

journal.window.entities.response.detail.invalid.target.kind = tipo de alvo inválido

journal.window.entities.response.detail.journal.read.failed = falha ao ler o diário

journal.window.entities.response.detail.limit.bounded.two.hundred = limit deve estar entre 0 e 200

journal.window.entities.response.detail.limit.is.required = limit é obrigatório

journal.window.entities.response.detail.limit.must.be.an.integer = limit deve ser um número inteiro

journal.window.entities.response.detail.member.ids.is.required = { $slot1 } é obrigatório

journal.window.entities.response.detail.member.ids.must.contain.only.strings = { $slot1 } deve conter apenas strings

journal.window.entities.response.detail.member.ids.must.not.be.empty = { $slot1 } não pode estar vazio

journal.window.entities.response.detail.merge.candidate.accept.failed = falha ao aceitar a mesclagem candidata

journal.window.entities.response.detail.merge.candidate.dismiss.failed = falha ao dispensar a mesclagem candidata

journal.window.entities.response.detail.merge.candidate.record.failed = falha ao registrar a mesclagem candidata

journal.window.entities.response.detail.merge.commit.failed = falha ao concluir a mesclagem

journal.window.entities.response.detail.merge.preview.failed = falha na prévia da mesclagem

journal.window.entities.response.detail.missing.name.key = falta { $slot1 }

journal.window.entities.response.detail.name.is.required = o nome é obrigatório

journal.window.entities.response.detail.no.data.provided = Nenhum dado fornecido

journal.window.entities.response.detail.observation.content.cannot.be.empty = o conteúdo da observação não pode estar vazio

journal.window.entities.response.detail.observation.entity.lookup.failed = falha ao consultar a entidade da observação

journal.window.entities.response.detail.offset.must.be.a.non.negative.integer = offset deve ser um inteiro não negativo

journal.window.entities.response.detail.offset.must.not.be.negative = offset não pode ser negativo

journal.window.entities.response.detail.old.name.and.new.name.are.required = { $slot1 } e { $slot2 } são obrigatórios

journal.window.entities.response.detail.operation.is.required = a operação é obrigatória

journal.window.entities.response.detail.operation.must.be.a.string = a operação deve ser uma string

journal.window.entities.response.detail.recorded.entity.choice.is.absent.from.this.facet = a entidade registrada como escolha não está nesta faceta

journal.window.entities.response.detail.recorded.entity.choice.is.hidden = a entidade registrada como escolha está oculta

journal.window.entities.response.detail.request.body.could.not.be.read = não foi possível ler o corpo da solicitação

journal.window.entities.response.detail.resolution.task.failed = falha na tarefa de resolução

journal.window.entities.response.detail.restore.is.not.available = a restauração não está disponível

journal.window.entities.response.detail.review.item.not.found = item de revisão não encontrado

journal.window.entities.response.detail.review.read.failed = falha ao ler a revisão

journal.window.entities.response.detail.review.restore.failed = falha ao restaurar a revisão

journal.window.entities.response.detail.review.sweep.failed = falha na varredura de revisão

journal.window.entities.response.detail.revision.is.required = a revisão é obrigatória

journal.window.entities.response.detail.since.must.be.a.yyyymmdd.day = since deve ser um dia { $slot1 }

journal.window.entities.response.detail.sort.must.be.activity.or.name = { $slot1 } deve ser { $slot2 } ou { $slot3 }

journal.window.entities.response.detail.source.and.target.resolve.to.the.same.entity = a origem e o alvo resolvem para a mesma entidade.

journal.window.entities.response.detail.source.is.required = a origem é obrigatória

journal.window.entities.response.detail.source.slug.is.required = { $slot1 } é obrigatório

journal.window.entities.response.detail.status.must.be.open.or.resolved = { $slot1 } deve ser { $slot2 } ou { $slot3 }

journal.window.entities.response.detail.suggestions.are.busy.try.again = as sugestões estão ocupadas; tente novamente

journal.window.entities.response.detail.target.is.required = o alvo é obrigatório

journal.window.entities.response.detail.target.slug.is.required = { $slot1 } é obrigatório

journal.window.entities.response.detail.the.name.couldn.t.be.changed.so.nothing.changed = não foi possível alterar o nome, então nada mudou

journal.window.entities.response.detail.the.names.hidden.in.this.facet.can.t.be = não foi possível ler os nomes ocultos nesta faceta, então nada mudou

journal.window.entities.response.detail.this.entity.is.hidden.so.its.names.can.t = esta entidade está oculta, então os nomes dela não podem ser alterados até você mostrá-la de novo

journal.window.entities.response.detail.this.entity.is.hidden.unhide.it.in.the.entities = Esta entidade está oculta. Mostre-a de novo primeiro na página de entidades.

journal.window.entities.response.detail.to.facet.is.required = { $slot1 } é obrigatório

journal.window.entities.response.detail.type.and.name.are.required = Tipo e nome são obrigatórios

journal.window.entities.response.detail.type.is.required = o tipo é obrigatório

journal.window.entities.response.detail.type.must.be.a.canonical.entity.type.or.other = o tipo deve ser um tipo de entidade canônico ou other

journal.window.entities.response.detail.version.id.is.required = { $slot1 } é obrigatório

journal.window.entities.response.entity.exists = A entidade '{ $entity_name }' já existe

journal.window.entities.response.entity.merged.permanent = '{ $merged_id }' foi mesclada em '{ $survivor_id }'. Não é possível desfazer mesclagens, então esse nome não pode ser adicionado como uma nova entidade; use '{ $survivor_id }'.

journal.window.entities.response.entity.missing = Entidade '{ $entity_id }' não encontrada

journal.window.entities.response.entity.type.invalid = Tipo de entidade inválido { $entity_type }

journal.window.entities.response.entity.type.invalid.query = Tipo de entidade inválido: { $entity_type }

journal.window.entities.response.entity.type.invalid.write = Tipo de entidade inválido '{ $entity_type }'

journal.window.entities.response.facet.entity.missing = '{ $entity_name }' não está nesta faceta. primeiro adicione aqui, depois escreva notas a respeito.

journal.window.entities.response.ids.count.invalid = número de ids inválido: { $id_count }

journal.window.entities.response.merge.refusal.both.principal = não é possível mesclar: as duas estão marcadas como você.

journal.window.entities.response.merge.refusal.person.type = não é possível mesclar uma pessoa em algo que não é uma pessoa.

journal.window.entities.response.merge.refusal.principal.type = não é possível mesclar você em algo que não é uma pessoa.

journal.window.entities.response.merge.refusal.same.entity = A origem e o alvo devem ser entidades diferentes.

journal.window.entities.response.merge.refusal.source.hidden = não é possível mesclar algo que está oculto. mostre de novo primeiro.

journal.window.entities.response.merge.refusal.source.missing = Entidade de origem não encontrada:{ $slot1 }{ $id }

journal.window.entities.response.merge.refusal.target.hidden = não é possível mesclar em algo que está oculto. mostre de novo primeiro.

journal.window.entities.response.merge.refusal.target.missing = Entidade alvo não encontrada:{ $slot1 }{ $id }

journal.window.entities.response.merge.repair = Entre em contato com um operador para reparar esta mesclagem.

journal.window.entities.response.operation.already.undone = a operação { $operation_id } já foi desfeita

journal.window.entities.response.operation.id.invalid = id de operação inválido: { $operation_id }

journal.window.entities.response.operation.limit.invalid = limit inválido: { $limit }

journal.window.entities.response.photo.entity.not.found = não foi possível encontrar essa pessoa.

journal.window.entities.response.photo.face.action.changed = isto mudou desde que a página foi carregada. atualize a página.

journal.window.entities.response.photo.face.not.found = essa foto não está mais disponível.

journal.window.entities.response.photo.faces.busy = os dados de rosto estão ocupados. tente novamente em breve.

journal.window.entities.response.photo.faces.disabled = ative as sugestões de foto de perfil antes de alterar uma foto de perfil.

journal.window.entities.response.photo.faces.enabled = desative as sugestões de foto de perfil antes de apagar os dados de rosto.

journal.window.entities.response.photo.faces.read.failed = não foi possível ler essas fotos. tente novamente.

journal.window.entities.response.photo.request.invalid = não foi possível ler essa solicitação de foto.

journal.window.entities.response.principal.protected = a entidade principal é protegida contra esta operação: { $entity_id }

journal.window.entities.response.query.integer.bounded = { $parameter_name } deve estar entre 0 e { $maximum }

journal.window.entities.response.query.integer.required = { $parameter_name } deve ser um número inteiro

journal.window.entities.response.refused = Solicitação de entidade recusada

journal.window.entities.response.summary.limit.bounded = limit deve estar entre 0 e { $maximum }

journal.window.entities.scope.showing.facet = mostrando { $facet_name } ⌄

journal.window.entities.scope.showing.journal = mostrando seu diário inteiro ⌄

journal.window.entities.search.finding.names = buscando entidades que correspondem a "{ $query }"…

journal.window.entities.search.finding.type = buscando entidades do tipo { $entity_type }…

journal.window.entities.search.finding.type.and.names = buscando entidades do tipo { $entity_type } que correspondem a "{ $query }"…

journal.window.entities.search.none.match = nenhuma entidade corresponde a "{ $query }".

journal.window.entities.search.placeholder.entity.count = { $total_quantity ->
        [one] buscar em { $total } entidade
        [many] buscar em { $total } de entidades
       *[other] buscar em { $total } entidades
    }

journal.window.entities.section.heading.detach = desassociar

journal.window.entities.section.heading.no.entities.yet = ainda não há entidades

journal.window.entities.state.edit.loading = carregando…

journal.window.entities.state.edit.unavailable = indisponível

journal.window.entities.text.couldn.t.hide.them = não foi possível ocultá-las.

journal.window.entities.text.hiding.stopped.partway.undo.puts.back = a ocultação parou no meio. desfazer restaura tudo o que foi ocultado.

journal.window.entities.text.loading = carregando…

journal.window.entities.text.loading.entities = carregando entidades…

journal.window.entities.text.undo.stopped.before.putting.any.back = o desfazer parou antes de restaurar qualquer uma. elas continuam em ocultos.

journal.window.entities.tidy.duplicate.count = { $pairs_quantity ->
        [one] { $pairs } possível duplicata
        [many] { $pairs } de possíveis duplicatas
       *[other] { $pairs } possíveis duplicatas
    }

journal.window.entities.tidy.group.load.error = não foi possível carregar este grupo.

journal.window.entities.tidy.id.count = { $entities_quantity ->
        [one] { $entities } parece um ID
        [many] { $entities } parecem IDs
       *[other] { $entities } parecem IDs
    }

journal.window.entities.title.couldn.t.erase.those = não foi possível apagá-las

journal.window.entities.title.couldn.t.move.that.to.the = não foi possível mover isso para a lixeira

journal.window.entities.title.couldn.t.move.those.to.the = não foi possível movê-las para a lixeira

journal.window.entities.title.couldn.t.recover.those = não foi possível recuperá-las

journal.window.entities.title.delete.this.entity = excluir esta entidade?

journal.window.entities.title.erase.this.entity.now = apagar esta entidade agora?

journal.window.entities.title.moved.to.the.trash = movida para a lixeira

journal.window.entities.title.your.journal.didn.t.answer = seu diário não respondeu

journal.window.entities.tooltip.add.to.facet = Adicionar à faceta

journal.window.entities.tooltip.cannot.hide.yourself = não é possível ocultar você

journal.window.entities.tooltip.entity.is.hidden.and.detached.from = a entidade está oculta e desassociada desta faceta

journal.window.entities.tooltip.entity.type = tipo: { $entity_type }

journal.window.entities.tooltip.facet.name = faceta: { $facet_name }

journal.window.entities.tooltip.has.voiceprint = Tem impressão de voz

journal.window.entities.tooltip.last.mentioned.full.day = última menção: { $day }

journal.window.entities.tooltip.last.mentioned.short.day = última menção { $day }

journal.window.entities.tooltip.mention.days = { $mentions_quantity ->
    [one] com detecção em { $mentions } dia nos últimos 30 dias
    [many] com detecção em { $mentions } de dias nos últimos 30 dias
   *[other] com detecção em { $mentions } dias nos últimos 30 dias
    }

journal.window.entities.tooltip.this.entity.is.hidden = esta entidade está oculta

journal.window.entities.tooltip.this.is.you = é você

journal.window.entities.tooltip.this.is.your.entity.in.this = Esta é a sua entidade nesta faceta

journal.window.entities.tooltip.unhide.this.entity = mostrar esta entidade de novo

journal.window.entities.tooltip.view.in.facet = Clique para ver em { $facet_name }

journal.window.entities.trust.history.change = { $previous_identity } → { $updated_identity }

journal.window.entities.trust.history.event = { $event_kind } · { $event_time } · { $entity_name }

journal.window.entities.trust.history.suggested.by = sugerido por { $agent_name }

journal.window.entities.trust.identity.details = { $entity_name } · { $entity_type } · outros nomes: { $aliases }

journal.window.entities.trust.merge.action.named = mesclar em "{ $target_name }"

journal.window.entities.trust.merge.cancel = manter separadas

journal.window.entities.trust.merge.confirm = mesclar { $source_name } em { $target_name }? não é possível desfazer uma mesclagem.

journal.window.entities.trust.merge.confirm.v2 = mesclar "{ $source_name }" em "{ $target_name }"? não é possível desfazer, e "{ $target_name }" fica como o nome. notas, vínculos de faceta, amostras de voz e fotos passam para "{ $target_name }", e "{ $source_name }" é mantido como outro nome.

journal.window.entities.trust.merge.preview.also.joins = notas, vínculos de faceta, amostras de voz e fotos passam para "{ $target_name }", e "{ $source_name }" é mantido como outro nome.

journal.window.entities.trust.merge.preview.counts = { $voice_samples_quantity ->
        [one] amostras de voz adicionadas: { $voice_samples } · amostras após a mesclagem: { $voice_total_quantity ->
                [one] { $voice_total }
                [many] { $voice_total }
               *[other] { $voice_total }
            } · notas no nome que está sendo mesclado: { $notes_quantity ->
                [one] { $notes }
                [many] { $notes }
               *[other] { $notes }
            } · rótulos de falante alterados: { $speaker_labels_quantity ->
                [one] { $speaker_labels }
                [many] { $speaker_labels }
               *[other] { $speaker_labels }
            } · itens de atividade alterados: { $activities_quantity ->
                [one] { $activities }
                [many] { $activities }
               *[other] { $activities }
            }
        [many] amostras de voz adicionadas: { $voice_samples } · amostras após a mesclagem: { $voice_total_quantity ->
                [one] { $voice_total }
                [many] { $voice_total }
               *[other] { $voice_total }
            } · notas no nome que está sendo mesclado: { $notes_quantity ->
                [one] { $notes }
                [many] { $notes }
               *[other] { $notes }
            } · rótulos de falante alterados: { $speaker_labels_quantity ->
                [one] { $speaker_labels }
                [many] { $speaker_labels }
               *[other] { $speaker_labels }
            } · itens de atividade alterados: { $activities_quantity ->
                [one] { $activities }
                [many] { $activities }
               *[other] { $activities }
            }
       *[other] amostras de voz adicionadas: { $voice_samples } · amostras após a mesclagem: { $voice_total_quantity ->
                [one] { $voice_total }
                [many] { $voice_total }
               *[other] { $voice_total }
            } · notas no nome que está sendo mesclado: { $notes_quantity ->
                [one] { $notes }
                [many] { $notes }
               *[other] { $notes }
            } · rótulos de falante alterados: { $speaker_labels_quantity ->
                [one] { $speaker_labels }
                [many] { $speaker_labels }
               *[other] { $speaker_labels }
            } · itens de atividade alterados: { $activities_quantity ->
                [one] { $activities }
                [many] { $activities }
               *[other] { $activities }
            }
    }

journal.window.entities.trust.merge.preview.item.activities = { $activities_quantity ->
        [one] { $activities } atividade atualizada
        [many] { $activities } de atividades atualizadas
       *[other] { $activities } atividades atualizadas
    }

journal.window.entities.trust.merge.preview.item.aliases = { $aliases_quantity ->
        [one] { $aliases } alias adicionado
        [many] { $aliases } de aliases adicionados
       *[other] { $aliases } aliases adicionados
    }

journal.window.entities.trust.merge.preview.item.emails = { $emails_quantity ->
        [one] { $emails } e-mail adicionado
        [many] { $emails } de e-mails adicionados
       *[other] { $emails } e-mails adicionados
    }

journal.window.entities.trust.merge.preview.item.notes = { $notes_quantity ->
        [one] { $notes } nota movida
        [many] { $notes } de notas movidas
       *[other] { $notes } notas movidas
    }

journal.window.entities.trust.merge.preview.item.speakers = { $speaker_labels_quantity ->
        [one] { $speaker_labels } rótulo de falante atualizado
        [many] { $speaker_labels } de rótulos de falante atualizados
       *[other] { $speaker_labels } rótulos de falante atualizados
    }

journal.window.entities.trust.merge.preview.item.voice = { $voice_samples_quantity ->
        [one] { $voice_samples } amostra de voz adicionada ({ $voice_total } após a mesclagem)
        [many] { $voice_samples } de amostras de voz adicionadas ({ $voice_total } após a mesclagem)
       *[other] { $voice_samples } amostras de voz adicionadas ({ $voice_total } após a mesclagem)
    }

journal.window.entities.trust.merge.preview.no.counts = nenhuma nota, amostra de voz, rótulo de falante ou atividade para atualizar.

journal.window.entities.trust.merge.preview.photo.conflict = as duas têm uma foto de perfil escolhida, então fica a de "{ $target_name }".

journal.window.entities.trust.merge.preview.summary = { $aliases_quantity ->
        [one] aliases adicionados: { $aliases } · e-mails adicionados: { $emails_quantity ->
                [one] { $emails }
                [many] { $emails }
               *[other] { $emails }
            }
        [many] aliases adicionados: { $aliases } · e-mails adicionados: { $emails_quantity ->
                [one] { $emails }
                [many] { $emails }
               *[other] { $emails }
            }
       *[other] aliases adicionados: { $aliases } · e-mails adicionados: { $emails_quantity ->
                [one] { $emails }
                [many] { $emails }
               *[other] { $emails }
            }
    }

journal.window.entities.trust.merge.swap.direction = manter "{ $source_name }" como o nome em vez disso

journal.window.entities.unhide.done = { $entity_name } está visível de novo.

journal.window.entities.visible.text.attach.to = associar a

journal.window.entities.visible.text.attach.to.facet = associar à faceta

journal.window.entities.visible.text.attaching = associando…

journal.window.entities.visible.text.cancel = cancelar

journal.window.entities.visible.text.clear.selection = limpar seleção

journal.window.entities.visible.text.comma.separated.list.of.alternative.names = lista de outros nomes, separados por vírgula, para a transcrição de áudio

journal.window.entities.visible.text.connections = vínculos

journal.window.entities.visible.text.couldn.t.load.that.page.of = não foi possível carregar essa página de entidades.

journal.window.entities.visible.text.description = descrição

journal.window.entities.visible.text.detach = desassociar

journal.window.entities.visible.text.detached = desassociada

journal.window.entities.visible.text.detected.entities = entidades detectadas

journal.window.entities.visible.text.dots.are.the.facets.a.name = os pontos são as facetas em que um nome aparece.

journal.window.entities.visible.text.each.pair.below.becomes.one.entity = cada par abaixo vira uma única entidade. não é possível desfazer uma mesclagem.

journal.window.entities.visible.text.edit.entity = editar entidade

journal.window.entities.visible.text.entities = entidades

journal.window.entities.visible.text.facets = facetas

journal.window.entities.visible.text.failed.to.save.changes = não foi possível salvar as alterações

journal.window.entities.visible.text.found.by.ai.in.the.last = encontradas pela IA nos últimos 30 dias. marque com estrela para adicionar ao seu diário

journal.window.entities.visible.text.has.voiceprint = Tem impressão de voz

journal.window.entities.visible.text.hidden = oculta

journal.window.entities.visible.text.hide = ocultar

journal.window.entities.visible.text.hiding = ocultando…

journal.window.entities.visible.text.how.does.this.entity.relate.to = (como esta entidade se relaciona com esta faceta?)

journal.window.entities.visible.text.loading = carregando…

journal.window.entities.visible.text.loading.entities = carregando entidades…

journal.window.entities.visible.text.loading.this.entity = carregando esta entidade…

journal.window.entities.visible.text.more.about.hidden = mais sobre ocultos

journal.window.entities.visible.text.name.is.required = o nome é obrigatório

journal.window.entities.visible.text.names.shaped.like.codes.file.names = nomes que parecem códigos, nomes de arquivo ou números de solicitação. nenhum tem nota.

journal.window.entities.visible.text.no.description.click.to.add = sem descrição. clique para adicionar…

journal.window.entities.visible.text.no.entities.match.your.search = nenhuma entidade corresponde à sua busca.

journal.window.entities.visible.text.no.entity.matches.that.name = nenhuma entidade corresponde a esse nome.

journal.window.entities.visible.text.not.attached = não associada

journal.window.entities.visible.text.not.attached.to.any.facets.yet = ainda não associada a nenhuma faceta.

journal.window.entities.visible.text.not.now = agora não

journal.window.entities.visible.text.nothing.here = nada aqui.

journal.window.entities.visible.text.only.in.facets.you.muted = só em facetas que você pôs em pausa.

journal.window.entities.visible.text.pairs.that.might.be.the.same = pares que podem ser a mesma pessoa ou coisa. uma mesclagem não pode ser desfeita.

journal.window.entities.visible.text.people.places.and.things.you.re = pessoas, lugares e coisas de que você cuida

journal.window.entities.visible.text.review = revisar

journal.window.entities.visible.text.review.the.group = revisar o grupo

journal.window.entities.visible.text.save = salvar

journal.window.entities.visible.text.save.changes = salvar alterações

journal.window.entities.visible.text.saved = salvo!

journal.window.entities.visible.text.saving = salvando…

journal.window.entities.visible.text.select.a.facet.to.add.entities = Selecione uma faceta para adicionar entidades ao seu diário.

journal.window.entities.visible.text.still.working = ainda em andamento…

journal.window.entities.visible.text.they.move.to.hidden.where.you = elas vão para os ocultos, onde você pode mostrá-las de novo. os agentes conectados não conseguem acessá-las. a sua própria entidade nunca está neste grupo.

journal.window.entities.visible.text.try.again = tentar novamente

journal.window.entities.visible.text.undo = desfazer

journal.window.entities.visible.text.unhide = mostrar de novo

journal.window.entities.visible.text.unhiding = mostrando de novo…

journal.window.entities.visible.text.unticked.ones.stay.as.they.are = as que não foram selecionadas ficam como estão.

journal.window.entities.visible.text.worth.a.look = vale conferir

journal.window.entities.visible.text.you = você

journal.window.entities.voice.audio.unavailable = amostra de áudio indisponível

journal.window.entities.voice.heading.count = { $samples_quantity ->
        [one] amostras de voz ({ $samples })
        [many] amostras de voz ({ $samples })
       *[other] amostras de voz ({ $samples })
    }

journal.window.entities.voice.invalid.key = chave de amostra de voz inválida

journal.window.entities.voice.play = reproduzir amostra

journal.window.entities.voice.playing = reproduzindo amostra…

journal.window.entities.voice.recording.removed = gravação removida do seu diário

journal.window.entities.voice.remove.body = remove de vez esta amostra da voz salva de { $name }. os rótulos anteriores de falante ficam como estão; gravações futuras não vão usá-la para fazer correspondência com { $name }.

journal.window.entities.voice.remove.body.unnamed = remove de vez esta amostra da voz salva desta pessoa. os rótulos anteriores de falante ficam como estão; gravações futuras não vão usá-la para fazer correspondência com essa pessoa.

journal.window.entities.voice.remove.last.body = remove de vez a última amostra de voz de { $name }. o reconhecimento automático da voz de { $name } fica interrompido até você dar um nome a essa voz de novo. os rótulos anteriores de falante ficam como estão.

journal.window.entities.voice.remove.last.body.unnamed = remove de vez a última amostra de voz desta pessoa. o reconhecimento automático da voz dela fica interrompido até você dar um nome a essa voz de novo. os rótulos anteriores de falante ficam como estão.

journal.window.entities.voice.remove.last.title = remover a última amostra de voz de { $name }?

journal.window.entities.voice.remove.last.title.unnamed = remover a última amostra de voz desta pessoa?

journal.window.entities.voice.removed.done = amostra de voz removida.

journal.window.entities.voice.sample.sentence = frase { $sentence_id }

journal.window.entities.voice.stop = parar amostra

journal.window.entities.voice.subtitle = o áudio é carregado quando você reproduz uma amostra. remova qualquer amostra que não seja de { $name }.

journal.window.entities.voice.subtitle.unnamed = o áudio é carregado quando você reproduz uma amostra. remova qualquer amostra que não pertença aqui.

journal.window.entities.window.explanation.couldn.t.keep.it.separate.it = não foi possível manter separado. o par continua na lista.

journal.window.entities.window.explanation.couldn.t.keep.them.separate.they = não foi possível mantê-los separados. eles continuam na lista.

journal.window.entities.window.explanation.couldn.t.merge.it.it.s = não foi possível mesclar. o par continua na lista.

journal.window.entities.window.explanation.couldn.t.merge.them.they.re = não foi possível mesclá-los. eles continuam na lista.

journal.window.entities.window.explanation.couldn.t.search.for.a.merge = não foi possível buscar um alvo de mesclagem.

journal.window.entities.window.explanation.failed.to.load.observations = não foi possível carregar estas notas

journal.window.entities.window.explanation.look.like.an.id = parecem IDs

journal.window.entities.window.explanation.this.entity.couldn.t.be.loaded = esta entidade não pôde ser carregada, então não pode ser editada.

journal.window.entities.window.state.text.couldn.t.attach.entity = não foi possível associar a entidade

journal.window.entities.window.state.text.couldn.t.detach.entity = não foi possível desassociar a entidade

journal.window.entities.window.state.text.couldn.t.hide.entity = não foi possível ocultar a entidade

journal.window.entities.window.state.text.couldn.t.re.attach.entity = não foi possível reassociar a entidade

journal.window.entities.window.state.text.couldn.t.save.description = não foi possível salvar a descrição

journal.window.entities.window.state.text.couldn.t.unhide.entity = não foi possível mostrar a entidade de novo

journal.window.entities.window.state.text.failed.to.attach = Não foi possível associar

journal.window.entities.window.state.text.failed.to.attach.variant2 = não foi possível associar

journal.window.entities.window.state.text.failed.to.detach = Não foi possível desassociar

journal.window.entities.window.state.text.failed.to.re.attach = Não foi possível reassociar

journal.window.entities.window.state.text.failed.to.save = Não foi possível salvar

journal.window.entities.window.state.text.finding.entities = buscando entidades…

journal.window.entities.window.state.text.loading.this.entity = carregando esta entidade…

journal.window.entities.window.state.text.next.page = próxima página

journal.window.entities.window.state.text.not.set = não definido

journal.window.entities.window.state.text.previous.page = página anterior

journal.window.entities.window.state.text.suggested.match = correspondência sugerida

journal.window.entities.window.state.text.try.again = tente novamente.

journal.window.network.accessible.label.your.journal.not.set.up.yet = o seu diário, ainda não configurado

journal.window.network.accessible.label.your.journal.s.mark.unavailable.right = a marca do seu diário, indisponível agora

journal.window.network.accessible.name.close = fechar

journal.window.network.accessible.name.devices = dispositivos

journal.window.network.accessible.name.how.your.devices.reach.your.journal = como os seus dispositivos se conectam ao seu diário

journal.window.network.address.home.address.hostname.unsupported = é preciso um endereço IP. para conectar ao seu diário pelo nome de qualquer lugar, ative a sua rede privada.

journal.window.network.address.home.invalid.port = use o endereço em que o seu diário está acessível, com a porta { $port }: um na sua própria rede, como 192.168.1.44:{ $port }, ou um endereço público que você configurou.

journal.window.network.app.onoff.label = rede

journal.window.network.app.onoff.sub.byo = ativada, acessível pela sua própria rede

journal.window.network.app.onoff.sub.byo.closed = ativada, fechada para os dispositivos na sua rede

journal.window.network.app.onoff.sub.hosted = ativada, acessível de qualquer lugar

journal.window.network.brandlock.line = seu diário continua sempre privado, e só seu.

journal.window.network.button.label.cancel.edit = cancelar edição

journal.window.network.button.label.clear.your.name = limpar o seu nome

journal.window.network.button.label.forget = esquecer

journal.window.network.button.label.forget.this.device = esquecer este dispositivo

journal.window.network.button.label.keep.it = manter

journal.window.network.button.label.save.name = salvar nome

journal.window.network.button.label.unpair = desparear

journal.window.network.ca.fp.label = impressão digital

journal.window.network.ca.fp.note = o seu dispositivo verifica isto ao se conectar, para que ninguém no meio do caminho possa se passar pelo seu diário.

journal.window.network.check.again.label = verificar de novo

journal.window.network.check.pairing.cta = verificar pareamento

journal.window.network.client.last.added.at = última adição: { $timestamp }

journal.window.network.computer.linux.note = no linux, você também pode salvar o link como { $filename } e executar:

journal.window.network.computer.step.one = envie o link de pareamento abaixo para esse computador e abra-o lá

journal.window.network.computer.step.two = escolha "abrir no app solstone", ou cole o link no app solstone onde ele for pedido

journal.window.network.connection.line.labels.connected.connected.now = conectado agora

journal.window.network.connection.line.labels.disconnected.not.connected.right.now = não conectado no momento

journal.window.network.connection.line.labels.stale.connection.not.reporting = conexão sem informar o estado

journal.window.network.delivery.adding = adicionando agora

journal.window.network.delivery.checkin.never = nunca

journal.window.network.delivery.connection.unavailable = conexão indisponível

journal.window.network.delivery.earlier = adicionado antes

journal.window.network.delivery.failing = envios recusados

journal.window.network.delivery.group.labels.adding.adding.to.your.journal.now = adicionando ao seu diário agora

journal.window.network.delivery.group.labels.failing.not.adding.right.now = sem adicionar no momento

journal.window.network.delivery.group.labels.never.nothing.added.yet = nada adicionado ainda

journal.window.network.delivery.group.labels.quiet.quiet.for.a.while = sem atividade há algum tempo

journal.window.network.delivery.group.labels.recent.added.recently = adicionado recentemente

journal.window.network.delivery.group.labels.unknown.delivery.unavailable = entrega indisponível

journal.window.network.delivery.never = nada adicionado ainda

journal.window.network.delivery.pair.image = QR de pareamento

journal.window.network.delivery.unknown = entrega indisponível

journal.window.network.details.disclosure = detalhes técnicos

journal.window.network.device.alerts.label = alertas

journal.window.network.device.alerts.manage = gerenciar em configurações

journal.window.network.device.alerts.registered = registrado

journal.window.network.device.back = voltar para a rede

journal.window.network.device.delivery.attention = o seu diário não conseguiu aceitar envios deste dispositivo

journal.window.network.device.delivery.attention.source = { $source }: o seu diário não conseguiu aceitar envios deste dispositivo

journal.window.network.device.details.heading = detalhes

journal.window.network.device.empty.body = pareie um dispositivo para ler o seu diário em qualquer lugar.

journal.window.network.device.empty.title = nenhum dispositivo conectado ainda

journal.window.network.device.fact.paired = pareado

journal.window.network.device.fact.type = tipo

journal.window.network.device.forget.confirm = esquecer { $device_name }? vai ser preciso parear de novo para adicionar qualquer coisa.

journal.window.network.device.forgetting = esquecendo…

journal.window.network.device.label.saved = salvo.

journal.window.network.device.label.saving = salvando…

journal.window.network.device.name.heading = nome

journal.window.network.device.not.found = este dispositivo não está mais pareado com o seu diário.

journal.window.network.device.pair.cta = parear um dispositivo

journal.window.network.device.refusal.that.device.couldn.t.be.forgotten = não foi possível esquecer esse dispositivo.

journal.window.network.device.refusal.that.device.couldn.t.be.forgotten.variant2 = não foi possível esquecer esse dispositivo. talvez o seu diário não esteja acessível.

journal.window.network.device.refusal.that.device.couldn.t.be.removed = não foi possível remover esse dispositivo. talvez o seu diário não esteja acessível.

journal.window.network.device.remove.heading = remover do seu diário

journal.window.network.device.security.body = o app solstone em { $device } está executando { $installed }, que não tem uma correção de segurança. atualize para { $fixed_in } ou posterior.

journal.window.network.device.security.body.no.version = o app solstone em { $device } não tem uma correção de segurança. atualize para { $fixed_in } ou posterior.

journal.window.network.device.security.recovery = { $kind ->
        [mac] atualize o app solstone nesse mac para este aviso sumir.
        [iphone] atualize o app solstone nesse iphone para este aviso sumir.
        [ipad] atualize o app solstone nesse ipad para este aviso sumir.
        [phone] atualize o app solstone nesse celular para este aviso sumir.
        [tablet] atualize o app solstone nesse tablet para este aviso sumir.
        [computer] atualize o app solstone nesse computador para este aviso sumir.
        [watch] atualize o app solstone nesse relógio para este aviso sumir.
       *[other] atualize o app solstone nesse dispositivo para este aviso sumir.
    }

journal.window.network.device.sources.empty = nada foi compartilhado deste dispositivo ainda.

journal.window.network.device.sources.heading = fontes deste dispositivo

journal.window.network.device.sources.open = abrir fontes

journal.window.network.disclosure.label.device.details = detalhes do dispositivo

journal.window.network.error.access.basis.required = é necessária uma base de acesso

journal.window.network.error.authorization.ledger.duplicate.cid.authorized.client.ledger.contains.a = o registro de clientes autorizados contém um identificador de cliente duplicado

journal.window.network.error.authorization.ledger.malformed.authorized.client.ledger.is.invalid = o registro de clientes autorizados é inválido

journal.window.network.error.authorization.ledger.unreadable.authorized.client.ledger.could.not = não foi possível ler o registro de clientes autorizados

journal.window.network.error.client.description.unreadable.client.description.store.could.not = não foi possível ler o armazenamento de descrições de clientes

journal.window.network.error.device.activity.unavailable.the.delivery.record.for.this = não foi possível ler o registro de entrega deste dispositivo, então não é possível esquecê-lo agora.

journal.window.network.error.device.has.delivered.this.device.has.added.material = este dispositivo já adicionou material ao seu diário, então não é possível esquecê-lo daqui. em vez disso, despareie nos detalhes do dispositivo.

journal.window.network.error.device.is.this.host.this.is.the.computer.your = este é o computador onde o seu diário fica. não é possível esquecê-lo daqui.

journal.window.network.error.internal.error.couldn.t.read.journal.config = não foi possível ler a configuração do diário

journal.window.network.error.internal.error.couldn.t.unpair.this.device = não foi possível desparear este dispositivo

journal.window.network.error.invalid.operation.for.state.device.label.matches.more.than = o rótulo do dispositivo corresponde a mais de um dispositivo pareado

journal.window.network.error.linked.device.access.required = é necessário o acesso de um dispositivo vinculado

journal.window.network.error.linked.device.revoked.or.unlisted = dispositivo vinculado revogado ou fora da lista

journal.window.network.error.local.network.closed.your.journal.is.closed.to = o seu diário está fechado para os dispositivos na sua rede. abra para parear outro dispositivo diretamente, ou ative a sua rede privada para parear pelo retransmissor.

journal.window.network.error.missing.required.field.fingerprint.or.device.label.is = fingerprint ou device_label é obrigatório

journal.window.network.error.missing.required.field.nonce.is.required = nonce é obrigatório

journal.window.network.error.missing.required.field.that.device.couldn.t.be = não foi possível identificar esse dispositivo.

journal.window.network.error.pair.window.manager.unavailable = gerenciador do período de pareamento indisponível

journal.window.network.error.paired.device.not.found.paired.device.not.found = dispositivo pareado não encontrado

journal.window.network.error.pairing.request.invalid.owner.access.is.required = é necessário o acesso de titular

journal.window.network.error.pairing.request.invalid.pairing.nonce.does.not.match = o nonce de pareamento não corresponde ao portador de pareamento

journal.window.network.error.pairing.request.invalid.pairing.request.could.not.be = não foi possível concluir a solicitação de pareamento

journal.window.network.error.pairing.request.invalid.pairing.request.must.be.an = a solicitação de pareamento deve ser um objeto

journal.window.network.error.pairing.request.invalid.pairing.requires.a.pairing.carrier = o pareamento exige um portador de pareamento

journal.window.network.error.relay.access.is.unavailable = o acesso ao retransmissor está indisponível

journal.window.network.error.relay.service.configuration.changed = a configuração do serviço de retransmissão mudou

journal.window.network.error.same.computer.pairing.unavailable.same.computer.pairing.isn.t = o pareamento no mesmo computador não está disponível onde o seu diário fica

journal.window.network.error.service.operation.failed.couldn.t.save.your.journal = não foi possível salvar o endereço do seu diário

journal.window.network.error.the.choice.couldn.t.be.saved.nothing.changed = não foi possível salvar a escolha. nada mudou.

journal.window.network.error.the.journal.is.stopping = o diário está parando.

journal.window.network.expired.button = este código expirou. mostrar um novo

journal.window.network.field.label.your.name.for.this.device = nome que você dá a este dispositivo

journal.window.network.free.already.away.note = já pareou um celular em casa? na próxima vez que ele se conectar pelo seu Wi-Fi ou VPN, ele passa a se conectar de qualquer lugar automaticamente. não é preciso parear de novo.

journal.window.network.free.cancel.cta = cancelar

journal.window.network.free.cancelled.headline = a rede privada não foi ativada.

journal.window.network.free.contact.support = falar com o suporte

journal.window.network.free.detail.p1 = { $slot1 } opera este retransmissor na { $slot2 } e é responsável por ele. o retransmissor repassa bytes criptografados que não consegue ler. { $slot3 } e { $slot4 } podem ver endereços de rede, horários e quantos dados criptografados passaram, e nada do que está dentro. a rede privada não exige um acesso.

journal.window.network.free.detail.p2 = o computador em que o seu diário está em execução ainda precisa estar ativo para que os dispositivos se conectem a ele quando você estiver fora.

journal.window.network.free.detail.p3 = se os serviços de { $slot1 } ficarem inacessíveis por um tempo, a conexão remota pode ficar em pausa até eles voltarem. o acesso pela rede local e pela VPN não é afetado.

journal.window.network.free.detail.p4 = desativar a rede privada interrompe a conexão remota e impede o seu diário de renovar o acesso ao retransmissor.

journal.window.network.free.detail.summary = como isso é protegido

journal.window.network.free.disable.confirm = desativar a rede privada? o seu diário continua seguro, os seus dispositivos continuam pareados e ainda podem se conectar ao seu diário pelo seu próprio Wi-Fi ou VPN. desativar interrompe a conexão de qualquer lugar, fecha as conexões ativas do retransmissor e impede o seu diário de renovar o acesso ao retransmissor. você pode ativar de novo quando quiser.

journal.window.network.free.disable.confirm.closed = desativar a rede privada? o seu diário continua seguro e os seus dispositivos continuam pareados, mas outros dispositivos não vão se conectar ao seu diário enquanto o acesso pela rede local estiver fechado. desativar interrompe a conexão de qualquer lugar, fecha as conexões ativas do retransmissor e impede o seu diário de renovar o acesso ao retransmissor. você pode ativar de novo quando quiser ou abrir o acesso pela rede local.

journal.window.network.free.enrollments.paused.detail = o seu diário vai continuar tentando, ou você pode cancelar para mantê-la desativada. o acesso pela rede local e pela VPN não é afetado.

journal.window.network.free.enrollments.paused.headline = a ativação da rede privada está em pausa no momento

journal.window.network.free.local.fail.detail = não foi possível conectar ao seu diário para ativar a rede privada. tente novamente daqui a pouco.

journal.window.network.free.local.fail.headline = não foi possível conectar ao seu diário

journal.window.network.free.mode.hosted.desc = conecte-se ao seu diário de qualquer lugar, por um retransmissor grátis que { $slot1 } opera para você.

journal.window.network.free.outage.body = a conexão remota volta a funcionar sozinha quando os serviços de { $slot1 } voltarem. não é preciso configurar nada de novo.

journal.window.network.free.outage.status = a sua rede privada fica em pausa enquanto os serviços de { $slot1 } estiverem inacessíveis. o seu diário tenta de novo sozinho. o acesso pela rede local e pela VPN não é afetado.

journal.window.network.free.pair.local.closed.body = o seu diário está fechado para os dispositivos na sua rede. abra para parear dispositivos no mesmo Wi-Fi ou VPN, ou ative a rede privada para parear de qualquer lugar.

journal.window.network.free.pair.network.expiry = o dispositivo precisa estar na sua rede (ou na sua VPN) para parear. expira em { $remaining_time }.

journal.window.network.free.paused.body = { $slot1 } colocou em pausa o acesso ao retransmissor para este diário. ativar a rede privada de novo não encerra a pausa. o acesso pela rede local e pela VPN não é afetado. fale com o suporte se você achar que é um engano.

journal.window.network.free.paused.status = a rede privada está em pausa para este diário.

journal.window.network.free.pending.detail = o seu diário ainda não conseguiu se conectar a { $slot1 } e vai continuar tentando. o acesso pela rede local e pela VPN não é afetado. você pode cancelar para mantê-la desativada.

journal.window.network.free.pending.headline = aguardando para ativar a rede privada...

journal.window.network.free.relay.sees = { $company } vê que houve uma conexão.

journal.window.network.free.selector.hint = a escolha é sua, troque quando quiser. de um jeito ou de outro, a conexão entre os seus dispositivos e o seu diário é criptografada de ponta a ponta; nada no meio do caminho consegue lê-la.

journal.window.network.free.turning.on.detail = conectando ao retransmissor de { $slot1 }. não é preciso um acesso.

journal.window.network.free.turning.on.status = ativando a sua rede privada...

journal.window.network.free.turnon.cta = ativar a rede privada

journal.window.network.heading.can.t.reach.pairing.service = não é possível conectar ao seu diário agora

journal.window.network.heading.couldn.t.load.network = não foi possível carregar a rede

journal.window.network.heading.your.devices.couldn.t.be.loaded = não foi possível carregar os seus dispositivos.

journal.window.network.home.candidates.error = não foi possível verificar os endereços do seu diário

journal.window.network.identity.header.label = este é o seu diário

journal.window.network.identity.id.copy.fail.toast = não foi possível copiar o id do diário

journal.window.network.identity.id.copy.label = copiar

journal.window.network.identity.id.copy.success.toast = id do diário copiado

journal.window.network.identity.id.label = id do diário

journal.window.network.local.network.agents.closes.note = ele fecha para eles quando você desativa isso em agentes.

journal.window.network.local.network.agents.note = o seu diário permanece aberto para dispositivos na sua rede enquanto "agentes na sua rede" estiver ativado.

journal.window.network.local.network.agents.on = o seu diário permanece aberto para dispositivos na sua rede enquanto "agentes na sua rede" estiver ativado. ele fecha para eles quando você desativa isso em agentes.

journal.window.network.local.network.close.confirm = fechar o seu diário para dispositivos na sua rede? qualquer dispositivo conectado pela sua rede agora vai se desconectar.

journal.window.network.local.network.close.cta = fechar para dispositivos na sua rede

journal.window.network.local.network.failed = não foi possível alterar se o seu diário está aberto para dispositivos na sua rede. tente novamente.

journal.window.network.local.network.firewall.blocked = o windows está impedindo os dispositivos na sua rede de se conectarem ao seu diário.

journal.window.network.local.network.firewall.blocked.note = o windows tem uma regra de entrada do tipo Bloquear para o journal, que pode continuar mesmo depois de escolher Cancelar. um administrador precisa abrir { $windowsRules } e remover as regras de bloqueio do { $executable } deste diário, depois permitir o journal no firewall. depois disso, recarregue esta página.

journal.window.network.local.network.firewall.note = se o windows não perguntou e um dispositivo ainda não consegue se conectar ao seu diário, uma escolha anterior no windows pode estar bloqueando o journal. um administrador pode permitir em { $windowsSecurity }, em { $windowsPath }.

journal.window.network.local.network.not.reachable = os dispositivos não conseguem se conectar ao seu diário agora.

journal.window.network.local.network.open = aberto para dispositivos na sua rede

journal.window.network.local.network.open.cta = abrir para dispositivos na sua rede

journal.window.network.local.network.open.note = dispositivos na mesma rede podem parear diretamente com o seu diário.

journal.window.network.local.network.other.devices.note = os dispositivos podem parear pela sua rede privada quando ela está ativada. abra o seu diário para os dispositivos na sua rede para parear diretamente.

journal.window.network.local.network.paired.change.note = você pode alterar o acesso pela rede local no computador em que o seu diário está em execução.

journal.window.network.local.network.paired.closed.note = os dispositivos podem parear pela sua rede privada quando ela está ativada. para parear diretamente, abra o acesso pela rede local no computador em que o seu diário está em execução.

journal.window.network.local.network.this.pc = fechado para dispositivos na sua rede

journal.window.network.local.network.this.pc.note = o app solstone neste computador ainda pode parear por "parear um dispositivo", e outro dispositivo também pode quando a sua rede privada estiver ativada. para parear um celular ou outro computador pela sua própria rede, abra o seu diário para ela.

journal.window.network.local.network.windows.asks.note = o windows pode então perguntar se o journal pode usar a rede e, em uma conta padrão, um administrador precisa permitir isso.

journal.window.network.modal.title = parear um dispositivo

journal.window.network.mode.byo.body.note = os seus dispositivos se conectam direto ao seu diário. nada passa por { $company }.

journal.window.network.mode.byo.name = a sua

journal.window.network.mode.byo.summary = o padrão: pela sua própria rede Wi-Fi ou VPN, sem nunca passar por { $company }.

journal.window.network.mode.byo.summary.closed = pela sua própria rede Wi-Fi ou VPN depois que você abrir o diário aos seus dispositivos, sem nunca passar por { $company }.

journal.window.network.mode.hosted.desc = conecte-se ao seu diário de qualquer lugar, por um retransmissor que { $company } opera para você.

journal.window.network.mode.hosted.name = rede privada

journal.window.network.mode.hosted.setup.cta = configurar o retransmissor →

journal.window.network.mode.hosted.setup.note = o retransmissor só repassa tráfego criptografado que ele não consegue ler.

journal.window.network.notice.pair.body = se não foi você que pareou, despareie na página de rede.

journal.window.network.offered.busy = a operação do serviço já está em execução. tente novamente daqui a pouco.

journal.window.network.operation.busy = operação já em execução

journal.window.network.pair.closefailed = não foi possível fechar este link. ele talvez ainda funcione até expirar. tente novamente.

journal.window.network.pair.closewarning = não foi possível fechar o link de pareamento. ele talvez ainda funcione até expirar.

journal.window.network.pair.compare = verifique se as marcas correspondem e depois confirme no seu outro dispositivo.

journal.window.network.pair.devices = revisar dispositivos

journal.window.network.pair.error.body = não é possível iniciar o pareamento. o seu diário ainda não está acessível em um endereço de rede.

journal.window.network.pair.help = está usando um app mais antigo?

journal.window.network.pair.link.addresses.line = este link direciona os seus dispositivos para:

journal.window.network.pair.link.copy.fail.toast = não foi possível copiar o link de pareamento

journal.window.network.pair.link.copy.label = copiar link

journal.window.network.pair.link.copy.success.toast = link de pareamento copiado

journal.window.network.pair.link.field.label = link de pareamento

journal.window.network.pair.local.network.closed.body = o seu diário está fechado para os dispositivos na sua rede, então um celular ou outro computador ainda não consegue se conectar a ele para parear. abrir o diário permite que dispositivos no mesmo Wi-Fi ou VPN pareiem diretamente com o seu diário. você também pode parear o app solstone neste computador, ou configurar o retransmissor que { $company } opera para parear de qualquer lugar.

journal.window.network.pair.local.network.closed.paired.body = o seu diário está fechado para os dispositivos na sua rede. abra o acesso pela rede local no computador em que o seu diário está em execução para parear dispositivos no mesmo Wi-Fi ou VPN, ou configure o retransmissor que { $company } opera para parear de qualquer lugar.

journal.window.network.pair.local.network.closed.without.local.body = o seu diário está fechado para os dispositivos na sua rede. abra para parear dispositivos no mesmo Wi-Fi ou VPN, ou configure o retransmissor que { $company } opera para parear de qualquer lugar.

journal.window.network.pair.moved = o pareamento passou para um novo dispositivo

journal.window.network.pair.movedbody = o pareamento antigo de { $device } não pode mais se conectar.

journal.window.network.pair.movehelp = se não foi você que fez essa mudança, revise os seus dispositivos pareados.

journal.window.network.pair.network.expiry = este dispositivo precisa estar na sua rede (ou na sua VPN) para parear. expira em { $remaining_time }.

journal.window.network.pair.note = este link permite parear um app mais antigo. atualize o app assim que puder.

journal.window.network.pair.older = parear um app mais antigo

journal.window.network.pair.public.address.expiry = este link de pareamento usa o seu endereço público. expira em { $remaining_time }.

journal.window.network.pair.relay.expiry = este link pareia pela sua rede privada, então o dispositivo pode estar em qualquer lugar. expira em { $remaining_time }.

journal.window.network.pair.removalunknown = não foi possível confirmar se este dispositivo foi removido. atualize a lista antes de tentar novamente.

journal.window.network.pair.start.fail.body = não foi possível iniciar o pareamento. tente novamente.

journal.window.network.pair.start.paired.device.body = o pareamento não começou. primeiro termine de parear este dispositivo.

journal.window.network.pair.success.named.device = "{ $device_name }" agora pode se conectar ao seu diário

journal.window.network.pair.this.computer.cta = parear o app solstone neste computador

journal.window.network.pair.this.computer.expiry = este link funciona apenas para o app solstone neste computador. expira em { $remaining_time }.

journal.window.network.pair.type.computer = outro computador

journal.window.network.pair.type.phone = um celular

journal.window.network.pair.type.prompt = o que vai se conectar?

journal.window.network.pair.update = atualize o app solstone no dispositivo que você está pareando e depois abra um link novo.

journal.window.network.pair.updated = obter um link para o app mais recente

journal.window.network.paired.day = pareado{ $slot1 }{ $date }

journal.window.network.pairing.refusal.address.unavailable = nenhum endereço local utilizável está disponível para o pareamento

journal.window.network.pairing.refusal.nonce.encoding = a codificação do nonce é inválida

journal.window.network.pairing.refusal.randomness.unavailable = aleatoriedade do sistema indisponível

journal.window.network.pairing.refusal.relay.off.machine = o pareamento por retransmissor exige uma solicitação de fora da máquina

journal.window.network.pairing.refusal.role.invalid = a função é inválida

journal.window.network.pairing.refusal.same.machine.boolean = { $field_name } deve ser um booleano

journal.window.network.pairing.refusal.same.machine.loopback = o pareamento na mesma máquina exige uma solicitação de loopback reforçado

journal.window.network.phone.step.one = abra o app solstone no seu celular e escaneie este código

journal.window.network.phone.step.two = ou aponte a câmera do celular para ele e toque no link

journal.window.network.private.link.disable.confirm = desativar a sua rede privada? os seus dispositivos só vão se conectar ao seu diário pelo seu próprio Wi-Fi ou VPN até você ativá-la de novo. os seus dispositivos continuam pareados. desativar isto aqui não altera nada no portal de serviços.

journal.window.network.private.link.disable.confirm.closed = desativar a sua rede privada? os seus outros dispositivos não vão se conectar ao seu diário de jeito nenhum enquanto o acesso pela rede local estiver desativado. os seus dispositivos continuam pareados, e desativar isto aqui não altera nada no portal de serviços.

journal.window.network.private.link.disable.cta = desativar rede privada

journal.window.network.private.link.disable.failed = não foi possível desativar a sua rede privada. ela continua ativada. tente novamente.

journal.window.network.private.link.disable.keep = manter ativada

journal.window.network.private.link.disable.success = a rede privada está desativada. os dispositivos ainda podem se conectar pelo seu Wi-Fi ou VPN.

journal.window.network.private.link.disable.success.closed = a rede privada está desativada. abra o acesso pela rede local ou ative-a de novo para que outros dispositivos se conectem ao seu diário.

journal.window.network.private.link.needs.repair = a sua rede privada precisa ser configurada de novo.

journal.window.network.private.link.needs.subscription.cta = abrir o portal de serviços

journal.window.network.private.link.needs.subscription.detail = o seu consentimento foi salvo. conclua a ativação no portal de serviços em até uma hora, e o seu diário percebe isso sozinho.

journal.window.network.private.link.needs.subscription.headline = a rede privada ainda não está ativada

journal.window.network.private.link.portal.cta = continuar para aprovar →

journal.window.network.private.link.retry.cta = tentar novamente

journal.window.network.private.link.setting.up = configurando a sua rede privada…

journal.window.network.private.link.setup.failed = não foi possível concluir a configuração da sua rede privada.

journal.window.network.private.link.setup.success = a sua rede privada está ativada. os seus dispositivos podem se conectar ao seu diário de qualquer lugar.

journal.window.network.private.link.timeout.body = a sua rede privada não respondeu a tempo. tente novamente.

journal.window.network.reach.bar.closed = fechado para outros dispositivos na sua rede

journal.window.network.reach.bar.hosted = acessível de qualquer lugar · rede privada

journal.window.network.reach.bar.local = acessível na sua própria rede

journal.window.network.reach.bar.settings = configurações de conexão

journal.window.network.reach.device.address.local = rede local

journal.window.network.reach.device.address.vpn = VPN

journal.window.network.reach.device.addresses.label = endereços que os seus dispositivos usam

journal.window.network.reach.home.address.label = o endereço do seu diário

journal.window.network.reach.home.address.unusable = este endereço salvo não pode ser usado para o pareamento.

journal.window.network.reach.home.candidates.label = escolha um endereço para o seu diário

journal.window.network.reach.home.candidates.refresh.fail = salvo, mas não foi possível atualizar. mostrando o último endereço confirmado.

journal.window.network.reach.home.candidates.unavailable = não foi possível verificar os endereços do seu diário. você ainda pode digitar um abaixo.

journal.window.network.reach.host.address.apply.label = aplicar

journal.window.network.reach.host.address.clear.label = limpar

journal.window.network.reach.host.address.disclosure = usar um endereço diferente

journal.window.network.reach.host.address.note = pode ser um endereço na sua própria rede, na sua VPN ou um endereço público que você configurou por conta própria, por exemplo redirecionando uma porta no seu roteador.

journal.window.network.reach.selector.hint = a escolha é sua, troque quando quiser. de um jeito ou de outro, o que é sincronizado é criptografado de ponta a ponta e só os seus dispositivos conseguem ler.

journal.window.network.reach.selector.title = como os seus dispositivos se conectam ao seu diário

journal.window.network.reach.spl.active.body = os seus dispositivos se conectam ao seu diário pela internet, onde quer que você esteja.

journal.window.network.reach.spl.connecting.note = o seu diário está se conectando. isso costuma ser rápido.

journal.window.network.reach.spl.manage.label = gerenciar a sua rede privada no portal de serviços →

journal.window.network.reach.spl.trust.line = a conexão é criptografada de ponta a ponta. { $company } e a Cloudflare podem ver quando o seu dispositivo e o seu diário se encontraram e quanto passou, e nada do que está dentro.

journal.window.network.reach.vpn.candidate.label = endereço da VPN

journal.window.network.reach.vpn.use.this = usar este

journal.window.network.section.heading.devices = dispositivos

journal.window.network.spl.not.enrolled.repair.cta = concluir a configuração da rede privada

journal.window.network.status.checking = verificando o seu diário…

journal.window.network.status.direct.closed = o seu diário está fechado para os dispositivos na sua rede.

journal.window.network.status.direct.online = o seu diário está acessível na sua rede.

journal.window.network.status.direct.online.vpn = o seu diário está acessível na sua rede e pela sua VPN.

journal.window.network.status.lan.unreachable = o seu diário está em execução, mas os dispositivos ainda não conseguem se conectar a ele para parear.

journal.window.network.status.offline = não é possível conectar ao seu diário agora.

journal.window.network.status.reconnecting = reconectando ao seu diário…

journal.window.network.status.spl.finishing.setup = finalizando a configuração com a sua rede privada…

journal.window.network.status.spl.not.enrolled = a sua rede privada ainda não está configurada. os dispositivos não conseguem se conectar de fora.

journal.window.network.status.spl.offline = o seu diário não está se conectando à rede agora. os dispositivos não conseguem se conectar de fora. no mesmo Wi-Fi que o seu diário, eles continuam funcionando.

journal.window.network.status.spl.online = o seu diário está acessível de qualquer lugar.

journal.window.network.status.text.checking.your.journal = verificando o seu diário…

journal.window.network.status.text.continue.to.approve = continuar para aprovar →

journal.window.network.status.text.couldn.t.copy.journal.id = não foi possível copiar o id do diário

journal.window.network.status.text.journal.id.copied = id do diário copiado

journal.window.network.status.text.open.the.services.portal = abrir o portal de serviços

journal.window.network.status.text.time.unavailable = horário indisponível

journal.window.network.status.text.try.again = tentar novamente

journal.window.network.success.done = concluído

journal.window.network.success.heading.unnamed = um novo dispositivo agora pode se conectar ao seu diário

journal.window.network.success.remove.fail = não foi possível desparear este dispositivo. tente novamente ou despareie em dispositivos.

journal.window.network.success.remove.label = desparear este dispositivo

journal.window.network.success.removed = despareado. o dispositivo não pode se conectar ao seu diário até ser pareado de novo.

journal.window.network.success.verify.note = nesse dispositivo, verifique se ele mostra esta mesma marca e depois responda por lá. não foi você que pareou?

journal.window.network.success.verify.note.anywhere = nesse dispositivo, verifique se ele mostra esta mesma marca e depois responda por lá. ele pode se conectar ao seu diário de qualquer lugar. não foi você que pareou?

journal.window.network.success.verify.note.this.computer = se o app solstone perguntar, verifique se ele mostra esta mesma marca e depois responda por lá. não foi você que pareou?

journal.window.network.text.loading.network = carregando a rede…

journal.window.network.this.computer.app.finds = se o app solstone neste computador ainda não estiver pareado, ele pode encontrar o seu diário sozinho: abra o app e escolha "conectar ao seu diário". para usar um link em vez disso:

journal.window.network.this.computer.step.one = copie o link de pareamento abaixo e abra-o no navegador deste computador

journal.window.network.title.pair.qr = QR de pareamento

journal.window.network.unpair.action = desparear dispositivo

journal.window.network.unpair.body = este dispositivo perde o acesso na hora, e a sincronização da biblioteca de fotos ou as notificações para ele param até você pareá-lo de novo. o que estiver no dispositivo e ainda não tiver chegado ao seu diário fica só no dispositivo. as lembranças que já estão no seu diário continuam seguras.

journal.window.network.unpair.body.named = { $device_name } perde o acesso na hora, e a sincronização da biblioteca de fotos ou as notificações para o dispositivo param até você parear de novo. o que estiver no dispositivo e ainda não tiver chegado ao seu diário fica só no dispositivo. as lembranças que já estão no seu diário continuam seguras.

journal.window.network.unpair.cancel = manter pareado

journal.window.network.unpair.named.device = desparear '{ $device_name }'?

journal.window.network.unpair.unnamed.device = desparear 'este dispositivo'?

journal.window.network.visible.text.connection = conexão

journal.window.network.visible.text.delivery.detail = detalhe de entrega

journal.window.network.visible.text.device.details.haven.t.been.shared = os detalhes do dispositivo ainda não foram compartilhados.

journal.window.network.visible.text.device.id = id do dispositivo

journal.window.network.visible.text.journal = diário

journal.window.network.visible.text.last.added = última adição

journal.window.network.visible.text.last.check.in = último estado

journal.window.network.visible.text.last.journal.segment = último segmento do diário

journal.window.network.visible.text.leave.blank.to.use.the.device = deixe em branco para usar o nome informado pelo dispositivo, quando disponível.

journal.window.network.visible.text.loading.devices = carregando dispositivos…

journal.window.network.visible.text.mark = marca

journal.window.network.visible.text.still.working = ainda em andamento…

journal.window.network.visible.text.unavailable = indisponível

journal.window.network.visible.text.use.this = usar este

journal.window.network.visible.text.your = seu

journal.window.network.window.closed.button = período de pareamento encerrado. abrir um novo

journal.window.network.window.explanation.a.device.can.add.material.without = um dispositivo pode adicionar material sem informar o estado de novo, então esses dois podem ser diferentes.

journal.window.network.window.explanation.couldn.t.confirm.the.save.check = não foi possível confirmar se foi salvo. verifique o nome atual antes de tentar novamente.

journal.window.network.window.explanation.couldn.t.finish.setting.up.your = não foi possível concluir a configuração da sua rede privada.

journal.window.network.window.explanation.couldn.t.finish.that.request = não foi possível concluir essa solicitação.

journal.window.network.window.explanation.couldn.t.turn.off.your.private = não foi possível desativar a sua rede privada.

journal.window.network.window.explanation.link.pairing.link.clipboard.write.failed = link: falha ao gravar o link de pareamento na área de transferência

journal.window.network.window.explanation.private.network.isn.t.on.yet = a rede privada ainda não está ativada

journal.window.network.window.explanation.timed.out.waiting.for.your.private = o tempo de espera pela sua rede privada se esgotou.

journal.window.network.window.explanation.use.a.shorter.name.without.control = use um nome mais curto, sem caracteres de controle.

journal.window.network.window.explanation.your.private.network.is.off = a sua rede privada está desativada.

journal.window.network.window.explanation.your.private.network.is.on = a sua rede privada está ativada.

journal.window.network.window.explanation.your.private.network.needs.setting.up = a sua rede privada precisa ser configurada de novo.

journal.window.network.window.state.text.another.journal = outro diário

journal.window.network.window.state.text.app = app

journal.window.network.window.state.text.app.version = versão do app

journal.window.network.window.state.text.device.type = tipo de dispositivo

journal.window.network.window.state.text.failed.to.unpair = não foi possível desparear este dispositivo

journal.window.network.window.state.text.nothing.yet = nada ainda

journal.window.network.window.state.text.platform = plataforma

journal.window.network.window.state.text.reported.name = nome informado

journal.window.network.window.state.text.setting.up.your.private.network = configurando a sua rede privada…

journal.window.network.window.state.text.this.device = este dispositivo

journal.window.stored.attachment.entry.numbered.audio = { $title } (gravação { $index })

journal.window.stored.attachment.entry.numbered.pdf = { $title } (PDF { $index })

journal.window.stored.attachment.entry.numbered.video = { $title } (vídeo { $index })

journal.window.stored.body.summary.activities.no.facet = { $quantity ->
        [one] { $count } treino, noite de sono ou sessão de atenção plena não aparece na página de atividades, porque essa parte do seu diário não tem faceta.
        [many] { $count } dos treinos, noites de sono e sessões de atenção plena não aparecem na página de atividades, porque essas partes do seu diário não têm faceta.
       *[other] { $count } dos treinos, noites de sono e sessões de atenção plena não aparecem na página de atividades, porque essas partes do seu diário não têm faceta.
    }

journal.window.stored.body.summary.activities.refreshed = { $quantity ->
        [one] { $count } treino, noite de sono ou sessão de atenção plena teve os horários ou o tipo alterados nesta importação e agora mostra os novos.
        [many] { $count } dos treinos, noites de sono e sessões de atenção plena tiveram os horários ou o tipo alterados nesta importação e agora mostram os novos.
       *[other] { $count } dos treinos, noites de sono e sessões de atenção plena tiveram os horários ou o tipo alterados nesta importação e agora mostram os novos.
    }

journal.window.stored.body.summary.activities.refused = Alguns treinos, noites de sono ou sessões de atenção plena não puderam ser mostrados em { $facets }. A próxima importação tenta de novo.

journal.window.stored.body.summary.activities.shown = { $quantity ->
        [one] { $count } treino, noite de sono ou sessão de atenção plena agora aparece no dia correspondente.
        [many] { $count } dos treinos, noites de sono e sessões de atenção plena agora aparecem nos dias correspondentes.
       *[other] { $count } dos treinos, noites de sono e sessões de atenção plena agora aparecem nos dias correspondentes.
    }

journal.window.stored.body.summary.counts.base = gravadas: { $written }, sem alterações: { $unchanged }, ilegíveis e deixadas como estavam: { $unreadable }.

journal.window.stored.body.summary.counts.stayed = gravadas: { $written }, sem alterações: { $unchanged }, continuaram excluídas: { $stayed_deleted }, ilegíveis e deixadas como estavam: { $unreadable }.

journal.window.stored.body.summary.deferred = { $quantity ->
        [one] { $source } moveu { $count } entrada para o outro lado da meia-noite; o seu diário mantém o horário que salvou primeiro.
        [many] { $source } moveu { $count } de entradas para o outro lado da meia-noite; o seu diário mantém os horários que salvou primeiro.
       *[other] { $source } moveu { $count } entradas para o outro lado da meia-noite; o seu diário mantém os horários que salvou primeiro.
    }

journal.window.stored.body.summary.earlier.waiting = { $quantity ->
        [one] { $count } treino anterior do Strava ainda não pôde ser atualizado, então ele pode aparecer duas vezes junto do que esta importação adicionou até ser atualizado.
        [many] { $count } de treinos anteriores do Strava ainda não puderam ser atualizados, então eles podem aparecer duas vezes junto do que esta importação adicionou até serem atualizados.
       *[other] { $count } treinos anteriores do Strava ainda não puderam ser atualizados, então eles podem aparecer duas vezes junto do que esta importação adicionou até serem atualizados.
    }

journal.window.stored.body.summary.entries.stayed.deleted = { $quantity ->
        [one] { $count } entrada não foi adicionada, porque você excluiu a parte do diário a que ela pertence.
        [many] { $count } de entradas não foram adicionadas, porque você excluiu a parte do diário a que elas pertencem.
       *[other] { $count } entradas não foram adicionadas, porque você excluiu a parte do diário a que elas pertencem.
    }

journal.window.stored.body.summary.facet.chosen = novas entradas ficam na faceta { $facet }.

journal.window.stored.body.summary.facet.none = nenhuma faceta foi escolhida para esta importação. entradas sem faceta podem ser lidas por um agente que pode ler o seu diário inteiro, e não por um limitado a facetas escolhidas.

journal.window.stored.body.summary.facets.another = outra faceta

journal.window.stored.body.summary.facets.earlier.only = uma classificação anterior

journal.window.stored.body.summary.facets.many = suas facetas { $rest } e { $last }

journal.window.stored.body.summary.facets.one = sua faceta { $facet }

journal.window.stored.body.summary.facets.with.earlier = { $named } e uma classificação anterior

journal.window.stored.body.summary.heading = # importação de { $source }

journal.window.stored.body.summary.held.back.reading = { $quantity ->
        [one] { $count } leitura não foi adicionada, porque a parte do diário a que ela pertence não pôde ser lida.
        [many] { $count } de leituras não foram adicionadas, porque a parte do diário a que elas pertencem não pôde ser lida.
       *[other] { $count } leituras não foram adicionadas, porque a parte do diário a que elas pertencem não pôde ser lida.
    }

journal.window.stored.body.summary.hole.converging = - { $endpoint }, { $place }: alterado no Oura desde então, e o diário ainda não terminou de movê-lo para o novo horário; uma importação que peça este dia novamente termina isso

journal.window.stored.body.summary.hole.deferred = - { $endpoint }, { $place }: o Oura moveu isto para o outro lado da meia-noite; o seu diário mantém o horário que salvou primeiro

journal.window.stored.body.summary.hole.held.back = - { $endpoint }, { $place }: ainda não adicionado: talvez já esteja em uma parte do diário que não pôde ser lida; uma importação que peça este dia novamente tenta de novo

journal.window.stored.body.summary.hole.moved.far = - { $endpoint }, { $place }: o Oura moveu isto em mais de um dia; o seu diário mantém onde foi salvo primeiro

journal.window.stored.body.summary.hole.record.refused = - { $endpoint }, { $place }: não pôde ser mostrado no dia correspondente; uma importação que peça este dia novamente tenta de novo

journal.window.stored.body.summary.hole.unreadable = - { $endpoint }, { $place }: não foi possível ler a parte do diário a que isto pertence; uma importação que peça este dia novamente tenta de novo

journal.window.stored.body.summary.joined.hidden = { $quantity ->
        [one] { $count } item entrou em um treino que você tinha ocultado, então também está oculto.
        [many] { $count } de itens entraram em um treino que você tinha ocultado, então também estão ocultos.
       *[other] { $count } itens entraram em um treino que você tinha ocultado, então também estão ocultos.
    }

journal.window.stored.body.summary.kept.facet = { $quantity ->
        [one] { $count } parte do seu diário já tem uma faceta de uma importação anterior, então o que esta importação adicionou também pode ser lido nessa faceta.
        [many] { $count } de partes do seu diário já têm uma faceta de uma importação anterior, então o que esta importação adicionou também pode ser lido nessa faceta.
       *[other] { $count } partes do seu diário já têm uma faceta de uma importação anterior, então o que esta importação adicionou também pode ser lido nessa faceta.
    }

journal.window.stored.body.summary.kept.unfiled = algumas entradas anteriores continuaram sem faceta. só um agente que pode ler o seu diário inteiro consegue lê-las.

journal.window.stored.body.summary.listed.moved = { $quantity ->
        [one] { $count } item que já aparecia na página de atividades passou de { $facets } para a faceta desta importação.
        [many] { $count } de itens que já apareciam na página de atividades passaram de { $facets } para a faceta desta importação.
       *[other] { $count } itens que já apareciam na página de atividades passaram de { $facets } para a faceta desta importação.
    }

journal.window.stored.body.summary.listed.over.none.none.shown = { $quantity ->
        [one] nada que já estava listado foi movido: { $count } item teria sido movido, e nenhum foi mostrado a você.
        [many] nada que já estava listado foi movido: { $count } de itens teriam sido movidos, e nenhum foi mostrado a você.
       *[other] nada que já estava listado foi movido: { $count } itens teriam sido movidos, e nenhum foi mostrado a você.
    }

journal.window.stored.body.summary.listed.over.none.shown = { $quantity ->
        [one] nada que já estava listado foi movido: { $count } item teria sido movido, e o número informado a você foi { $shown }.
        [many] nada que já estava listado foi movido: { $count } de itens teriam sido movidos, e o número informado a você foi { $shown }.
       *[other] nada que já estava listado foi movido: { $count } itens teriam sido movidos, e o número informado a você foi { $shown }.
    }

journal.window.stored.body.summary.listed.over.some.none.shown = { $quantity ->
        [one] o restante do que já estava listado ficou onde estava: { $count } item teria sido movido no total, e nenhum foi mostrado a você.
        [many] o restante do que já estava listado ficou onde estava: { $count } de itens teriam sido movidos no total, e nenhum foi mostrado a você.
       *[other] o restante do que já estava listado ficou onde estava: { $count } itens teriam sido movidos no total, e nenhum foi mostrado a você.
    }

journal.window.stored.body.summary.listed.over.some.shown = { $quantity ->
        [one] o restante do que já estava listado ficou onde estava: { $count } item teria sido movido no total, e o número informado a você foi { $shown }.
        [many] o restante do que já estava listado ficou onde estava: { $count } de itens teriam sido movidos no total, e o número informado a você foi { $shown }.
       *[other] o restante do que já estava listado ficou onde estava: { $count } itens teriam sido movidos no total, e o número informado a você foi { $shown }.
    }

journal.window.stored.body.summary.metric.daily.activity = atividade diária

journal.window.stored.body.summary.metric.daily.cardiovascular.age = idade cardiovascular

journal.window.stored.body.summary.metric.daily.readiness = prontidão

journal.window.stored.body.summary.metric.daily.resilience = resiliência

journal.window.stored.body.summary.metric.daily.sleep = pontuações de sono

journal.window.stored.body.summary.metric.daily.spo2 = oxigênio no sangue

journal.window.stored.body.summary.metric.daily.stress = estresse

journal.window.stored.body.summary.metric.heartrate = frequência cardíaca

journal.window.stored.body.summary.metric.rest.mode.period = períodos de descanso

journal.window.stored.body.summary.metric.ring.configuration = detalhes do anel

journal.window.stored.body.summary.metric.session = sessões

journal.window.stored.body.summary.metric.sleep.time = horários sugeridos para dormir

journal.window.stored.body.summary.metric.tags = etiquetas

journal.window.stored.body.summary.metric.vo2.max = VO2 máx

journal.window.stored.body.summary.metric.workout = treinos

journal.window.stored.body.summary.moved = { $quantity ->
        [one] { $source } alterou desde então o horário de { $count } entrada; o diário agora a mostra no novo horário.
        [many] { $source } alterou desde então os horários de { $count } de entradas; o diário agora as mostra nos novos horários.
       *[other] { $source } alterou desde então os horários de { $count } entradas; o diário agora as mostra nos novos horários.
    }

journal.window.stored.body.summary.moved.far = { $quantity ->
        [one] { $source } moveu { $count } entrada em mais de um dia; o seu diário a mantém onde foi salva primeiro.
        [many] { $source } moveu { $count } de entradas em mais de um dia; o seu diário as mantém onde foram salvas primeiro.
       *[other] { $source } moveu { $count } entradas em mais de um dia; o seu diário as mantém onde foram salvas primeiro.
    }

journal.window.stored.body.summary.oura.days.heartrate = { $from } a { $to }

journal.window.stored.body.summary.oura.days.other = dias do Oura de { $from } a { $to }

journal.window.stored.body.summary.oura.empty = - { $endpoint }: vazio: nada para { $days }

journal.window.stored.body.summary.oura.failed = - { $endpoint }: falha: { $error }

journal.window.stored.body.summary.oura.failed.part.way = - { $endpoint }: falha no meio: lido por completo até { $through }, depois { $error }

journal.window.stored.body.summary.oura.read.entries = { $quantity ->
        [one] - { $endpoint }: lido: { $count } entrada para { $days }
        [many] - { $endpoint }: lido: { $count } de entradas para { $days }
       *[other] - { $endpoint }: lido: { $count } entradas para { $days }
    }

journal.window.stored.body.summary.oura.read.heartrate = { $quantity ->
        [one] - { $endpoint }: lido: { $count } leitura para { $days }
        [many] - { $endpoint }: lido: { $count } de leituras para { $days }
       *[other] - { $endpoint }: lido: { $count } leituras para { $days }
    }

journal.window.stored.body.summary.oura.refusal.documented = isto precisa da permissão "{ $scope }"; para importar isso, conecte o Oura de novo e permita-a

journal.window.stored.body.summary.oura.refusal.named = o Oura diz que isto precisa da permissão { $scopes }; para importar isso, conecte o Oura de novo e permita-a

journal.window.stored.body.summary.oura.refusal.not.named = o Oura não disse qual permissão é necessária para isto

journal.window.stored.body.summary.oura.refusal.said = o Oura disse: { $detail }

journal.window.stored.body.summary.oura.refused = - { $endpoint }: recusado: { $why }

journal.window.stored.body.summary.oura.refused.part.way = - { $endpoint }: recusado no meio: lido por completo até { $through }, depois { $why }

journal.window.stored.body.summary.oura.through.day = dia { $day } do Oura

journal.window.stored.body.summary.overlapping.nights = noites do Oura nesta importação que se sobrepõem a outra: { $count }. cada uma é mantida como o Oura enviou, então, se o Oura registrou uma noite alterada como nova, as duas aparecem.

journal.window.stored.body.summary.placed.zone = Dias e horários definidos com base em { $zone }.

journal.window.stored.body.summary.refiled = { $quantity ->
        [one] { $count } parte do seu diário já tinha itens, e agora eles ficam nesta faceta em vez da que tinham.
        [many] { $count } de partes do seu diário já tinham itens, e agora eles ficam nesta faceta em vez da que tinham.
       *[other] { $count } partes do seu diário já tinham itens, e agora eles ficam nesta faceta em vez da que tinham.
    }

journal.window.stored.body.summary.replaced = Esta importação foi substituída por uma posterior antes de terminar.

journal.window.stored.body.summary.retained.revisions = { $quantity ->
        [one] { $count } entrada atualizada continuou em { $facets }, onde já estava.
        [many] { $count } de entradas atualizadas continuaram em { $facets }, onde já estavam.
       *[other] { $count } entradas atualizadas continuaram em { $facets }, onde já estavam.
    }

journal.window.stored.body.summary.retained.unfiled = { $quantity ->
        [one] { $count } entrada atualizada continuou sem faceta.
        [many] { $count } de entradas atualizadas continuaram sem faceta.
       *[other] { $count } entradas atualizadas continuaram sem faceta.
    }

journal.window.stored.body.summary.section.couldnt.be.read = ## não foi possível ler

journal.window.stored.body.summary.section.from.oura = ## Do Oura

journal.window.stored.body.summary.section.held.back = ## Retidos

journal.window.stored.body.summary.section.held.back.intro = Ainda não adicionados: cada um talvez já esteja em uma parte do diário que não pôde ser lida. A próxima importação tenta de novo.

journal.window.stored.body.summary.section.not.read = ## não lidos

journal.window.stored.body.summary.section.not.saved.yet = ## ainda não salvos

journal.window.stored.body.summary.section.not.written.in.full = ## Não gravados por completo

journal.window.stored.body.summary.section.not.written.in.full.intro = O Oura respondeu sobre estes, e o diário não conseguiu gravar tudo.

journal.window.stored.body.summary.section.read = ## lidos

journal.window.stored.body.summary.split.rows = { $quantity ->
        [one] { $count } nova entrada foi salva separada das entradas anteriores no mesmo intervalo de tempo, então cada uma mantém a própria faceta.
        [many] { $count } de novas entradas foram salvas separadas das entradas anteriores no mesmo intervalo de tempo, então cada uma mantém a própria faceta.
       *[other] { $count } novas entradas foram salvas separadas das entradas anteriores no mesmo intervalo de tempo, então cada uma mantém a própria faceta.
    }

journal.window.stored.body.summary.stage.end.before.start = terminou antes de começar

journal.window.stored.body.summary.stage.row.too.large = grande demais para manter

journal.window.stored.body.summary.stage.span.too.long = cobre um período longo demais

journal.window.stored.body.summary.stage.time = sem horário que o diário conseguisse ler

journal.window.stored.body.summary.stage.type = sem tipo que o diário conseguisse ler

journal.window.stored.body.summary.strava.added.and.updated = { $quantity ->
        [one] { $added }, { $updated } treino alterado desde a última importação e atualizado.
        [many] { $added }, { $updated } de treinos alterados desde a última importação e atualizados.
       *[other] { $added }, { $updated } treinos alterados desde a última importação e atualizados.
    }

journal.window.stored.body.summary.strava.added.count = { $quantity ->
        [one] { $count } treino adicionado
        [many] { $count } de treinos adicionados
       *[other] { $count } treinos adicionados
    }

journal.window.stored.body.summary.strava.added.none = nenhum treino novo.

journal.window.stored.body.summary.strava.added.only = { $quantity ->
        [one] { $count } treino adicionado.
        [many] { $count } de treinos adicionados.
       *[other] { $count } treinos adicionados.
    }

journal.window.stored.body.summary.strava.conversion.moves.open = { $quantity ->
        [one] { $count } item ainda não terminou de ser movido. o seu diário tenta de novo na próxima vez que iniciar, e depois disso você pode editá-lo.
        [many] { $count } de itens ainda não terminaram de ser movidos. o seu diário tenta de novo na próxima vez que iniciar, e depois disso você pode editá-los.
       *[other] { $count } itens ainda não terminaram de ser movidos. o seu diário tenta de novo na próxima vez que iniciar, e depois disso você pode editá-los.
    }

journal.window.stored.body.summary.strava.conversion.no.workout = { $quantity ->
        [one] { $count } item anterior não foi alterado porque o seu diário não conseguiu confirmar a qual treino ele pertencia.
        [many] { $count } de itens anteriores não foram alterados porque o seu diário não conseguiu confirmar a quais treinos eles pertenciam.
       *[other] { $count } itens anteriores não foram alterados porque o seu diário não conseguiu confirmar a quais treinos eles pertenciam.
    }

journal.window.stored.body.summary.strava.conversion.waiting = alguns treinos anteriores ainda não puderam ser atualizados. o seu diário tenta de novo na próxima vez que iniciar.

journal.window.stored.body.summary.strava.facet.chosen = você escolheu a faceta { $facet } para esta importação.

journal.window.stored.body.summary.strava.facet.chosen.none = você não escolheu nenhuma faceta para esta importação: um treino sem faceta não aparece na página de atividades, nenhuma pessoa ou coisa vem dele, e agentes limitados a algumas facetas não vão vê-lo. a busca e a visualização do corpo ainda o mostram.

journal.window.stored.body.summary.strava.facet.default = novos treinos ficam na faceta { $facet }, a que você escolheu para as importações do Strava.

journal.window.stored.body.summary.strava.facet.unset = novos treinos não têm faceta, porque nenhuma foi escolhida para esta importação e nenhuma está definida para as importações do Strava, ou a definida está em pausa ou não existe mais: um treino sem faceta não aparece na página de atividades, nenhuma pessoa ou coisa vem dele, e agentes limitados a algumas facetas não vão vê-lo. a busca e a visualização do corpo ainda o mostram.

journal.window.stored.body.summary.strava.filed = { $quantity ->
        [one] { $count } treino agora está na faceta { $facet }.
        [many] { $count } de treinos agora estão na faceta { $facet }.
       *[other] { $count } treinos agora estão na faceta { $facet }.
    }

journal.window.stored.body.summary.strava.filed.one.moved = 1 treino agora está na faceta { $facet }. ele veio de outra faceta.

journal.window.stored.body.summary.strava.filed.some.moved = { $quantity ->
        [one] { $count } treino agora está na faceta { $facet }. { $moved } deles vieram de outra faceta.
        [many] { $count } de treinos agora estão na faceta { $facet }. { $moved } deles vieram de outra faceta.
       *[other] { $count } treinos agora estão na faceta { $facet }. { $moved } deles vieram de outra faceta.
    }

journal.window.stored.body.summary.strava.kept.filed = { $quantity ->
        [one] { $count } treino continuou na faceta { $facet }, onde já estava.
        [many] { $count } de treinos continuaram na faceta { $facet }, onde já estavam.
       *[other] { $count } treinos continuaram na faceta { $facet }, onde já estavam.
    }

journal.window.stored.body.summary.strava.kept.sensed = { $quantity ->
        [one] { $count } treino ficou onde estava, porque já aparece na página de atividades.
        [many] { $count } de treinos ficaram onde estavam, porque já aparecem na página de atividades.
       *[other] { $count } treinos ficaram onde estavam, porque já aparecem na página de atividades.
    }

journal.window.stored.body.summary.strava.kept.unfiled = { $quantity ->
        [one] { $count } treino continuou sem faceta.
        [many] { $count } de treinos continuaram sem faceta.
       *[other] { $count } treinos continuaram sem faceta.
    }

journal.window.stored.body.summary.strava.kept.unreadable = { $quantity ->
        [one] { $count } treino ficou onde estava, porque o seu diário não conseguiu ler o que aparece na página de atividades no dia dele. importar de novo tenta mais uma vez.
        [many] { $count } de treinos ficaram onde estavam, porque o seu diário não conseguiu ler o que aparece na página de atividades no dia deles. importar de novo tenta mais uma vez.
       *[other] { $count } treinos ficaram onde estavam, porque o seu diário não conseguiu ler o que aparece na página de atividades no dia deles. importar de novo tenta mais uma vez.
    }

journal.window.stored.body.summary.strava.listed.moved = { $quantity ->
        [one] { $count } treino passou de { $facets } para a faceta desta importação.
        [many] { $count } de treinos passaram de { $facets } para a faceta desta importação.
       *[other] { $count } treinos passaram de { $facets } para a faceta desta importação.
    }

journal.window.stored.body.summary.strava.listed.over.none.shown = { $quantity ->
        [one] nada que já estava classificado foi movido: { $count } treino teria sido movido, e nenhum foi mostrado a você.
        [many] nada que já estava classificado foi movido: { $count } de treinos teriam sido movidos, e nenhum foi mostrado a você.
       *[other] nada que já estava classificado foi movido: { $count } treinos teriam sido movidos, e nenhum foi mostrado a você.
    }

journal.window.stored.body.summary.strava.listed.over.shown = { $quantity ->
        [one] nada que já estava classificado foi movido: { $count } treino teria sido movido, e o número informado a você foi { $shown }.
        [many] nada que já estava classificado foi movido: { $count } de treinos teriam sido movidos, e o número informado a você foi { $shown }.
       *[other] nada que já estava classificado foi movido: { $count } treinos teriam sido movidos, e o número informado a você foi { $shown }.
    }

journal.window.stored.body.summary.strava.names.cached = { $quantity ->
        [one] as palavras de { $count } treino foram lidas em uma importação anterior.
        [many] as palavras de { $count } de treinos foram lidas em uma importação anterior.
       *[other] as palavras de { $count } treinos foram lidas em uma importação anterior.
    }

journal.window.stored.body.summary.strava.names.created = { $quantity ->
        [one] { $count } pessoa ou coisa foi adicionada a partir dos seus treinos.
        [many] { $count } de pessoas e coisas foram adicionadas a partir dos seus treinos.
       *[other] { $count } pessoas e coisas foram adicionadas a partir dos seus treinos.
    }

journal.window.stored.body.summary.strava.names.elsewhere = { $quantity ->
        [one] as palavras de { $count } treino não foram lidas, porque outra importação está lendo as palavras de treinos agora. elas são lidas quando você importar de novo.
        [many] as palavras de { $count } de treinos não foram lidas, porque outra importação está lendo as palavras de treinos agora. elas são lidas quando você importar de novo.
       *[other] as palavras de { $count } treinos não foram lidas, porque outra importação está lendo as palavras de treinos agora. elas são lidas quando você importar de novo.
    }

journal.window.stored.body.summary.strava.names.failed = { $quantity ->
        [one] não foi possível ler { $count } treino; importar de novo tenta mais uma vez.
        [many] não foi possível ler { $count } de treinos; importar de novo tenta mais uma vez.
       *[other] não foi possível ler { $count } treinos; importar de novo tenta mais uma vez.
    }

journal.window.stored.body.summary.strava.names.none.created = nenhuma pessoa ou coisa foi adicionada desta vez.

journal.window.stored.body.summary.strava.names.promotion.unavailable = não foi possível adicionar nenhuma pessoa ou coisa desta vez, porque o seu diário não conseguiu ler as suas facetas. importar de novo tenta mais uma vez.

journal.window.stored.body.summary.strava.names.read = { $quantity ->
        [one] as próprias palavras de { $count } treino foram lidas para encontrar as pessoas e os equipamentos que elas citam.
        [many] as próprias palavras de { $count } de treinos foram lidas para encontrar as pessoas e os equipamentos que elas citam.
       *[other] as próprias palavras de { $count } treinos foram lidas para encontrar as pessoas e os equipamentos que elas citam.
    }

journal.window.stored.body.summary.strava.names.set.aside = { $quantity ->
        [one] as palavras de { $count } treino não foram lidas, porque ele está em uma faceta que está em pausa ou não existe mais. elas são lidas quando essa faceta for reativada, ou quando uma importação classificar o treino em outra.
        [many] as palavras de { $count } de treinos não foram lidas, porque eles estão em uma faceta que está em pausa ou não existe mais. elas são lidas quando essa faceta for reativada, ou quando uma importação classificar os treinos em outra.
       *[other] as palavras de { $count } treinos não foram lidas, porque eles estão em uma faceta que está em pausa ou não existe mais. elas são lidas quando essa faceta for reativada, ou quando uma importação classificar os treinos em outra.
    }

journal.window.stored.body.summary.strava.names.store.unavailable = o seu diário não conseguiu abrir ou salvar o que anotou dos seus treinos, então nem toda pessoa ou equipamento neles foi lido ou adicionado desta vez. importar de novo tenta mais uma vez.

journal.window.stored.body.summary.strava.names.waiting.lane = { $quantity ->
        [one] as palavras de { $count } treino não foram lidas desta vez: não há nenhum pensamento configurado que possa lê-las, então elas serão lidas quando houver e você importar de novo.
        [many] as palavras de { $count } de treinos não foram lidas desta vez: não há nenhum pensamento configurado que possa lê-las, então elas serão lidas quando houver e você importar de novo.
       *[other] as palavras de { $count } treinos não foram lidas desta vez: não há nenhum pensamento configurado que possa lê-las, então elas serão lidas quando houver e você importar de novo.
    }

journal.window.stored.body.summary.strava.names.waiting.no.condition = { $quantity ->
        [one] as palavras de { $count } treino não foram lidas desta vez: o seu diário espera um período de processamento, e nenhum está configurado, então elas serão lidas quando houver um e você importar de novo.
        [many] as palavras de { $count } de treinos não foram lidas desta vez: o seu diário espera um período de processamento, e nenhum está configurado, então elas serão lidas quando houver um e você importar de novo.
       *[other] as palavras de { $count } treinos não foram lidas desta vez: o seu diário espera um período de processamento, e nenhum está configurado, então elas serão lidas quando houver um e você importar de novo.
    }

journal.window.stored.body.summary.strava.names.waiting.settings = { $quantity ->
        [one] as palavras de { $count } treino não foram lidas desta vez: não foi possível ler as configurações do seu diário, então elas serão lidas quando você importar de novo.
        [many] as palavras de { $count } de treinos não foram lidas desta vez: não foi possível ler as configurações do seu diário, então elas serão lidas quando você importar de novo.
       *[other] as palavras de { $count } treinos não foram lidas desta vez: não foi possível ler as configurações do seu diário, então elas serão lidas quando você importar de novo.
    }

journal.window.stored.body.summary.strava.names.waiting.stopped = { $quantity ->
        [one] as palavras de { $count } treino não foram lidas desta vez: elas serão lidas quando você importar de novo.
        [many] as palavras de { $count } de treinos não foram lidas desta vez: elas serão lidas quando você importar de novo.
       *[other] as palavras de { $count } treinos não foram lidas desta vez: elas serão lidas quando você importar de novo.
    }

journal.window.stored.body.summary.strava.names.waiting.window = { $quantity ->
        [one] as palavras de { $count } treino não foram lidas desta vez: elas serão lidas quando você importar durante o seu período de processamento.
        [many] as palavras de { $count } de treinos não foram lidas desta vez: elas serão lidas quando você importar durante o seu período de processamento.
       *[other] as palavras de { $count } treinos não foram lidas desta vez: elas serão lidas quando você importar durante o seu período de processamento.
    }

journal.window.stored.body.summary.strava.records.no.facet = { $quantity ->
        [one] { $count } treino não tem faceta, então não aparece na página de atividades.
        [many] { $count } de treinos não têm faceta, então não aparecem na página de atividades.
       *[other] { $count } treinos não têm faceta, então não aparecem na página de atividades.
    }

journal.window.stored.body.summary.strava.records.refused = nem todos os treinos puderam ser listados na página de atividades desta vez. importar de novo tenta mais uma vez.

journal.window.stored.body.summary.strava.records.written = { $quantity ->
        [one] { $count } treino passou a aparecer na página de atividades do dia dele.
        [many] { $count } de treinos passaram a aparecer na página de atividades dos dias deles.
       *[other] { $count } treinos passaram a aparecer na página de atividades dos dias deles.
    }

journal.window.stored.body.summary.strava.replaced = { $quantity ->
        [one] { $count } treino foi recolocado no horário certo, porque uma versão anterior do seu diário o tinha colocado no horário errado.
        [many] { $count } de treinos foram recolocados no horário certo, porque uma versão anterior do seu diário os tinha colocado no horário errado.
       *[other] { $count } treinos foram recolocados no horário certo, porque uma versão anterior do seu diário os tinha colocado no horário errado.
    }

journal.window.stored.body.summary.strava.section.activities = ## atividades

journal.window.stored.body.summary.strava.section.facet = ## faceta

journal.window.stored.body.summary.strava.section.people.and.gear = ## pessoas e equipamentos

journal.window.stored.body.summary.strava.updated.only = { $quantity ->
        [one] nenhum treino novo, { $updated } treino alterado desde a última importação e atualizado.
        [many] nenhum treino novo, { $updated } de treinos alterados desde a última importação e atualizados.
       *[other] nenhum treino novo, { $updated } treinos alterados desde a última importação e atualizados.
    }

journal.window.stored.body.summary.took.facet = { $quantity ->
        [one] { $count } parte do seu diário assumiu a faceta da entrada que o Oura moveu para ela, então o que está nela pode ser lido nessa faceta.
        [many] { $count } de partes do seu diário assumiram cada uma a faceta da entrada que o Oura moveu para elas, então o que está nelas pode ser lido nessa faceta.
       *[other] { $count } partes do seu diário assumiram cada uma a faceta da entrada que o Oura moveu para elas, então o que está nelas pode ser lido nessa faceta.
    }

journal.window.stored.body.summary.unsure.bullet = { $quantity ->
        [one] - { $endpoint }: { $count } não adicionado; o diário não consegue saber se ele estava no que você excluiu de { $days }
        [many] - { $endpoint }: { $count } não adicionados; o diário não consegue saber se eles estavam no que você excluiu de { $days }
       *[other] - { $endpoint }: { $count } não adicionados; o diário não consegue saber se eles estavam no que você excluiu de { $days }
    }

journal.window.stored.body.summary.windows.count = { $quantity ->
        [one] { $count } parte do seu diário
        [many] { $count } de partes do seu diário
       *[other] { $count } partes do seu diário
    }

journal.window.stored.daylio.activities.line = atividades no { $daylio } · { $activities }

journal.window.stored.daylio.field = { $name }: { $value }

journal.window.stored.daylio.mood.line = humor no { $daylio } · { $mood }

journal.window.stored.document.calls.count = { $quantity ->
        [one] { $count } chamada ao modelo
        [many] { $count } de chamadas ao modelo
       *[other] { $count } chamadas ao modelo
    }

journal.window.stored.document.date = **Data:** { $date } ({ $source })

journal.window.stored.document.engine.unknown = desconhecido

journal.window.stored.document.extraction = **Extração:** { $engine } — camada de texto: { $text_layer }, extraídas pelo modelo: { $model_extracted }, indisponíveis: { $unavailable }, de { $pages }; imagens descritas: { $image_described }; { $model_calls }

journal.window.stored.document.extraction.recognized = **Extração:** { $engine } — camada de texto: { $text_layer }, texto reconhecido: { $recognized }, extraídas pelo modelo: { $model_extracted }, indisponíveis: { $unavailable }, de { $pages }; imagens descritas: { $image_described }; { $model_calls }

journal.window.stored.document.marker.image.description = > [descrição de imagem — gerada por modelo]

journal.window.stored.document.marker.image.description.raster = > [descrição de imagem — gerada por modelo; arquivo original: { $path }]

journal.window.stored.document.marker.image.description.unavailable.no.raster = > [descrição de imagem indisponível — { $reason }; não foi possível gerar a imagem da página]

journal.window.stored.document.marker.image.description.unavailable.raster = > [descrição de imagem indisponível — { $reason }; imagem da página preservada em { $path }]

journal.window.stored.document.marker.image.description.unavailable.stripped = > [descrição de imagem indisponível — { $reason }]

journal.window.stored.document.marker.model.extracted = > [extraído pelo modelo a partir da imagem da página — pode conter erros]

journal.window.stored.document.marker.model.extracted.raster = > [extraído pelo modelo a partir da imagem da página — pode conter erros; arquivo original: { $path }]

journal.window.stored.document.marker.page.text.unavailable.no.raster = > [texto da página indisponível — { $reason }; não foi possível gerar a imagem da página]

journal.window.stored.document.marker.page.text.unavailable.raster = > [texto da página indisponível — { $reason }; imagem da página preservada em { $path }]

journal.window.stored.document.marker.page.text.unavailable.stripped = > [texto da página indisponível — { $reason }]

journal.window.stored.document.page.heading = ## Página { $page }

journal.window.stored.document.pages = **Páginas:** { $count }

journal.window.stored.document.pages.count = { $quantity ->
        [one] { $count } página
        [many] { $count } de páginas
       *[other] { $count } páginas
    }

journal.window.stored.document.type = **Tipo:** Documento

journal.window.stored.document.worker.warnings = **Avisos do processo de trabalho:**

journal.window.stored.event.all.day.multi = { $quantity ->
        [one] **{ $date }** ({ $days } dia)
        [many] **{ $date }** ({ $days } de dias)
       *[other] **{ $date }** ({ $days } dias)
    }

journal.window.stored.event.all.day.single = **{ $date }** (o dia todo)

journal.window.stored.event.preview.all.day = o dia todo

journal.window.stored.event.preview.days = { $quantity ->
        [one] { $days } dia
        [many] { $days } de dias
       *[other] { $days } dias
    }

journal.window.stored.event.repeats = Repetição: { $rule }

journal.window.stored.event.rrule.count = { $quantity ->
        [one] { $base }, { $count } vez
        [many] { $base }, { $count } de vezes
       *[other] { $base }, { $count } vezes
    }

journal.window.stored.event.rrule.daily = diariamente

journal.window.stored.event.rrule.every.days = A cada { $interval } dias

journal.window.stored.event.rrule.every.months = A cada { $interval } meses

journal.window.stored.event.rrule.every.weeks = A cada { $interval } semanas

journal.window.stored.event.rrule.every.years = A cada { $interval } anos

journal.window.stored.event.rrule.in.months = { $base } em { $months }

journal.window.stored.event.rrule.month.apr = Abr

journal.window.stored.event.rrule.month.aug = Ago

journal.window.stored.event.rrule.month.dec = Dez

journal.window.stored.event.rrule.month.feb = Fev

journal.window.stored.event.rrule.month.jan = Jan

journal.window.stored.event.rrule.month.jul = Jul

journal.window.stored.event.rrule.month.jun = Jun

journal.window.stored.event.rrule.month.mar = Mar

journal.window.stored.event.rrule.month.may = Mai

journal.window.stored.event.rrule.month.nov = Nov

journal.window.stored.event.rrule.month.oct = Out

journal.window.stored.event.rrule.month.sep = Set

journal.window.stored.event.rrule.monthly = Mensalmente

journal.window.stored.event.rrule.nth.fri = { $position ->
    [first] na primeira sexta-feira
    [second] na segunda sexta-feira
    [third] na terceira sexta-feira
    [fourth] na quarta sexta-feira
    [fifth] na quinta sexta-feira
   *[last] na última sexta-feira
}

journal.window.stored.event.rrule.nth.mon = { $position ->
    [first] na primeira segunda-feira
    [second] na segunda segunda-feira
    [third] na terceira segunda-feira
    [fourth] na quarta segunda-feira
    [fifth] na quinta segunda-feira
   *[last] na última segunda-feira
}

journal.window.stored.event.rrule.nth.sat = { $position ->
    [first] no primeiro sábado
    [second] no segundo sábado
    [third] no terceiro sábado
    [fourth] no quarto sábado
    [fifth] no quinto sábado
   *[last] no último sábado
}

journal.window.stored.event.rrule.nth.sun = { $position ->
    [first] no primeiro domingo
    [second] no segundo domingo
    [third] no terceiro domingo
    [fourth] no quarto domingo
    [fifth] no quinto domingo
   *[last] no último domingo
}

journal.window.stored.event.rrule.nth.thu = { $position ->
    [first] na primeira quinta-feira
    [second] na segunda quinta-feira
    [third] na terceira quinta-feira
    [fourth] na quarta quinta-feira
    [fifth] na quinta quinta-feira
   *[last] na última quinta-feira
}

journal.window.stored.event.rrule.nth.tue = { $position ->
    [first] na primeira terça-feira
    [second] na segunda terça-feira
    [third] na terceira terça-feira
    [fourth] na quarta terça-feira
    [fifth] na quinta terça-feira
   *[last] na última terça-feira
}

journal.window.stored.event.rrule.nth.wed = { $position ->
    [first] na primeira quarta-feira
    [second] na segunda quarta-feira
    [third] na terceira quarta-feira
    [fourth] na quarta quarta-feira
    [fifth] na quinta quarta-feira
   *[last] na última quarta-feira
}

journal.window.stored.event.rrule.on.days = { $base } em { $days }

journal.window.stored.event.rrule.on.monthday = { $base } no dia { $days }

journal.window.stored.event.rrule.on.nth = { $base } { $days }

journal.window.stored.event.rrule.until = { $base }, até { $until }

journal.window.stored.event.rrule.weekday.fri = Sex

journal.window.stored.event.rrule.weekday.mon = Seg

journal.window.stored.event.rrule.weekday.sat = Sáb

journal.window.stored.event.rrule.weekday.sun = Dom

journal.window.stored.event.rrule.weekday.thu = Qui

journal.window.stored.event.rrule.weekday.tue = Ter

journal.window.stored.event.rrule.weekday.wed = Qua

journal.window.stored.event.rrule.weekly = semanalmente

journal.window.stored.event.rrule.yearly = Anualmente

journal.window.stored.event.timed.duration = **{ $when }** ({ $minutes } min)

journal.window.stored.event.where = Local: { $location }

journal.window.stored.event.with = Com: { $names }

journal.window.stored.evernote.attachment.missing = falta um anexo nesta exportação.

journal.window.stored.evernote.attachment.oversized = um anexo tem mais de 25 MB, então ficou de fora.

journal.window.stored.evernote.attachment.unmatched = um anexo não correspondia a esta nota, então ficou de fora.

journal.window.stored.evernote.author = autoria: { $author }

journal.window.stored.evernote.encrypted = uma parte desta nota está criptografada no Evernote. ela não foi trazida.

journal.window.stored.evernote.tags = etiquetas: { $tags }

journal.window.stored.evernote.task.due = { $title }, prazo { $due }

journal.window.stored.evernote.url = url: { $url }

journal.window.stored.image.caption = **Legenda:**

journal.window.stored.image.date = **Data:** { $date }

journal.window.stored.image.description.header = > [descrição de imagem — derivada por modelo]

journal.window.stored.image.description.unavailable = > indisponível — { $reason }

journal.window.stored.image.dimensions = **Dimensões:** { $width }×{ $height }

journal.window.stored.image.entry.numbered = { $title } (foto { $index })

journal.window.stored.image.entry.untitled = { $source } · { $date }

journal.window.stored.image.format = **Formato:** { $format }

journal.window.stored.image.type = **Tipo:** Imagem

journal.window.system.health.backlog.age.day = { $quantity ->
        [one] { $count } dia
        [many] { $count } de dias
       *[other] { $count } dias
    }

journal.window.system.health.backlog.age.hour = { $quantity ->
        [one] { $count } hora
        [many] { $count } de horas
       *[other] { $count } horas
    }

journal.window.system.health.backlog.age.minute = { $quantity ->
        [one] { $count } minuto
        [many] { $count } de minutos
       *[other] { $count } minutos
    }

journal.window.system.health.backlog.day.a.chatgpt.usage.limit.was.reached.check.usage.and.app.limits.in.chatgpt = um limite de uso do ChatGPT foi atingido. verifique o uso e os limites do app nas configurações do ChatGPT

journal.window.system.health.backlog.day.a.processing.step.keeps.failing.try.again = uma etapa de processamento continua falhando. tente novamente

journal.window.system.health.backlog.day.a.setting.s.missing.check.your.journal.s.setup = falta uma configuração. verifique a configuração do seu diário

journal.window.system.health.backlog.day.confidential.processing.isn.t.active.for.this.journal.open.the.thinking = o processamento confidencial não está ativo para este diário. abra a página de pensamento para ver por quê.

journal.window.system.health.backlog.day.original.raw.media.is.missing.or.damaged.re.import.it = a mídia bruta original está faltando ou danificada. importe-a de novo

journal.window.system.health.backlog.day.repair.has.stalled.try.again = o reparo está parado sem avançar. tente novamente

journal.window.system.health.backlog.day.repair.is.having.trouble.keeping.up.may.need.a.hand = o reparo está com dificuldade de acompanhar o ritmo. talvez precise de uma ajuda

journal.window.system.health.backlog.day.repair.status.is.unclear.right.now = o estado do reparo não está claro agora

journal.window.system.health.backlog.day.repairing.itself.check.back.soon = reparando-se sozinho. volte daqui a pouco

journal.window.system.health.backlog.day.signed.out.of.chatgpt.sign.in.again.on.the.thinking.page = você saiu do ChatGPT. entre novamente na página de pensamento

journal.window.system.health.backlog.day.the.ai.model.spent.its.whole.reply.thinking.try.another.model.on.the.th = o modelo de IA gastou a resposta inteira pensando. tente outro modelo na página de pensamento

journal.window.system.health.backlog.day.the.ai.provider.refused.a.request.retrying.won.t.help.this.is.a.defect = o provedor de IA recusou uma solicitação. tentar de novo não ajuda; isto é um defeito para relatar.

journal.window.system.health.backlog.day.the.ai.provider.was.unreachable.try.again = não foi possível conectar ao provedor de IA. tente novamente

journal.window.system.health.backlog.day.this.chatgpt.account.can.t.be.used.for.thinking.pick.another.provider.o = esta conta do ChatGPT não pode ser usada para o pensamento. escolha outro provedor na página de pensamento

journal.window.system.health.backlog.day.this.day.s.remaining.content.still.will.not.fit.the.on.device.model.aft = o conteúdo restante deste dia ainda não cabe no modelo no próprio dispositivo, mesmo depois de reduzido. vai continuar tentando

journal.window.system.health.backlog.day.waiting.to.retry.automatically.no.action.needed.yet = aguardando para tentar de novo automaticamente. ainda não é preciso fazer nada

journal.window.system.health.backlog.day.your.ai.provider.turned.down.your.key.check.it.on.the.thinking.page = seu provedor de IA recusou a sua chave. verifique a chave na página de pensamento

journal.window.system.health.backlog.verdict.age.unknown = sem um horário confiável da última atualização de estado, o seu diário não consegue saber se está em dia.

journal.window.system.health.backlog.verdict.all.caught.up = o seu diário está com tudo em dia.

journal.window.system.health.backlog.verdict.caught.up = o seu diário está em dia.

journal.window.system.health.backlog.verdict.mixed = { $stuck_quantity ->
        [one] { $stuck_days } dia precisa de uma ajuda. { $pending_quantity ->
                [one] mais { $pending_days } dia ainda está sendo posto em dia.
                [many] mais { $pending_days } de dias ainda estão sendo postos em dia.
               *[other] mais { $pending_days } dias ainda estão sendo postos em dia.
            }
        [many] { $stuck_days } de dias precisam de uma ajuda. { $pending_quantity ->
                [one] mais { $pending_days } dia ainda está sendo posto em dia.
                [many] mais { $pending_days } de dias ainda estão sendo postos em dia.
               *[other] mais { $pending_days } dias ainda estão sendo postos em dia.
            }
       *[other] { $stuck_days } dias precisam de uma ajuda. { $pending_quantity ->
                [one] mais { $pending_days } dia ainda está sendo posto em dia.
                [many] mais { $pending_days } de dias ainda estão sendo postos em dia.
               *[other] mais { $pending_days } dias ainda estão sendo postos em dia.
            }
    }

journal.window.system.health.backlog.verdict.pending = { $quantity ->
        [one] { $count } dia ainda está sendo posto em dia.
        [many] { $count } de dias ainda estão sendo postos em dia.
       *[other] { $count } dias ainda estão sendo postos em dia.
    }

journal.window.system.health.backlog.verdict.stale.day = { $quantity ->
        [one] não está claro se o seu diário está em dia; a última atualização foi há { $count } dia.
        [many] não está claro se o seu diário está em dia; a última atualização foi há { $count } de dias.
       *[other] não está claro se o seu diário está em dia; a última atualização foi há { $count } dias.
    }

journal.window.system.health.backlog.verdict.stale.hour = { $quantity ->
        [one] não está claro se o seu diário está em dia; a última atualização foi há { $count } hora.
        [many] não está claro se o seu diário está em dia; a última atualização foi há { $count } de horas.
       *[other] não está claro se o seu diário está em dia; a última atualização foi há { $count } horas.
    }

journal.window.system.health.backlog.verdict.stale.unknown = sem um horário confiável da última atualização de estado, o seu diário não consegue saber se está em dia.

journal.window.system.health.backlog.verdict.stuck = { $quantity ->
        [one] em dia, exceto { $count } dia que precisa de uma ajuda.
        [many] em dia, exceto { $count } de dias que precisam de uma ajuda.
       *[other] em dia, exceto { $count } dias que precisam de uma ajuda.
    }

journal.window.system.health.backlog.verdict.unclear.now = não está claro se o seu diário está em dia agora.

journal.window.system.health.index.behind.count = { $quantity ->
        [one] a busca está atualizando o índice com { $count } alteração no seu diário.
        [many] a busca está atualizando o índice com { $count } de alterações no seu diário.
       *[other] a busca está atualizando o índice com { $count } alterações no seu diário.
    }

journal.window.system.health.index.building = a busca ainda está sendo montada.

journal.window.system.health.index.catching.up = a busca está atualizando o índice com o seu diário.

journal.window.system.health.index.check.overdue = a verificação diária da busca não termina há mais de dois dias, então algumas alterações podem não aparecer na busca.

journal.window.system.health.index.classification.stalled = a busca parou de classificar algumas entradas mais antigas nas suas facetas e precisa de um reparo.

journal.window.system.health.index.damage.check = a busca encontrou um problema no índice e está verificando.

journal.window.system.health.index.failed.deletions = não foi possível tirar da busca algumas entradas removidas.

journal.window.system.health.index.failed.files = não foi possível adicionar à busca algumas atualizações do diário.

journal.window.system.health.index.newer.generation = uma versão mais recente do solstone foi a última a atualizar a busca, então esta versão não vai adicionar alterações novas a ela.

journal.window.system.health.index.ok = a busca está em dia com o seu diário.

journal.window.system.health.index.queued.unavailable = a busca não consegue verificar as atualizações na fila agora.

journal.window.system.health.index.repair = a busca parou de se atualizar e precisa de um reparo.

journal.window.system.health.index.repeated.rebuild = a busca precisou se reconstruir mais de uma vez nesta semana, o que pode indicar que o disco está falhando.

journal.window.system.health.index.retained.count = { $quantity ->
        [one] a busca ainda mostra { $count } entrada que não está mais no seu diário.
        [many] a busca ainda mostra { $count } de entradas que não estão mais no seu diário.
       *[other] a busca ainda mostra { $count } entradas que não estão mais no seu diário.
    }

journal.window.system.health.index.unreadable = a busca não consegue ler o índice agora.

journal.window.system.health.not.yet.engine = o seu diário começa a pôr tudo em dia assim que você escolher onde o pensamento acontece.

journal.window.system.health.not.yet.engine.byo = o seu diário começa a pôr tudo em dia assim que o seu próprio modelo estiver configurado.

journal.window.system.health.not.yet.engine.local = o seu diário começa a pôr tudo em dia assim que o pensamento local estiver configurado.

journal.window.system.health.not.yet.engine.spp = o seu diário começa a pôr tudo em dia assim que o processamento confidencial estiver configurado.

journal.window.system.health.not.yet.first.night = você vai ver se o seu diário está em dia depois da primeira noite dele.

journal.window.system.health.not.yet.search = a busca atualiza o índice durante a noite.

journal.window.system.health.unfinished.template.many.days = { $slot1 } atividades não terminaram de ser processadas. a mais antiga: { $slot2 }

journal.window.system.health.unfinished.template.many.one.day = { $slot1 } atividades de { $slot2 } não terminaram de ser processadas

journal.window.system.health.unfinished.template.one = uma atividade de { $slot1 } não terminou de ser processada

journal.window.time.duration.day.count = { $quantity ->
        [one] { $count } dia
        [many] { $count } de dias
       *[other] { $count } dias
    }

journal.window.time.duration.hour.count = { $quantity ->
        [one] { $count } hora
        [many] { $count } de horas
       *[other] { $count } horas
    }

journal.window.time.duration.minute.count = { $quantity ->
        [one] { $count } minuto
        [many] { $count } de minutos
       *[other] { $count } minutos
    }

journal.window.time.duration.month.count = { $quantity ->
        [one] { $count } mês
        [many] { $count } de meses
       *[other] { $count } meses
    }

journal.window.time.duration.second.count = { $quantity ->
        [one] { $count } segundo
        [many] { $count } de segundos
       *[other] { $count } segundos
    }

journal.window.time.duration.week.count = { $quantity ->
        [one] { $count } semana
        [many] { $count } de semanas
       *[other] { $count } semanas
    }

journal.window.entities.delete.erases.when = { $when ->
    [today] será apagada hoje a menos que você a recupere.
    [tomorrow] será apagada amanhã a menos que você a recupere.
   *[date] será apagada em { $erase_day } a menos que você a recupere.
    }

journal.window.entities.delete.they.erase.when = { $when ->
    [today] serão apagadas hoje a menos que você as recupere.
    [tomorrow] serão apagadas amanhã a menos que você as recupere.
   *[date] serão apagadas em { $erase_day } a menos que você as recupere.
    }

journal.window.entities.faces.self.chosen.alt = sua foto de perfil

journal.window.entities.faces.self.confirmed.lede = você escolheu esta como sua foto de perfil.

journal.window.entities.faces.self.dismissed.lede = você escolheu não ter foto de perfil. se surgirem outras fotos de perfil que possam ser você, elas podem aparecer aqui.

journal.window.entities.faces.self.done.chosen = sua foto de perfil foi salva.

journal.window.entities.faces.self.done.dismissed = nenhuma foto de perfil salva para você.

journal.window.entities.faces.self.done.rejected = ok, essa não é você.

journal.window.entities.faces.self.facet.hint = escolher sua foto de perfil

journal.window.entities.faces.self.meeting.alt = uma foto de perfil de uma reunião em { $day } que pode ser você

journal.window.entities.faces.self.not.them = não sou eu

journal.window.entities.faces.self.photo.alt = uma foto de perfil tirada de uma foto em { $day } que pode ser você

journal.window.entities.faces.self.possible.lede = estas fotos de perfil das suas reuniões podem ser você. nenhuma é usada até você escolher uma.

journal.window.entities.faces.self.possible.lede.photos = estas fotos de perfil das suas reuniões ou fotos podem ser você. nenhuma é usada até você escolher uma.

journal.window.entities.faces.self.possible.lede.photos.only = estas fotos de perfil tiradas das suas fotos podem ser você. nenhuma é usada até você escolher uma.

journal.window.entities.faces.self.possible.title = escolha sua foto de perfil

journal.window.entities.faces.self.source.anchored = ao lado do seu nome

journal.window.entities.faces.self.source.box = no seu tile de vídeo

journal.window.entities.faces.self.suggested.title = é você?

journal.window.network.device.sources.recent = áudio, tela e localização mostram só os envios recentes.
