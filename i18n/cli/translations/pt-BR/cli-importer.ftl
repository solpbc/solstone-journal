journal.cli.backfill.committed = ALTERAÇÕES GRAVADAS

journal.cli.backfill.day.missing = O dia { $day } não foi encontrado no diário

journal.cli.backfill.days = Não foi possível listar os dias do chronicle: { $error }

journal.cli.backfill.flags.conflict = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: erro: argumento { $flag }: não permitido com o argumento { $previous }

journal.cli.backfill.flags.missing = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: erro: argumento { $day_flag }: era esperado um argumento

journal.cli.backfill.flags.unknown = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: erro: argumentos não reconhecidos: { $argument }

journal.cli.backfill.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }Preencher com registros de processamento vazios as saídas nativas{ $line_break }de { $handlers } paradas só com o cabeçalho{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }exibir esta mensagem de ajuda e sair{ $line_break }{ $indent_2 }{ $day_option }{ $gap_6 }Dia no formato { $date_format }; o padrão são todos os dias{ $line_break }{ $indent_2 }{ $commit_option }{ $gap_7 }Reescrever os cabeçalhos { $jsonl_format } elegíveis com registros de processamento vazios{ $line_break }{ $indent_2 }{ $dry_run_option }{ $gap_6 }Ver prévia das saídas elegíveis sem gravar alterações{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }Ativar a saída detalhada{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }Ativar os registros de depuração

journal.cli.backfill.identity.ambiguous = o diretório de fluxo nomeado "{ $default_stream }" não pode ser escrito como identidade de registro: { $path }

journal.cli.backfill.identity.duplicate = vários segmentos compartilham o fluxo { $stream } e a chave { $key }

journal.cli.backfill.identity.encoding = o caminho do segmento não pode ser representado em { $encoding }: { $path }

journal.cli.backfill.invalid.day = era esperado um dia no formato { $date_format }

journal.cli.backfill.marker = { $path } foi carimbado, mas não foi possível marcar o dia { $day } como atualizado: { $error }

journal.cli.backfill.preview = SIMULAÇÃO (nenhuma alteração gravada)

journal.cli.backfill.segment.directory = Não foi possível listar o diretório de segmentos { $path }: { $error }

journal.cli.backfill.segments = Não foi possível listar os segmentos do dia { $day }: { $error }

journal.cli.backfill.stamp.changed = Não foi possível carimbar { $path }: o arquivo mudou depois da classificação

journal.cli.backfill.stamp.read = Não foi possível carimbar { $path }: não foi possível ler o arquivo de novo: { $error }

journal.cli.backfill.stamp.write = Não foi possível carimbar { $path }: falha na gravação: { $error }

journal.cli.backfill.stream.directory = Não foi possível listar o diretório de fluxo { $path }: não é um diretório

journal.cli.backfill.stream.encoding = o fluxo do segmento não pode ser representado em { $encoding }: { $path }

journal.cli.doctor.backlog.backfill.consolidation.failed = falha nas atualizações de entidades do histórico antigo: { $error }

journal.cli.doctor.backlog.backfill.consolidation.fix = corrija a causa do erro acima, remova { $path }, se existir, e reinicie seu diário para tentar novamente

journal.cli.doctor.backlog.backfill.consolidation.unreadable = não foi possível ler o estado da atualização de entidades do histórico antigo: { $error }

journal.cli.doctor.backlog.band = { $recording_count ->
    [one] faixa { $band }: { $recordings } segmento pronto / restantes: { $recordings_left }, { $outputs } { $output_count ->
        [one] saída diária pronta
        [many] de saídas diárias prontas
       *[other] saídas diárias prontas
    } / restantes: { $outputs_left }, { $activities } { $activity_count ->
        [one] atividade restante
        [many] de atividades restantes
       *[other] atividades restantes
    }, { $requests } { $request_count ->
        [one] solicitação do titular
        [many] de solicitações do titular
       *[other] solicitações do titular
    }, { $permission } aguardando permissão, { $prerequisites } aguardando pré-requisitos
    [many] faixa { $band }: { $recordings } de segmentos prontos / restantes: { $recordings_left }, { $outputs } { $output_count ->
        [one] saída diária pronta
        [many] de saídas diárias prontas
       *[other] saídas diárias prontas
    } / restantes: { $outputs_left }, { $activities } { $activity_count ->
        [one] atividade restante
        [many] de atividades restantes
       *[other] atividades restantes
    }, { $requests } { $request_count ->
        [one] solicitação do titular
        [many] de solicitações do titular
       *[other] solicitações do titular
    }, { $permission } aguardando permissão, { $prerequisites } aguardando pré-requisitos
   *[other] faixa { $band }: { $recordings } segmentos prontos / restantes: { $recordings_left }, { $outputs } { $output_count ->
        [one] saída diária pronta
        [many] de saídas diárias prontas
       *[other] saídas diárias prontas
    } / restantes: { $outputs_left }, { $activities } { $activity_count ->
        [one] atividade restante
        [many] de atividades restantes
       *[other] atividades restantes
    }, { $requests } { $request_count ->
        [one] solicitação do titular
        [many] de solicitações do titular
       *[other] solicitações do titular
    }, { $permission } aguardando permissão, { $prerequisites } aguardando pré-requisitos
}

journal.cli.doctor.backlog.caught = em dia

journal.cli.doctor.backlog.caught.capped = { $day_count ->
    [one] em dia; { $days } dia concluído com { $unit_count ->
        [one] trabalho do dia limitado
        [many] trabalhos do dia limitados
       *[other] trabalhos do dia limitados
    }
    [many] em dia; { $days } de dias concluídos com { $unit_count ->
        [one] trabalho do dia limitado
        [many] trabalhos do dia limitados
       *[other] trabalhos do dia limitados
    }
   *[other] em dia; { $days } dias concluídos com { $unit_count ->
        [one] trabalho do dia limitado
        [many] trabalhos do dia limitados
       *[other] trabalhos do dia limitados
    }
}

journal.cli.doctor.backlog.change.recorded = { $name } registrou uma alteração em { $location }; resolva a alteração registrada antes que esse dia seja refeito

journal.cli.doctor.backlog.change.started = { $name } pode ter iniciado uma alteração, mas não confirmou a conclusão em { $location }; resolva a alteração em andamento antes de reprocessar

journal.cli.doctor.backlog.checked = trabalho recente verificado

journal.cli.doctor.backlog.checked.capped = { $day_count ->
    [one] trabalho recente verificado; { $days } dia concluído com { $unit_count ->
        [one] trabalho do dia limitado
        [many] trabalhos do dia limitados
       *[other] trabalhos do dia limitados
    }
    [many] trabalho recente verificado; { $days } de dias concluídos com { $unit_count ->
        [one] trabalho do dia limitado
        [many] trabalhos do dia limitados
       *[other] trabalhos do dia limitados
    }
   *[other] trabalho recente verificado; { $days } dias concluídos com { $unit_count ->
        [one] trabalho do dia limitado
        [many] trabalhos do dia limitados
       *[other] trabalhos do dia limitados
    }
}

journal.cli.doctor.backlog.deferred = { $name } parou em { $location }; pode tentar novamente em uma execução posterior, depois que o dia local mudar

journal.cli.doctor.backlog.deferred.reason = { $name } parou em { $location } com o motivo { $reason }; pode tentar novamente em uma execução posterior, depois que o dia local mudar

journal.cli.doctor.backlog.eligible = { $name } parou em { $location }; pode tentar novamente na próxima execução elegível

journal.cli.doctor.backlog.eligible.reason = { $name } parou em { $location } com o motivo { $reason }; pode tentar novamente na próxima execução elegível

journal.cli.doctor.backlog.empty.date = nenhum

journal.cli.doctor.backlog.exhausted = { $name } parou em { $location } após a nova tentativa automática; execute { $command }

journal.cli.doctor.backlog.exhausted.reason = { $name } parou em { $location } com o motivo { $reason } após a nova tentativa automática; execute { $command }

journal.cli.doctor.backlog.hold.retry = { $day }: { $reason } (tentar novamente: { $unit })

journal.cli.doctor.backlog.inventory.partial.current = { $quantity ->
    [one] { $inspected } de { $total } dia examinado, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame incompleto; em espera: { $holds }
    [many] { $inspected } de { $total } de dias examinados, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame incompleto; em espera: { $holds }
   *[other] { $inspected } de { $total } dias examinados, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame incompleto; em espera: { $holds }
}

journal.cli.doctor.backlog.inventory.partial.current.clear = { $quantity ->
    [one] { $inspected } de { $total } dia examinado, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame incompleto
    [many] { $inspected } de { $total } de dias examinados, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame incompleto
   *[other] { $inspected } de { $total } dias examinados, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame incompleto
}

journal.cli.doctor.backlog.inventory.partial.last = { $quantity ->
    [one] { $inspected } de { $total } dia examinado, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame incompleto; último progresso conhecido; em espera: { $holds }
    [many] { $inspected } de { $total } de dias examinados, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame incompleto; último progresso conhecido; em espera: { $holds }
   *[other] { $inspected } de { $total } dias examinados, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame incompleto; último progresso conhecido; em espera: { $holds }
}

journal.cli.doctor.backlog.inventory.partial.last.clear = { $quantity ->
    [one] { $inspected } de { $total } dia examinado, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame incompleto; último progresso conhecido
    [many] { $inspected } de { $total } de dias examinados, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame incompleto; último progresso conhecido
   *[other] { $inspected } de { $total } dias examinados, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame incompleto; último progresso conhecido
}

journal.cli.doctor.backlog.inventory.whole.current = { $quantity ->
    [one] { $inspected } de { $total } dia examinado, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame do diário inteiro; em espera: { $holds }
    [many] { $inspected } de { $total } de dias examinados, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame do diário inteiro; em espera: { $holds }
   *[other] { $inspected } de { $total } dias examinados, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame do diário inteiro; em espera: { $holds }
}

journal.cli.doctor.backlog.inventory.whole.current.clear = { $quantity ->
    [one] { $inspected } de { $total } dia examinado, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame do diário inteiro
    [many] { $inspected } de { $total } de dias examinados, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame do diário inteiro
   *[other] { $inspected } de { $total } dias examinados, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame do diário inteiro
}

journal.cli.doctor.backlog.inventory.whole.last = { $quantity ->
    [one] { $inspected } de { $total } dia examinado, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame do diário inteiro; último progresso conhecido; em espera: { $holds }
    [many] { $inspected } de { $total } de dias examinados, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame do diário inteiro; último progresso conhecido; em espera: { $holds }
   *[other] { $inspected } de { $total } dias examinados, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame do diário inteiro; último progresso conhecido; em espera: { $holds }
}

journal.cli.doctor.backlog.inventory.whole.last.clear = { $quantity ->
    [one] { $inspected } de { $total } dia examinado, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame do diário inteiro; último progresso conhecido
    [many] { $inspected } de { $total } de dias examinados, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame do diário inteiro; último progresso conhecido
   *[other] { $inspected } de { $total } dias examinados, de { $oldest } a { $newest }, situação em { $as_of }; { $bands }; exame do diário inteiro; último progresso conhecido
}

journal.cli.doctor.backlog.pending = pendente: { $days }

journal.cli.doctor.backlog.pending.counts = { $pending_count ->
    [one] { $pending } dia pendente, { $stuck } { $stuck_count ->
        [one] dia parado
        [many] de dias parados
       *[other] dias parados
    }
    [many] { $pending } de dias pendentes, { $stuck } { $stuck_count ->
        [one] dia parado
        [many] de dias parados
       *[other] dias parados
    }
   *[other] { $pending } dias pendentes, { $stuck } { $stuck_count ->
        [one] dia parado
        [many] de dias parados
       *[other] dias parados
    }
}

journal.cli.doctor.backlog.pending.oldest = { $pending_count ->
    [one] { $pending } dia pendente, { $stuck } { $stuck_count ->
        [one] dia parado
        [many] de dias parados
       *[other] dias parados
    }; pendência mais antiga: { $day }
    [many] { $pending } de dias pendentes, { $stuck } { $stuck_count ->
        [one] dia parado
        [many] de dias parados
       *[other] dias parados
    }; pendência mais antiga: { $day }
   *[other] { $pending } dias pendentes, { $stuck } { $stuck_count ->
        [one] dia parado
        [many] de dias parados
       *[other] dias parados
    }; pendência mais antiga: { $day }
}

journal.cli.doctor.backlog.resolve = { $name } parou em { $location }; resolva o conflito antes de reprocessar um dia passado

journal.cli.doctor.backlog.resolve.reason = { $name } parou em { $location } com o motivo { $reason }; resolva o conflito antes de reprocessar um dia passado

journal.cli.doctor.backlog.retry = { $name } parou em { $location }; execute { $command }

journal.cli.doctor.backlog.retry.reason = { $name } parou em { $location } com o motivo { $reason }; execute { $command }

journal.cli.doctor.backlog.review.started = { $name } pode ter iniciado uma alteração de revisão de entidade, mas não confirmou a conclusão em { $location }; resolva a alteração em andamento antes de reprocessar

journal.cli.doctor.backlog.stuck = parado: { $days }

journal.cli.doctor.backlog.unfinished = { $activity_count ->
    [one] { $activities } atividade em { $days } { $day_count ->
        [one] dia concluído
        [many] de dias concluídos
       *[other] dias concluídos
    } não terminou de ser processada
    [many] { $activities } de atividades em { $days } { $day_count ->
        [one] dia concluído
        [many] de dias concluídos
       *[other] dias concluídos
    } não terminaram de ser processadas
   *[other] { $activities } atividades em { $days } { $day_count ->
        [one] dia concluído
        [many] de dias concluídos
       *[other] dias concluídos
    } não terminaram de ser processadas
}

journal.cli.doctor.backlog.unknown = desconhecido: { $days }

journal.cli.doctor.backlog.unknown.count = { $quantity ->
    [one] não foi possível determinar tudo; { $days } dia desconhecido
    [many] não foi possível determinar tudo; { $days } de dias desconhecidos
   *[other] não foi possível determinar tudo; { $days } dias desconhecidos
}

journal.cli.doctor.backup.association = { $association ->
    [unbound] associação com a configuração desconhecida; apenas histórico
    [unknown] associação com a configuração atual indisponível
    [superseded] configuração substituída; apenas histórico
    [current] corresponde à configuração selecionada
   *[invalid] associação registrada com a configuração indisponível
}

journal.cli.doctor.backup.attempt.incomplete = { $outcome ->
    [success] backup ativado; última tentativa registrada: cópia bem-sucedida em { $date }; alguns arquivos não foram copiados; { $history }; { $association }
    [incomplete] backup ativado; última tentativa registrada: cópia incompleta em { $date }; alguns arquivos não foram copiados; { $history }; { $association }
   *[failed] backup ativado; última tentativa registrada: falha em { $date }; alguns arquivos não foram copiados; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.locked = { $outcome ->
    [success] backup ativado; última tentativa registrada: cópia bem-sucedida em { $date }; o repositório estava bloqueado; { $history }; { $association }
    [incomplete] backup ativado; última tentativa registrada: cópia incompleta em { $date }; o repositório estava bloqueado; { $history }; { $association }
   *[failed] backup ativado; última tentativa registrada: falha em { $date }; o repositório estava bloqueado; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.ordinary = { $outcome ->
    [success] backup ativado; última tentativa registrada: cópia bem-sucedida em { $date }; { $history }; { $association }
    [incomplete] backup ativado; última tentativa registrada: cópia incompleta em { $date }; { $history }; { $association }
   *[failed] backup ativado; última tentativa registrada: falha em { $date }; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.refused = { $outcome ->
    [success] backup ativado; última tentativa registrada: cópia bem-sucedida em { $date }; chave de backup recusada; { $history }; { $association }
    [incomplete] backup ativado; última tentativa registrada: cópia incompleta em { $date }; chave de backup recusada; { $history }; { $association }
   *[failed] backup ativado; última tentativa registrada: falha em { $date }; chave de backup recusada; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.timeout = { $outcome ->
    [success] backup ativado; última tentativa registrada: cópia bem-sucedida em { $date }; tempo esgotado; { $history }; { $association }
    [incomplete] backup ativado; última tentativa registrada: cópia incompleta em { $date }; tempo esgotado; { $history }; { $association }
   *[failed] backup ativado; última tentativa registrada: falha em { $date }; tempo esgotado; { $history }; { $association }
}

journal.cli.doctor.backup.attempt.unknown = { $outcome ->
    [success] backup ativado; última tentativa registrada: cópia bem-sucedida em { $date }; causa desconhecida; { $history }; { $association }
    [incomplete] backup ativado; última tentativa registrada: cópia incompleta em { $date }; causa desconhecida; { $history }; { $association }
   *[failed] backup ativado; última tentativa registrada: falha em { $date }; causa desconhecida; { $history }; { $association }
}

journal.cli.doctor.backup.date.unknown = data desconhecida

journal.cli.doctor.backup.history.incomplete.dated = { $quantity ->
    [one] última cópia bem-sucedida (histórico): instantâneo { $snapshot } em { $date }, idade de { $seconds } segundo; cópia incompleta, alguns arquivos não foram copiados; cobertura e verificação atuais desconhecidas
    [many] última cópia bem-sucedida (histórico): instantâneo { $snapshot } em { $date }, idade de { $seconds } de segundos; cópia incompleta, alguns arquivos não foram copiados; cobertura e verificação atuais desconhecidas
   *[other] última cópia bem-sucedida (histórico): instantâneo { $snapshot } em { $date }, idade de { $seconds } segundos; cópia incompleta, alguns arquivos não foram copiados; cobertura e verificação atuais desconhecidas
}

journal.cli.doctor.backup.history.incomplete.undated = última cópia bem-sucedida (histórico): instantâneo { $snapshot } em { $date }, idade desconhecida; cópia incompleta, alguns arquivos não foram copiados; cobertura e verificação atuais desconhecidas

journal.cli.doctor.backup.history.success.dated = { $quantity ->
    [one] última cópia bem-sucedida (histórico): instantâneo { $snapshot } em { $date }, idade de { $seconds } segundo; cobertura e verificação atuais desconhecidas
    [many] última cópia bem-sucedida (histórico): instantâneo { $snapshot } em { $date }, idade de { $seconds } de segundos; cobertura e verificação atuais desconhecidas
   *[other] última cópia bem-sucedida (histórico): instantâneo { $snapshot } em { $date }, idade de { $seconds } segundos; cobertura e verificação atuais desconhecidas
}

journal.cli.doctor.backup.history.success.undated = última cópia bem-sucedida (histórico): instantâneo { $snapshot } em { $date }, idade desconhecida; cobertura e verificação atuais desconhecidas

journal.cli.doctor.backup.history.unknown = última cópia bem-sucedida desconhecida

journal.cli.doctor.backup.invalid.history = backup ativado; estado registrado indisponível; { $history }

journal.cli.doctor.backup.paused.history = backup pausado por você desde { $date }; { $history }

journal.cli.doctor.backup.snapshot.unknown = desconhecido

journal.cli.doctor.backup.status.invalid.pause = estado do backup indisponível: configuração de pausa inválida

journal.cli.doctor.backup.status.invalid.settings = estado do backup indisponível: configurações de backup inválidas

journal.cli.doctor.backup.status.invalid.switch = estado do backup indisponível: configuração de ativar/desativar inválida

journal.cli.doctor.backup.status.no.attempt = backup ativado; nenhuma tentativa registrada

journal.cli.doctor.backup.status.off = backup desativado

journal.cli.doctor.backup.status.unavailable.journal = estado do backup indisponível: não foi possível ler o diário

journal.cli.doctor.backup.status.unavailable.settings = estado do backup indisponível: não foi possível ler as configurações

journal.cli.doctor.backup.status.unconfigured = backup não configurado

journal.cli.doctor.brain.age.unknown = desconhecida

journal.cli.doctor.brain.no.component = nenhum

journal.cli.doctor.brain.report = { $headline }; { $state_key }={ $state }; { $reason_key }={ $reason }; { $component_key }={ $component }; { $age_key }={ $age }

journal.cli.doctor.brain.unknown = desconhecido: estado do cérebro indisponível

journal.cli.doctor.brain.unknown.reason = desconhecido: { $reason }

journal.cli.doctor.capture.health.active = { $rollup }; o app { $brand } está em dia em todos os dispositivos que já adicionaram algo ao seu diário

journal.cli.doctor.capture.health.data.unavailable = { $rollup }; atividade dos dispositivos indisponível

journal.cli.doctor.capture.health.inspect = abra { $health_path } para examinar cada dispositivo

journal.cli.doctor.capture.health.no.senders = { $rollup }; o app { $brand } ainda não adicionou nada ao seu diário

journal.cli.doctor.capture.health.quiet = { $rollup }; nenhum envio recusado registrado; consulte os dispositivos para ver os horários da última entrega

journal.cli.doctor.capture.health.registry.unavailable = { $rollup }; lista de dispositivos indisponível

journal.cli.doctor.capture.recent = o app { $brand } em { $client } adicionou algo pela última vez há { $hours } h

journal.cli.doctor.capture.recent.sources = { $quantity ->
    [one] o app { $brand } em { $client } adicionou algo pela última vez há { $hours } h ({ $sources } precisa de atenção)
    [many] o app { $brand } em { $client } adicionou algo pela última vez há { $hours } h ({ $sources } precisam de atenção)
   *[other] o app { $brand } em { $client } adicionou algo pela última vez há { $hours } h ({ $sources } precisam de atenção)
}

journal.cli.doctor.capture.rollup = { $rollup }; { $devices }

journal.cli.doctor.capture.sources = o app { $brand } em { $client } está com dificuldade para adicionar { $sources }

journal.cli.doctor.capture.trouble = o app { $brand } em { $client } está com dificuldade para adicionar

journal.cli.doctor.capture.trouble.sources = { $quantity ->
    [one] o app { $brand } em { $client } está com dificuldade para adicionar ({ $sources } precisa de atenção)
    [many] o app { $brand } em { $client } está com dificuldade para adicionar ({ $sources } precisam de atenção)
   *[other] o app { $brand } em { $client } está com dificuldade para adicionar ({ $sources } precisam de atenção)
}

journal.cli.doctor.client.binding.active = registros de cliente ativos={ $records }; unbound=0; o vínculo { $certificate_term } é o que vale

journal.cli.doctor.client.delivery.stall.activity.unavailable = atividade dos dispositivos indisponível

journal.cli.doctor.client.delivery.stall.inspect = abra { $health_path } para examinar o envio recusado

journal.cli.doctor.client.delivery.stall.list.unavailable = lista de dispositivos indisponível

journal.cli.doctor.client.delivery.stall.no.senders = o app { $brand } ainda não adicionou nada ao seu diário

journal.cli.doctor.client.delivery.stall.quiet = nenhum envio recusado registrado; consulte os dispositivos para ver os horários da última entrega

journal.cli.doctor.client.ingest.health.healthy = nenhum dispositivo com falha na recepção

journal.cli.doctor.client.ingest.health.rejection = falha na recepção do dispositivo { $device }: { $reason }, { $attempts }x desde { $since }

journal.cli.doctor.client.ingest.health.repair = atualize ou reinicie o dispositivo e confirme que um envio válido resolve a recusa

journal.cli.doctor.client.transport.refusal.healthy = nenhum dispositivo teve solicitações recusadas nos últimos 7 dias

journal.cli.doctor.client.transport.refusal.repair = esta é uma conexão ocupada, não perdida; relate o problema se ele continuar acontecendo

journal.cli.doctor.clients.ledger.unavailable = registro de clientes autorizados indisponível: { $reason }

journal.cli.doctor.config.dir.readable.config.unwritable = não é possível gravar no diretório de configuração do serviço: { $path }

journal.cli.doctor.config.dir.readable.config.will.create = é possível gravar no diretório pessoal; a instalação vai criar { $path }

journal.cli.doctor.config.dir.readable.config.writable = é possível gravar no diretório pessoal e no diretório de configuração do serviço ({ $path })

journal.cli.doctor.config.dir.readable.home.missing = o diretório pessoal não existe: { $path }

journal.cli.doctor.config.dir.readable.home.unusable = não é possível ler e gravar no diretório pessoal: { $path }

journal.cli.doctor.config.dir.readable.owner.unavailable = não foi possível encontrar seu diretório pessoal: { $error }

journal.cli.doctor.config.dir.readable.owner.windows = um diretório pessoal do Windows só pode ser lido no Windows

journal.cli.doctor.config.restore = repare { $config_file } ou restaure-o a partir de um backup

journal.cli.doctor.context.failed = o doctor não conseguiu resolver o contexto: { $error }

journal.cli.doctor.default.stt.ready.backend = o mecanismo configurado é { $backend }; a prontidão do parakeet não se aplica

journal.cli.doctor.default.stt.ready.download = o modelo parakeet { $coreml } não foi baixado — baixe-o com: { $models_command }

journal.cli.doctor.default.stt.ready.other.model.ready = modelo parakeet pronto em { $path }

journal.cli.doctor.default.stt.ready.unsupported = esta plataforma não aceita o parakeet

journal.cli.doctor.delivery.rejected = o diário recusou um envio de { $client }

journal.cli.doctor.delivery.rejected.sources = { $quantity ->
    [one] o diário recusou um envio de { $client } ({ $sources } precisa de atenção)
    [many] o diário recusou um envio de { $client } ({ $sources } precisam de atenção)
   *[other] o diário recusou um envio de { $client } ({ $sources } precisam de atenção)
}

journal.cli.doctor.device.day.listing.chronicle.error = fluxos dos dispositivos indisponíveis: não foi possível ler o chronicle: { $error }

journal.cli.doctor.device.day.listing.continuity.error = fluxos dos dispositivos indisponíveis: não foi possível ler a continuidade dos fluxos: { $error }

journal.cli.doctor.device.day.listing.continuity.malformed = fluxos dos dispositivos indisponíveis: não foi possível ler a continuidade dos fluxos: o registro de continuidade está malformado ou não é aceito

journal.cli.doctor.device.day.listing.fault = dia { $day } fluxo { $stream } dispositivo { $device }: { $reason }

journal.cli.doctor.device.day.listing.readable = o diário consegue ler os últimos { $days } dias de todos os dispositivos vinculados

journal.cli.doctor.device.day.listing.record.line = fluxos dos dispositivos indisponíveis: não foi possível ler o cadastro de fluxos: registro de fluxo { $record } malformado: dados malformados em { $path } na linha { $line }

journal.cli.doctor.device.day.listing.record.malformed = fluxos dos dispositivos indisponíveis: não foi possível ler o cadastro de fluxos: registro de fluxo { $record } malformado: dados malformados em { $path }

journal.cli.doctor.device.day.listing.registry.error = fluxos dos dispositivos indisponíveis: não foi possível ler o cadastro de fluxos: { $error }

journal.cli.doctor.device.day.listing.repair = um dispositivo que sincroniza esse dia recebe o aviso de que o diário não consegue lê-lo; um app { $brand } anterior à correção de 2026-09 mostra isso como offline; examine os segmentos do diretório de fluxo indicado e os respectivos { $events_file }

journal.cli.doctor.device.day.listing.streams.unbound = nenhum fluxo de dispositivo vinculado

journal.cli.doctor.device.refusal.count = { $quantity ->
    [one] o dispositivo { $device } teve solicitação recusada: { $reason }, { $attempts }x até { $last_seen }
    [many] o dispositivo { $device } teve solicitações recusadas: { $reason }, { $attempts }x até { $last_seen }
   *[other] o dispositivo { $device } teve solicitações recusadas: { $reason }, { $attempts }x até { $last_seen }
}

journal.cli.doctor.devices.absent = nenhum dispositivo cadastrado

journal.cli.doctor.devices.more = { $devices }{ $separator }+{ $extra } a mais

journal.cli.doctor.devices.unavailable = registros de dispositivos indisponíveis: { $error }

journal.cli.doctor.disk.space.layout.unsupported = a raiz de instalação resolvida não é uma árvore de instalação do tipo layout

journal.cli.doctor.disk.space.package.install = uma instalação por pacote é substituída no próprio lugar quando é atualizada, então não é preciso uma segunda cópia

journal.cli.doctor.disk.space.root.unresolved = não foi possível resolver a raiz de instalação a partir do diretório bin da instalação: { $path }

journal.cli.doctor.disk.space.size.overflow = estouro no tamanho da árvore de instalação em { $path }

journal.cli.doctor.disk.space.size.unreadable = não foi possível medir a árvore de instalação em { $path }: { $error }

journal.cli.doctor.disk.space.space.available = { $free_gib } { $gib } livres no sistema de arquivos que contém { $path } ({ $required_gib } { $gib } correspondem a uma segunda cópia desta instalação mais uma folga)

journal.cli.doctor.disk.space.space.inspect = não foi possível examinar o espaço livre em { $path }: { $error }

journal.cli.doctor.disk.space.space.low = apenas { $free_gib } { $gib } livres no sistema de arquivos que contém { $path }; { $required_gib } { $gib } correspondem a uma segunda cópia desta instalação mais uma folga

journal.cli.doctor.disk.space.space.unreadable = não foi possível ler o espaço livre em { $path }

journal.cli.doctor.durability.action.recovered = nenhuma ação é necessária: os registros recuperados ficam ao lado dos originais e estão listados aqui

journal.cli.doctor.durability.action.refused = o diário não vai iniciar até isso se resolver; cada linha acima diz se o problema se resolve depois que o computador reiniciar ou se precisa de ajuda

journal.cli.doctor.durability.action.unreadable = verifique os caminhos em 'não foi possível examinar'; os registros recuperados ficam ao lado dos originais e estão listados aqui

journal.cli.doctor.durability.admission.helper = { $finding ->
    [exited] geração { $generation } admissão { $admission }: processo auxiliar { $identity }, encerrado
    [escalated] geração { $generation } admissão { $admission }: processo auxiliar { $identity }, retirado (escalated: true)
    [retired] geração { $generation } admissão { $admission }: processo auxiliar { $identity }, retirado
    [unacknowledged] geração { $generation } admissão { $admission }: processo auxiliar { $identity }, nunca confirmado
    [spawn] geração { $generation } admissão { $admission }: processo auxiliar { $identity }, falha ao iniciar
    [unidentified] geração { $generation } admissão { $admission }: processo auxiliar { $identity }, não identificado
    [rejected] geração { $generation } admissão { $admission }: processo auxiliar { $identity }, rejeitado e recolhido
   *[reused] geração { $generation } admissão { $admission }: processo auxiliar { $identity }, PID reutilizado por outra conta
}

journal.cli.doctor.durability.admission.service = { $finding ->
    [exited] geração { $generation } admissão { $admission }: serviço { $identity }, encerrado
    [escalated] geração { $generation } admissão { $admission }: serviço { $identity }, retirado (escalated: true)
    [retired] geração { $generation } admissão { $admission }: serviço { $identity }, retirado
    [unacknowledged] geração { $generation } admissão { $admission }: serviço { $identity }, nunca confirmado
    [spawn] geração { $generation } admissão { $admission }: serviço { $identity }, falha ao iniciar
    [unidentified] geração { $generation } admissão { $admission }: serviço { $identity }, não identificado
    [rejected] geração { $generation } admissão { $admission }: serviço { $identity }, rejeitado e recolhido
   *[reused] geração { $generation } admissão { $admission }: serviço { $identity }, PID reutilizado por outra conta
}

journal.cli.doctor.durability.clean = nenhuma recuperação registrada a informar

journal.cli.doctor.durability.clean.outstanding = { $quantity ->
    [one] nenhuma recuperação registrada a informar; a execução mais recente (geração { $generation }) ainda deve { $launches } inicialização
    [many] nenhuma recuperação registrada a informar; a execução mais recente (geração { $generation }) ainda deve { $launches } de inicializações
   *[other] nenhuma recuperação registrada a informar; a execução mais recente (geração { $generation }) ainda deve { $launches } inicializações
}

journal.cli.doctor.durability.closed = { $quantity ->
    [one] a geração { $generation } foi encerrada pela inicialização que se tornou a geração { $successor } ({ $time }): { $total } admissão, já encerradas: { $exited }, paradas pelo diário: { $retired }, nunca admitidas: { $never }
    [many] a geração { $generation } foi encerrada pela inicialização que se tornou a geração { $successor } ({ $time }): { $total } de admissões, já encerradas: { $exited }, paradas pelo diário: { $retired }, nunca admitidas: { $never }
   *[other] a geração { $generation } foi encerrada pela inicialização que se tornou a geração { $successor } ({ $time }): { $total } admissões, já encerradas: { $exited }, paradas pelo diário: { $retired }, nunca admitidas: { $never }
}

journal.cli.doctor.durability.closed.restarted = { $quantity ->
    [one] a geração { $generation } foi encerrada pela inicialização que se tornou a geração { $successor } ({ $time }): { $total } admissão, já encerradas: { $exited }, paradas pelo diário: { $retired }, nunca admitidas: { $never }; o computador foi reiniciado desde então
    [many] a geração { $generation } foi encerrada pela inicialização que se tornou a geração { $successor } ({ $time }): { $total } de admissões, já encerradas: { $exited }, paradas pelo diário: { $retired }, nunca admitidas: { $never }; o computador foi reiniciado desde então
   *[other] a geração { $generation } foi encerrada pela inicialização que se tornou a geração { $successor } ({ $time }): { $total } admissões, já encerradas: { $exited }, paradas pelo diário: { $retired }, nunca admitidas: { $never }; o computador foi reiniciado desde então
}

journal.cli.doctor.durability.heading.aside = arquivos internos separados ({ $count }):

journal.cli.doctor.durability.heading.closed = execuções encerradas por uma inicialização posterior ({ $count }):

journal.cli.doctor.durability.heading.refused = inicializações recusadas ({ $count }):

journal.cli.doctor.durability.heading.unreadable = não foi possível examinar ({ $count }):

journal.cli.doctor.durability.heading.unresolved = execuções que não pararam corretamente ({ $count }):

journal.cli.doctor.durability.more = ... e mais { $count }

journal.cli.doctor.durability.outstanding = { $quantity ->
    [one] a execução mais recente (geração { $generation }) ainda deve { $launches } inicialização
    [many] a execução mais recente (geração { $generation }) ainda deve { $launches } de inicializações
   *[other] a execução mais recente (geração { $generation }) ainda deve { $launches } inicializações
}

journal.cli.doctor.durability.refusal.restart = geração { $generation }: o registro dos processos que uma retirada iniciou se perdeu, por isso o diário não vai iniciar; isso se resolve depois que o computador reiniciar

journal.cli.doctor.durability.refusal.support = geração { $generation }: o registro dos processos que uma retirada iniciou se perdeu, por isso o diário não vai iniciar; isso não se resolve sozinho e precisa de ajuda do suporte

journal.cli.doctor.durability.unresolved = geração { $generation }: { $reason }

journal.cli.doctor.executable.directory = não foi possível determinar o diretório do executável: { $path }

journal.cli.doctor.execution.error = falha na execução da verificação: { $kind }

journal.cli.doctor.execution.error.detail = falha na execução da verificação: { $kind }: { $error }

journal.cli.doctor.facet.fix = { $unrouted_quantity ->
    [one] esse segmento está faltando nas listas de atividades; verifique as declarações de facetas com `{ $doctor_command }` e as execuções recentes do Sense com `{ $logs_command }`
    [many] esses segmentos estão faltando nas listas de atividades; verifique as declarações de facetas com `{ $doctor_command }` e as execuções recentes do Sense com `{ $logs_command }`
   *[other] esses segmentos estão faltando nas listas de atividades; verifique as declarações de facetas com `{ $doctor_command }` e as execuções recentes do Sense com `{ $logs_command }`
}

journal.cli.doctor.facet.no.active = nenhum segmento ativo nos dias mais recentes

journal.cli.doctor.facet.routed = { $active_quantity ->
    [one] { $routed } de { $active } segmento ativo desde { $since } arquivado em uma faceta
    [many] { $routed } de { $active } de segmentos ativos desde { $since } arquivados em uma faceta
   *[other] { $routed } de { $active } segmentos ativos desde { $since } arquivados em uma faceta
}

journal.cli.doctor.facet.unrouted = { $active_quantity ->
    [one] { $unrouted } de { $active } segmento ativo desde { $since } { $unrouted_quantity ->
        [one] não foi arquivado
        [many] não foram arquivados
       *[other] não foram arquivados
    } em nenhuma faceta
    [many] { $unrouted } de { $active } de segmentos ativos desde { $since } { $unrouted_quantity ->
        [one] não foi arquivado
        [many] não foram arquivados
       *[other] não foram arquivados
    } em nenhuma faceta
   *[other] { $unrouted } de { $active } segmentos ativos desde { $since } { $unrouted_quantity ->
        [one] não foi arquivado
        [many] não foram arquivados
       *[other] não foram arquivados
    } em nenhuma faceta
}

journal.cli.doctor.help = usage: { $syntax }{ $line_break }{ $line_break }Executar o diagnóstico do { $brand }.{ $line_break }{ $line_break }opções:{ $line_break }{ $indent }{ $help_option }{ $help_gap }exibir esta mensagem de ajuda e sair{ $line_break }{ $indent }{ $verbose_option }{ $verbose_gap }mostrar o resultado de cada verificação{ $line_break }{ $indent }{ $json_option }{ $json_gap }emitir JSON em vez de texto{ $line_break }{ $indent }{ $jsonl_option }{ $jsonl_gap }emitir eventos com um JSON por linha em vez de texto{ $line_break }{ $indent }{ $port_option }{ $port_gap }porta a sondar (padrão: { $port }){ $line_break }{ $indent }{ $readiness_option }{ $readiness_gap }executar as verificações de prontidão da configuração inicial{ $line_break }{ $line_break }Se '{ $command }' não estiver disponível, compile o doctor nativo a partir desta árvore de trabalho:{ $line_break }{ $build_command }

journal.cli.doctor.holds.partition = partição retida { $partition }

journal.cli.doctor.holds.partition.stopped = a partição { $partition } estava em execução quando o diário parou; o diário a retém na próxima inicialização até que os processos dela deixem de existir

journal.cli.doctor.holds.record.empty = o arquivo de registro está vazio

journal.cli.doctor.holds.record.filename = nome de arquivo de partição inválido no diretório de escopo; o diário ainda o lê como um registro de tarefa

journal.cli.doctor.holds.record.invalid = não foi possível interpretar o registro: { $error }

journal.cli.doctor.holds.record.stray = entrada que não é um registro no diretório de escopo

journal.cli.doctor.holds.record.unreadable = não foi possível ler o registro: { $error }

journal.cli.doctor.holds.remove = remova { $path }: ele não guarda nada

journal.cli.doctor.holds.scope.unknown = formato de diretório de escopo não reconhecido; o diário ainda retém qualquer tarefa registrada nele

journal.cli.doctor.holds.scope.unreadable = não foi possível listar o diretório de escopo: { $error }

journal.cli.doctor.holds.stray = há um item que não é um diretório no caminho de tarefas em andamento da fila

journal.cli.doctor.holds.unreadable = não foi possível listar o diretório de retenções em andamento: { $error }

journal.cli.doctor.index.fix.checking = a busca está verificando isso por conta própria e reconstrói o índice se o dano for confirmado; execute { $command } para ver detalhes

journal.cli.doctor.index.fix.deletions = a busca continua tentando fazer essas remoções; execute { $command } para ver detalhes

journal.cli.doctor.index.fix.errors = execute { $command } e verifique os erros

journal.cli.doctor.index.fix.failed.files = a busca tenta essas atualizações novamente na verificação diária; execute { $command } para ver detalhes

journal.cli.doctor.index.fix.failed.work = a busca tenta esse trabalho novamente a cada hora; execute { $command } para ver detalhes

journal.cli.doctor.index.fix.full = execute { $command }

journal.cli.doctor.index.fix.rebuild = a busca reconstrói o índice a partir do seu diário assim que o dano for confirmado; se o problema persistir, execute { $command }

journal.cli.doctor.index.fix.reset = execute { $command }

journal.cli.doctor.index.fix.upgrade = atualize o { $brand } para a versão mais recente

journal.cli.doctor.index.fix.warnings = execute { $command } e verifique os avisos

journal.cli.doctor.journal.absent = nenhum diário local

journal.cli.doctor.journal.caught.up.backlog.unavailable = não foi possível determinar tudo; falha ao ler as pendências: { $error }

journal.cli.doctor.journal.caught.up.chronicle.entry.unavailable = não foi possível determinar tudo; falha ao ler uma entrada do chronicle: { $error }

journal.cli.doctor.journal.caught.up.chronicle.unavailable = não foi possível determinar tudo; falha ao ler o chronicle: { $error }

journal.cli.doctor.journal.caught.up.configs.unavailable = não foi possível determinar tudo; falha ao ler as configurações diárias: { $error }

journal.cli.doctor.journal.caught.up.coverage.unavailable = não foi possível determinar a cobertura dos trabalhos do dia em { $day }: { $error }

journal.cli.doctor.journal.caught.up.definitions.unavailable = não foi possível determinar tudo; não foi possível localizar as definições do processamento diário: { $error }

journal.cli.doctor.journal.caught.up.facets.day.unavailable = não foi possível determinar tudo; falha ao verificar as facetas ativas de { $day }: { $error }

journal.cli.doctor.journal.caught.up.facets.unavailable = não foi possível determinar tudo; falha ao ler as facetas: { $error }

journal.cli.doctor.journal.caught.up.inspect = abra a página de estado para ver o trabalho que está aguardando e qualquer confirmação de gasto; reprocesse um dia passado para que ele tenha prioridade logo depois de hoje

journal.cli.doctor.journal.caught.up.inventory.fix = abra a página de estado para ver o trabalho que está aguardando e o próximo passo dele

journal.cli.doctor.journal.caught.up.inventory.unavailable = exame do diário inteiro indisponível: { $error }

journal.cli.doctor.journal.caught.up.inventory.waiting = o exame do diário inteiro ainda não informou nada

journal.cli.doctor.journal.caught.up.outside.backlog = trabalho do dia fora das pendências recentes em { $day }

journal.cli.doctor.journal.caught.up.repair = execute { $doctor_command } novamente; se o problema persistir, verifique os registros do seu diário

journal.cli.doctor.journal.caught.up.unit.identity = não foi possível ler o arquivo de trabalho do dia { $file_name } no dia { $day }: a identidade do registro não corresponde ao caminho dele

journal.cli.doctor.journal.caught.up.unit.invalid = não foi possível determinar tudo; arquivo de trabalho do dia { $file_name } malformado no dia { $day }: { $source }

journal.cli.doctor.journal.caught.up.unit.unreadable = não foi possível determinar tudo; arquivo de trabalho do dia { $file_name } ilegível no dia { $day }: { $source }

journal.cli.doctor.journal.caught.up.unit.version = não foi possível ler o arquivo de trabalho do dia { $file_name } no dia { $day }: versão de registro não aceita { $version }

journal.cli.doctor.journal.caught.up.units.entry.unavailable = não foi possível determinar tudo; falha ao ler uma entrada de trabalhos do dia de { $day }: { $error }

journal.cli.doctor.journal.caught.up.units.unavailable = não foi possível determinar tudo; falha ao ler o diretório de trabalhos do dia de { $day }: { $error }

journal.cli.doctor.journal.dir.writable.move = mova ou remova { $path } e execute novamente

journal.cli.doctor.journal.dir.writable.not.directory = o caminho do diário existe, mas não é um diretório: { $path }

journal.cli.doctor.journal.dir.writable.parent.unwritable = diretório do diário ausente; não é possível gravar no diretório acima existente mais próximo: { $path }

journal.cli.doctor.journal.dir.writable.parent.writable = diretório do diário ausente; é possível gravar no diretório pai { $path }

journal.cli.doctor.journal.dir.writable.unwritable = não é possível gravar no diretório do diário: { $path }

journal.cli.doctor.journal.dir.writable.writable = é possível gravar no diretório do diário: { $path }

journal.cli.doctor.journal.sources.readable.healthy = a última análise não encontrou dias ilegíveis

journal.cli.doctor.journal.sources.readable.inspect.folders = verifique as pastas de dias citadas acima — um nome que não é uma data do calendário não é um dia que o diário possa processar

journal.cli.doctor.journal.sources.readable.repair.files = repare o arquivo citado acima e depois execute { $reprocess_command } para cada dia listado que já terminou

journal.cli.doctor.journal.sources.readable.reprocess = execute { $reprocess_command } para cada dia listado que já terminou

journal.cli.doctor.journal.sources.readable.stats.invalid = não foi possível verificar — as estatísticas estão ilegíveis

journal.cli.doctor.journal.sources.readable.stats.missing = não foi possível verificar — não há estatísticas para ler

journal.cli.doctor.journal.sources.readable.stats.predates = não foi possível verificar — as estatísticas são anteriores a esta versão

journal.cli.doctor.launchd.stale.plist.absent = plist do launchd ausente

journal.cli.doctor.launchd.stale.plist.arguments.missing = falta { $plist_argument } no plist

journal.cli.doctor.launchd.stale.plist.invalid = não foi possível interpretar o plist: { $plist_error }: { $error }

journal.cli.doctor.launchd.stale.plist.repair.managed = execute { $uninstall_command } para remover este plist desatualizado e depois abra o app do diário

journal.cli.doctor.launchd.stale.plist.repair.manual = examine { $path } e deixe-o onde está se você não tiver certeza do que o criou; { $uninstall_command } só remove plists XML comuns que correspondam ao formato esperado

journal.cli.doctor.launchd.stale.plist.target.exists = o destino do plist do launchd existe ({ $path })

journal.cli.doctor.launchd.stale.plist.target.missing = o plist aponta para um executável ausente: { $path }

journal.cli.doctor.local.bin.solstone.reachable.file.invalid = { $path } não é um arquivo

journal.cli.doctor.local.bin.solstone.reachable.file.missing = { $path } está faltando

journal.cli.doctor.local.bin.solstone.reachable.path.absent = o { $brand } não está no { $path_variable }

journal.cli.doctor.local.bin.solstone.reachable.path.mismatch = { $path_variable }: { $brand } aponta para { $resolved }, mas o esperado era { $expected }

journal.cli.doctor.local.bin.solstone.reachable.path.ready = { $wrapper_path } está no { $path_variable } em { $path }

journal.cli.doctor.local.bin.solstone.reachable.path.repair = coloque { $bin_dir } antes no { $path_variable } ou execute { $setup_command } para apontar o script de encapsulamento gerenciado para o lugar certo

journal.cli.doctor.local.bin.solstone.reachable.symlink.ready = { $wrapper_path } é um link simbólico para o { $brand } do { $path_variable } em { $path }

journal.cli.doctor.local.bin.solstone.reachable.windows.path.priority = coloque { $install_dir } antes de { $other_dir } no seu { $path_variable }

journal.cli.doctor.local.bin.solstone.reachable.windows.ready = o { $brand } está no { $path_variable } em { $path }

journal.cli.doctor.local.bin.solstone.reachable.windows.repair = reinstale o diário para restaurar { $executable }

journal.cli.doctor.local.bin.solstone.reachable.windows.terminal = abra uma nova janela do terminal e tente novamente; se o { $brand } ainda não for encontrado, reinstale o diário

journal.cli.doctor.local.bin.solstone.reachable.wrapper.install = execute { $setup_command } para instalar o script de encapsulamento gerenciado do { $brand }

journal.cli.doctor.orphan.pdf.found = { $quantity ->
    [one] { $count } original PDF bruto sem transcrição legível do documento: { $paths }
    [many] { $count } de originais PDF brutos sem transcrição legível do documento: { $paths }
   *[other] { $count } originais PDF brutos sem transcrição legível do documento: { $paths }
}

journal.cli.doctor.orphan.segment.pdf.chronicle.unavailable = diretório chronicle indisponível

journal.cli.doctor.orphan.segment.pdf.clear = todos os originais PDF brutos têm transcrições legíveis do documento

journal.cli.doctor.orphan.segment.pdf.repair = adicione um { $transcript_file } legível ao lado do PDF original e depois execute { $doctor_command } novamente

journal.cli.doctor.package.executable.parent = o executável não tem diretório pai

journal.cli.doctor.package.layout = não foi possível localizar as raízes empacotadas das tarefas de processamento a partir do diretório do executável { $directory }{ $newline }diretório acima percorrido { $ancestor }{ $newline }candidato em site-packages: { $site }{ $newline }candidato de árvore de trabalho ({ $pyproject } + { $git_dir }): { $checkout }{ $newline }âncoras de compartilhamento do layout { $bundle }, { $layout }, { $template }: { $install }{ $newline }candidato { $journal_payload } no pacote da Apple: { $embedded }

journal.cli.doctor.package.missing = na raiz de instalação { $root } falta o diretório { $path }

journal.cli.doctor.package.none = nenhum

journal.cli.doctor.package.target = { $newline }o diretório de destino do Cargo { $target } está fora de qualquer árvore de trabalho: um binário compilado ali não consegue encontrar a carga, então mantenha { $target_env } dentro da árvore de trabalho

journal.cli.doctor.package.unavailable = não foi possível localizar as raízes empacotadas das tarefas de processamento a partir do diretório do executável { $directory }

journal.cli.doctor.parakeet.coreml.configured = falha na verificação do parakeet: o cache instalado { $installed } não corresponde ao configurado { $configured }

journal.cli.doctor.parakeet.coreml.digest = falha na verificação do parakeet: o digest do recurso não corresponde em { $file }: esperado { $expected }, encontrado { $found }

journal.cli.doctor.parakeet.coreml.failed = falha na verificação do parakeet: { $error }

journal.cli.doctor.parakeet.coreml.missing = falha na verificação do parakeet: recurso ausente: { $file }

journal.cli.doctor.parakeet.coreml.missing.error = falha na verificação do parakeet: recurso ausente: { $file }: { $error }

journal.cli.doctor.parakeet.coreml.sentinel = falha na verificação do parakeet: sentinela não está pronta em { $path }

journal.cli.doctor.parakeet.coreml.size = falha na verificação do parakeet: o tamanho do recurso não corresponde em { $file }: esperado { $expected }, encontrado { $found }

journal.cli.doctor.parakeet.coreml.unreadable = falha na verificação do parakeet: não foi possível ler { $file }: { $error }

journal.cli.doctor.parakeet.cpp.executable = falha na verificação do { $parakeet_cpp }: { $name } não é executável em { $path }

journal.cli.doctor.parakeet.cpp.missing = falha na verificação do { $parakeet_cpp }: { $name } ausente em { $path }

journal.cli.doctor.parakeet.cpp.model = falha na verificação do { $parakeet_cpp }: modelo ausente em { $path }

journal.cli.doctor.parakeet.cpp.pin = o pin do { $parakeet_cpp } não tem { $key }

journal.cli.doctor.parakeet.cpp.platform = o { $parakeet_cpp } não é aceito em { $os }/{ $arch }

journal.cli.doctor.parakeet.cpp.stt.ready.backend.not.selected = o mecanismo configurado não é { $backend_name }; a verificação não se aplica

journal.cli.doctor.parakeet.cpp.stt.ready.binary.unavailable = o binário do { $backend_name } não consegue iniciar

journal.cli.doctor.parakeet.cpp.stt.ready.install = o { $backend_name } não está pronto: baixe o modelo de fala com { $provider_command } ou reinstale o diário se o auxiliar incluído estiver ausente

journal.cli.doctor.parakeet.cpp.stt.ready.online = { $backend_name } pronto (o auxiliar e o modelo correspondem ao pacote assinado, auxiliar acessível)

journal.cli.doctor.parakeet.cpp.stt.ready.ready = { $backend_name } pronto (auxiliar incluído presente, modelo instalado, auxiliar acessível)

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.install = instale o ambiente de execução { $openmp } do sistema que fornece { $runtime_file } e depois execute { $doctor_command } novamente

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.unavailable = o { $backend_name } não consegue iniciar: ambiente de execução { $openmp } indisponível ({ $runtime_file })

journal.cli.doctor.parakeet.cpp.stt.ready.unsupported = o { $backend_name } só é aceito no linux e no windows

journal.cli.doctor.parakeet.helper.missing = auxiliar { $parakeet } inacessível: seu diário está em execução, mas o auxiliar não

journal.cli.doctor.parakeet.helper.offline = auxiliar { $parakeet } inacessível: seu diário não está em execução

journal.cli.doctor.parakeet.helper.phase = auxiliar { $parakeet } inacessível: seu diário informa que o estado dele é { $phase }

journal.cli.doctor.parakeet.helper.phase.checking = auxiliar { $parakeet } inacessível: seu diário informa que o estado dele é verificando

journal.cli.doctor.parakeet.helper.start = o auxiliar { $parakeet } está inacessível; inicie seu diário: { $start_command }

journal.cli.doctor.parakeet.helper.status.unreachable = { $cause ->
    [absent] auxiliar { $parakeet } inacessível: nada está escutando
    [unknown] auxiliar { $parakeet } inacessível: não dá para saber se há algo escutando
    [runtime] auxiliar { $parakeet } inacessível: nada respondeu
    [timeout] auxiliar { $parakeet } inacessível: demorou demais para responder
   *[transport] auxiliar { $parakeet } inacessível: a conexão caiu
}

journal.cli.doctor.parakeet.helper.unreachable = auxiliar { $parakeet } inacessível: { $error }

journal.cli.doctor.parakeet.reinstall = reinstale o diário

journal.cli.doctor.path.repair = corrija o proprietário e as permissões de { $path }

journal.cli.doctor.platform.unsupported = não aceito em { $platform }

journal.cli.doctor.progress.check = { $seconds } s verificando { $name }

journal.cli.doctor.progress.hash = { $seconds } s verificando { $member }: { $hashed } de { $total } { $megabytes }

journal.cli.doctor.search.log.finished = não foi possível ler a última verificação de busca concluída: { $error }

journal.cli.doctor.search.log.unavailable = estado do índice de busca indisponível: { $error }

journal.cli.doctor.search.log.work = não foi possível ler a lista de trabalho da busca: { $error }

journal.cli.doctor.sense.dispatch.capped.reason = pelo menos 99 erros de despacho do Sense desde a última sincronização bem-sucedida do manipulador; motivo mais recente: { $reason }

journal.cli.doctor.sense.dispatch.capped.unknown = pelo menos 99 erros de despacho do Sense desde a última sincronização bem-sucedida do manipulador; motivo mais recente indisponível

journal.cli.doctor.sense.dispatch.clear = nenhum erro de despacho do Sense desde a última sincronização bem-sucedida do manipulador

journal.cli.doctor.sense.dispatch.count.invalid = o estado do Sense está incompleto: não há uma contagem válida e não negativa de erros de despacho

journal.cli.doctor.sense.dispatch.count.out.of.range = o estado do Sense está incompleto: a contagem de erros de despacho está fora do intervalo aceito

journal.cli.doctor.sense.dispatch.errors.reason = { $quantity ->
    [one] { $count } erro de despacho do Sense desde a última sincronização bem-sucedida do manipulador; motivo mais recente: { $reason }
    [many] { $count } de erros de despacho do Sense desde a última sincronização bem-sucedida do manipulador; motivo mais recente: { $reason }
   *[other] { $count } erros de despacho do Sense desde a última sincronização bem-sucedida do manipulador; motivo mais recente: { $reason }
}

journal.cli.doctor.sense.dispatch.errors.unknown = { $quantity ->
    [one] { $count } erro de despacho do Sense desde a última sincronização bem-sucedida do manipulador; motivo mais recente indisponível
    [many] { $count } de erros de despacho do Sense desde a última sincronização bem-sucedida do manipulador; motivo mais recente indisponível
   *[other] { $count } erros de despacho do Sense desde a última sincronização bem-sucedida do manipulador; motivo mais recente indisponível
}

journal.cli.doctor.sense.dispatch.unreachable = { $cause ->
    [absent] não foi possível confirmar o estado de despacho do Sense: nada está escutando
    [unknown] não foi possível confirmar o estado de despacho do Sense: não dá para saber se há algo escutando
    [runtime] não foi possível confirmar o estado de despacho do Sense: nada respondeu
    [timeout] não foi possível confirmar o estado de despacho do Sense: demorou demais para responder
   *[transport] não foi possível confirmar o estado de despacho do Sense: a conexão caiu
}

journal.cli.doctor.service.absent = nenhum serviço local do diário

journal.cli.doctor.service.conflict.warning = resolva o aviso de conflito do supervisor no macos antes de alterar seu diário

journal.cli.doctor.service.crash.list = ciclo de paradas: { $services }

journal.cli.doctor.service.identity.repair = execute { $setup_command } para reinstalar o serviço

journal.cli.doctor.service.identity.repair.force = execute { $setup_command } a partir desta instalação para atualizar o serviço

journal.cli.doctor.service.identity.target.absent = a unidade do serviço está malformada: não há um executável de destino em { $path }

journal.cli.doctor.service.identity.target.current = o destino do serviço corresponde à instalação atual: { $raw } -> { $path }

journal.cli.doctor.service.identity.target.mismatch = o destino do serviço não corresponde: { $raw } aponta para { $resolved }, mas o esperado era { $expected }

journal.cli.doctor.service.identity.windows.current = o destino do serviço corresponde à instalação atual: { $command }

journal.cli.doctor.service.identity.windows.mismatch = o destino do serviço não corresponde: { $mismatch }

journal.cli.doctor.service.registration.unreadable = não foi possível ler o registro do serviço do diário — { $reason }

journal.cli.doctor.service.restart.attempts = { $quantity ->
    [one] { $name } ({ $attempts } tentativa de reinicialização)
    [many] { $name } ({ $attempts } de tentativas de reinicialização)
   *[other] { $name } ({ $attempts } tentativas de reinicialização)
}

journal.cli.doctor.service.running.logs = execute { $logs_command }

journal.cli.doctor.service.running.pid.invalid = o PID do filho da sondagem não cabe em um ID de grupo de processos

journal.cli.doctor.service.running.registration.no.reader = não há um leitor para o registro do serviço

journal.cli.doctor.service.running.restart = execute { $restart_command }; se o problema persistir, execute { $logs_command }

journal.cli.doctor.service.running.running = o serviço do diário está em execução

journal.cli.doctor.service.running.start = execute { $start_command }

journal.cli.doctor.service.running.stopped = o serviço está instalado, mas não está em execução

journal.cli.doctor.service.running.unit.failed = a unidade do serviço do diário está com falha

journal.cli.doctor.service.running.unreachable = { $cause ->
    [absent] não foi possível obter o estado — nada está escutando
    [unknown] não foi possível obter o estado — não dá para saber se há algo escutando
    [runtime] não foi possível obter o estado — nada respondeu
    [timeout] não foi possível obter o estado — demorou demais para responder
   *[transport] não foi possível obter o estado — a conexão caiu
}

journal.cli.doctor.skill.state.checkout.required = o estado da skill roteadora só está disponível a partir de uma árvore de trabalho do código-fonte

journal.cli.doctor.skill.state.directories.missing = os diretórios da skill roteadora estão indisponíveis

journal.cli.doctor.skill.state.install = execute { $skills_command }

journal.cli.doctor.skill.state.link.foreign = { $skill } aponta para outro lugar em { $path }

journal.cli.doctor.skill.state.link.missing = { $skill } ausente em { $path }

journal.cli.doctor.skill.state.link.stale = link desatualizado da skill roteadora em { $path }

journal.cli.doctor.skill.state.links.ready = as skills roteadoras { $brand }, journal estão instaladas e atualizadas

journal.cli.doctor.source.default = padrão

journal.cli.doctor.sources.days.more = { $days } e mais { $more }

journal.cli.doctor.sources.fold.failed = { $quantity ->
    [one] { $count } dia não terminou de ser processado ({ $days })
    [many] { $count } de dias não terminaram de ser processados ({ $days })
   *[other] { $count } dias não terminaram de ser processados ({ $days })
}

journal.cli.doctor.sources.statistics.refresh = execute { $command }; se o problema persistir, verifique os registros do seu diário

journal.cli.doctor.sources.statistics.stale = não foi possível verificar — as estatísticas têm { $hours } horas

journal.cli.doctor.sources.unreadable = { $quantity ->
    [one] não foi possível analisar { $count } dia ({ $days })
    [many] não foi possível analisar { $count } de dias ({ $days })
   *[other] não foi possível analisar { $count } dias ({ $days })
}

journal.cli.doctor.sources.unreadable.cause = { $quantity ->
    [one] não foi possível analisar { $count } dia ({ $days }): { $day }: { $cause }
    [many] não foi possível analisar { $count } de dias ({ $days }): { $day }: { $cause }
   *[other] não foi possível analisar { $count } dias ({ $days }): { $day }: { $cause }
}

journal.cli.doctor.sources.unreadable.undated = { $quantity ->
    [one] não foi possível analisar { $count } dia ({ $days }): esse dia: { $cause }
    [many] não foi possível analisar { $count } de dias ({ $days }): esse dia: { $cause }
   *[other] não foi possível analisar { $count } dias ({ $days }): esse dia: { $cause }
}

journal.cli.doctor.speakers.installation.app = a instalação do { $speakers_name } está incompleta ({ $detail }). Reparo: reinstale o app do diário.

journal.cli.doctor.speakers.installation.journal = a instalação do { $speakers_name } está incompleta ({ $detail }). Reparo: reinstale o diário.

journal.cli.doctor.speakers.ready = instalação do { $command } pronta

journal.cli.doctor.speakers.reinstall.app = reinstale o app do diário

journal.cli.doctor.speakers.unavailable = instalação do { $command } indisponível

journal.cli.doctor.status.error = ERRO

journal.cli.doctor.status.fail = FALHA

journal.cli.doctor.status.ok = OK

journal.cli.doctor.status.skip = PULADO

journal.cli.doctor.status.warn = AVISO

journal.cli.doctor.storage.inspection.log = privacidade do armazenamento: { $error }

journal.cli.doctor.storage.privacy.choice = outras contas neste computador talvez consigam ler seu diário. não foi possível tornar a pasta dele privada nesta unidade. você pode mantê-lo nesta unidade ou movê-lo para uma unidade que mantenha as pastas privadas. para mantê-lo nesta unidade, escolha isso na página de estado do seu diário.

journal.cli.doctor.summary = { $total_quantity ->
    [one] doctor: { $total } verificação, falhas: { $failed }, { $warnings } { $warning_quantity ->
        [one] aviso
        [many] de avisos
       *[other] avisos
    }, puladas: { $skipped }, { $errors } { $error_quantity ->
        [one] erro
        [many] de erros
       *[other] erros
    }
    [many] doctor: { $total } de verificações, falhas: { $failed }, { $warnings } { $warning_quantity ->
        [one] aviso
        [many] de avisos
       *[other] avisos
    }, puladas: { $skipped }, { $errors } { $error_quantity ->
        [one] erro
        [many] de erros
       *[other] erros
    }
   *[other] doctor: { $total } verificações, falhas: { $failed }, { $warnings } { $warning_quantity ->
        [one] aviso
        [many] de avisos
       *[other] avisos
    }, puladas: { $skipped }, { $errors } { $error_quantity ->
        [one] erro
        [many] de erros
       *[other] erros
    }
}

journal.cli.doctor.supervisor.conflict.clear = nenhum conflito de supervisor no macOS (verificação nativa: apenas a análise de iniciadores de terceiros; nenhum iniciador KeepAlive concorrente foi encontrado)

journal.cli.doctor.supervisor.conflict.repair = { $quantity ->
    [one] remova o iniciador de terceiros que aponta para { $app_path }: { $commands }; depois execute { $doctor_command } novamente
    [many] remova os iniciadores de terceiros que apontam para { $app_path }: { $commands }; depois execute { $doctor_command } novamente
   *[other] remova os iniciadores de terceiros que apontam para { $app_path }: { $commands }; depois execute { $doctor_command } novamente
}

journal.cli.doctor.supervisor.conflict.report = { $quantity ->
    [one] conflito de supervisor no macOS: { $count } iniciador { $keep_alive } de terceiros aponta para { $app_path }
    [many] conflito de supervisor no macOS: { $count } de iniciadores { $keep_alive } de terceiros apontam para { $app_path }
   *[other] conflito de supervisor no macOS: { $count } iniciadores { $keep_alive } de terceiros apontam para { $app_path }
}

journal.cli.doctor.supervisor.conflict.resolve = { $quantity ->
    [one] primeiro resolva o conflito de supervisor no macOS: remova o iniciador de terceiros que aponta para { $app_path }: { $commands }; depois execute { $doctor_command } novamente
    [many] primeiro resolva o conflito de supervisor no macOS: remova os iniciadores de terceiros que apontam para { $app_path }: { $commands }; depois execute { $doctor_command } novamente
   *[other] primeiro resolva o conflito de supervisor no macOS: remova os iniciadores de terceiros que apontam para { $app_path }: { $commands }; depois execute { $doctor_command } novamente
}

journal.cli.doctor.supervisor.conflict.unsupported = não aceito no windows

journal.cli.doctor.sync.directory.required = um item dentro do diretório plano não é um diretório: { $path }

journal.cli.doctor.sync.entry.changed = a entrada mudou durante a observação: { $reason }

journal.cli.doctor.sync.entry.invalid = entrada inválida no diretório plano { $entry }: { $reason }

journal.cli.doctor.sync.entry.replaced = mudou ou desapareceu durante o exame

journal.cli.doctor.sync.entry.unsafe = Instalação: precisa de atenção{ $newline }seu diário contém um item que não pode ser verificado com segurança.{ $newline }tire da pasta `{ $sync_folder }` do seu diário o item citado nos detalhes e tente novamente.{ $newline }{ $newline }detalhes:{ $newline }caminho: { $path }{ $newline }tipo: { $entry_type }{ $newline }motivo: { $reason }

journal.cli.doctor.sync.entry.unsafe.bytes = Instalação: precisa de atenção{ $newline }seu diário contém um item que não pode ser verificado com segurança.{ $newline }tire da pasta `{ $sync_folder }` do seu diário o item citado nos detalhes e tente novamente.{ $newline }{ $newline }detalhes:{ $newline }caminho: { $path }{ $newline }tipo: { $entry_type }{ $newline }motivo: { $reason }{ $newline }bytes do nome: { $bytes }

journal.cli.doctor.sync.entry.vanished = a entrada do diretório plano sumiu durante a listagem: { $path }

journal.cli.doctor.sync.file.required = a entrada do diretório plano não é um arquivo comum: { $path }

journal.cli.doctor.sync.folder.full = Instalação: precisa de atenção{ $newline }seu diário tem itens demais para verificar com segurança.{ $newline }revise os itens da pasta `{ $sync_folder }` do seu diário. tire de lá somente itens que você sabe que não pertencem a ela, até restarem 256 ou menos, e tente novamente.{ $newline }{ $newline }detalhes:{ $newline }pasta: { $folder }{ $newline }itens encontrados: mais de 256{ $newline }máximo verificado: 256

journal.cli.doctor.sync.folder.unsafe = Instalação: precisa de atenção{ $newline }uma parte do seu diário não pode ser verificada com segurança.{ $newline }confira o caminho citado nos detalhes. antes de tentar novamente, ele precisa ser uma pasta comum dentro do seu diário que você consiga abrir.{ $newline }{ $newline }detalhes:{ $newline }caminho: { $path }{ $newline }motivo: { $reason }

journal.cli.doctor.sync.heartbeat = Instalação: precisa de atenção{ $newline }há um sinal de vida recente de outra execução.{ $newline }aguarde um momento e tente novamente.

journal.cli.doctor.sync.identity.changed = a identidade do diretório plano mudou: { $path }

journal.cli.doctor.sync.io = { $operation } falhou em { $path }: { $reason }

journal.cli.doctor.sync.kind.blockdevice = dispositivo de blocos

journal.cli.doctor.sync.kind.characterdevice = dispositivo de caracteres

journal.cli.doctor.sync.kind.directory = diretório

journal.cli.doctor.sync.kind.fifo = pipe nomeado

journal.cli.doctor.sync.kind.other = outro objeto do sistema de arquivos

journal.cli.doctor.sync.kind.regularfile = arquivo comum

journal.cli.doctor.sync.kind.socket = socket Unix

journal.cli.doctor.sync.kind.symlink = link simbólico

journal.cli.doctor.sync.local = somente este computador ({ $host })

journal.cli.doctor.sync.path.invalid = caminho inválido no diretório plano { $path }: { $reason }

journal.cli.doctor.sync.peer.legacy = somente este computador ({ $host }){ $newline }  último outro processo de escrita: { $writer } (máquina antiga { $prefix }...)

journal.cli.doctor.sync.peer.unknown = somente este computador ({ $host }){ $newline }  último outro processo de escrita: { $writer } (sinal de vida não identificado)

journal.cli.doctor.sync.peer.writer = somente este computador ({ $host }){ $newline }  último outro processo de escrita: { $writer } (processo de escrita { $prefix }... execução { $run })

journal.cli.doctor.sync.reason.disappeared = a entrada desapareceu durante a observação

journal.cli.doctor.sync.reason.nonregular = não é um arquivo comum ({ $kind })

journal.cli.doctor.sync.reason.oversized = o arquivo comum tem { $size } bytes; o limite é { $limit }

journal.cli.doctor.sync.reason.read = não foi possível ler o arquivo observado

journal.cli.doctor.sync.size = grande demais para verificar: { $path } ({ $kind }) tem { $size } bytes, acima do limite de { $limit }

journal.cli.doctor.sync.symlink = um item dentro do diretório plano é um link simbólico: { $path }

journal.cli.doctor.sync.unsupported = Instalação: precisa de atenção{ $newline }a capacidade de nova análise de sincronização não está disponível nesta plataforma.

journal.cli.doctor.sync.unverifiable = Instalação: precisa de atenção{ $newline }não foi possível verificar o estado da inicialização.{ $newline }aguarde um momento e tente novamente.

journal.cli.doctor.sync.waiting = Instalação: aguardando{ $newline }foi encontrado um sinal de vida recente de outra execução.{ $newline }o app { $brand } está aguardando enquanto verifica se essa atividade continua. ele vai verificar de novo em breve.

journal.cli.doctor.task.pace.about.cap = um trabalho está demorando; ele será interrompido automaticamente se passar do limite — nenhuma ação é necessária, a menos que persista

journal.cli.doctor.task.pace.healthy = tarefas no ritmo

journal.cli.doctor.task.pace.retry.wait = o pensamento falhou várias vezes. seu diário está aguardando alguns minutos antes de tentar novamente.

journal.cli.doctor.task.pace.status.unavailable = estado do supervisor indisponível

journal.cli.doctor.task.queue.holds.absent = não há registros de partições de tarefas em andamento nem retidas

journal.cli.doctor.task.queue.holds.clear = todos os registros de partições de tarefas estão limpos

journal.cli.doctor.tasks.duration = { $task } ({ $seconds } s do limite de { $limit } s)

journal.cli.doctor.tasks.long = demorando: { $tasks }

journal.cli.doctor.transcription.unretryable = { $quantity ->
    [one] { $count } gravação que o diário não vai tentar novamente por conta própria ({ $handler_key }: { $handler }, { $reason_key }: { $reason_code }): { $identities }
    [many] { $count } de gravações que o diário não vai tentar novamente por conta própria ({ $handler_key }: { $handler }, { $reason_key }: { $reason_code }): { $identities }
   *[other] { $count } gravações que o diário não vai tentar novamente por conta própria ({ $handler_key }: { $handler }, { $reason_key }: { $reason_code }): { $identities }
}

journal.cli.doctor.unretryable.transcribe.input.clear = 0 gravação que o diário não vai tentar novamente por conta própria (handler: { $handler }, { $reason_key }: { $reason_code })

journal.cli.doctor.unretryable.transcribe.input.days.unreadable = falha ao ler os dias do chronicle: { $error }

journal.cli.doctor.unretryable.transcribe.input.directory.unreadable = não foi possível ler o diretório do segmento { $path }: { $error }

journal.cli.doctor.unretryable.transcribe.input.entry.unreadable = não foi possível ler uma entrada de segmento em { $path }: { $error }

journal.cli.doctor.unretryable.transcribe.input.handler.missing = falta o campo handler no registro de processamento em { $path }

journal.cli.doctor.unretryable.transcribe.input.identity.invalid = identidade de segmento inválida em { $path }: { $error }

journal.cli.doctor.unretryable.transcribe.input.open = não foi possível abrir { $path }: { $error }

journal.cli.doctor.unretryable.transcribe.input.read = não foi possível ler { $path }: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.encoding = a primeira linha de { $path } não é utf-8 válido: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.json = a primeira linha de { $path } não é json válido: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.large = a primeira linha de { $path } passa do limite em bytes

journal.cli.doctor.unretryable.transcribe.input.row.unavailable = a primeira linha de { $path } não pode ser determinada ou passa do limite em bytes

journal.cli.doctor.unretryable.transcribe.input.scan.failed = não foi possível determinar quantas gravações o diário não vai tentar novamente por conta própria ({ $reason })

journal.cli.doctor.unretryable.transcribe.input.segments.unreadable = falha ao listar os segmentos do dia { $day }: { $error }

journal.cli.doctor.usage.argument = usage: { $syntax }{ $line_break }{ $command }: erro: argumento inesperado

journal.cli.doctor.usage.formats = usage: { $syntax }{ $line_break }{ $command }: erro: { $json_flag } e { $jsonl_flag } são mutuamente exclusivos

journal.cli.doctor.usage.port = usage: { $syntax }{ $line_break }{ $command }: erro: { $port_flag } exige um número inteiro

journal.cli.doctor.vad.contract = o auxiliar { $vad } foi executado, mas não informou o contrato de uso com stdin fechado (código de saída { $exit_code }): { $stderr }

journal.cli.doctor.vad.executable = não foi possível determinar o executável atual para o auxiliar { $vad }: { $error }

journal.cli.doctor.vad.layout = a consulta do auxiliar { $vad } está fora da carga do app assinado em execução

journal.cli.doctor.vad.loader = o auxiliar { $vad } não conseguiu carregar { $library }

journal.cli.doctor.vad.missing = o binário do auxiliar { $vad } está faltando: { $path }

journal.cli.doctor.vad.parent = o executável atual não tem diretório pai para a consulta do auxiliar { $vad }

journal.cli.doctor.vad.probe.log = falha na sondagem do auxiliar { $vad }: { $error }

journal.cli.doctor.vad.ready = o auxiliar { $vad } pode ser iniciado (contrato de uso com stdin fechado)

journal.cli.doctor.vad.repair.install = reinstale o diário e depois execute { $doctor_command } novamente

journal.cli.doctor.vad.repair.install.app = reinstale o app do diário e depois execute { $doctor_command } novamente

journal.cli.doctor.vad.repair.restart = reinicie o diário e depois execute { $doctor_command } novamente; se o tempo limite ainda se esgotar, reinstale o diário

journal.cli.doctor.vad.repair.restart.app = reinicie o app do diário e depois execute { $doctor_command } novamente; se o tempo limite ainda se esgotar, reinstale o app do diário

journal.cli.doctor.vad.spawn = não foi possível executar o auxiliar { $vad }: { $cause }

journal.cli.doctor.vad.timeout = o auxiliar { $vad } não terminou em { $timeout }

journal.cli.doctor.vad.unresolved = não foi possível resolver o caminho do auxiliar { $vad }: { $cause }

journal.cli.doctor.windows.onnx.helper = o auxiliar { $onnx } não é o membro declarado na carga do app assinado

journal.cli.doctor.windows.onnx.member = a carga { $onnx } assinada do app recusa { $member }: { $error }

journal.cli.doctor.windows.onnx.platform = a verificação do pacote { $windows } { $onnx } exige um ambiente de execução { $windows }

journal.cli.doctor.windows.onnx.verification = não foi possível verificar a carga { $onnx } assinada do app: { $error }

journal.cli.doctor.windows.parakeet.executable = não foi possível determinar o executável do diário em execução: { $error }

journal.cli.doctor.windows.parakeet.layout = o executável do diário em execução não está no diretório bin do pacote: { $path }

journal.cli.doctor.windows.parakeet.member = a carga { $parakeet_name } assinada do app recusa { $member }: { $error }

journal.cli.doctor.windows.parakeet.parent = o executável do diário em execução não tem um diretório que o contenha: { $path }

journal.cli.doctor.windows.parakeet.platform = a verificação do pacote Windows { $parakeet_name } exige um ambiente de execução Windows

journal.cli.doctor.windows.parakeet.root = o diretório bin do pacote não tem raiz de pacote: { $path }

journal.cli.doctor.windows.parakeet.verification = não foi possível verificar a carga { $parakeet_name } assinada do app: { $error }

journal.cli.importer.arg.archive.conflict.commands = argumentos não reconhecidos: comandos de acervo de áudio em conflito

journal.cli.importer.arg.archive.conflict.flags = argumentos não reconhecidos: opções de acervo de áudio em conflito

journal.cli.importer.arg.archive.identity.scope = --archive-identity só é válido com --audio-archive

journal.cli.importer.arg.archive.identity.sha256 = --archive-identity precisa ser uma identidade SHA-256

journal.cli.importer.arg.error = solstone journal importer: erro: { $detail }

journal.cli.importer.arg.expected.one = argumento { $argument }: era esperado um argumento

journal.cli.importer.arg.facet.scope = --facet só é válido ao importar um único arquivo de áudio ou de texto, ou em uma importação de dados do corpo

journal.cli.importer.arg.invalid.int = argumento { $flag }: valor inteiro inválido: '{ $value }'

journal.cli.importer.arg.media.required = os seguintes argumentos são obrigatórios: media

journal.cli.importer.arg.offset.limit.scope = argumentos não reconhecidos: --offset/--limit só são válidos com --audio-archive-members

journal.cli.importer.arg.resume.scope = argumentos não reconhecidos: --resume só é válido com --audio-archive

journal.cli.importer.arg.source.zone.scope = argumentos não reconhecidos: --source-zone só é válido com --audio-archive

journal.cli.importer.arg.unrecognized = argumentos não reconhecidos: { $arguments }

journal.cli.importer.arg.usage = usage: solstone journal importer [-h] [options] media [timestamp]

journal.cli.importer.audio.archive.admitted.line1 = acervo de áudio { $run_id }: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.changed = o acervo de áudio mudou depois da prévia; veja a prévia novamente

journal.cli.importer.audio.archive.complete.line2 = salvo: { $parts } em { $tiles }; aguardando processamento: { $pending }, processados: { $processed }, indisponíveis: { $unavailable }, recusados: { $rejected }

journal.cli.importer.audio.archive.dry.run.resume = use --audio-archive-status para examinar uma execução admitida

journal.cli.importer.audio.archive.failed = falha no acervo de áudio: { $error }

journal.cli.importer.audio.archive.folder.needs.zone = uma pasta exige --source-zone

journal.cli.importer.audio.archive.left.out.header = de fora:

journal.cli.importer.audio.archive.left.out.inline = de fora: { $counts }

journal.cli.importer.audio.archive.members.failed = falha nos membros do acervo de áudio: { $error }

journal.cli.importer.audio.archive.members.summary = membros do acervo de áudio: run_id={ $run_id } offset={ $offset } count={ $count }

journal.cli.importer.audio.archive.preview.line1 = prévia do acervo de áudio: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.progress.saved = salvo: { $saved } de { $total } ({ $tiles })

journal.cli.importer.audio.archive.span.line = intervalo: { $span }

journal.cli.importer.audio.archive.span.none = nenhum

journal.cli.importer.audio.archive.span.range = { $first } a { $last }

journal.cli.importer.audio.archive.status.failed = falha no estado do acervo de áudio: { $error }

journal.cli.importer.audio.archive.status.summary = estado do acervo de áudio: run_id={ $run_id } total_parts={ $total_parts } saved_parts={ $saved_parts } saved_tiles={ $saved_tiles } pending_processing={ $pending } processed_parts={ $processed } unavailable_parts={ $unavailable } rejected_parts={ $rejected } save_complete={ $save_complete }

journal.cli.importer.audio.archive.zone.changed = o fuso horário mudou depois da prévia; veja a prévia novamente

journal.cli.importer.audio.complete = Importação genérica de áudio concluída: { $outcome }

journal.cli.importer.audio.dropped.notice = não foi possível importar parte desta gravação: { $ranges } após o início. as outras partes estão no seu diário, e importar o arquivo novamente as adicionaria uma segunda vez.

journal.cli.importer.audio.dropped.range = { $start } a { $end }

journal.cli.importer.audio.failed = falha na importação de áudio: { $error }

journal.cli.importer.audio.manifest.failed = a importação de áudio foi salva no seu diário, mas não foi possível marcar este arquivo como importado, então importá-lo novamente o adicionaria uma segunda vez: { $error }

journal.cli.importer.audio.processing.failed = falha no processamento da importação de áudio: { $segments }

journal.cli.importer.audio.processing.stalled = a importação de áudio ainda estava sendo processada quando o importador parou de esperar: { $segments }

journal.cli.importer.audio.runtime.failed = falha na execução da importação de áudio: { $error }

journal.cli.importer.backends.header = Serviços sincronizáveis:

journal.cli.importer.blog.by = por { $value }

journal.cli.importer.blog.choose = escolher…

journal.cli.importer.blog.clock = quando os relógios foram atrasados, qual ocorrência do horário estas entradas devem usar?

journal.cli.importer.blog.comments = incluir os comentários com os autores deles

journal.cli.importer.blog.conflict = adicionar também esta versão de { $value } ao seu diário?

journal.cli.importer.blog.current.mood = humor registrado: { $value }

journal.cli.importer.blog.current.music = música: { $value }

journal.cli.importer.blog.description = traga para o seu diário publicações e comentários de um blog antigo

journal.cli.importer.blog.dreamwidth = Dreamwidth

journal.cli.importer.blog.earlier = a primeira ocorrência

journal.cli.importer.blog.future = entradas com data no futuro

journal.cli.importer.blog.kept = seu diário manteve uma cópia da exportação do seu blog

journal.cli.importer.blog.later = a segunda ocorrência

journal.cli.importer.blog.links = referências de mídia mantidas como links: { $value }

journal.cli.importer.blog.livejournal = LiveJournal

journal.cli.importer.blog.missingdate = entradas sem uma data utilizável

journal.cli.importer.blog.missingid = entradas sem um ID

journal.cli.importer.blog.name = nome deste blog (use o mesmo nome nas outras exportações dele)

journal.cli.importer.blog.no = não

journal.cli.importer.blog.on = resposta à publicação { $value }

journal.cli.importer.blog.originals = manter cópias da mídia anexada

journal.cli.importer.blog.orphans = respostas sem uma publicação correspondente nesta exportação: { $value }

journal.cli.importer.blog.other = outro site de blogs

journal.cli.importer.blog.partial = continuar sem os itens listados acima?

journal.cli.importer.blog.platform = de onde veio este blog?

journal.cli.importer.blog.reply = resposta

journal.cli.importer.blog.revised = outra versão desta entrada

journal.cli.importer.blog.revision = adicionar esta versão

journal.cli.importer.blog.skip = pular esta versão

journal.cli.importer.blog.skipped = entradas puladas: { $value }

journal.cli.importer.blog.undated = data da resposta desconhecida, mostrada na data da publicação

journal.cli.importer.blog.unplacedmedia = mídia sem uma publicação correspondente

journal.cli.importer.blog.untitled = publicação sem título

journal.cli.importer.blog.yes = sim

journal.cli.importer.blog.zone = fuso horário usado pelo blog

journal.cli.importer.body.apple.already.ran = esta importação já foi executada, então nada foi importado. comece uma nova pelo cartão do app Saúde.

journal.cli.importer.body.apple.card.only = --import-id serve apenas para salvar uma exportação do app Saúde pelo cartão dela, então nada foi importado.

journal.cli.importer.body.apple.preview.intro = isto parece uma exportação do app Saúde. salvar essa exportação lê { $head } e { $tail }.

journal.cli.importer.body.apple.preview.moves = { $quantity ->
    [one] dizer sim pode mover até { $count } item já listado em outra faceta.
    [many] dizer sim pode mover até { $count } de itens já listados em outra faceta.
   *[other] dizer sim pode mover até { $count } itens já listados em outra faceta.
}

journal.cli.importer.body.apple.preview.span = vai de { $first } a { $last }: { $workouts }, { $nights } com base nas fases do sono, { $mindful }, { $readings }, { $daily } e { $logged }.

journal.cli.importer.body.apple.reads.daily = totais diários como passos e distância

journal.cli.importer.body.apple.reads.logged = entradas registradas como alimentação e sintomas

journal.cli.importer.body.apple.reads.mindful = tempo de atenção plena

journal.cli.importer.body.apple.reads.readings = frequência cardíaca e outras leituras

journal.cli.importer.body.apple.reads.sleep = sono

journal.cli.importer.body.apple.reads.workouts = treinos

journal.cli.importer.body.apple.unknown.import = --import-id não corresponde a nenhuma importação, então nada foi importado.

journal.cli.importer.body.apple.whole = uma importação do app Saúde sempre lê a exportação inteira, por isso não aceita --date-from, --date-to nem --force. nada foi salvo; execute novamente sem eles.

journal.cli.importer.body.apple.wrong.export = essa importação não contém esta exportação, então nada foi importado.

journal.cli.importer.body.days.hidden = { $quantity ->
    [one] { $count } dia de dados do corpo estava oculto no arquivo compactado, por isso também está oculto neste diário.
    [many] { $count } de dias de dados do corpo estavam ocultos no arquivo compactado, por isso também estão ocultos neste diário.
   *[other] { $count } dias de dados do corpo estavam ocultos no arquivo compactado, por isso também estão ocultos neste diário.
}

journal.cli.importer.body.facet.ask.existing = arquivar seus treinos, sono e outros dados do corpo na faceta que você chamou de { $facet }?

journal.cli.importer.body.facet.ask.make.body = criar uma faceta de corpo para seus treinos, sono e outros dados do corpo?

journal.cli.importer.body.facet.ask.unmute = sua faceta de corpo está em pausa. reativar para seus treinos, sono e outros dados do corpo?

journal.cli.importer.body.facet.moves.body = { $quantity ->
    [one] responder sim pode mover até { $count } item já listado na página de atividades, de { $from }.
    [many] responder sim pode mover até { $count } de itens já listados na página de atividades, de { $from }.
   *[other] responder sim pode mover até { $count } itens já listados na página de atividades, de { $from }.
}

journal.cli.importer.body.facet.moves.strava = { $quantity ->
    [one] responder sim move { $count } treino já arquivado, de { $from }.
    [many] responder sim move { $count } de treinos já arquivados, de { $from }.
   *[other] responder sim move { $count } treinos já arquivados, de { $from }.
}

journal.cli.importer.body.facet.no.means.body = se você disser não, treinos e sono novos não aparecem na página de atividades, e agentes limitados a algumas facetas não os verão. a busca e a visualização do corpo ainda os mostram.

journal.cli.importer.body.facet.no.means.strava = se você disser não, treinos novos não aparecem na página de atividades, nenhuma pessoa ou coisa surge deles, e agentes limitados a algumas facetas não os verão. a busca e a visualização do corpo ainda os mostram.

journal.cli.importer.body.facet.prompt.yn = { $question } [y/n]

journal.cli.importer.body.facet.save.failed = não foi possível salvar sua resposta: { $error }

journal.cli.importer.body.oura.bad.date = { $flag } aceita uma data como 2026-01-31, e { $text } não é uma. nada foi lido.

journal.cli.importer.body.oura.date.to.needs.from = --date-to precisa de um --date-from junto. nada foi lido.

journal.cli.importer.body.oura.range.future = esse intervalo passa de hoje, e o Oura ainda não tem nada ali. nada foi lido.

journal.cli.importer.body.oura.window.conflict = use --window-days ou datas, não os dois. nada foi lido.

journal.cli.importer.body.oura.window.zero = --window-days precisa de pelo menos um dia. nada foi lido.

journal.cli.importer.body.zones.hours = { $quantity ->
    [one] { $count } hora de { $source } pode aparecer no horário errado: ela foi salva em um fuso horário diferente daquele que este diário guarda para { $source }.
    [many] { $count } de horas de { $source } podem aparecer no horário errado: elas foram salvas em um fuso horário diferente daquele que este diário guarda para { $source }.
   *[other] { $count } horas de { $source } podem aparecer no horário errado: elas foram salvas em um fuso horário diferente daquele que este diário guarda para { $source }.
}

journal.cli.importer.body.zones.under.hour = menos de uma hora de { $source } pode aparecer no horário errado: ela foi salva em um fuso horário diferente daquele que este diário guarda para { $source }.

journal.cli.importer.connect.available = Serviços que podem ser conectados: oura, plaud

journal.cli.importer.connect.oura.both.required = o Oura precisa do ID do cliente e do segredo do cliente, então nada foi salvo.

journal.cli.importer.connect.oura.done = O Oura está conectado, e a conexão foi salva nas configurações deste diário.

journal.cli.importer.connect.oura.scopes = permissões solicitadas: { $scopes }

journal.cli.importer.connect.unknown.backend = Serviço de conexão desconhecido: { $backend }

journal.cli.importer.count.attendee = { $quantity ->
    [one] { $count } participante diferente
    [many] { $count } de participantes diferentes
   *[other] { $count } participantes diferentes
}

journal.cli.importer.count.calendar.event = { $quantity ->
    [one] { $count } evento de calendário
    [many] { $count } de eventos de calendário
   *[other] { $count } eventos de calendário
}

journal.cli.importer.count.conversation = { $quantity ->
    [one] { $count } conversa
    [many] { $count } de conversas
   *[other] { $count } conversas
}

journal.cli.importer.count.daily.total = { $quantity ->
    [one] { $count } total diário
    [many] { $count } de totais diários
   *[other] { $count } totais diários
}

journal.cli.importer.count.day = { $quantity ->
    [one] { $count } dia
    [many] { $count } de dias
   *[other] { $count } dias
}

journal.cli.importer.count.entity = { $quantity ->
    [one] { $count } entidade
    [many] { $count } de entidades
   *[other] { $count } entidades
}

journal.cli.importer.count.event = { $quantity ->
    [one] { $count } evento
    [many] { $count } de eventos
   *[other] { $count } eventos
}

journal.cli.importer.count.facet = { $quantity ->
    [one] { $count } faceta
    [many] { $count } de facetas
   *[other] { $count } facetas
}

journal.cli.importer.count.logged.entry = { $quantity ->
    [one] { $count } entrada registrada
    [many] { $count } de entradas registradas
   *[other] { $count } entradas registradas
}

journal.cli.importer.count.member = { $quantity ->
    [one] { $count } membro
    [many] { $count } de membros
   *[other] { $count } membros
}

journal.cli.importer.count.message = { $quantity ->
    [one] { $count } mensagem
    [many] { $count } de mensagens
   *[other] { $count } mensagens
}

journal.cli.importer.count.mindful.session = { $quantity ->
    [one] { $count } sessão de atenção plena
    [many] { $count } de sessões de atenção plena
   *[other] { $count } sessões de atenção plena
}

journal.cli.importer.count.night = { $quantity ->
    [one] { $count } noite
    [many] { $count } de noites
   *[other] { $count } noites
}

journal.cli.importer.count.part = { $quantity ->
    [one] { $count } parte
    [many] { $count } de partes
   *[other] { $count } partes
}

journal.cli.importer.count.pdf.document = { $quantity ->
    [one] { $count } documento
    [many] { $count } de documentos
   *[other] { $count } documentos
}

journal.cli.importer.count.reading = { $quantity ->
    [one] { $count } leitura
    [many] { $count } de leituras
   *[other] { $count } leituras
}

journal.cli.importer.count.recording = { $quantity ->
    [one] { $count } gravação
    [many] { $count } de gravações
   *[other] { $count } gravações
}

journal.cli.importer.count.segment = { $quantity ->
    [one] { $count } segmento
    [many] { $count } de segmentos
   *[other] { $count } segmentos
}

journal.cli.importer.count.source.byte = { $quantity ->
    [one] { $count } byte de origem
    [many] { $count } de bytes de origem
   *[other] { $count } bytes de origem
}

journal.cli.importer.count.tile = { $quantity ->
    [one] { $count } bloco de áudio
    [many] { $count } de blocos de áudio
   *[other] { $count } blocos de áudio
}

journal.cli.importer.count.total.page = { $quantity ->
    [one] { $count } página no total
    [many] { $count } de páginas no total
   *[other] { $count } páginas no total
}

journal.cli.importer.count.warning = { $quantity ->
    [one] { $count } aviso
    [many] { $count } de avisos
   *[other] { $count } avisos
}

journal.cli.importer.count.workout = { $quantity ->
    [one] { $count } treino
    [many] { $count } de treinos
   *[other] { $count } treinos
}

journal.cli.importer.desktop.exe.no.parent = o executável atual não tem diretório pai

journal.cli.importer.desktop.missing.sibling = executável irmão ausente { $path }

journal.cli.importer.embedded.body.refusal = exportações do app Saúde e dados do Oura são importados por um diário em um computador, então nada foi importado.

journal.cli.importer.error.apple.inspect = não foi possível examinar a exportação do app Saúde; tente novamente com uma exportação válida

journal.cli.importer.error.facet.not.unmuted = "{ $facet }" não é uma das suas facetas que não estão em pausa, então nada foi importado. suas facetas que não estão em pausa: { $enabled }

journal.cli.importer.error.facet.scope = --facet só se aplica a um arquivo de áudio, um arquivo de texto simples ou uma importação de dados do corpo, então nada foi importado; importe este sem essa opção

journal.cli.importer.error.facets.unreadable = não foi possível ler suas facetas, então nada foi importado: { $error }

journal.cli.importer.error.no.facet.conflict = argumento --no-facet: não permitido junto com o argumento --facet

journal.cli.importer.error.no.facet.scope = --no-facet só se aplica a uma importação de dados do corpo, então nada foi importado; importe este sem essa opção

journal.cli.importer.error.preview.failed = não foi possível ver a prévia da importação: { $error }

journal.cli.importer.error.stopped = importação interrompida

journal.cli.importer.error.timestamp.format = a data e hora precisa estar no formato YYYYMMDD_HHMMSS

journal.cli.importer.error.timestamp.format.offset = a data e hora precisa ser YYYYMMDD_HHMMSS, ou uma data e hora com o deslocamento, como 2025-11-02T01:30:00-07:00

journal.cli.importer.error.unknown.source = fonte de importação desconhecida: { $source }

journal.cli.importer.error.zone.changed.preview = o fuso horário mudou depois da prévia; veja a prévia novamente antes de importar

journal.cli.importer.facebook.added = itens adicionados: { $value }

journal.cli.importer.facebook.album = imagens adicionadas ao Facebook

journal.cli.importer.facebook.albumpicturesadded = imagens incluídas que estão só nos seus álbuns, cada uma registrada no seu diário com a data em que foi adicionada ao Facebook: { $value }

journal.cli.importer.facebook.albumpicturesleft = imagens dos seus álbuns deixadas de fora porque seu diário não conseguiu identificar quais também estão nas suas publicações: { $value }

journal.cli.importer.facebook.already = já importados antes: { $value }

journal.cli.importer.facebook.archived = publicação arquivada do Facebook

journal.cli.importer.facebook.chatpicturesadded = imagens incluídas com suas conversas: { $value }

journal.cli.importer.facebook.chatpicturesheld = imagens em conversas não adicionadas porque elas, ou as mensagens delas, já tinham sido importadas antes: { $value }

journal.cli.importer.facebook.chatpicturesleft = imagens em conversas deixadas de fora porque seu diário não consegue saber com certeza a que conversa ou mensagem pertencem: { $value }

journal.cli.importer.facebook.chatpicturesover = imagens deixadas de fora porque só 20 podem entrar a cada cinco minutos de uma conversa: { $value }

journal.cli.importer.facebook.chats = conversas do Messenger, não importadas: { $value }

journal.cli.importer.facebook.comment = comentário do Facebook

journal.cli.importer.facebook.dated = data que você informou: { $value }

journal.cli.importer.facebook.description = importe suas publicações, comentários, eventos e conversas do Messenger a partir de uma exportação do Facebook

journal.cli.importer.facebook.edited = editados desde que você os importou pela primeira vez, mantidos como estavam: { $value }

journal.cli.importer.facebook.event = evento do Facebook

journal.cli.importer.facebook.friend = nova amizade no Facebook

journal.cli.importer.facebook.going = você disse que ia

journal.cli.importer.facebook.group = grupo: { $value }

journal.cli.importer.facebook.groupcomment = comentário em grupo do Facebook

journal.cli.importer.facebook.groupjoin = entrou em um grupo do Facebook

journal.cli.importer.facebook.grouppost = publicação em grupo do Facebook

journal.cli.importer.facebook.held = esta é uma conversa que você já importou ou outra conversa desta exportação? { $value }

journal.cli.importer.facebook.heldchoose = sem resposta, deixar de fora

journal.cli.importer.facebook.heldlater = mais conversas sobre as quais perguntar a você, deixadas de fora por enquanto: { $value }. importe esta exportação novamente para responder sobre elas.

journal.cli.importer.facebook.heldseparate = não, uma conversa separada

journal.cli.importer.facebook.heldthat = sim, a mesma conversa que { $value }

journal.cli.importer.facebook.heldwaiting = conversas deixadas de fora até você responder sobre elas: { $value }

journal.cli.importer.facebook.hosted = você organizou este evento

journal.cli.importer.facebook.html = esta exportação está em formato HTML. exporte suas informações novamente e escolha JSON como formato.

journal.cli.importer.facebook.inalbum = álbum: { $value }

journal.cli.importer.facebook.media = imagens, vídeos e arquivos de som, não importados: { $value }

journal.cli.importer.facebook.mediaonly = este ZIP só tem imagens e vídeos. na tela de importações, comece pelo ZIP que tem suas publicações ou conversas e adicione este antes de iniciar a importação.

journal.cli.importer.facebook.messages = mensagens a adicionar: { $value }

journal.cli.importer.facebook.messagesadded = mensagens adicionadas: { $value }

journal.cli.importer.facebook.messagesalready = mensagens já importadas antes: { $value }

journal.cli.importer.facebook.messagesedited = mensagens editadas desde que você as importou pela primeira vez, mantidas como estavam: { $value }

journal.cli.importer.facebook.messagesundated = mensagens deixadas de fora porque não têm uma data utilizável: { $value }

journal.cli.importer.facebook.newchats = conversas do Messenger com mensagens a adicionar: { $value }

journal.cli.importer.facebook.nothing = não há publicações, comentários, eventos nem conversas para importar desta exportação.

journal.cli.importer.facebook.notyours = conversas em que você nunca escreveu, deixadas de fora: { $value }

journal.cli.importer.facebook.otherpage = publicação do Facebook em outra página ou outro perfil

journal.cli.importer.facebook.otherpeople = publicações que outras pessoas escreveram na sua linha do tempo, deixadas de fora: { $value }

journal.cli.importer.facebook.partial = continuar sem os arquivos que não puderam ser lidos

journal.cli.importer.facebook.picturechoice = imagens nas suas publicações e nos seus álbuns

journal.cli.importer.facebook.picturechoicechats = imagens nesta exportação

journal.cli.importer.facebook.pictures = imagens e vídeos não importados: { $value }

journal.cli.importer.facebook.picturesadded = imagens incluídas com suas publicações: { $value }

journal.cli.importer.facebook.pictureselsewhere = imagens que não foram encontradas, mas podem estar em outro ZIP desta exportação: { $value }

journal.cli.importer.facebook.picturesheld = imagens não adicionadas porque as publicações delas já tinham sido importadas: { $value }

journal.cli.importer.facebook.picturesinchats = importar cópias pequenas das que estão nas suas publicações, nos seus álbuns e nas conversas que você importar

journal.cli.importer.facebook.picturesmissing = imagens deixadas de fora porque não foram encontradas: { $value }

journal.cli.importer.facebook.picturesnone = deixar de fora

journal.cli.importer.facebook.picturesnoroom = não há espaço livre suficiente no computador em que seu diário roda para estas imagens. libere espaço ou deixe as imagens de fora.

journal.cli.importer.facebook.picturesonposts = importar cópias pequenas das que estão nas suas publicações e nos seus álbuns

journal.cli.importer.facebook.picturesover = imagens deixadas de fora porque só 20 podem entrar a cada cinco minutos de publicações: { $value }

journal.cli.importer.facebook.picturesposts = importar cópias pequenas

journal.cli.importer.facebook.picturesunusable = imagens deixadas de fora porque são grandes demais, animadas ou ilegíveis: { $value }

journal.cli.importer.facebook.place = local: { $value }

journal.cli.importer.facebook.post = publicação do Facebook

journal.cli.importer.facebook.reach = desde quando importar as conversas do Messenger

journal.cli.importer.facebook.reachall = tudo

journal.cli.importer.facebook.reachchoose = escolha desde quando

journal.cli.importer.facebook.reachfive = os últimos 5 anos

journal.cli.importer.facebook.reachnone = não importar conversas

journal.cli.importer.facebook.reachone = o último ano

journal.cli.importer.facebook.reachthree = os últimos 3 anos

journal.cli.importer.facebook.reaction = reação do Facebook

journal.cli.importer.facebook.reel = reel do Facebook

journal.cli.importer.facebook.several = este ZIP tem mais de uma exportação do Facebook. importe cada exportação em um ZIP próprio.

journal.cli.importer.facebook.small = incluir reações, novas amizades e grupos em que você entrou

journal.cli.importer.facebook.smallfound = reações, novas amizades e entradas em grupos, deixadas de fora: { $value }

journal.cli.importer.facebook.span = datas nesta exportação: { $value }

journal.cli.importer.facebook.story = story do Facebook

journal.cli.importer.facebook.trash = publicações na sua lixeira do Facebook, deixadas de fora: { $value }

journal.cli.importer.facebook.twoyou = conversa deixada de fora porque duas pessoas nela têm o seu nome: { $value }

journal.cli.importer.facebook.undated = itens deixados de fora porque não têm uma data utilizável: { $value }

journal.cli.importer.facebook.unnamed = conversa sem nome

journal.cli.importer.facebook.unreadable = não foi possível ler estes arquivos: { $value }

journal.cli.importer.facebook.unrecognized = itens deixados de fora porque o diário ainda não consegue lê-los: { $value }

journal.cli.importer.facebook.unsent = mensagens com envio cancelado, deixadas de fora: { $value }

journal.cli.importer.facebook.upcoming = eventos que ainda não aconteceram, deixados de fora: { $value }. importe uma exportação mais recente para adicioná-los.

journal.cli.importer.facebook.who = qual é o seu nome nestas conversas?

journal.cli.importer.facebook.whochoose = escolha seu nome

journal.cli.importer.facebook.whosure = { $value } (em todas as conversas)

journal.cli.importer.facebook.with = pessoas marcadas: { $value }

journal.cli.importer.facebook.wordless = mensagens sem palavras, como imagens e figurinhas, deixadas de fora: { $value }

journal.cli.importer.facebook.yourname = seu nome nestas conversas: { $value }

journal.cli.importer.force.day.notice = aviso: a data deste arquivo é { $fresh }, e uma importação anterior usou { $stored }. esta importação com --force vai usar { $planned }. os segmentos existentes não são movidos.

journal.cli.importer.force.pdf.day.notice = aviso: a data no nome deste arquivo é { $fresh }, e uma importação anterior usou { $stored }. as datas do próprio PDF podem indicar um dia diferente. escolha --timestamp para definir a data dele. os segmentos existentes não são movidos.

journal.cli.importer.generic.text.complete = Importação genérica de texto concluída: segments={ $segments }

journal.cli.importer.generic.text.untimed.line1 = não foram encontrados horários de falas neste arquivo, então ele entrou como um único segmento no horário de início da importação, com cada linha como foi escrita.

journal.cli.importer.generic.text.untimed.line2 = se suas transcrições marcam os horários de um jeito que o diário ainda não lê, peça que a gente adicione: { $url }

journal.cli.importer.help.opt.archive.members = { $indent }Listar os membros de uma execução de acervo de áudio (use com --offset e --limit)

journal.cli.importer.help.opt.archive.status = { $indent }Exibir um estado resumido de uma execução de acervo de áudio

journal.cli.importer.help.opt.audio.archive.line1 = { $indent }--audio-archive PATH  Importar uma pasta de gravações Ogg Opus ou um manifesto JSON

journal.cli.importer.help.opt.audio.archive.line2 = { $indent }Pasta: nomes de arquivo do Limitless e --source-zone são obrigatórios.

journal.cli.importer.help.opt.audio.archive.line3 = { $indent }Manifesto: { $example }

journal.cli.importer.help.opt.audio.archive.line4 = { $indent }Ou use local_civil e source_zone para o horário de um membro.

journal.cli.importer.help.opt.audio.archive.line5 = { $indent }Os caminhos são absolutos ou relativos ao manifesto.

journal.cli.importer.help.opt.audio.archive.line6 = { $indent }Horários explícitos no manifesto têm precedência sobre os nomes de arquivo.

journal.cli.importer.help.opt.audio.archive.line7 = { $indent }Aceita Ogg Opus mono/estéreo de fluxo único; outros contêineres ficam de fora.

journal.cli.importer.help.opt.audio.archive.line8 = { $indent }Mostra o tamanho antes de salvar; --dry-run não salva nada.

journal.cli.importer.help.opt.auto = { $indent }--auto                usar a data e hora detectadas

journal.cli.importer.help.opt.backends = { $indent }--backends            Listar os serviços de importação sincronizáveis

journal.cli.importer.help.opt.confirm.body = { $indent }--confirm-body-save   Confirmar que esta execução pode salvar a saída sensível do importador de dados do corpo

journal.cli.importer.help.opt.debug = { $indent }-d, --debug            Ativar o registro de depuração

journal.cli.importer.help.opt.deterministic.line1 = { $indent }--deterministic-only  Quando não der para ler nenhuma data do arquivo, ignorá-lo (código de saída 0)

journal.cli.importer.help.opt.deterministic.line2 = { $indent }em vez de falhar

journal.cli.importer.help.opt.dry.run = { $indent }--dry-run             Mostrar o que seria importado sem gravar no diário

journal.cli.importer.help.opt.facet.line1 = { $indent }--facet FACET         Arquivar este arquivo de áudio ou de texto, ou esta importação de dados do corpo, em FACET,

journal.cli.importer.help.opt.facet.line2 = { $indent }uma das suas facetas que não estão em pausa, em vez de deixar seu diário escolher

journal.cli.importer.help.opt.facet.line3 = { $indent }(em uma importação de dados do corpo: sua faceta guardada, ou nenhuma)

journal.cli.importer.help.opt.force = { $indent }--force               Importar novamente. Os segmentos anteriores de uma gravação permanecem, então ela fica guardada duas vezes; fontes de dados do corpo criam uma importação separada

journal.cli.importer.help.opt.help = { $indent }-h, --help            exibir esta mensagem de ajuda e sair

journal.cli.importer.help.opt.json.line1 = { $indent }--json                Exibir os resultados em JSON; ao salvar um acervo de áudio, são emitidos objetos de progresso

journal.cli.importer.help.opt.json.line2 = { $indent }e um resultado final, um objeto JSON por linha.

journal.cli.importer.help.opt.limit = { $indent }--limit LIMIT         Máximo de membros a listar (padrão 100, máximo 1000)

journal.cli.importer.help.opt.list.importers = { $indent }--list-importers      Listar os importadores de arquivo disponíveis

journal.cli.importer.help.opt.no.facet.line1 = { $indent }--no-facet            Não arquivar esta importação de dados do corpo em nenhuma faceta, qualquer que seja o padrão

journal.cli.importer.help.opt.no.facet.line2 = { $indent }guardado

journal.cli.importer.help.opt.offset = { $indent }--offset OFFSET       Deslocamento do primeiro membro na listagem de membros

journal.cli.importer.help.opt.resume = { $indent }--resume IMPORT_ID    Preencher as partes não salvas do plano congelado de um acervo de áudio

journal.cli.importer.help.opt.save = { $indent }--save                Com --sync: baixar e importar arquivos novos (o padrão é a simulação)

journal.cli.importer.help.opt.source = { $indent }--source SOURCE       Obrigatória para formatos classificados (ics, exportação de conversa, imagem, PDF)

journal.cli.importer.help.opt.source.zone = { $indent }--source-zone IANA    Fuso horário para acervos de áudio em pastas ou horários civis (ex.: America/New_York)

journal.cli.importer.help.opt.timestamp = { $indent }Arquivos .txt/.md genéricos usam esta opção, ou --auto para adotar uma data e hora detectadas (--timestamp YYYYMMDD_HHMMSS, ou uma data e hora com o deslocamento, como 2025-11-02T01:30:00-07:00)

journal.cli.importer.help.opt.verbose = { $indent }-v, --verbose         Ativar saída detalhada

journal.cli.importer.help.options.header = opções:

journal.cli.importer.help.positional.header = argumentos posicionais:

journal.cli.importer.help.positional.media = { $indent }media                 Caminho do arquivo de áudio ou de texto

journal.cli.importer.help.summary = Importar um arquivo de mídia para o diário

journal.cli.importer.help.usage = usage: solstone journal importer [-h] [--timestamp TIMESTAMP] [--facet FACET] [--no-facet]

journal.cli.importer.keep.added = notas e entradas adicionadas: { $value }

journal.cli.importer.keep.additional = outros detalhes encontrados nestas notas: { $value }

journal.cli.importer.keep.already = notas que já estão no seu diário: { $value }

journal.cli.importer.keep.archived = incluir notas arquivadas

journal.cli.importer.keep.calendar = para importar calendários, escolha a importação de calendário.

journal.cli.importer.keep.description = importe notas do Google Keep a partir de um ZIP do Google Takeout

journal.cli.importer.keep.keep.attachments = manter uma cópia dos anexos

journal.cli.importer.keep.labels = rótulos nesta exportação: { $value }

journal.cli.importer.keep.match = como o diário deve adicionar { $value }?

journal.cli.importer.keep.media.failed = não foi possível ler { $value }. seu envio continua disponível.

journal.cli.importer.keep.missing = não foi possível importar estes arquivos: { $value }

journal.cli.importer.keep.no = não

journal.cli.importer.keep.other = outras pastas deixadas de fora desta importação: { $value }

journal.cli.importer.keep.partial = continuar com as notas e os anexos disponíveis

journal.cli.importer.keep.pending = uma importação anterior ainda está terminando. tente novamente quando ela acabar.

journal.cli.importer.keep.product = incluir o Google Keep

journal.cli.importer.keep.retained = originais dos anexos mantidos: { $value }

journal.cli.importer.keep.retention = esta escolha vale para os anexos das notas incluídas nesta importação. o diário deixa de fora os outros arquivos do ZIP.

journal.cli.importer.keep.revision.of = adicionar como uma edição de { $value }

journal.cli.importer.keep.separate = adicionar como uma nota separada

journal.cli.importer.keep.stale = sua importação mudou. revise-a novamente antes de começar.

journal.cli.importer.keep.trash = incluir notas da lixeira

journal.cli.importer.keep.untitled = nota sem título

journal.cli.importer.keep.yes = sim

journal.cli.importer.linkedin.added = itens adicionados: { $value }

journal.cli.importer.linkedin.already = já importados antes: { $value }

journal.cli.importer.linkedin.article = artigo do LinkedIn

journal.cli.importer.linkedin.articleundated = a exportação não informa quando isto foi publicado

journal.cli.importer.linkedin.badrows = itens deixados de fora porque não puderam ser lidos: { $value }

journal.cli.importer.linkedin.basic = esta exportação não tem publicações, comentários nem reações. se você pediu o arquivo de dados maior, o LinkedIn envia esses itens em um segundo e-mail, até dois dias depois. importe esse ZIP também, e só o que for novo é adicionado.

journal.cli.importer.linkedin.career = seu perfil do LinkedIn

journal.cli.importer.linkedin.careernote = o que seu perfil mostrava em { $value }, não algo que aconteceu nesse dia

journal.cli.importer.linkedin.chats = conversas do LinkedIn, não importadas: { $value }

journal.cli.importer.linkedin.comment = comentário do LinkedIn

journal.cli.importer.linkedin.companyfollow = empresa seguida no LinkedIn

journal.cli.importer.linkedin.connectedwith = conexão no LinkedIn com { $value }

journal.cli.importer.linkedin.connections = novas conexões do LinkedIn: { $value }

journal.cli.importer.linkedin.course = curso do LinkedIn Learning concluído

journal.cli.importer.linkedin.description = importe suas publicações, comentários, conexões, eventos e mensagens a partir de uma exportação do LinkedIn

journal.cli.importer.linkedin.drafts = rascunhos de artigos, deixados de fora: { $value }

journal.cli.importer.linkedin.edited = editados desde que você os importou pela primeira vez, mantidos como estavam: { $value }

journal.cli.importer.linkedin.endorsementgiven = endosso de competência que você deu no LinkedIn

journal.cli.importer.linkedin.endorsementreceived = endosso de competência que você recebeu no LinkedIn

journal.cli.importer.linkedin.event = evento do LinkedIn

journal.cli.importer.linkedin.eventnote = listado nos seus eventos do LinkedIn. a exportação não informa se você foi.

journal.cli.importer.linkedin.facts = nas páginas das pessoas, mostrar quando você se conectou e o cargo que o LinkedIn listava, se a exportação trouxer

journal.cli.importer.linkedin.jobapplication = candidatura a vaga no LinkedIn

journal.cli.importer.linkedin.jobs = incluir vagas às quais você se candidatou ou que salvou

journal.cli.importer.linkedin.jobsfound = vagas às quais você se candidatou ou que salvou, deixadas de fora: { $value }

journal.cli.importer.linkedin.left = outros arquivos desta exportação, não abertos: { $value }

journal.cli.importer.linkedin.listedthen = em { $day }, o LinkedIn listava { $value }

journal.cli.importer.linkedin.matched = pessoas no seu diário com o mesmo nome completo de uma conexão: { $value }. isso muda conforme as pessoas no seu diário mudam.

journal.cli.importer.linkedin.media = a imagem ou o vídeo que acompanhava isto não foi importado

journal.cli.importer.linkedin.memberfollow = pessoa seguida no LinkedIn

journal.cli.importer.linkedin.messagedrafts = rascunhos de mensagens, deixados de fora: { $value }

journal.cli.importer.linkedin.messagesadded = mensagens adicionadas: { $value }

journal.cli.importer.linkedin.namelessnotes = notas de convite deixadas de fora porque a exportação não informa a que conversa pertencem: { $value }

journal.cli.importer.linkedin.newchats = conversas do LinkedIn com mensagens a adicionar: { $value }

journal.cli.importer.linkedin.nothing = isto não parece ser o arquivo compactado maior de dados do LinkedIn. solicite esse arquivo e importe o ZIP dele.

journal.cli.importer.linkedin.partial = continuar sem os arquivos que não puderam ser lidos

journal.cli.importer.linkedin.post = publicação do LinkedIn

journal.cli.importer.linkedin.reach = desde quando importar as mensagens do LinkedIn

journal.cli.importer.linkedin.reaction = reação do LinkedIn

journal.cli.importer.linkedin.reactioncelebrate = reação: parabéns

journal.cli.importer.linkedin.reactioncurious = reação: curioso

journal.cli.importer.linkedin.reactionfunny = reação: divertido

journal.cli.importer.linkedin.reactioninsightful = reação: genial

journal.cli.importer.linkedin.reactionlike = reação: gostei

journal.cli.importer.linkedin.reactionlove = reação: amei

journal.cli.importer.linkedin.reactionsupport = reação: apoio

journal.cli.importer.linkedin.receivedfrom = escrito sobre você por { $value }:

journal.cli.importer.linkedin.recommendationgiven = recomendação do LinkedIn que você escreveu

journal.cli.importer.linkedin.recommendationreceived = recomendação do LinkedIn sobre você

journal.cli.importer.linkedin.repost = republicação do LinkedIn

journal.cli.importer.linkedin.savedjob = vaga salva no LinkedIn

journal.cli.importer.linkedin.sectioncertification = certificações

journal.cli.importer.linkedin.sectioneducation = formação acadêmica

journal.cli.importer.linkedin.sectionheadline = título

journal.cli.importer.linkedin.sectionposition = cargos

journal.cli.importer.linkedin.sectionproject = projetos

journal.cli.importer.linkedin.sectionpublication = publicações

journal.cli.importer.linkedin.sectionskill = competências

journal.cli.importer.linkedin.sectionsummary = resumo

journal.cli.importer.linkedin.several = este ZIP tem mais de uma exportação do LinkedIn. importe cada exportação em um ZIP próprio.

journal.cli.importer.linkedin.small = incluir reações, votos em enquetes, perfis seguidos, endossos e cursos concluídos

journal.cli.importer.linkedin.smallfound = reações, votos em enquetes, perfis seguidos, endossos e cursos concluídos, deixados de fora: { $value }

journal.cli.importer.linkedin.span = datas nesta exportação: { $value }

journal.cli.importer.linkedin.twoyou = conversa deixada de fora porque dois perfis nela poderiam ser o seu: { $value }

journal.cli.importer.linkedin.undated = itens deixados de fora porque não têm uma data utilizável: { $value }

journal.cli.importer.linkedin.unfollowed = deixado de seguir desde então

journal.cli.importer.linkedin.unnamed = conexões deixadas de fora porque a exportação não informa o nome delas: { $value }

journal.cli.importer.linkedin.unplaced = publicações, comentários, reações, votos e republicações deixados de fora porque os horários deles não são confiáveis: { $value }

journal.cli.importer.linkedin.unplacedmessages = mensagens deixadas de fora porque a exportação não informa a que conversa pertencem: { $value }

journal.cli.importer.linkedin.unreadable = não foi possível ler estes arquivos: { $value }

journal.cli.importer.linkedin.upcoming = eventos que ainda não aconteceram, deixados de fora: { $value }. importe uma exportação mais recente para adicioná-los.

journal.cli.importer.linkedin.vote = voto em enquete do LinkedIn

journal.cli.importer.list.desc.apple.health = Ver uma prévia dos dados do export.xml do app Saúde sem gravar no diário

journal.cli.importer.list.desc.apple.journal = entradas de uma exportação do Diário da Apple

journal.cli.importer.list.desc.chatgpt = Importar conversas de uma exportação do ChatGPT

journal.cli.importer.list.desc.claude = Importar conversas de uma exportação de conversas do Claude

journal.cli.importer.list.desc.day.one = entradas e anexos de uma exportação { $slot2 } do { $slot1 }

journal.cli.importer.list.desc.daylio = humores, atividades e notas de uma exportação { $slot2 } do { $slot1 }

journal.cli.importer.list.desc.document = Importar documentos, com extração de texto e de imagens rasterizadas feita por um processo auxiliar

journal.cli.importer.list.desc.evernote = Notas de uma exportação do Evernote

journal.cli.importer.list.desc.gemini = Importar conversas de uma exportação do Gemini ou do Bard feita pelo Google Takeout

journal.cli.importer.list.desc.ics = Importar eventos de arquivos de calendário ICS ou de um ZIP de exportação do Google Agenda

journal.cli.importer.list.desc.image = Importar uma única imagem e descrever o conteúdo dela com visão computacional

journal.cli.importer.list.desc.journal.archive = Mesclar no diário atual o arquivo compactado de um diário exportado

journal.cli.importer.list.desc.oura = Ver uma prévia de documentos JSON da API v2 do Oura (dados de teste sintéticos; o caminho de salvamento é uma fase posterior, com liberação própria)

journal.cli.importer.list.desc.strava = Treinos de um download do Strava (só o activities.csv dele é lido)

journal.cli.importer.list.header = Importadores de arquivos:

journal.cli.importer.mem.absent = arquivos com link nas suas notas que não estão no ZIP: { $value }

journal.cli.importer.mem.added = notas adicionadas: { $value }

journal.cli.importer.mem.already = notas que já estão no seu diário: { $value }

journal.cli.importer.mem.collections = coleções: { $value }

journal.cli.importer.mem.description = importe suas notas e imagens a partir de uma exportação do Mem

journal.cli.importer.mem.files = outros arquivos deixados de fora: { $value }

journal.cli.importer.mem.incomplete = o Mem não conseguiu incluir tudo nesta exportação. se o ZIP tiver um export-report.md, ele lista o que está faltando.

journal.cli.importer.mem.linked = do arquivo vinculado { $value }:

journal.cli.importer.mem.nothing = isto não parece ser o ZIP que o Mem cria quando você exporta para o seu computador. no Mem, inicie uma nova exportação, escolha "My Computer" e importe esse ZIP como está.

journal.cli.importer.mem.recordings = gravações de áudio e vídeo deixadas de fora: { $value }

journal.cli.importer.mem.span = datas destas notas: { $value }

journal.cli.importer.mem.texts = arquivos de texto sem link em nenhuma nota, deixados de fora: { $value }

journal.cli.importer.mem.undated = notas deixadas de fora porque não têm uma data utilizável: { $value }

journal.cli.importer.mem.unread = notas deixadas de fora porque não puderam ser lidas: { $value }

journal.cli.importer.mem.untitled = nota sem título

journal.cli.importer.notes.folder.retired = a importação de uma pasta de notas não existe mais; um cofre do Obsidian entra no seu diário quando você o ativa no app solstone no computador onde o cofre fica

journal.cli.importer.oura.app.needed = este diário ainda não está conectado a um app que você registrou no Oura. registre um, depois execute `solstone journal importer --connect oura` em um terminal e cole o ID do cliente e o segredo do cliente dele. como fazer: { $how }

journal.cli.importer.oura.app.prompt.client.id = ID do cliente:

journal.cli.importer.oura.app.prompt.client.secret = segredo do cliente:

journal.cli.importer.oura.app.prompt.intro = este diário ainda não está conectado a um app que você registrou no Oura. para conectar um:

journal.cli.importer.oura.app.prompt.note = eles ficam guardados nas configurações deste diário e são usados somente para conectar ao Oura. nada é salvo até o Oura aceitar. como fazer: { $how }

journal.cli.importer.oura.app.prompt.step1 = { $indent }1. entre em https://developer.ouraring.com e crie um app

journal.cli.importer.oura.app.prompt.step2 = { $indent }2. adicione o URI de redirecionamento http://localhost:8765/callback

journal.cli.importer.oura.app.prompt.step3 = { $indent }3. cole abaixo o ID do cliente e o segredo do cliente do app

journal.cli.importer.oura.connect.failed.browser = não foi possível abrir um navegador aqui. execute isto no computador do diário, não em uma sessão remota.

journal.cli.importer.oura.connect.failed.callback = o acesso ao Oura volta para este computador na porta 8765, e outra coisa está usando essa porta. feche o que está usando a porta e execute novamente.

journal.cli.importer.oura.connect.failed.declined = o Oura não se conectou, então nada foi salvo.

journal.cli.importer.oura.connect.failed.exchange = o Oura não aceitou a conexão, então nada foi salvo. verifique o segredo do cliente na página do seu app no Oura e execute novamente.

journal.cli.importer.oura.connect.failed.timeout = o acesso ao Oura não terminou em cinco minutos, então nada foi salvo. execute novamente para tentar de novo.

journal.cli.importer.plaud.begin.invalid.redirect = URI de redirecionamento de retorno do Plaud inválido

journal.cli.importer.plaud.begin.loopback.bind = não foi possível vincular o listener local de retorno

journal.cli.importer.plaud.begin.random.failed = falha ao gerar o identificador de acesso

journal.cli.importer.plaud.connect.detail.busy = outro acesso ou outra sincronização já está em andamento

journal.cli.importer.plaud.connect.detail.callback.invalid = o endereço de acesso era inválido

journal.cli.importer.plaud.connect.detail.cancelled = acesso cancelado

journal.cli.importer.plaud.connect.detail.denied = o acesso não foi aprovado

journal.cli.importer.plaud.connect.detail.exchange.failed = não foi possível concluir o acesso

journal.cli.importer.plaud.connect.detail.expired = o tempo da tentativa de acesso se esgotou

journal.cli.importer.plaud.connect.detail.storage = não foi possível salvar o acesso neste diário

journal.cli.importer.plaud.connect.done = O { $provider } está conectado, e seu acesso foi salvo neste diário.

journal.cli.importer.plaud.connect.done.account = O { $provider } está conectado como { $account }, e seu acesso foi salvo neste diário.

journal.cli.importer.plaud.connect.failed = não foi possível conectar o { $provider }: { $detail }

journal.cli.importer.plaud.connect.next = execute { $command } para importar gravações agora, ou ative a sincronização a cada hora nas configurações.

journal.cli.importer.plaud.connect.open = abra este link para entrar no { $provider }:

journal.cli.importer.plaud.connect.retry.url = esse não era o endereço de acesso do { $provider }. cole o endereço completo da barra do seu navegador ou conclua no navegador.

journal.cli.importer.plaud.connect.waiting = aguardando o { $provider } concluir o acesso. se o seu navegador estiver em outro dispositivo, cole o endereço final da barra do navegador e pressione enter:

journal.cli.importer.plaud.failure.audio.not.ready = o link para baixar o áudio ainda não está pronto; vai tentar novamente na próxima sincronização

journal.cli.importer.plaud.failure.catalogue = falha no catálogo

journal.cli.importer.plaud.failure.download = falha no download

journal.cli.importer.plaud.failure.manifest = falha na correspondência da importação

journal.cli.importer.plaud.failure.pipeline = falha na importação

journal.cli.importer.plaud.failure.temporary.url = falha ao obter a URL de download

journal.cli.importer.plaud.failure.token.refused = o acesso expirou ou foi revogado; entre novamente nas configurações

journal.cli.importer.plaud.preview.complete = Prévia da sincronização do Plaud concluída: files={ $files }

journal.cli.importer.plaud.sync.busy = seu diário já está verificando o { $provider }. tente novamente quando terminar.

journal.cli.importer.plaud.sync.missing.credential = a credencial do Plaud não está configurada

journal.cli.importer.plaud.sync.operation = Plaud { $detail }

journal.cli.importer.plaud.sync.state.failed = falha no estado da sincronização do Plaud: { $message }

journal.cli.importer.preview.chatgpt = { $messages } da exportação do ChatGPT

journal.cli.importer.preview.claude = { $messages } da exportação de conversas do Claude

journal.cli.importer.preview.document.counts = { $documents }, { $pages }

journal.cli.importer.preview.document.none = Nenhum documento encontrado

journal.cli.importer.preview.document.unreadable = { $documents }, { $pages }; { $unreadable } sem leitura ({ $failures })

journal.cli.importer.preview.gemini = { $messages } da exportação do Gemini

journal.cli.importer.preview.ics.counts = { $events }, { $attendees }

journal.cli.importer.preview.ics.no.events = Nenhum evento encontrado nos dados ICS

journal.cli.importer.preview.ics.none = Nenhum dado ICS encontrado

journal.cli.importer.preview.image.one = 1 imagem ({ $format }, { $width }×{ $height })

journal.cli.importer.registry.archive.error.and.record.failed = falha na importação de { $source }: { $error }; falha ao registrar a tentativa: { $record_error }

journal.cli.importer.registry.archive.missing.facts = falha na importação de { $source }: faltam os dados da tentativa { $attempt }

journal.cli.importer.registry.archive.missing.provenance = falha na importação de { $source }: falta a proveniência da tentativa { $attempt }

journal.cli.importer.registry.archive.record.attempt.failed = falha na importação de { $source }: falha ao registrar a tentativa: { $error }

journal.cli.importer.registry.archive.record.completed.failed = falha na importação de { $source }: falha ao registrar a tentativa concluída: { $error }

journal.cli.importer.registry.archive.record.merge.failed = falha na importação de { $source }: falha ao registrar os resultados da mesclagem: { $error }

journal.cli.importer.registry.attempt.superseded = falha na importação de { $source }: a tentativa { $import_id }:{ $generation } foi substituída

journal.cli.importer.registry.evernote.attachments.failed = Falha na importação do Evernote. { $error }

journal.cli.importer.registry.found.nothing = falha na importação de { $source }: nada encontrado para importar

journal.cli.importer.registry.gemini.folder.unreadable = Falha na importação do Gemini. não foi possível ler a pasta de exportação salva.

journal.cli.importer.registry.originals.choice.unreadable = não foi possível ler a opção de manter os originais. abra a importação novamente para tentar outra vez.

journal.cli.importer.registry.originals.cleanup.failed = salvo no seu diário. não foi possível remover a cópia extra.

journal.cli.importer.registry.originals.keep.failed = não foi possível manter uma cópia do original. tente novamente.

journal.cli.importer.registry.preview.failed = falha na prévia da importação: { $error }

journal.cli.importer.registry.strava.discard.failed = não foi possível remover o download preparado do Strava: { $error }

journal.cli.importer.registry.strava.filing.failed = falha na importação de { $source }: não foi possível arquivar os treinos: { $error }

journal.cli.importer.registry.strava.release.failed = não foi possível liberar os treinos colocados no horário errado

journal.cli.importer.registry.summary.image = 1 imagem importada

journal.cli.importer.registry.summary.pdf = importado: { $documents }

journal.cli.importer.registry.unconfirmed = a importação de { $source } foi salva no seu diário, mas não foi possível confirmar que as entradas estão prontas para busca; execute novamente

journal.cli.importer.size.listed.moves = { $quantity ->
    [one] { $count } treino já listado na página de atividades passaria para a faceta desta importação, de { $from }
    [many] { $count } de treinos já listados na página de atividades passariam para a faceta desta importação, de { $from }
   *[other] { $count } treinos já listados na página de atividades passariam para a faceta desta importação, de { $from }
}

journal.cli.importer.size.recordings.across = { $recordings } em { $days }

journal.cli.importer.size.skipped = pulados: { $count }

journal.cli.importer.skipped.already = Importação ignorada: este arquivo já foi importado; use --force para importá-lo novamente

journal.cli.importer.skipped.confirm.date = Importação ignorada: a data do arquivo precisa ser confirmada; execute novamente com --timestamp ou --auto

journal.cli.importer.skipped.no.date = Importação ignorada: não foi possível ler nenhuma data do arquivo; informe uma com --timestamp YYYYMMDD_HHMMSS

journal.cli.importer.source.archive.already.present = a importação de { $source } não mesclou nada: o conteúdo do arquivo compactado já está presente

journal.cli.importer.source.archive.complete = importação de { $source } concluída: segments_copied={ $segments_copied } imports_copied={ $imports_copied } entities_created={ $entities_created } entities_merged={ $entities_merged } facets_created={ $facets_created } facets_merged={ $facets_merged }

journal.cli.importer.source.archive.incomplete = importação de { $source } incompleta: { $detail }

journal.cli.importer.source.complete = importação de { $source } concluída: entries_written={ $entries } files_created={ $files } errors={ $errors } summary={ $summary }

journal.cli.importer.source.failed = falha na importação de { $source }: { $detail }

journal.cli.importer.source.preview = prévia de { $source }: date_range={ $start }..{ $end } items={ $items } entities={ $entities } summary={ $summary }

journal.cli.importer.summary.archive = exportação do diário: { $days }, { $entities }, { $facets } ({ $warnings })

journal.cli.importer.summary.conversations = importado: { $messages } de { $conversations } em { $days }

journal.cli.importer.summary.document = importado: { $documents } em { $days }, em { $segments }

journal.cli.importer.summary.ics.base = importado: { $events } em { $days }

journal.cli.importer.summary.ics.over.limit = ; sem lista pelo dia em que acontecem: { $count }, além das { $limit } datas que uma importação lista

journal.cli.importer.summary.ics.reason.invalid = ilegíveis: { $count }

journal.cli.importer.summary.ics.reason.no.change = sem horário de alteração: { $count }

journal.cli.importer.summary.ics.reason.unknown.zone = em um fuso horário desconhecido: { $count }

journal.cli.importer.summary.ics.skipped = ; sem lista pelo dia em que acontecem: { $skipped } ({ $reasons })

journal.cli.importer.summary.ics.truncated.series = { $quantity ->
    [one] ; { $count } série recorrente listada só nas { $limit } datas mais recentes
    [many] ; { $count } de séries recorrentes listadas só nas { $limit } datas mais recentes
   *[other] ; { $count } séries recorrentes listadas só nas { $limit } datas mais recentes
}

journal.cli.importer.summary.ics.unexpandable.series = { $quantity ->
    [one] ; { $count } série recorrente listada só na primeira data
    [many] ; { $count } de séries recorrentes listadas só na primeira data
   *[other] ; { $count } séries recorrentes listadas só na primeira data
}

journal.cli.importer.summary.image.none = Nenhuma imagem legível encontrada

journal.cli.importer.sync.available = Serviços disponíveis: { $backends }

journal.cli.importer.sync.complete = sincronização de { $backend } concluída: saved={ $saved } errors={ $errors }

journal.cli.importer.sync.unknown.backend = Serviço de sincronização desconhecido: { $backend }

journal.cli.importer.text.failed = falha na importação de texto: { $error }

journal.cli.importer.text.unconfirmed = a importação de texto foi salva no seu diário, mas não foi possível confirmar que as entradas estão prontas para busca; execute novamente

journal.cli.importer.timestamp.confirm = data e hora detectadas: { $timestamp }; execute novamente com --timestamp { $timestamp } ou --auto

journal.cli.maintenance.backup.erase = backup erase: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending }

journal.cli.maintenance.backup.erase.error.detail = backup erase: erro { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.erase.reason = backup erase: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending } { $reason_field }{ $reason }

journal.cli.maintenance.backup.error = backup: erro { $reason_field }{ $reason }

journal.cli.maintenance.backup.error.detail = backup: erro { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.ok = backup: ok { $field }{ $snapshot }

journal.cli.maintenance.backup.paused = backup: pulado. o backup está em pausa, então nada foi executado. execute `{ $resume }` para retomá-lo.

journal.cli.maintenance.backup.prune.error = backup prune: erro { $reason_field }{ $reason }

journal.cli.maintenance.backup.prune.error.detail = backup prune: erro { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.prune.ok = backup prune: ok

journal.cli.maintenance.backup.prune.paused = backup prune: pulado. o backup está em pausa, então nada foi executado. execute `{ $resume }` para retomá-lo.

journal.cli.maintenance.backup.prune.skipped = backup prune: pulado

journal.cli.maintenance.backup.skipped = backup: pulado


journal.cli.maintenance.backup.unavailable = os serviços de manutenção do backup estão indisponíveis.

journal.cli.maintenance.backup.usage.offload = usage: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: erro: argumentos não reconhecidos: { $args }

journal.cli.maintenance.backup.usage.routine = usage: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: erro: argumentos não reconhecidos: { $args }

journal.cli.maintenance.backup.verify.error = backup verify: erro { $reason_field }{ $reason }

journal.cli.maintenance.backup.verify.error.detail = backup verify: erro { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.verify.ok = backup verify: ok { $field }{ $subset }

journal.cli.maintenance.backup.verify.paused = backup verify: pulado. o backup está em pausa, então nada foi executado. execute `{ $resume }` para retomá-lo.

journal.cli.maintenance.backup.verify.skipped = backup verify: pulado

journal.cli.maintenance.description.backup.erase = remover também dos seus backups o que você apagou, quando você tiver optado por isso.

journal.cli.maintenance.description.backup.offload = liberar o espaço ocupado pela mídia bruta verificada depois do backup.

journal.cli.maintenance.description.backup.prune = aplicar a política de retenção do backup criptografado.

journal.cli.maintenance.description.backup.run = executar o backup criptografado.

journal.cli.maintenance.description.backup.verify = verificar se o backup criptografado pode ser lido de volta.

journal.cli.maintenance.description.faces.backfill = atualizar as sugestões de foto de perfil a partir de reuniões, inclusive reuniões passadas.

journal.cli.maintenance.description.health.mark.raw = listar a mídia original pronta para remoção.

journal.cli.maintenance.description.health.prune.logs = podar registros operacionais antigos.

journal.cli.maintenance.description.retention.owner.voice.originals = terminar de excluir o áudio original de gravações recentes processadas com "deixar de fora as outras vozes" ativado.

journal.cli.maintenance.description.speakers.backfill.labels = nomear os falantes, sem o modelo, em áudios que ainda não têm rótulos de falante.

journal.cli.maintenance.description.speakers.backfill.pool = pôr em dia a lista de vozes com o áudio já transcrito e depois procurar a sua voz.

journal.cli.maintenance.description.speakers.candidate.pair.suggestions = encontrar pares de vozes que podem ser a mesma pessoa, para a página de sugestões.

journal.cli.maintenance.description.speakers.consolidate.pool = mesclar vozes sem nome que parecem ser da mesma pessoa.

journal.cli.maintenance.description.speakers.discover.voices = Atualizar o cache de descoberta de vozes recorrentes.

journal.cli.maintenance.description.speakers.name.variants = Encontrar variantes de nomes de falantes para Sugestões.

journal.cli.maintenance.description.trash.erase = terminar etapas da lixeira que uma parada interrompeu e apagar o que já esperou os dias previstos.

journal.cli.maintenance.face.generation = a geração para processar os rostos que ficaram para trás não foi admitida

journal.cli.maintenance.face.log.cache = cache de análise dos rostos que ficaram para trás não salvo: { $detail }

journal.cli.maintenance.face.log.deferred = recuperação da participação por rosto adiada: { $detail }

journal.cli.maintenance.face.log.failed = falha ao processar os rostos que ficaram para trás: { $detail }

journal.cli.maintenance.face.priority = prioridade do histórico de rostos indisponível: { $error }

journal.cli.maintenance.face.reconciliation = reconciliação de rostos: { $error }

journal.cli.maintenance.health.config.days = { $field } precisa ser um número inteiro positivo

journal.cli.maintenance.health.config.enabled = { $field } precisa ser um booleano

journal.cli.maintenance.health.keep = { $routine }: suas configurações de retenção mantêm toda a mídia original.

journal.cli.maintenance.health.mark.entry = { $indent }{ $id }: { $reason }

journal.cli.maintenance.health.mark.refused = { $routine }: não foi possível listar alguns itens:

journal.cli.maintenance.health.mark.summary = { $routine }: itens novos: { $new }.{ $line_break }  total atual: { $total }.

journal.cli.maintenance.health.mark.unavailable = { $routine }: não foi possível montar a lista: { $error }

journal.cli.maintenance.health.prune.args.integer = usage: { $command } { $syntax }{ $line_break }{ $command }: erro: argumento { $flag }: valor inteiro inválido: '{ $value }'

journal.cli.maintenance.health.prune.args.missing = usage: { $command } { $syntax }{ $line_break }{ $command }: erro: argumento { $flag }: era esperado um argumento

journal.cli.maintenance.health.prune.args.positive = { $routine }: { $flag } precisa ser um número inteiro positivo

journal.cli.maintenance.health.prune.args.unexpected = usage: { $command } { $syntax }{ $line_break }{ $command }: erro: argumentos não reconhecidos: { $value }

journal.cli.maintenance.health.prune.class = { $files_quantity ->
    [one] { $dirs_quantity ->
        [one] { $indent }{ $class }: { $files } arquivo, { $dirs } diretório de cache, { $bytes }
        [many] { $indent }{ $class }: { $files } arquivo, { $dirs } de diretórios de cache, { $bytes }
       *[other] { $indent }{ $class }: { $files } arquivo, { $dirs } diretórios de cache, { $bytes }
    }
    [many] { $dirs_quantity ->
        [one] { $indent }{ $class }: { $files } de arquivos, { $dirs } diretório de cache, { $bytes }
        [many] { $indent }{ $class }: { $files } de arquivos, { $dirs } de diretórios de cache, { $bytes }
       *[other] { $indent }{ $class }: { $files } de arquivos, { $dirs } diretórios de cache, { $bytes }
    }
   *[other] { $dirs_quantity ->
        [one] { $indent }{ $class }: { $files } arquivos, { $dirs } diretório de cache, { $bytes }
        [many] { $indent }{ $class }: { $files } arquivos, { $dirs } de diretórios de cache, { $bytes }
       *[other] { $indent }{ $class }: { $files } arquivos, { $dirs } diretórios de cache, { $bytes }
    }
}

journal.cli.maintenance.health.prune.disabled = { $routine }: desativada

journal.cli.maintenance.health.prune.halted = { $routine }: { $message }

journal.cli.maintenance.health.prune.missing = o diretório do diário está indisponível

journal.cli.maintenance.health.prune.preview = { $files_quantity ->
    [one] { $dirs_quantity ->
        [one] { $routine }: podaria { $files } arquivo de registro operacional, { $dirs } diretório de cache, { $bytes } { $cutoff_field }{ $cutoff }
        [many] { $routine }: podaria { $files } arquivo de registro operacional, { $dirs } de diretórios de cache, { $bytes } { $cutoff_field }{ $cutoff }
       *[other] { $routine }: podaria { $files } arquivo de registro operacional, { $dirs } diretórios de cache, { $bytes } { $cutoff_field }{ $cutoff }
    }
    [many] { $dirs_quantity ->
        [one] { $routine }: podaria { $files } de arquivos de registro operacional, { $dirs } diretório de cache, { $bytes } { $cutoff_field }{ $cutoff }
        [many] { $routine }: podaria { $files } de arquivos de registro operacional, { $dirs } de diretórios de cache, { $bytes } { $cutoff_field }{ $cutoff }
       *[other] { $routine }: podaria { $files } de arquivos de registro operacional, { $dirs } diretórios de cache, { $bytes } { $cutoff_field }{ $cutoff }
    }
   *[other] { $dirs_quantity ->
        [one] { $routine }: podaria { $files } arquivos de registro operacional, { $dirs } diretório de cache, { $bytes } { $cutoff_field }{ $cutoff }
        [many] { $routine }: podaria { $files } arquivos de registro operacional, { $dirs } de diretórios de cache, { $bytes } { $cutoff_field }{ $cutoff }
       *[other] { $routine }: podaria { $files } arquivos de registro operacional, { $dirs } diretórios de cache, { $bytes } { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.queue = um registro foi removido, mas não foi possível colocar na fila a atualização dele na busca: { $error }

journal.cli.maintenance.health.prune.refused = { $routine }: não foi possível podar alguns registros: { $summary }

journal.cli.maintenance.health.prune.refused.unnamed = { $routine }: não foi possível podar alguns registros: a ferramenta de retenção recusou sem nomear nenhuma entrada.

journal.cli.maintenance.health.prune.result = { $files_quantity ->
    [one] { $dirs_quantity ->
        [one] { $routine }: podou { $files } arquivo de registro operacional, { $dirs } diretório de cache, { $bytes } { $cutoff_field }{ $cutoff }
        [many] { $routine }: podou { $files } arquivo de registro operacional, { $dirs } de diretórios de cache, { $bytes } { $cutoff_field }{ $cutoff }
       *[other] { $routine }: podou { $files } arquivo de registro operacional, { $dirs } diretórios de cache, { $bytes } { $cutoff_field }{ $cutoff }
    }
    [many] { $dirs_quantity ->
        [one] { $routine }: podou { $files } de arquivos de registro operacional, { $dirs } diretório de cache, { $bytes } { $cutoff_field }{ $cutoff }
        [many] { $routine }: podou { $files } de arquivos de registro operacional, { $dirs } de diretórios de cache, { $bytes } { $cutoff_field }{ $cutoff }
       *[other] { $routine }: podou { $files } de arquivos de registro operacional, { $dirs } diretórios de cache, { $bytes } { $cutoff_field }{ $cutoff }
    }
   *[other] { $dirs_quantity ->
        [one] { $routine }: podou { $files } arquivos de registro operacional, { $dirs } diretório de cache, { $bytes } { $cutoff_field }{ $cutoff }
        [many] { $routine }: podou { $files } arquivos de registro operacional, { $dirs } de diretórios de cache, { $bytes } { $cutoff_field }{ $cutoff }
       *[other] { $routine }: podou { $files } arquivos de registro operacional, { $dirs } diretórios de cache, { $bytes } { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.unavailable = { $routine }: não foi possível podar os registros: { $error }

journal.cli.maintenance.health.prune.undateable = { $indent }erro: não foi possível determinar a data de retenção da entrada

journal.cli.maintenance.health.prune.unreadable = { $indent }erro: { $detail }

journal.cli.maintenance.health.unavailable = os serviços de manutenção do diário estão indisponíveis.

journal.cli.maintenance.health.usage = usage: { $command } { $id } { $syntax }{ $line_break }{ $command } { $id }: erro: argumentos não reconhecidos: { $args }

journal.cli.maintenance.help.list = usage: { $syntax }

journal.cli.maintenance.help.root = usage: { $syntax }

journal.cli.maintenance.help.run = usage: { $syntax }

journal.cli.maintenance.help.sync = usage: { $syntax }

journal.cli.maintenance.list.empty = Nenhuma rotina de manutenção encontrada.

journal.cli.maintenance.list.heading.description = DESCRIÇÃO

journal.cli.maintenance.list.heading.every = CICLO

journal.cli.maintenance.list.heading.id = ID

journal.cli.maintenance.list.heading.runtime = TEMPO MÁX.

journal.cli.maintenance.list.heading.status = ESTADO

journal.cli.maintenance.list.status.divergent = diferente

journal.cli.maintenance.list.status.missing = ausente

journal.cli.maintenance.list.status.nothere = n/a

journal.cli.maintenance.list.status.synced = em dia

journal.cli.maintenance.missing.root = usage: { $syntax }{ $line_break }{ $command }: erro: os seguintes argumentos são obrigatórios: { $argument }

journal.cli.maintenance.missing.run = usage: { $syntax }{ $line_break }{ $command }: erro: os seguintes argumentos são obrigatórios: { $argument }

journal.cli.maintenance.retention.import.owed = a limpeza do áudio importado ficou incompleta: { $error }

journal.cli.maintenance.retention.owed = a limpeza dos originais da voz do titular ficou incompleta: { $error }

journal.cli.maintenance.retention.summary = { $routine }: excluídos { $deleted }, excluídos sem registro { $deleted_unrecorded }, já ausentes { $gone }, ainda pendentes { $owed }, mantidos de vez { $refused }, sem como comprovar { $not_provable }, nada pendente { $not_owed }, pulados por estarem ocupados { $skipped }, eventos ilegíveis { $unknown }

journal.cli.maintenance.retention.usage = usage: { $id } não aceita argumentos.

journal.cli.maintenance.routine.unimplemented = { $count_quantity ->
    [one] a rotina de manutenção { $id } ainda não foi implementada ({ $count } argumento repassado).
    [many] a rotina de manutenção { $id } ainda não foi implementada ({ $count } de argumentos repassados).
   *[other] a rotina de manutenção { $id } ainda não foi implementada ({ $count } argumentos repassados).
}

journal.cli.maintenance.routine.unknown = Rotina de manutenção desconhecida: { $id }. Execute `{ $command }` para ver as rotinas disponíveis.

journal.cli.maintenance.schedule.error = erro ao ler/atualizar { $path }: { $error }

journal.cli.maintenance.schedule.io = falha de E/S na programação: { $detail }

journal.cli.maintenance.schedule.malformed = configuração de programações malformada em { $path }

journal.cli.maintenance.schedule.metadata = chaves desconhecidas nos metadados da programação: { $keys }

journal.cli.maintenance.schedule.shape = { $path }: a configuração de programações precisa ser um objeto JSON

journal.cli.maintenance.schedule.state.shape = o estado da programação em { $path } precisa ser um objeto JSON

journal.cli.maintenance.speakers.discovery.helper = falha no auxiliar de descoberta de falantes em { $stage }: { $reason }

journal.cli.maintenance.speakers.discovery.input = falha na descoberta de falantes: { $detail }

journal.cli.maintenance.speakers.error.owner.voice.look.failed = falha ao procurar a voz do titular: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.consolidation.failed = falha na consolidação de possíveis falantes: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.pair.refresh.failed = falha na atualização dos pares de possíveis falantes: { $error }

journal.cli.maintenance.speakers.error.speaker.label.backfill.failed = falha ao processar os rótulos de falantes que ficaram para trás: { $error }

journal.cli.maintenance.speakers.error.speaker.name.variant.refresh.failed = falha na atualização das variantes de nomes de falantes: { $error }

journal.cli.maintenance.speakers.not.admitted = a geração da descoberta de falantes não foi admitida na entrada da manutenção

journal.cli.maintenance.speakers.usage.backfill.labels = usage: { $command }

journal.cli.maintenance.speakers.usage.backfill.pool = usage: { $command }

journal.cli.maintenance.speakers.usage.candidate.pair.suggestions = usage: { $command }

journal.cli.maintenance.speakers.usage.consolidate.pool = usage: { $command }

journal.cli.maintenance.speakers.usage.discover.voices = usage: { $command }

journal.cli.maintenance.speakers.usage.name.variants = usage: { $command }

journal.cli.maintenance.sync.added = adicionadas: { $count }: { $ids }

journal.cli.maintenance.sync.added.empty = adicionadas: 0

journal.cli.maintenance.sync.disabled = desativadas: { $count }: { $ids }

journal.cli.maintenance.sync.disabled.empty = desativadas: 0

journal.cli.maintenance.sync.divergent = diferentes: { $count }: { $ids }

journal.cli.maintenance.sync.divergent.empty = diferentes: 0

journal.cli.maintenance.sync.removed = removidas: { $count }: { $ids }

journal.cli.maintenance.sync.removed.empty = removidas: 0

journal.cli.maintenance.sync.synced = sincronizadas: { $count }: { $ids }

journal.cli.maintenance.sync.synced.empty = sincronizadas: 0

journal.cli.maintenance.sync.warning.disabled = AVISO: a programação de { $id } está desativada; mantida desativada

journal.cli.maintenance.sync.warning.divergent = AVISO: a programação de { $id } está diferente; mantida sem alteração

journal.cli.maintenance.trash.erased = lixeira: apagados { $erased }, concluídos { $finished }, aguardando { $waiting }, com falha { $failed }

journal.cli.maintenance.trash.error = lixeira: { $failure }

journal.cli.maintenance.trash.usage = usage: { $id } não aceita argumentos.

journal.cli.maintenance.usage.face = usage: { $syntax }{ $line_break }{ $command }: erro: argumentos não reconhecidos: argumentos inesperados de reconciliação de rostos

journal.cli.maintenance.usage.unknown = usage: { $syntax }{ $line_break }{ $command }: erro: argumentos não reconhecidos: { $arguments }

journal.cli.reprocess.empty.range = sem dados para os dias de { $day } a { $through }

journal.cli.reprocess.facet.classification = { $path }: classificação de faceta inválida

journal.cli.reprocess.facet.utf8 = faceta que não está em { $encoding }

journal.cli.reprocess.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $line_break }Enviar um dia passado do diário para reprocessamento{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $day_column }Dia passado no formato { $date_format }{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_9 }exibir esta mensagem de ajuda e sair{ $line_break }{ $indent_2 }{ $through_option }{ $gap_2 }Fim do intervalo (inclusive), no formato { $date_format }{ $line_break }{ $syntax_continuation_13 }{ $line_break }{ $indent_2 }{ $unit_option }{ $gap_8 }Pedir nova tentativa de um trabalho diário de processamento que falhou{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_6 }Faceta desse trabalho; obrigatória quando o trabalho tem uma faceta{ $line_break }{ $indent_2 }{ $from_scratch_option }{ $gap_5 }Forçar uma nova execução diária completa, preservando os marcadores (não{ $line_break }                     marca o dia como atualizado){ $line_break }{ $indent_2 }{ $mark_updated_option }{ $gap_5 }Marcar o dia como tendo novos dados brutos, para que o processamento{ $line_break }                     diário o coloque de novo na fila, e depois acionar a fila{ $line_break }{ $indent_2 }{ $owed_option }{ $gap_13 }Listar as saídas diárias pendentes no dia ou no intervalo e o motivo,{ $line_break }                     sem enviar nada{ $line_break }{ $indent_2 }{ $json_option }{ $gap_13 }Com { $owed_flag }, relatar cada dia em estados e contagens: os{ $line_break }                     marcadores dele, a cobertura, quantas saídas diárias ele tem e{ $line_break }                     quantas estão pendentes, por causa{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_6 }Ativar saída detalhada{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_8 }Ativar o registro de depuração

journal.cli.reprocess.input.day = dia inválido: { $day }

journal.cli.reprocess.intent.busy = o dia solicitado está com outro executor

journal.cli.reprocess.intent.invalid.day = dia de trabalho inválido

journal.cli.reprocess.intent.uncertain = não é certo que o pedido de processamento tenha sido publicado: { $outcome }

journal.cli.reprocess.intent.unrecognized = pedido de processamento não reconhecido

journal.cli.reprocess.native.arguments = falha no { $binary } { $verb } nativo: os argumentos não são { $encoding } válidos

journal.cli.reprocess.no.data = sem dados para o dia { $day }

journal.cli.reprocess.no.engine = nenhum modelo foi escolhido ainda. escolha um em pensamento e tente de novo

journal.cli.reprocess.owed.internal = { $flag } só relata; use { $function }

journal.cli.reprocess.owed.only = { $owed_flag } só relata; nada foi enviado

journal.cli.reprocess.owed.summary = { $owed_quantity ->
    [one] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $owed } saída pendente em { $days } dia passado; { $unreadable } dia ilegível
            [many] { $owed } saída pendente em { $days } dia passado; { $unreadable } de dias ilegíveis
           *[other] { $owed } saída pendente em { $days } dia passado; { $unreadable } dias ilegíveis
        }
        [many] { $unreadable_quantity ->
            [one] { $owed } saída pendente em { $days } de dias passados; { $unreadable } dia ilegível
            [many] { $owed } saída pendente em { $days } de dias passados; { $unreadable } de dias ilegíveis
           *[other] { $owed } saída pendente em { $days } de dias passados; { $unreadable } dias ilegíveis
        }
       *[other] { $unreadable_quantity ->
            [one] { $owed } saída pendente em { $days } dias passados; { $unreadable } dia ilegível
            [many] { $owed } saída pendente em { $days } dias passados; { $unreadable } de dias ilegíveis
           *[other] { $owed } saída pendente em { $days } dias passados; { $unreadable } dias ilegíveis
        }
    }
    [many] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $owed } de saídas pendentes em { $days } dia passado; { $unreadable } dia ilegível
            [many] { $owed } de saídas pendentes em { $days } dia passado; { $unreadable } de dias ilegíveis
           *[other] { $owed } de saídas pendentes em { $days } dia passado; { $unreadable } dias ilegíveis
        }
        [many] { $unreadable_quantity ->
            [one] { $owed } de saídas pendentes em { $days } de dias passados; { $unreadable } dia ilegível
            [many] { $owed } de saídas pendentes em { $days } de dias passados; { $unreadable } de dias ilegíveis
           *[other] { $owed } de saídas pendentes em { $days } de dias passados; { $unreadable } dias ilegíveis
        }
       *[other] { $unreadable_quantity ->
            [one] { $owed } de saídas pendentes em { $days } dias passados; { $unreadable } dia ilegível
            [many] { $owed } de saídas pendentes em { $days } dias passados; { $unreadable } de dias ilegíveis
           *[other] { $owed } de saídas pendentes em { $days } dias passados; { $unreadable } dias ilegíveis
        }
    }
   *[other] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $owed } saídas pendentes em { $days } dia passado; { $unreadable } dia ilegível
            [many] { $owed } saídas pendentes em { $days } dia passado; { $unreadable } de dias ilegíveis
           *[other] { $owed } saídas pendentes em { $days } dia passado; { $unreadable } dias ilegíveis
        }
        [many] { $unreadable_quantity ->
            [one] { $owed } saídas pendentes em { $days } de dias passados; { $unreadable } dia ilegível
            [many] { $owed } saídas pendentes em { $days } de dias passados; { $unreadable } de dias ilegíveis
           *[other] { $owed } saídas pendentes em { $days } de dias passados; { $unreadable } dias ilegíveis
        }
       *[other] { $unreadable_quantity ->
            [one] { $owed } saídas pendentes em { $days } dias passados; { $unreadable } dia ilegível
            [many] { $owed } saídas pendentes em { $days } dias passados; { $unreadable } de dias ilegíveis
           *[other] { $owed } saídas pendentes em { $days } dias passados; { $unreadable } dias ilegíveis
        }
    }
}

journal.cli.reprocess.owed.summary.causes = { $owed_quantity ->
    [one] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $owed } saída pendente em { $days } dia passado: { $summary }; { $unreadable } dia ilegível
            [many] { $owed } saída pendente em { $days } dia passado: { $summary }; { $unreadable } de dias ilegíveis
           *[other] { $owed } saída pendente em { $days } dia passado: { $summary }; { $unreadable } dias ilegíveis
        }
        [many] { $unreadable_quantity ->
            [one] { $owed } saída pendente em { $days } de dias passados: { $summary }; { $unreadable } dia ilegível
            [many] { $owed } saída pendente em { $days } de dias passados: { $summary }; { $unreadable } de dias ilegíveis
           *[other] { $owed } saída pendente em { $days } de dias passados: { $summary }; { $unreadable } dias ilegíveis
        }
       *[other] { $unreadable_quantity ->
            [one] { $owed } saída pendente em { $days } dias passados: { $summary }; { $unreadable } dia ilegível
            [many] { $owed } saída pendente em { $days } dias passados: { $summary }; { $unreadable } de dias ilegíveis
           *[other] { $owed } saída pendente em { $days } dias passados: { $summary }; { $unreadable } dias ilegíveis
        }
    }
    [many] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $owed } de saídas pendentes em { $days } dia passado: { $summary }; { $unreadable } dia ilegível
            [many] { $owed } de saídas pendentes em { $days } dia passado: { $summary }; { $unreadable } de dias ilegíveis
           *[other] { $owed } de saídas pendentes em { $days } dia passado: { $summary }; { $unreadable } dias ilegíveis
        }
        [many] { $unreadable_quantity ->
            [one] { $owed } de saídas pendentes em { $days } de dias passados: { $summary }; { $unreadable } dia ilegível
            [many] { $owed } de saídas pendentes em { $days } de dias passados: { $summary }; { $unreadable } de dias ilegíveis
           *[other] { $owed } de saídas pendentes em { $days } de dias passados: { $summary }; { $unreadable } dias ilegíveis
        }
       *[other] { $unreadable_quantity ->
            [one] { $owed } de saídas pendentes em { $days } dias passados: { $summary }; { $unreadable } dia ilegível
            [many] { $owed } de saídas pendentes em { $days } dias passados: { $summary }; { $unreadable } de dias ilegíveis
           *[other] { $owed } de saídas pendentes em { $days } dias passados: { $summary }; { $unreadable } dias ilegíveis
        }
    }
   *[other] { $days_quantity ->
        [one] { $unreadable_quantity ->
            [one] { $owed } saídas pendentes em { $days } dia passado: { $summary }; { $unreadable } dia ilegível
            [many] { $owed } saídas pendentes em { $days } dia passado: { $summary }; { $unreadable } de dias ilegíveis
           *[other] { $owed } saídas pendentes em { $days } dia passado: { $summary }; { $unreadable } dias ilegíveis
        }
        [many] { $unreadable_quantity ->
            [one] { $owed } saídas pendentes em { $days } de dias passados: { $summary }; { $unreadable } dia ilegível
            [many] { $owed } saídas pendentes em { $days } de dias passados: { $summary }; { $unreadable } de dias ilegíveis
           *[other] { $owed } saídas pendentes em { $days } de dias passados: { $summary }; { $unreadable } dias ilegíveis
        }
       *[other] { $unreadable_quantity ->
            [one] { $owed } saídas pendentes em { $days } dias passados: { $summary }; { $unreadable } dia ilegível
            [many] { $owed } saídas pendentes em { $days } dias passados: { $summary }; { $unreadable } de dias ilegíveis
           *[other] { $owed } saídas pendentes em { $days } dias passados: { $summary }; { $unreadable } dias ilegíveis
        }
    }
}

journal.cli.reprocess.past.only = o reprocessamento vale só para o passado (não é possível reprocessar o dia de hoje nem um dia futuro)

journal.cli.reprocess.path.utf8 = caminho de fonte que não está em { $encoding }

journal.cli.reprocess.range.plan = { $days_quantity ->
    [one] { $segments_quantity ->
        [one] plano de reprocessamento do zero:{ $break }{ $days } dia com dados ({ $segments } segmento) vai para a fila. O progresso ficará visível em { $top } ou { $health }. As solicitações sobrevivem a uma reinicialização do supervisor; um dia que não puder ser concluído do zero é concluído como um reprocessamento comum.{ $break }Este dia pode levar horas; o trabalho de hoje vai primeiro entre uma tarefa e outra.{ $break }execute novamente com { $yes } para prosseguir
        [many] plano de reprocessamento do zero:{ $break }{ $days } dia com dados ({ $segments } de segmentos) vai para a fila. O progresso ficará visível em { $top } ou { $health }. As solicitações sobrevivem a uma reinicialização do supervisor; um dia que não puder ser concluído do zero é concluído como um reprocessamento comum.{ $break }Este dia pode levar horas; o trabalho de hoje vai primeiro entre uma tarefa e outra.{ $break }execute novamente com { $yes } para prosseguir
       *[other] plano de reprocessamento do zero:{ $break }{ $days } dia com dados ({ $segments } segmentos) vai para a fila. O progresso ficará visível em { $top } ou { $health }. As solicitações sobrevivem a uma reinicialização do supervisor; um dia que não puder ser concluído do zero é concluído como um reprocessamento comum.{ $break }Este dia pode levar horas; o trabalho de hoje vai primeiro entre uma tarefa e outra.{ $break }execute novamente com { $yes } para prosseguir
    }
    [many] { $segments_quantity ->
        [one] plano de reprocessamento do zero:{ $break }{ $days } de dias com dados ({ $segments } segmento) vão para a fila. O progresso ficará visível em { $top } ou { $health }. As solicitações sobrevivem a uma reinicialização do supervisor; um dia que não puder ser concluído do zero é concluído como um reprocessamento comum.{ $break }Estes dias podem levar horas; o trabalho de hoje vai primeiro entre uma tarefa e outra.{ $break }execute novamente com { $yes } para prosseguir
        [many] plano de reprocessamento do zero:{ $break }{ $days } de dias com dados ({ $segments } de segmentos) vão para a fila. O progresso ficará visível em { $top } ou { $health }. As solicitações sobrevivem a uma reinicialização do supervisor; um dia que não puder ser concluído do zero é concluído como um reprocessamento comum.{ $break }Estes dias podem levar horas; o trabalho de hoje vai primeiro entre uma tarefa e outra.{ $break }execute novamente com { $yes } para prosseguir
       *[other] plano de reprocessamento do zero:{ $break }{ $days } de dias com dados ({ $segments } segmentos) vão para a fila. O progresso ficará visível em { $top } ou { $health }. As solicitações sobrevivem a uma reinicialização do supervisor; um dia que não puder ser concluído do zero é concluído como um reprocessamento comum.{ $break }Estes dias podem levar horas; o trabalho de hoje vai primeiro entre uma tarefa e outra.{ $break }execute novamente com { $yes } para prosseguir
    }
   *[other] { $segments_quantity ->
        [one] plano de reprocessamento do zero:{ $break }{ $days } dias com dados ({ $segments } segmento) vão para a fila. O progresso ficará visível em { $top } ou { $health }. As solicitações sobrevivem a uma reinicialização do supervisor; um dia que não puder ser concluído do zero é concluído como um reprocessamento comum.{ $break }Estes dias podem levar horas; o trabalho de hoje vai primeiro entre uma tarefa e outra.{ $break }execute novamente com { $yes } para prosseguir
        [many] plano de reprocessamento do zero:{ $break }{ $days } dias com dados ({ $segments } de segmentos) vão para a fila. O progresso ficará visível em { $top } ou { $health }. As solicitações sobrevivem a uma reinicialização do supervisor; um dia que não puder ser concluído do zero é concluído como um reprocessamento comum.{ $break }Estes dias podem levar horas; o trabalho de hoje vai primeiro entre uma tarefa e outra.{ $break }execute novamente com { $yes } para prosseguir
       *[other] plano de reprocessamento do zero:{ $break }{ $days } dias com dados ({ $segments } segmentos) vão para a fila. O progresso ficará visível em { $top } ou { $health }. As solicitações sobrevivem a uma reinicialização do supervisor; um dia que não puder ser concluído do zero é concluído como um reprocessamento comum.{ $break }Estes dias podem levar horas; o trabalho de hoje vai primeiro entre uma tarefa e outra.{ $break }execute novamente com { $yes } para prosseguir
    }
}

journal.cli.reprocess.range.saved = { $days_quantity ->
    [one] { $segments_quantity ->
        [one] solicitações de reprocessamento do zero salvas para { $days } dia ({ $segments } segmento){ $break }o progresso fica visível no estado; o trabalho de hoje vai primeiro
        [many] solicitações de reprocessamento do zero salvas para { $days } dia ({ $segments } de segmentos){ $break }o progresso fica visível no estado; o trabalho de hoje vai primeiro
       *[other] solicitações de reprocessamento do zero salvas para { $days } dia ({ $segments } segmentos){ $break }o progresso fica visível no estado; o trabalho de hoje vai primeiro
    }
    [many] { $segments_quantity ->
        [one] solicitações de reprocessamento do zero salvas para { $days } de dias ({ $segments } segmento){ $break }o progresso fica visível no estado; o trabalho de hoje vai primeiro
        [many] solicitações de reprocessamento do zero salvas para { $days } de dias ({ $segments } de segmentos){ $break }o progresso fica visível no estado; o trabalho de hoje vai primeiro
       *[other] solicitações de reprocessamento do zero salvas para { $days } de dias ({ $segments } segmentos){ $break }o progresso fica visível no estado; o trabalho de hoje vai primeiro
    }
   *[other] { $segments_quantity ->
        [one] solicitações de reprocessamento do zero salvas para { $days } dias ({ $segments } segmento){ $break }o progresso fica visível no estado; o trabalho de hoje vai primeiro
        [many] solicitações de reprocessamento do zero salvas para { $days } dias ({ $segments } de segmentos){ $break }o progresso fica visível no estado; o trabalho de hoje vai primeiro
       *[other] solicitações de reprocessamento do zero salvas para { $days } dias ({ $segments } segmentos){ $break }o progresso fica visível no estado; o trabalho de hoje vai primeiro
    }
}

journal.cli.reprocess.record.invalid = Registro de trabalho diário malformado: identidade de trabalho diário inválida

journal.cli.reprocess.record.io = Erro de E/S: { $cause }

journal.cli.reprocess.record.mismatch = Registro de trabalho diário malformado: a identidade não corresponde no registro em { $path }: esperado { $expected }, encontrado { $found }

journal.cli.reprocess.retry.accepted = esta saída diária já foi aceita

journal.cli.reprocess.retry.disabled = a tarefa de processamento diária não está mais ativada

journal.cli.reprocess.retry.invalid.day = dia inválido para nova tentativa

journal.cli.reprocess.retry.invalid.unit = trabalho inválido para nova tentativa

journal.cli.reprocess.retry.missing = o trabalho diário está faltando

journal.cli.reprocess.retry.missing.evidence = os indícios retidos estão faltando

journal.cli.reprocess.retry.no.longer.held = o trabalho não está mais retido

journal.cli.reprocess.retry.not.daily = não é um trabalho diário

journal.cli.reprocess.retry.state = não é possível tentar novamente este trabalho diário sem resolver o estado atual dele

journal.cli.reprocess.schedule.lookback = período retroativo da programação diária fora de { $range }

journal.cli.reprocess.schema.missing = o caminho do prompt do esquema está faltando

journal.cli.reprocess.schema.name = o esquema precisa ser um nome de arquivo

journal.cli.reprocess.shape.invalid = estrutura inválida para { $path }

journal.cli.reprocess.shape.object = o arquivo acompanhante de estrutura não é um objeto

journal.cli.reprocess.shape.written = estrutura de fonte gravada inválida: { $path }

journal.cli.reprocess.source.json.object = { $path } não é um objeto { $encoding }

journal.cli.reprocess.source.line.error = { $path } linha { $line }: { $error }

journal.cli.reprocess.source.line.object = { $path } linha { $line } não é um objeto

journal.cli.reprocess.source.symlink = a fonte diária é um link simbólico: { $path }

journal.cli.reprocess.source.utf8 = caminho de fonte diária que não está em { $encoding }

journal.cli.reprocess.submitted.from.scratch = reprocessamento (from-scratch) enviado para { $day }

journal.cli.reprocess.submitted.mark.updated = reprocessamento (mark-updated) enviado para { $day }

journal.cli.reprocess.submitted.process.now = reprocessamento (process-now) enviado para { $day }

journal.cli.reprocess.talent.overrides = falha ao ler as substituições de tarefas de processamento em { $path }

journal.cli.reprocess.template.utf8 = nome de template que não está em { $encoding }

journal.cli.reprocess.through.order = { $through_flag } precisa ser o dia inicial ou um dia posterior

journal.cli.reprocess.through.required = { $through_flag } exige { $from_scratch_flag }

journal.cli.reprocess.unit.failed = falha no reprocessamento do trabalho: { $error }

journal.cli.reprocess.unit.saved = solicitação de nova tentativa salva para { $unit } em { $day }

journal.cli.reprocess.unreadable = { $day }  (ilegível: { $error })

journal.cli.reprocess.usage.conflict = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: erro: argumento { $option }: não permitido junto com o argumento { $previous }

journal.cli.reprocess.usage.missing.day = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: erro: os seguintes argumentos são obrigatórios: { $positional }

journal.cli.reprocess.usage.missing.value = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: erro: argumento { $option }: era esperado um argumento

journal.cli.reprocess.usage.requires = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: erro: argumento { $option }: exige { $required }

journal.cli.reprocess.usage.unknown = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: erro: argumentos não reconhecidos: { $arguments }

journal.cli.reprocess.waiting = solicitação salva; inicie o serviço em segundo plano com { $start_command } para processá-la

journal.cli.schedule.cell.disabled = desativado

journal.cli.schedule.cell.invalid = inválido

journal.cli.schedule.cell.midnight = meia-noite

journal.cli.schedule.cell.never = nunca

journal.cli.schedule.cell.now = agora

journal.cli.schedule.config = Configuração: { $path }

journal.cli.schedule.empty = Nenhuma programação configurada.{ $line_break }{ $line_break }Adicione programações em: { $path }

journal.cli.schedule.error.cmd.invalid = a programação '{ $name }' tem um cmd inválido

journal.cli.schedule.error.config.malformed = a configuração de programações em { $path } está malformada

journal.cli.schedule.error.config.not.object = a configuração de programações em { $path } precisa ser um objeto JSON

journal.cli.schedule.error.config.unreadable = a configuração de programações em { $path } está ilegível

journal.cli.schedule.error.entry.invalid = a programação '{ $name }' não é uma entrada válida

journal.cli.schedule.error.state.malformed = o estado do agendador em { $path } está malformado

journal.cli.schedule.error.state.not.object = o estado do agendador em { $path } precisa ser um objeto JSON

journal.cli.schedule.error.state.unreadable = o estado do agendador em { $path } está ilegível

journal.cli.schedule.header.cmd = CMD

journal.cli.schedule.header.every = A CADA

journal.cli.schedule.header.last.run = ÚLTIMA EXECUÇÃO

journal.cli.schedule.header.name = NOME

journal.cli.schedule.header.next.due = PRÓXIMA EXECUÇÃO

journal.cli.schedule.tag.disabled = [desativado]

journal.cli.schedule.weekly.friday = sexta-feira { $time }

journal.cli.schedule.weekly.monday = segunda-feira { $time }

journal.cli.schedule.weekly.saturday = sábado { $time }

journal.cli.schedule.weekly.sunday = domingo { $time }

journal.cli.schedule.weekly.thursday = quinta-feira { $time }

journal.cli.schedule.weekly.tuesday = terça-feira { $time }

journal.cli.schedule.weekly.wednesday = quarta-feira { $time }

journal.cli.setup.clean.changed.during.service = a instalação mudou enquanto o serviço dela era removido

journal.cli.setup.clean.child.exited = a desinstalação do serviço saiu com o código { $code }

journal.cli.setup.clean.child.exited.detail = a desinstalação do serviço saiu com o código { $code }: { $detail }

journal.cli.setup.clean.child.timed.out = a desinstalação do serviço saiu com o código { $code } (tempo limite esgotado)

journal.cli.setup.clean.child.timed.out.detail = a desinstalação do serviço saiu com o código { $code } (tempo limite esgotado): { $detail }

journal.cli.setup.clean.config.invalid.toml = a configuração não é um TOML válido

journal.cli.setup.clean.config.io = não foi possível ler a configuração: { $error }

journal.cli.setup.clean.config.missing.journal = a configuração não tem a chave journal

journal.cli.setup.clean.config.not.absolute = o caminho do diário na configuração não é absoluto

journal.cli.setup.clean.config.not.string = o valor journal da configuração não é uma string

journal.cli.setup.clean.confirm.keep.header = não vai remover:

journal.cli.setup.clean.confirm.keep.journal = { $indent }- seu diário: { $path }

journal.cli.setup.clean.confirm.keep.macos.app = { $indent }- /Applications/solstone.app

journal.cli.setup.clean.confirm.keep.macos.permissions = { $indent }- permissões de microfone ou de gravação de tela do macos

journal.cli.setup.clean.confirm.keep.macos.support = { $indent }- ~/Library/Application Support/solstone/, exceto o que está marcado para remoção acima

journal.cli.setup.clean.confirm.keep.python = { $indent }- uma instalação restante do diário feita com pip, uv ou pipx

journal.cli.setup.clean.confirm.marker.absent = ausente

journal.cli.setup.clean.confirm.service.unavailable = { $indent }local do serviço indisponível: { $error }

journal.cli.setup.clean.journal.line = diário: { $path }

journal.cli.setup.clean.no.binding = desinstalação limpa recusada: nenhuma identidade de instalação adotada

journal.cli.setup.clean.no.owned.path = nenhum caminho próprio

journal.cli.setup.clean.outcome.already.complete = a desinstalação limpa já está concluída

journal.cli.setup.clean.outcome.cancelled = cancelado

journal.cli.setup.clean.outcome.complete = desinstalação limpa concluída: removidos { $removed }, já ausentes { $already_absent }, preservados { $preserved }, pulados { $skipped }, com falha { $failed }

journal.cli.setup.clean.outcome.no.eligible = não há arquivos de instalação elegíveis para remover

journal.cli.setup.clean.outcome.not.tty = não é um tty; execute novamente com --yes para continuar sem interação (cancelado)

journal.cli.setup.clean.outcome.service.unavailable = local do serviço indisponível: { $error }

journal.cli.setup.clean.outcome.stopped.failed = desinstalação limpa interrompida depois de uma etapa com falha

journal.cli.setup.clean.preflight.census.error = o inventário das identidades de instalação está ilegível: { $error }

journal.cli.setup.clean.preflight.census.unreadable = o inventário das identidades de instalação está ilegível

journal.cli.setup.clean.preflight.config.mismatch = o diário da configuração não corresponde à identidade de instalação

journal.cli.setup.clean.preflight.failed = falha na verificação prévia da desinstalação limpa: { $error }

journal.cli.setup.clean.preflight.overlap = o armazenamento de identidades se sobrepõe a um diário protegido

journal.cli.setup.clean.preflight.prepared = a identidade de instalação está no estado preparado

journal.cli.setup.clean.readmit.failed = não foi possível admitir a instalação novamente depois de remover o serviço dela: { $error }

journal.cli.setup.clean.reason.manifest.preserved = o manifesto do diário é preservado

journal.cli.setup.clean.reason.no.owned.path.known = nenhum caminho próprio conhecido

journal.cli.setup.clean.reason.no.owned.path.platform = nenhum caminho próprio nesta plataforma

journal.cli.setup.clean.reason.preserved.mark = preservado: { $mark }

journal.cli.setup.clean.reason.preserved.non.dir = destino preservado que não é um diretório

journal.cli.setup.clean.reason.preserved.symlink = link simbólico preservado

journal.cli.setup.clean.reason.service.guard.mismatch = a proteção do serviço ou do script de encapsulamento não corresponde a esta instalação; não será removido

journal.cli.setup.clean.reason.skill.foreign = o destino do link simbólico é de terceiros

journal.cli.setup.clean.reason.skill.preserved = o conteúdo das suas próprias skills é preservado

journal.cli.setup.clean.reason.skipped.after.failure = a etapa não foi executada depois de uma falha anterior

journal.cli.setup.clean.reason.wrapper.cross.repo = o alias aponta para { $target }; não será removido

journal.cli.setup.clean.reason.wrapper.dangling = o alias está quebrado (falta o destino { $target }); não será removido

journal.cli.setup.clean.reason.wrapper.foreign = o alias não é um link simbólico gerenciado; não será removido

journal.cli.setup.clean.reason.wrapper.guard.mismatch = a proteção do script de encapsulamento não corresponde a esta instalação; não será removido

journal.cli.setup.clean.reason.wrapper.unexpected = estado inesperado do alias: { $state }

journal.cli.setup.clean.reason.wrapper.unknown = desconhecido

journal.cli.setup.clean.reason.wrapper.worktree = a ação foi recusada porque partiu de uma git worktree

journal.cli.setup.clean.refusal.incompatible = --clean-uninstall não pode ser combinado com { $flags }

journal.cli.setup.clean.refusal.jsonl = A saída JSONL não é aceita com --clean-uninstall nesta versão.

journal.cli.setup.clean.refused = desinstalação limpa recusada: { $reason }

journal.cli.setup.clean.step.running = [etapa { $step }/{ $total }] executando a desinstalação de { $name }...

journal.cli.setup.error.home.dir = a configuração inicial não conseguiu determinar seu diretório pessoal

journal.cli.setup.error.refused.before.mutation = solstone journal setup: recusado antes de qualquer alteração: { $error }

journal.cli.setup.error.sign.in.windows.only = solstone journal setup: --initial-start-at-sign-in só está disponível no Windows

journal.cli.setup.host.journal.binding.changed = o vínculo do diário mudou

journal.cli.setup.host.packaged.speech.unavailable = comprovação de fala empacotada indisponível

journal.cli.setup.identity.adopted.no.marker = o registro adotado não tem marcador de adoção

journal.cli.setup.identity.changed.retry = a instalação mudou enquanto a pasta do diário era trocada; tente novamente

journal.cli.setup.identity.executable.unavailable = o executável atual está indisponível

journal.cli.setup.identity.finish.recovery.first = conclua a configuração inicial ou a recuperação antes de trocar a pasta do diário

journal.cli.setup.identity.finish.setup.first = conclua a configuração do diário antes de trocar a pasta dele

journal.cli.setup.identity.foreign.artifacts = os artefatos existentes de script de encapsulamento ou de serviço estão vinculados a outra instalação

journal.cli.setup.identity.generation.decimal = a geração não é um decimal canônico

journal.cli.setup.identity.generation.nonzero = a geração precisa ser diferente de zero

journal.cli.setup.identity.generation.overflow = estouro de geração

journal.cli.setup.identity.generation.range = a geração está fora do intervalo

journal.cli.setup.identity.guard.duplicate = { $field } duplicado na proteção de identidade

journal.cli.setup.identity.guard.incomplete = a proteção do artefato não é uma identidade correspondente completa

journal.cli.setup.identity.guard.invalid = { $field } inválido na proteção de identidade

journal.cli.setup.identity.guard.mismatch = a proteção do artefato não corresponde à identidade

journal.cli.setup.identity.guard.missing = os campos da proteção de identidade estão incompletos

journal.cli.setup.identity.guard.root.mismatch = a proteção do artefato não corresponde à raiz admitida

journal.cli.setup.identity.guarded.no.record = os artefatos existentes de script de encapsulamento ou de serviço têm proteção, mas não há um registro de instalação correspondente no armazenamento de identidades

journal.cli.setup.identity.home.unset = a variável HOME não está definida

journal.cli.setup.identity.io.create.home = criar o diretório pessoal da configuração: { $error }

journal.cli.setup.identity.legacy.manifest.invalid = os indícios do manifesto legado estão malformados ou ilegíveis

journal.cli.setup.identity.legacy.needs.manifest = os artefatos legados precisam de um manifesto schema-v1 válido e sem provedor

journal.cli.setup.identity.namespace.mismatch = o registro de namespace não corresponde ao namespace raiz dele

journal.cli.setup.identity.no.bootstrap.evidence = os artefatos existentes não têm indícios válidos de inicialização

journal.cli.setup.identity.not.found = a identidade de instalação não existe

journal.cli.setup.identity.owner.root.changed = a raiz de admissão do usuário mudou durante a trava

journal.cli.setup.identity.path.outside = o PATH resolve para fora da instalação V2

journal.cli.setup.identity.prepared.uninstall = uma identidade preparada não pode ser desinstalada

journal.cli.setup.identity.provider.app.dir = a base do provedor de instalação não tem diretório de aplicação

journal.cli.setup.identity.provider.parent = a base do provedor de instalação não tem diretório pai

journal.cli.setup.identity.record.stage.malformed = etapa intermediária de registro malformada

journal.cli.setup.identity.record.stage.stale = a etapa intermediária de registro desatualizada não corresponde ao nome dela

journal.cli.setup.identity.root.unavailable = a raiz da instalação está indisponível

journal.cli.setup.identity.tombstoned.no.marker = o registro marcado como removido (tombstone) não tem marcador de adoção

journal.cli.setup.identity.uncertain.artifacts = o vínculo do artefato está malformado ou ambíguo

journal.cli.setup.identity.windows.path.odd = o caminho do Windows tem um número ímpar de bytes

journal.cli.setup.identity.windows.platform.mismatch = a plataforma do usuário não corresponde a este build do Windows

journal.cli.setup.identity.wrapper.journal.unsafe = o caminho efetivo do diário não pode ser representado com segurança nos scripts de encapsulamento gerenciados

journal.cli.setup.narrate.artifacts.header = artefatos:

journal.cli.setup.narrate.artifacts.none = { $indent }nenhum

journal.cli.setup.narrate.close.finish.unix = conclua a configuração: solstone journal open /init

journal.cli.setup.narrate.close.finish.url = conclua a configuração: { $url }/init

journal.cli.setup.narrate.close.open.unix = abra seu diário: solstone journal open

journal.cli.setup.narrate.close.open.url = abra seu diário: { $url }

journal.cli.setup.narrate.close.skip.service.unix = quando seu diário estiver em execução, abra-o com: solstone journal open

journal.cli.setup.narrate.close.skip.service.url = quando seu diário estiver em execução, abra-o em { $url }

journal.cli.setup.narrate.complete.counts = { $skipped } de { $total } etapas já feitas; executadas: { $ran }

journal.cli.setup.narrate.complete.installed = o solstone está instalado.

journal.cli.setup.narrate.complete.set.up = o solstone está configurado.

journal.cli.setup.narrate.model.recovery.direct = a instalação do modelo não terminou. execute { $journal } install-models --variant { $variant } e depois { $journal } setup.

journal.cli.setup.narrate.model.recovery.installer = a instalação do modelo não terminou. execute { $journal } install-models --variant { $variant }.

journal.cli.setup.narrate.prior.clean.force = solstone journal setup rodou sem falhas pela última vez em { $completed_at }; executando todas as etapas novamente (--force).

journal.cli.setup.narrate.prior.clean.verify = solstone journal setup rodou sem falhas pela última vez em { $completed_at }; verificando o estado atual.

journal.cli.setup.narrate.prior.force.hint = Use --force para executar todas as etapas novamente, sem condições.

journal.cli.setup.narrate.prior.incomplete.header = solstone journal setup, na última execução em { $started_at }, deixou estas etapas incompletas:

journal.cli.setup.narrate.prior.incomplete.hint = Executar de novo vai verificar o estado e refazer as etapas incompletas.

journal.cli.setup.narrate.prior.incomplete.item = { $indent }- { $name } (falhou)

journal.cli.setup.narrate.sol.keeps.journal = o solstone neste Mac já cuida deste diário, por isso a configuração inicial não instalou um iniciador em segundo plano.{ $line_break }Execute solstone journal doctor se algo parecer errado.

journal.cli.setup.narrate.step.failed = solstone journal setup: { $name } falhou: { $message }

journal.cli.setup.narrate.step.running = [etapa { $index }/{ $total }] executando { $name }...

journal.cli.setup.narrate.step.running.command = [etapa { $index }/{ $total }] executando { $name }: { $command }

journal.cli.setup.narrate.step.skipped = [etapa { $index }/{ $total }] { $name } foi pulada: { $reason }

journal.cli.setup.parser.cwd = não foi possível determinar o diretório atual: { $error }

journal.cli.setup.parser.path.empty = { $journal_flag } não pode estar vazia

journal.cli.setup.parser.path.encoding = não foi possível resolver { $journal_flag }: o caminho não está em { $encoding }

journal.cli.setup.parser.path.resolve = não foi possível resolver { $journal_flag }: { $error }

journal.cli.setup.parser.port = { $port_flag } precisa estar em { $range } (recebido: { $value })

journal.cli.setup.parser.sign.in.encoding = argumento { $sign_in_flag }: era esperado { $on_value } ou { $off_value }

journal.cli.setup.parser.sign.in.invalid = argumento { $sign_in_flag }: escolha inválida: { $value } (escolha entre { $choices })

journal.cli.setup.parser.sign.in.repeated = argumento { $sign_in_flag }: não pode ser repetido

journal.cli.setup.parser.timeout = argumento { $timeout_flag }: valor inteiro inválido

journal.cli.setup.parser.unknown = argumentos não reconhecidos

journal.cli.setup.parser.variant = argumento { $variant_flag }: escolha inválida: { $value } (escolha entre { $choices })

journal.cli.setup.path.added = path: ~/.local/bin adicionado ao PATH do shell

journal.cli.setup.path.added.restart = path: ~/.local/bin adicionado ao PATH do shell — reinicie o shell ou execute 'exec $SHELL -l' para aplicar

journal.cli.setup.path.already = path: ~/.local/bin já está no PATH

journal.cli.setup.path.manual = path: não foi possível adicionar ~/.local/bin ao PATH automaticamente — adicione esta linha manualmente ao rc do seu shell: export PATH="$HOME/.local/bin:$PATH"

journal.cli.setup.path.windows = Os pacotes do Windows expõem o solstone diretamente; nenhum script de encapsulamento POSIX de PATH foi instalado.

journal.cli.setup.plan.brain = definiria a faixa do provedor local, se este computador pudesse rodar o modelo local, e faria a inicialização dela se nada impedisse

journal.cli.setup.plan.doctor = executaria: { $binary } journal doctor --readiness

journal.cli.setup.plan.heading.dry.run = simulação da configuração inicial:

journal.cli.setup.plan.heading.explain = plano da configuração inicial:

journal.cli.setup.plan.identity.admission = admissão da identidade: seria executada antes das etapas de configuração que fazem alterações

journal.cli.setup.plan.install.models = executaria: { $binary } journal install-models --variant { $variant }

journal.cli.setup.plan.journal = { $indent }diário: { $path } ({ $source })

journal.cli.setup.plan.mode = { $indent }modo: { $mode }

journal.cli.setup.plan.model.download.default = { $indent }download do modelo: sem limite de tempo na configuração inicial (padrão)

journal.cli.setup.plan.port = { $indent }porta: { $value } ({ $source })

journal.cli.setup.plan.service = instalaria e iniciaria o serviço do diário

journal.cli.setup.plan.skills.journal = executaria: { $binary } skills install --project { $journal } --agent all

journal.cli.setup.plan.skills.user = executaria: { $binary } skills install --agent all

journal.cli.setup.plan.source.checkout.false = { $indent }árvore de trabalho do código-fonte: False

journal.cli.setup.plan.source.checkout.true = { $indent }árvore de trabalho do código-fonte: True

journal.cli.setup.plan.step.header = [etapa { $index }/{ $total }] { $name }

journal.cli.setup.plan.step.timeout = { $indent }step_timeout_seconds: { $value } ({ $source })

journal.cli.setup.plan.variant = { $indent }variante: { $value } ({ $source })

journal.cli.setup.plan.wrapper.unix = provisionaria, no próprio processo, os scripts de encapsulamento gerenciados de solstone e journal

journal.cli.setup.plan.wrapper.windows = pularia o provisionamento do script de encapsulamento POSIX; o pacote do Windows expõe os comandos diretamente

journal.cli.setup.plan.write.config = gravaria: { $path }

journal.cli.setup.prompt.existing.journal = { $path } já contém dados do diário; prosseguir? [y/N]:

journal.cli.setup.prompt.proceed = prosseguir? [y/N]:

journal.cli.setup.retarget.config.unreadable = não foi possível ler as configurações salvas do diário: { $error }

journal.cli.setup.retarget.rollback.failed = a configuração inicial falhou e não foi possível restaurar o vínculo anterior salvo do diário: { $error }

journal.cli.setup.service.restart.exited = a reinicialização do serviço saiu com o código { $code }

journal.cli.setup.warning.launcher.ownership = aviso: não foi possível examinar a quem pertence o iniciador do solstone: { $error }

journal.cli.setup.warning.manifest = aviso: não foi possível gravar o manifesto da configuração inicial: { $error }

journal.cli.setup.warning.package.receipt = solstone journal setup: aviso: o comprovante de instalação do pacote não foi gravado: { $error }

journal.cli.setup.wrapper.retired.note = as ferramentas de linha de comando da versão anterior foram removidas; os backups delas estão em ~/.local/share/solstone/setup-backups

journal.cli.setup.wrapper.skip.path = os arquivos de login do shell não foram alterados porque --skip-path foi selecionado

journal.cli.speakers.backfill.error.flags.mismatch = as opções imutáveis do processamento do que ficou para trás não correspondem na operação { $operation_id }: esperado commit={ $expected_commit } reattribute={ $expected_reattribute } accumulation={ $expected_accumulation }, recebido commit={ $got_commit } reattribute={ $got_reattribute } accumulation={ $got_accumulation }

journal.cli.speakers.backfill.error.invalid.flags = opções inválidas para processar o que ficou para trás: { $detail }

journal.cli.speakers.backfill.error.journal.root = falha na admissão da raiz do diário: { $error }

journal.cli.speakers.backfill.error.ledger = falha na operação do registro: { $error }

journal.cli.speakers.backfill.error.lock = falha no bloqueio de execução do processamento do que ficou para trás: { $error }

journal.cli.speakers.backfill.error.not.found = operação de processamento do que ficou para trás não encontrada: { $id }

journal.cli.speakers.backfill.error.scan = falha na análise do que ficou para trás: { $error }

journal.cli.speakers.owner.voice.error.identity.invalid = a identidade configurada do titular não foi admitida

journal.cli.speakers.owner.voice.error.no.candidate = Nenhuma voz candidata disponível

journal.cli.speakers.owner.voice.error.no.saved.voice = Nenhuma voz do titular está salva

journal.cli.speakers.owner.voice.error.stale.candidate = A versão do candidato não confere ou a geração está desatualizada

journal.cli.speakers.pool.error.centroid.width = a largura dos centroides do grupo de possíveis falantes não confere

journal.cli.speakers.pool.error.lock = falha no bloqueio do grupo de possíveis falantes: { $error }

journal.cli.speakers.pool.error.read = falha na leitura do grupo de possíveis falantes: { $error }

journal.cli.speakers.pool.error.write = falha na gravação do grupo de possíveis falantes: { $error }

journal.cli.speakers.pool.refusal.days.unreadable = atualização da lista de vozes recusada: não foi possível listar os dias do diário

journal.cli.speakers.pool.refusal.format.unsupported = atualização da lista de vozes recusada: a lista de vozes está em um formato ao qual esta versão não consegue adicionar

journal.cli.speakers.pool.refusal.lock.timeout = atualização da lista de vozes recusada: o tempo de espera pelo bloqueio da lista de vozes se esgotou

journal.cli.speakers.pool.refusal.lock.timeout.kept = atualização da lista de vozes recusada: o tempo de espera pelo bloqueio da lista de vozes se esgotou; o que foi adicionado foi mantido

journal.cli.speakers.pool.refusal.pool.unreadable = atualização da lista de vozes recusada: não foi possível ler a lista de vozes

journal.cli.speakers.pool.refusal.pool.write.failed = atualização da lista de vozes recusada: não foi possível gravar a lista de vozes

journal.cli.speakers.pool.refusal.pool.write.failed.kept = atualização da lista de vozes recusada: não foi possível gravar a lista de vozes; o que foi adicionado foi mantido

journal.cli.speakers.pool.refusal.progress.invalid = atualização da lista de vozes recusada: o arquivo de progresso da atualização é inválido; remover awareness/speaker_candidates_backfill.json do seu diário reinicia a atualização com segurança

journal.cli.speakers.pool.refusal.progress.unreadable = atualização da lista de vozes recusada: não foi possível ler o arquivo de progresso da atualização; verifique se a pasta awareness do seu diário pode ser lida

journal.cli.speakers.pool.refusal.progress.write.failed = atualização da lista de vozes recusada: não foi possível gravar o arquivo de progresso da atualização

journal.cli.speakers.pool.refusal.progress.write.failed.kept = atualização da lista de vozes recusada: não foi possível gravar o arquivo de progresso da atualização; o que foi adicionado foi mantido

journal.cli.think.activity.blocked = atividade bloqueada

journal.cli.think.activity.body.data = esta atividade vem de um treino do { $provider }, que são dados do corpo; nada mais é executado sobre ela.

journal.cli.think.activity.day.missing = o arquivo do dia da atividade está faltando: { $path }

journal.cli.think.activity.fingerprint.failed = não foi possível calcular a impressão digital das entradas da atividade

journal.cli.think.activity.malformed = a declaração da faceta está malformada. corrija-a e tente novamente com { $reactivate_flag }.

journal.cli.think.activity.missing = a faceta de destino está faltando. depois de restaurar a declaração dela, tente novamente com { $reactivate_flag }; caso contrário, reclassifique o segmento de origem.

journal.cli.think.activity.muted.blocked = a faceta de destino está em pausa. reative-a e tente novamente a atividade bloqueada com { $reactivate_flag }.

journal.cli.think.activity.muted.retry = a faceta de destino está em pausa. reative-a para retomar o processamento das atividades não concluídas.

journal.cli.think.activity.owner.field.held = a saída da atividade está retida pelo titular

journal.cli.think.activity.pending = nova tentativa da atividade pendente

journal.cli.think.activity.read.blocked = não foi possível ler a declaração da faceta. depois de restaurar o acesso, tente novamente a atividade bloqueada com { $reactivate_flag }.

journal.cli.think.activity.read.retry = não foi possível ler a declaração da faceta. a atividade não concluída será tentada novamente automaticamente.

journal.cli.think.activity.record.missing = não existe registro de atividade para esta classificação. depois de corrigir a declaração, reprocesse o segmento de origem.

journal.cli.think.activity.repair.required = precisa de reparo

journal.cli.think.activity.replaced = a faceta de destino foi substituída. reclassifique o segmento de origem; um resultado antigo não pode ser aplicado à substituta.

journal.cli.think.activity.retry.identity = a identidade do trabalho da atividade não corresponde

journal.cli.think.activity.retry.kind = não é um trabalho de atividade

journal.cli.think.activity.retry.muted = a faceta da atividade está em pausa

journal.cli.think.activity.routing = corrija a declaração e depois reprocesse este segmento de origem.

journal.cli.think.activity.row.missing = a linha da atividade está faltando: { $path }

journal.cli.think.activity.settled = { $facet }/{ $activity } encerrada: esta atividade vem de um treino do { $provider }, que são dados do corpo; nada mais é executado sobre ela.

journal.cli.think.activity.state = estado da atividade não salvo: { $error }

journal.cli.think.activity.state.segment = { $segment }: estado da atividade não salvo: { $error }

journal.cli.think.activity.work.malformed = trabalho de atividade malformado: { $path }

journal.cli.think.activity.work.pending = trabalho de atividade pendente: { $failures }

journal.cli.think.activity.work.running = a entrada de atividade anterior ainda está em execução

journal.cli.think.activity.work.unreadable = não foi possível ler o trabalho de atividade { $path }: { $error }

journal.cli.think.activity.work.version = versão do trabalho de atividade não aceita

journal.cli.think.argument.integer = argumento { $option }: valor inteiro inválido

journal.cli.think.argument.unknown = argumentos não reconhecidos: { $argument }

journal.cli.think.argument.value = argumento { $option }: era esperado um argumento

journal.cli.think.cancelled = pensamento cancelado

journal.cli.think.daily.blockers.more = { $names }, +{ $count } a mais

journal.cli.think.daily.incomplete = { $units ->
    [one] { $blockers ->
        [one] { $phase } ({ $units } trabalho diário em estado não final; resta { $blockers } bloqueio de segmento{ $details })
        [many] { $phase } ({ $units } trabalho diário em estado não final; restam { $blockers } de bloqueios de segmento{ $details })
       *[other] { $phase } ({ $units } trabalho diário em estado não final; restam { $blockers } bloqueios de segmento{ $details })
    }
    [many] { $blockers ->
        [one] { $phase } ({ $units } de trabalhos diários em estado não final; resta { $blockers } bloqueio de segmento{ $details })
        [many] { $phase } ({ $units } de trabalhos diários em estado não final; restam { $blockers } de bloqueios de segmento{ $details })
       *[other] { $phase } ({ $units } de trabalhos diários em estado não final; restam { $blockers } bloqueios de segmento{ $details })
    }
   *[other] { $blockers ->
        [one] { $phase } ({ $units } trabalhos diários em estado não final; resta { $blockers } bloqueio de segmento{ $details })
        [many] { $phase } ({ $units } trabalhos diários em estado não final; restam { $blockers } de bloqueios de segmento{ $details })
       *[other] { $phase } ({ $units } trabalhos diários em estado não final; restam { $blockers } bloqueios de segmento{ $details })
    }
}

journal.cli.think.daily.incomplete.record = { $phase } ({ $units } trabalho(s) diário(s) em estado não final; { $blockers } bloqueio(s) de segmento restante(s){ $details })

journal.cli.think.daily.inputs.changed = a entrada bruta mudou durante o processamento do dia inteiro

journal.cli.think.daily.location.packet = a reutilização da localização diária não tem um pacote armazenado

journal.cli.think.daily.location.read = não foi possível ler a localização diária

journal.cli.think.daily.snapshot.changed = os indícios diários mudaram antes da preparação

journal.cli.think.daily.snapshot.changed.after = os indícios ou o contrato diários mudaram durante a preparação

journal.cli.think.daily.snapshot.freeze = preparação da entrada diária: { $error }

journal.cli.think.daily.snapshot.parent = a raiz das tarefas de processamento não tem diretório pai

journal.cli.think.daily.snapshot.removed = a tarefa de processamento diária foi removida durante a preparação

journal.cli.think.error = { $command }: { $message }

journal.cli.think.error.with.log = { $primary }; { $log }

journal.cli.think.health.day.invalid = dia inválido { $day }; era esperado { $date_format }

journal.cli.think.health.directory = não foi possível ler o diretório { $path }: { $detail }

journal.cli.think.health.marker = erro no marcador de estado do sistema: { $detail }

journal.cli.think.health.marker.atomic = falha ao publicar o marcador de estado do sistema: { $error }

journal.cli.think.health.marker.fingerprint = falha ao ler a impressão digital do marcador de estado do sistema: { $detail }

journal.cli.think.health.marker.io = falha de E/S no marcador de estado do sistema em { $path }: { $error }

journal.cli.think.health.marker.lock = falha no bloqueio do marcador de estado do sistema: { $error }

journal.cli.think.health.marker.malformed = o marcador de estado do sistema está malformado: { $path }

journal.cli.think.health.marker.stream = o marcador de estado do sistema do fluxo está malformado

journal.cli.think.health.metadata = não foi possível ler os metadados do arquivo { $path }: { $detail }

journal.cli.think.health.progress.unreadable = o progresso dos segmentos contém registros ilegíveis

journal.cli.think.health.read = erro de E/S do diário: { $detail }

journal.cli.think.health.source = erro na fonte do registro de estado do sistema: { $detail }

journal.cli.think.help = usage: { $syntax }

journal.cli.think.host.sense.missing = o executor Sense hospedado está indisponível

journal.cli.think.intent.gone = a solicitação destrutiva não está mais aguardando

journal.cli.think.log.activity.join = { $command }: { $day }/{ $segment }, que chegou atrasado, entrou na atividade aberta dele

journal.cli.think.log.activity.no.advance = { $command }: { $day }/{ $segment } não avança o estado de atividade ao vivo

journal.cli.think.log.activity.replay = { $command }: { $day }/{ $segment }, que chegou atrasado, é refeito junto com o dia do fluxo dele

journal.cli.think.log.activity.turn = avançando o estado de atividade de { $stream } sem aguardar a vez dele: { $error }

journal.cli.think.log.budget = o resultado do pensamento excede o limite de tamanho dos registros do log operacional

journal.cli.think.log.cadence.read = Falha ao carregar o estado do ciclo: { $error }

journal.cli.think.log.cadence.set.aside = Falha ao carregar o estado do ciclo: artefato corrompido separado

journal.cli.think.log.daily.search = não foi possível examinar o trabalho de busca antes do pensamento diário: { $error }

journal.cli.think.log.day.format = o dia precisa ser { $date_format }

journal.cli.think.log.day.local = dia local inválido

journal.cli.think.log.display.metadata = não foi possível salvar os metadados de exibição de { $path }: { $error }

journal.cli.think.log.failed = falha no registro de execução do pensamento { $path }: { $detail }

journal.cli.think.log.failure.lock = o bloqueio de falha do registro de execução do pensamento está envenenado

journal.cli.think.log.held.release = não foi possível liberar { $name } retido para { $segment }: { $error }

journal.cli.think.log.lock = o bloqueio do registro de execução do pensamento está envenenado

journal.cli.think.log.name.answers = respostas sobre nomes: { $answers } alteradas, { $judged } atividades avaliadas novamente, { $changed } alteradas, { $waiting } aguardando

journal.cli.think.log.provider = { $left ->
    [one] o provedor de pensamento está indisponível; { $left } segmento aguarda a próxima execução
    [many] o provedor de pensamento está indisponível; { $left } de segmentos aguardam a próxima execução
   *[other] o provedor de pensamento está indisponível; { $left } segmentos aguardam a próxima execução
}

journal.cli.think.log.provider.record = o provedor de pensamento está indisponível; { $left } segmentos aguardam a próxima execução

journal.cli.think.log.reconciliation = falha na reconciliação das novas tentativas: { $error }

journal.cli.think.log.segment.turn = pensando em { $day }/{ $segment } sem aguardar a vez dele: { $error }

journal.cli.think.log.work.discovery = descoberta de trabalho: a passagem levou { $elapsed } ms em { $inspected } de { $days } dias; tarefas classificadas para a fila: { $handed }

journal.cli.think.markdown.entities = Entidades do Sense

journal.cli.think.markdown.entity = { $kind } — { $name } (role={ $role }, source={ $source }) — { $context }

journal.cli.think.markdown.object.both = { $frames ->
    [one] { $photos ->
        [one] { $class }: em { $frames } quadro e { $photos } foto
        [many] { $class }: em { $frames } quadro e { $photos } de fotos
       *[other] { $class }: em { $frames } quadro e { $photos } fotos
    }
    [many] { $photos ->
        [one] { $class }: em { $frames } de quadros e { $photos } foto
        [many] { $class }: em { $frames } de quadros e { $photos } de fotos
       *[other] { $class }: em { $frames } de quadros e { $photos } fotos
    }
   *[other] { $photos ->
        [one] { $class }: em { $frames } quadros e { $photos } foto
        [many] { $class }: em { $frames } quadros e { $photos } de fotos
       *[other] { $class }: em { $frames } quadros e { $photos } fotos
    }
}

journal.cli.think.markdown.object.both.maximum = { $frames ->
    [one] { $photos ->
        [one] { $class }: em { $frames } quadro e { $photos } foto, até { $most } de uma vez
        [many] { $class }: em { $frames } quadro e { $photos } de fotos, até { $most } de uma vez
       *[other] { $class }: em { $frames } quadro e { $photos } fotos, até { $most } de uma vez
    }
    [many] { $photos ->
        [one] { $class }: em { $frames } de quadros e { $photos } foto, até { $most } de uma vez
        [many] { $class }: em { $frames } de quadros e { $photos } de fotos, até { $most } de uma vez
       *[other] { $class }: em { $frames } de quadros e { $photos } fotos, até { $most } de uma vez
    }
   *[other] { $photos ->
        [one] { $class }: em { $frames } quadros e { $photos } foto, até { $most } de uma vez
        [many] { $class }: em { $frames } quadros e { $photos } de fotos, até { $most } de uma vez
       *[other] { $class }: em { $frames } quadros e { $photos } fotos, até { $most } de uma vez
    }
}

journal.cli.think.markdown.object.frames = { $frames ->
    [one] { $class }: em { $frames } quadro
    [many] { $class }: em { $frames } de quadros
   *[other] { $class }: em { $frames } quadros
}

journal.cli.think.markdown.object.frames.maximum = { $frames ->
    [one] { $class }: em { $frames } quadro, até { $most } de uma vez
    [many] { $class }: em { $frames } de quadros, até { $most } de uma vez
   *[other] { $class }: em { $frames } quadros, até { $most } de uma vez
}

journal.cli.think.markdown.object.photos = { $photos ->
    [one] { $class }: em { $photos } foto
    [many] { $class }: em { $photos } de fotos
   *[other] { $class }: em { $photos } fotos
}

journal.cli.think.markdown.object.photos.maximum = { $photos ->
    [one] { $class }: em { $photos } foto, até { $most } de uma vez
    [many] { $class }: em { $photos } de fotos, até { $most } de uma vez
   *[other] { $class }: em { $photos } fotos, até { $most } de uma vez
}

journal.cli.think.markdown.objects = Objetos

journal.cli.think.markdown.partial.counts = Ficou de fora: { $details }

journal.cli.think.markdown.partial.input = Ficou de fora: parte da entrada não coube. Este resultado foi escrito a partir de uma parte da entrada.

journal.cli.think.markdown.partial.story = Esta história, e qualquer coisa salva com ela, foi escrita a partir de uma parte da atividade, não dela toda.

journal.cli.think.markdown.quotes = Citações

journal.cli.think.markdown.sense.entities = ### Entidades

journal.cli.think.markdown.sense.facets = ### Facetas

journal.cli.think.markdown.sense.record = ## Sense: { $kind }

journal.cli.think.markdown.sense.speakers = **Falantes:** { $names }

journal.cli.think.markdown.speaker = Falante { $number }

journal.cli.think.markdown.terminal.clock = { $clock } · terminal

journal.cli.think.markdown.terminal.notice = texto exibido no seu terminal. isto informa o que estava visível, não o que você leu, digitou ou fez. o mascaramento de senhas e outros segredos é feito na medida do possível; o que você deixa de fora das descrições de tela não é removido deste texto.

journal.cli.think.markdown.topics = Tópicos

journal.cli.think.outcome.completed = { $command }: concluídos: { $count }

journal.cli.think.outcome.failed = { $command }: com falha: { $count }

journal.cli.think.phase.daily.prerequisites = o trabalho diário está aguardando os pré-requisitos de segmento

journal.cli.think.phase.exit = código de saída { $code }

journal.cli.think.phase.segment.prerequisites = os pré-requisitos do segmento mudaram

journal.cli.think.plan.activity.count = segmentos: { $segments }

journal.cli.think.plan.activity.empty = Nenhum agente corresponde ao tipo de atividade '{ $kind }'

journal.cli.think.plan.activity.heading = { $operation ->
    [refresh] Dia { $day } { $activity_flag } { $activity } { $facet_flag } { $facet } (atualização)
   *[ordinary] Dia { $day } { $activity_flag } { $activity } { $facet_flag } { $facet }
}

journal.cli.think.plan.activity.missing = Atividade não encontrada: { $activity } na faceta '{ $facet }' em { $day }

journal.cli.think.plan.activity.type = tipo:     { $kind }

journal.cli.think.plan.cadence = Dia { $day } — agentes do ciclo

journal.cli.think.plan.cadence.fire = { $segments ->
    [one] { $activities ->
        [one] roda  { $name } — janela: { $segments } segmento, { $activities } atividade
        [many] roda  { $name } — janela: { $segments } segmento, { $activities } de atividades
       *[other] roda  { $name } — janela: { $segments } segmento, { $activities } atividades
    }
    [many] { $activities ->
        [one] roda  { $name } — janela: { $segments } de segmentos, { $activities } atividade
        [many] roda  { $name } — janela: { $segments } de segmentos, { $activities } de atividades
       *[other] roda  { $name } — janela: { $segments } de segmentos, { $activities } atividades
    }
   *[other] { $activities ->
        [one] roda  { $name } — janela: { $segments } segmentos, { $activities } atividade
        [many] roda  { $name } — janela: { $segments } segmentos, { $activities } de atividades
       *[other] roda  { $name } — janela: { $segments } segmentos, { $activities } atividades
    }
}

journal.cli.think.plan.cadence.fire.record = roda  { $name } — janela: { $segments } segmento(s), { $activities } atividade(s)

journal.cli.think.plan.cadence.idle = nada  { $name } — nenhum trabalho novo desde a última execução do ciclo

journal.cli.think.plan.cadence.skip = pula  { $name } — o intervalo ainda não passou ({ $seconds } s < { $minutes } min)

journal.cli.think.plan.day = Dia { $day }

journal.cli.think.plan.day.refresh = Dia { $day } (atualização)

journal.cli.think.plan.day.segment = Dia { $day } segmento { $segment }

journal.cli.think.plan.day.segment.refresh = Dia { $day } segmento { $segment } (atualização)

journal.cli.think.plan.empty.cadence = Nenhum prompt para a programação: { $cadence }

journal.cli.think.plan.empty.weekly = Nenhum prompt para a programação: { $weekly }

journal.cli.think.plan.flush = Dia { $day } { $flush_flag } segmento { $segment }

journal.cli.think.plan.flush.empty = Nenhum agente elegível para o fechamento do segmento

journal.cli.think.plan.flush.talent = { $kind ->
    [generate] gen  { $name }
   *[agent] agent  { $name }
}

journal.cli.think.plan.idle = segmentos inativos: gravar somente stubs (a menos que se use { $refresh_flag })

journal.cli.think.plan.orchestrator = Orquestrador do Sense (linear):

journal.cli.think.plan.post.indexer = Pós-fase: { $command }

journal.cli.think.plan.post.stats = Pós-fase: { $command }

journal.cli.think.plan.pre = Pré-fase:  { $command } { $day } { $jobs_flag } { $jobs }

journal.cli.think.plan.priority = Prioridade { $priority }:

journal.cli.think.plan.reprocess = { $count ->
    [one] Dia { $day } — reprocessar { $count } segmento
    [many] Dia { $day } — reprocessar { $count } de segmentos
   *[other] Dia { $day } — reprocessar { $count } segmentos
}

journal.cli.think.plan.reprocess.record = Dia { $day } — reprocessar { $count } segmentos

journal.cli.think.plan.schedule.empty = Nenhum prompt para a programação: { $schedule }

journal.cli.think.plan.segment.row = [{ $index }/{ $total }] { $segment } ({ $start }-{ $end }) stream={ $stream }

journal.cli.think.plan.skip = pula { $name } — sem atividade: { $facets }

journal.cli.think.plan.state = máquina de estados de atividade: atualiza a cada segmento

journal.cli.think.plan.step.entities = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (existe) — sempre para segmentos que não estejam inativos
    [new] { $step }. { $name } ({ $kind }/{ $format }) (novo) — sempre para segmentos que não estejam inativos
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — sempre para segmentos que não estejam inativos
}

journal.cli.think.plan.step.possible = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (existe) — se for uma transcrição de fala (nunca bloqueia o segmento)
    [new] { $step }. { $name } ({ $kind }/{ $format }) (novo) — se for uma transcrição de fala (nunca bloqueia o segmento)
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — se for uma transcrição de fala (nunca bloqueia o segmento)
}

journal.cli.think.plan.step.screen = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (existe) — se { $recommend_screen_record }
    [new] { $step }. { $name } ({ $kind }/{ $format }) (novo) — se { $recommend_screen_record }
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — se { $recommend_screen_record }
}

journal.cli.think.plan.step.sense = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (existe) — obrigatório
    [new] { $step }. { $name } ({ $kind }/{ $format }) (novo) — obrigatório
   *[plain] { $step }. { $name } ({ $kind }/{ $format }) — obrigatório
}

journal.cli.think.plan.step.speaker.voices = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (existe), se houver representações vetoriais de áudio
    [new] { $step }. { $name } ({ $kind }/{ $format }) (novo), se houver representações vetoriais de áudio
   *[plain] { $step }. { $name } ({ $kind }/{ $format }), se houver representações vetoriais de áudio
}

journal.cli.think.plan.table.facet = { $row ->
    [generator_existing] gen  { $name }/{ $facet } (existe)
    [generator_new] gen  { $name }/{ $facet } (novo)
    [generator_plain] gen  { $name }/{ $facet }
    [agent_existing] agent  { $name }/{ $facet } (existe)
    [agent_new] agent  { $name }/{ $facet } (novo)
   *[agent_plain] agent  { $name }/{ $facet }
}

journal.cli.think.plan.table.talent = { $row ->
    [generator_existing] gen  { $name } (existe)
    [generator_new] gen  { $name } (novo)
    [generator_plain] gen  { $name }
    [agent_existing] agent  { $name } (existe)
    [agent_new] agent  { $name } (novo)
   *[agent_plain] agent  { $name }
}

journal.cli.think.plan.total = { $total ->
    [one] Total: { $total } agente
    [many] Total: { $total } de agentes
   *[other] Total: { $total } agentes
}

journal.cli.think.plan.total.record = Total: { $total } agentes

journal.cli.think.plan.weekly = Dia { $day } — agentes semanais

journal.cli.think.preflight.disk = O disco do seu diário ficou sem espaço ({ $detail }). Reparo: libere espaço nesse disco e inicie seu diário novamente.

journal.cli.think.preflight.held = { $reason }: { $role_key }{ $role } { $pid_key }{ $pid } { $time_key }{ $started } { $generation_key }{ $generation } { $age_key }{ $age }; use o caminho supervisionado ou encerre esse processo de forma limpa

journal.cli.think.preflight.held.unavailable = { $reason }: { $owner }; use o caminho supervisionado ou encerre o processo atual de forma limpa

journal.cli.think.priority.environment = prioridade de trabalho inválida: { $error }

journal.cli.think.priority.syntax = prioridade de trabalho inválida; era esperada uma faixa de 1 a 6 e um horário de origem

journal.cli.think.repair.segment.missing = o segmento de reparo está faltando

journal.cli.think.reprocess.record = não foi possível registrar o resultado do reprocessamento: { $error }

journal.cli.think.retry.activity.changed = a permissão de nova tentativa da atividade mudou

journal.cli.think.retry.activity.released = a atividade não está mais em espera

journal.cli.think.retry.daily.changed = a permissão de nova tentativa diária mudou

journal.cli.think.retry.daily.missing = a permissão diária está faltando

journal.cli.think.retry.daily.released = o trabalho diário não está mais retido

journal.cli.think.retry.daily.terminal.missing = o registro final do trabalho diário está faltando

journal.cli.think.retry.daily.unresolved = a nova tentativa diária ainda não foi resolvida

journal.cli.think.retry.daily.unused = o processo de escrita diário não consumiu a permissão de nova tentativa

journal.cli.think.retry.day.mismatch = o dia da nova tentativa não corresponde

journal.cli.think.retry.evidence.missing = os indícios para a nova tentativa estão faltando

journal.cli.think.retry.permission.changed = a permissão de nova tentativa mudou

journal.cli.think.retry.raw.coordinate.invalid = coordenada nativa de nova tentativa inválida

journal.cli.think.retry.raw.coordinate.utf8 = coordenada de nova tentativa que não está em UTF8

journal.cli.think.retry.raw.fingerprint.invalid = a impressão digital da entrada da falha nativa está malformada

journal.cli.think.retry.raw.handler.missing = a falha nativa não tem manipulador

journal.cli.think.retry.raw.header.incomplete = o cabeçalho do processamento nativo está incompleto

journal.cli.think.retry.raw.header.kind = o cabeçalho do processamento nativo não é um objeto

journal.cli.think.retry.raw.kind = não é uma análise nativa

journal.cli.think.retry.raw.parent.missing = a saída nativa não tem pai

journal.cli.think.retry.raw.permission.unused = o processo de escrita nativo não consumiu a permissão de nova tentativa

journal.cli.think.retry.raw.receipt.changed = os indícios finais nativos mudaram

journal.cli.think.retry.raw.receipt.missing = os indícios finais nativos estão faltando

journal.cli.think.retry.raw.receipt.unpublished = o processo de escrita nativo não publicou os indícios finais desta nova tentativa

journal.cli.think.retry.raw.receipt.unreadable = os indícios finais nativos estão ilegíveis

journal.cli.think.retry.raw.record.malformed = o registro de processamento nativo está malformado

journal.cli.think.retry.raw.released = a saída nativa não está mais retida

journal.cli.think.retry.raw.schema.unknown = o esquema de processamento nativo não é reconhecido

journal.cli.think.retry.raw.source.invalid = a falha nativa não tem um nome de arquivo de fonte seguro

journal.cli.think.retry.raw.source.mismatch = a fonte da falha nativa não corresponde à saída dela

journal.cli.think.retry.segment.changed = a permissão de nova tentativa do segmento mudou

journal.cli.think.retry.talent.disabled = a tarefa de processamento retida não está mais ativada

journal.cli.think.retry.talent.dispatch = não foi possível despachar a tarefa de processamento retida

journal.cli.think.retry.talent.segment.missing = o segmento não existe mais

journal.cli.think.retry.talent.skipped = não foi possível tentar novamente a tarefa de processamento retida

journal.cli.think.routing.log.malformed = não é possível ler a recuperação de roteamento em registros de estado do sistema malformados

journal.cli.think.routing.source.invalid = a fonte de roteamento mantida é inválida

journal.cli.think.segment.ambiguous = { $count ->
    [one] segmento ambíguo { $day }/{ $segment }: { $count } fluxo compartilha este nome
    [many] segmento ambíguo { $day }/{ $segment }: { $count } de fluxos compartilham este nome
   *[other] segmento ambíguo { $day }/{ $segment }: { $count } fluxos compartilham este nome
}

journal.cli.think.sense.complete = Processamento em lote concluído

journal.cli.think.sense.config.concurrency = sense: { $handler }.{ $setting } inválido; usando o padrão 1

journal.cli.think.sense.config.read = sense: configuração do diário indisponível: { $error }

journal.cli.think.sense.config.runtime = sense: { $handler }.{ $setting } inválido; usando o padrão de { $seconds } s

journal.cli.think.sense.conflict = { $sense_batch_flag } é incompatível com { $options }

journal.cli.think.sense.day = { $sense_batch_flag } exige { $day_flag }

journal.cli.think.sense.day.missing = Diretório do dia não encontrado: { $path }

journal.cli.think.sense.deferred = { $quantity ->
    [one] Processamento em lote adiado: { $deferred } de { $ran } manipulador aguardando; os arquivos não concluídos serão tentados novamente
    [many] Processamento em lote adiado: { $deferred } de { $ran } de manipuladores aguardando; os arquivos não concluídos serão tentados novamente
   *[other] Processamento em lote adiado: { $deferred } de { $ran } manipuladores aguardando; os arquivos não concluídos serão tentados novamente
}

journal.cli.think.sense.dry.empty = Nenhum arquivo não processado encontrado

journal.cli.think.sense.dry.would.process = { $quantity ->
    [one] processaria { $count } arquivo ({ $breakdown }):
    [many] processaria { $count } de arquivos ({ $breakdown }):
   *[other] processaria { $count } arquivos ({ $breakdown }):
}

journal.cli.think.sense.error.delete = não foi possível excluir { $path }: { $error }

journal.cli.think.sense.error.deleted.dirty = o reprocessamento removeu { $path }, mas não foi possível marcar de forma durável o dia { $day } como modificado: { $detail }

journal.cli.think.sense.error.failed = com falha: { $failed } de { $ran } executados

journal.cli.think.sense.error.held = o lease do lote do Sense para o dia { $day } está com outro processo

journal.cli.think.sense.error.join = o processo de trabalho do Sense não encerrou de forma limpa

journal.cli.think.sense.error.lease = erro no lease do lote do Sense: { $error }

journal.cli.think.sense.error.runtime = o ambiente de execução do callosum para lotes está indisponível

journal.cli.think.sense.error.scan = não foi possível analisar { $path }: { $error }

journal.cli.think.sense.error.timeout = o lote do Sense passou do tempo limite depois de { $duration }

journal.cli.think.sense.files = { $quantity ->
    [one] { $count } arquivo não processado encontrado para processar ({ $extensions })
    [many] { $count } de arquivos não processados encontrados para processar ({ $extensions })
   *[other] { $count } arquivos não processados encontrados para processar ({ $extensions })
}

journal.cli.think.sense.interrupted.write = falha ao registrar o evento { $event } em { $path }: { $error }

journal.cli.think.sense.lease.skip = O lease do lote do Sense para o dia { $day } está ocupado; pulando o percurso do lote

journal.cli.think.sense.nothing = Nenhum arquivo não processado encontrado em { $path }

journal.cli.think.sense.priority.encoding = { $variable } contém UTF-8 inválido

journal.cli.think.sense.processing.day = { $quantity ->
    [one] Processando arquivos do dia { $day } com { $jobs } trabalho simultâneo
    [many] Processando arquivos do dia { $day } com { $jobs } de trabalhos simultâneos
   *[other] Processando arquivos do dia { $day } com { $jobs } trabalhos simultâneos
}

journal.cli.think.sense.processing.segment = { $quantity ->
    [one] Processando arquivos do dia { $day } (segmento: { $segment }) com { $jobs } trabalho simultâneo
    [many] Processando arquivos do dia { $day } (segmento: { $segment }) com { $jobs } de trabalhos simultâneos
   *[other] Processando arquivos do dia { $day } (segmento: { $segment }) com { $jobs } trabalhos simultâneos
}

journal.cli.think.sense.refused = lote do Sense recusado: { $reason }

journal.cli.think.sense.reprocess.deleted.count = { $quantity ->
    [one] { $count } arquivo de saída excluído
    [many] { $count } de arquivos de saída excluídos
   *[other] { $count } arquivos de saída excluídos
}

journal.cli.think.sense.reprocess.deleted.file = excluído: { $path }

journal.cli.think.sense.reprocess.dry.empty = nenhum arquivo para excluir

journal.cli.think.sense.reprocess.dry.would.delete = { $quantity ->
    [one] excluiria { $count } arquivo de saída:
    [many] excluiria { $count } de arquivos de saída:
   *[other] excluiria { $count } arquivos de saída:
}

journal.cli.think.sense.reprocess.kept.before.voice.only = { $quantity ->
    [one] { $count } transcrição mantida, feita antes de "deixar de fora as outras vozes" ser ativado: desative a opção para reprocessar essa transcrição
    [many] { $count } de transcrições mantidas, feitas antes de "deixar de fora as outras vozes" ser ativado: desative a opção para reprocessá-las
   *[other] { $count } transcrições mantidas, feitas antes de "deixar de fora as outras vozes" ser ativado: desative a opção para reprocessá-las
}

journal.cli.think.sense.reprocess.kept.voice.only = { $quantity ->
    [one] { $count } arquivo de saída mantido, feito com "deixar de fora as outras vozes" ativado: ele não é reprocessado
    [many] { $count } de arquivos de saída mantidos, feitos com "deixar de fora as outras vozes" ativado: eles não são reprocessados
   *[other] { $count } arquivos de saída mantidos, feitos com "deixar de fora as outras vozes" ativado: eles não são reprocessados
}

journal.cli.think.sense.retry.changed = as entradas da nova tentativa nativa mudaram

journal.cli.think.sense.retry.handler = manipulador desconhecido na nova tentativa nativa

journal.cli.think.sense.retry.kind = a nova tentativa não é uma análise nativa

journal.cli.think.sense.retry.mismatch = o manipulador da falha nativa não corresponde à fonte dela

journal.cli.think.sense.worker.authority = a autoridade para iniciar { $handler } não era gerenciada

journal.cli.think.sense.worker.deferred = adiado (código de saída { $code })

journal.cli.think.sense.worker.detail = sense: day={ $day } stream={ $stream } segment={ $segment } file={ $file } error={ $error }

journal.cli.think.sense.worker.exit = { $handler } saiu com o código { $code }

journal.cli.think.sense.worker.failed = falhou (código de saída { $code })

journal.cli.think.sense.worker.launch = não foi possível criar o processo de { $handler }

journal.cli.think.sense.worker.launch.failed = sense: falha ao iniciar { $handler }: { $error }

journal.cli.think.sense.worker.log.tail = sense: diagnóstico do manipulador log={ $log } tail={ $tail }

journal.cli.think.sense.worker.log.unreadable = sense: diagnóstico do manipulador log={ $log } ilegível: { $error }

journal.cli.think.sense.worker.output.incomplete = { $handler } saiu com 0 e com a saída não concluída (saída de análise incompleta): { $path }

journal.cli.think.sense.worker.output.nonregular = { $handler } saiu com 0 sem gravar a saída em um arquivo comum: { $path }

journal.cli.think.sense.worker.output.unfinished = { $handler } saiu com 0 e com a saída não concluída ({ $reason }): { $path }

journal.cli.think.sense.worker.output.unreadable = { $handler } saiu com 0 sem uma saída legível { $path }: { $error }

journal.cli.think.sense.worker.pool = pool de { $handler } indisponível

journal.cli.think.sense.worker.program.executable = falha no current_exe do despachante de { $handler }: { $error }

journal.cli.think.sense.worker.program.missing = o despachante de { $handler } está faltando: { $path }

journal.cli.think.sense.worker.program.nonexecutable = o despachante de { $handler } não é executável: { $path }

journal.cli.think.sense.worker.program.nonregular = o despachante de { $handler } não é um arquivo: { $path }

journal.cli.think.sense.worker.status = sense: handler={ $handler } file={ $file } outcome={ $outcome } log={ $log }

journal.cli.think.sense.worker.survivors = sense: process-tree-not-reaped handler={ $handler } reason={ $reason } survivors={ $count }

journal.cli.think.sense.worker.termination = sense: falha no encerramento gerenciado handler={ $handler }: { $error }

journal.cli.think.sense.worker.timeout = { $handler } watchdog_timeout depois de { $seconds } s

journal.cli.think.sense.worker.watchdog = falha no watchdog ou na espera pelo processo

journal.cli.think.settle.save = estado de encerramento da atividade não salvo: { $error }

journal.cli.think.updated.capability = a capacidade de pôr em dia não está disponível nesta plataforma

journal.cli.think.updated.conflict = { $updated_flag } é incompatível com { $options }

journal.cli.think.updated.io = falha de E/S ao pôr em dia, em { $path }: { $error }

journal.cli.think.updated.marker = erro no marcador usado para pôr em dia: { $error }

journal.cli.think.updated.path = erro no caminho do diário ao pôr em dia: { $error }

journal.cli.think.updated.state = o estado usado para pôr em dia está malformado: { $detail }

journal.cli.think.usage.error = usage: { $syntax }{ $line_break }{ $command }: erro: { $message }

journal.cli.think.validation.activity.incompatible = { $activity_flag } é incompatível com { $segment_flag }, { $segments_flag } e { $flush_flag }

journal.cli.think.validation.activity.requires.day = { $activity_flag } exige { $day_flag }

journal.cli.think.validation.activity.requires.facet = { $activity_flag } exige { $facet_flag }

journal.cli.think.validation.cadence.incompatible = { $cadence_flag } é incompatível com { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag } e { $weekly_flag }

journal.cli.think.validation.daily.only = { $daily_only_flag } exige { $day_flag } e não pode ser combinada com outro modo de pensamento

journal.cli.think.validation.facet.requires.activity = { $facet_flag } exige { $activity_flag }

journal.cli.think.validation.flush.incompatible = { $flush_flag } é incompatível com { $segments_flag } e { $refresh_flag }

journal.cli.think.validation.flush.requires.segment = { $flush_flag } exige { $segment_flag }

journal.cli.think.validation.multi.worker.unlimited.jobs = { $jobs_flag } 0 é incompatível com { $segments_flag } com vários processos de trabalho; defina { $jobs_flag } com um limite positivo ou { $segment_workers_flag } 1

journal.cli.think.validation.no.activity.prompts.with.activity = { $no_activity_prompts_flag } não pode ser combinada com { $activity_flag }

journal.cli.think.validation.reactivate.incompatible.refresh = { $reactivate_flag } é incompatível com { $refresh_flag }

journal.cli.think.validation.reactivate.requires.activity = { $reactivate_flag } exige { $activity_flag }

journal.cli.think.validation.repair.segment = { $repair_segment_flag } exige { $day_flag } e { $segment_flag } e não pode ser combinada com outro modo de pensamento

journal.cli.think.validation.retry.unit = { $retry_unit_flag } exige { $day_flag } e { $retry_cause_flag }, sem outro modo de pensamento

journal.cli.think.validation.segment.workers.range = { $segment_workers_flag } precisa estar entre 1 e 32

journal.cli.think.validation.segments.incompatible = { $segments_flag } é incompatível com { $segment_flag } e { $facet_flag }

journal.cli.think.validation.settle.incompatible = { $settle_flag } é incompatível com { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag }, { $refresh_flag }, { $weekly_flag } e { $cadence_flag }

journal.cli.think.validation.weekly.incompatible = { $weekly_flag } é incompatível com { $segment_flag }, { $segments_flag }, { $activity_flag } e { $flush_flag }

journal.cli.think.validation.work.intent = { $work_intent_flag } exige uma solicitação diária do zero

journal.cli.think.wait.cortex = falha na espera pelo cortex: { $error }

journal.cli.think.wait.failed = falha na espera: { $error }

journal.cli.doctor.backup.check.failed = { $found ->
    [damage] backup ativado; última verificação por amostra registrada: falha em { $date }; danos encontrados
    [refused] backup ativado; última verificação por amostra registrada: falha em { $date }; chave de backup recusada
    [missing] backup ativado; última verificação por amostra registrada: falha em { $date }; nenhum backup no destino
   *[unrecorded] backup ativado; última verificação por amostra registrada: falha em { $date }
}

journal.cli.doctor.backup.check.failed.elsewhere = { $found ->
    [damage] backup ativado; última verificação por amostra registrada: falha em { $date }; danos encontrados; configuração substituída, que pode ter guardado a única cópia de mídia liberada
    [refused] backup ativado; última verificação por amostra registrada: falha em { $date }; chave de backup recusada; configuração substituída, que pode ter guardado a única cópia de mídia liberada
   *[missing] backup ativado; última verificação por amostra registrada: falha em { $date }; nenhum backup no destino; configuração substituída, que pode ter guardado a única cópia de mídia liberada
}

journal.cli.doctor.backup.see.status = execute `{ $command_status }` para ver o erro

journal.cli.doctor.backup.status.taken.over = backup desativado; outra cópia do seu diário assumiu o backup criptografado

journal.cli.importer.audio.archive.complete.run = { $operation ->
    [new] nova execução do acervo de áudio: { $run_id }
    [resume] execução do acervo de áudio retomada: { $run_id }
   *[unchanged] execução do acervo de áudio, nada mais para salvar: { $run_id }
}

journal.cli.importer.audio.archive.left.out.count = { $reason }: { $count }

journal.cli.importer.audio.archive.left.out.reason = { $reason ->
    [source_rejected] não foi possível usar o arquivo
    [unreadable] não foi possível ler o arquivo
    [unsupported] danificado, ou não é um tipo de arquivo que esta importação aceita
    [changed] o arquivo mudou depois da primeira leitura
    [bad_duration] a gravação está vazia
    [unsettled_time] o horário de início não é conhecido
    [nonexistent_local_time] o horário de início foi pulado por uma mudança de horário
    [conflicting_evidence] os horários de início não coincidem
    [interval_conflict] se sobrepõe a outra gravação
    [held_by_existing_run] já está em outra execução
    [duplicate_member] a mesma gravação já está nesta execução
    [published_tile] já há algo salvo para esse horário
   *[other] outro motivo
}

journal.cli.importer.audio.archive.members.included = incluída

journal.cli.importer.audio.archive.members.row = { $name } ({ $bytes } bytes, { $duration } ms): { $state }

journal.cli.maintenance.backup.prune.skipped.reason = backup prune: pulado { $reason_field }{ $reason }

journal.cli.maintenance.backup.taken.over = backup: outra cópia do seu diário assumiu o backup criptografado, então ele está desativado aqui. procure ajuda antes de configurar o backup de novo: { $support_link }


journal.cli.doctor.durability.heading.restored = arquivos que uma restauração não conseguiu associar a uma gravação ({ $count }):

journal.cli.importer.instagram.archived = publicação arquivada do Instagram
journal.cli.importer.instagram.chats = conversas do Instagram deixadas de fora: { $value }
journal.cli.importer.instagram.comment = comentário do Instagram
journal.cli.importer.instagram.left = outros arquivos nesta exportação deixados sem abrir: { $value }
journal.cli.importer.instagram.mediaonly = escolha o ZIP com a sua atividade do Instagram em formato JSON.
journal.cli.importer.instagram.newchats = conversas do Instagram com mensagens a adicionar: { $value }
journal.cli.importer.instagram.nothing = não foram encontrados comentários, publicações, stories, reels ou conversas do Instagram. escolha um ZIP com a sua atividade do Instagram em formato JSON.
journal.cli.importer.instagram.omitted = partes de mensagens deixadas de fora, como reações ou figurinhas: { $value }
journal.cli.importer.instagram.picturechoice = imagens nas suas publicações e nos seus stories
journal.cli.importer.instagram.picturesinchats = importar cópias pequenas das imagens das publicações, dos stories e das conversas que você importar
journal.cli.importer.instagram.picturesonposts = importar cópias pequenas das imagens das publicações e dos stories
journal.cli.importer.instagram.post = publicação do Instagram
journal.cli.importer.instagram.reach = desde quando importar as conversas do Instagram
journal.cli.importer.instagram.reaction = curtida do Instagram
journal.cli.importer.instagram.reel = reel do Instagram
journal.cli.importer.instagram.several = este ZIP tem mais de uma exportação do Instagram. escolha uma exportação por vez.
journal.cli.importer.instagram.small = incluir curtidas
journal.cli.importer.instagram.smallfound = curtidas deixadas de fora: { $value }
journal.cli.importer.instagram.story = story do Instagram
journal.cli.importer.instagram.videos = vídeos e áudios deixados de fora de publicações, stories e reels: { $value }
journal.cli.importer.telegram.actions = avisos do Telegram, como alguém entrando em um grupo, deixados de fora: { $value }
journal.cli.importer.telegram.edits = quando a mesma mensagem tem textos diferentes, o seu diário guarda as duas versões.
journal.cli.importer.telegram.extra = outros detalhes que o seu diário não reconheceu: { $value }
journal.cli.importer.telegram.format = no Telegram Desktop, exporte as suas conversas em JSON. escolha result.json ou compacte a pasta da exportação em ZIP e escolha o ZIP para incluir as imagens.
journal.cli.importer.telegram.limits = o Telegram deixa de fora as conversas secretas. alguns grupos e canais podem mostrar apenas as suas mensagens.
journal.cli.importer.telegram.local = mensagens sem fuso horário, datadas pelo fuso horário do seu diário: { $value }
journal.cli.importer.telegram.loose = para incluir as imagens, compacte em ZIP a pasta que contém result.json e escolha o ZIP.
journal.cli.importer.telegram.media = vídeos, mensagens de voz, figurinhas e outros arquivos deixados de fora: { $value }
journal.cli.importer.telegram.missingowner = este arquivo não tem nenhum remetente que você possa escolher como sendo você. tente exportar as suas conversas com as informações da sua conta.
journal.cli.importer.telegram.omitted = imagens deixadas de fora por escolha sua: { $value }
journal.cli.importer.telegram.oneside = grupos e canais em que o arquivo mostra apenas as suas mensagens: { $value }
journal.cli.importer.telegram.other = outras seções e arquivos deixados de fora: { $value }
journal.cli.importer.telegram.outside = mensagens fora das datas que você está importando: { $value }
journal.cli.importer.telegram.pictures = importar cópias pequenas das imagens destas conversas
journal.cli.importer.telegram.reach = desde quando importar as conversas do Telegram
journal.cli.importer.telegram.reactions = mensagens cujas reações não vão aparecer no texto: { $value }
journal.cli.importer.telegram.unread = conversas ou mensagens que o seu diário não conseguiu ler: { $value }
journal.cli.importer.telegram.unwritten = conversas deixadas de fora porque não há nenhuma mensagem sua neste arquivo nem em uma importação anterior: { $value }
journal.cli.importer.tiktok.activity = comentários e links a adicionar: { $value }
journal.cli.importer.tiktok.chats = conversas do TikTok deixadas de fora: { $value }
journal.cli.importer.tiktok.comment = seu comentário
journal.cli.importer.tiktok.favorites = importar links para os seus favoritos: { $value }
journal.cli.importer.tiktok.fields = campos que o seu diário deixou de fora: { $value }
journal.cli.importer.tiktok.files = outros arquivos deixados de fora, incluindo eventuais imagens e vídeos: { $value }
journal.cli.importer.tiktok.json = escolha o arquivo JSON do TikTok ou o ZIP que o contém. se você tiver arquivos de texto, peça os seus dados ao TikTok novamente e escolha JSON.
journal.cli.importer.tiktok.liked = vídeo que você curtiu
journal.cli.importer.tiktok.likes = importar links para vídeos que você curtiu: { $value }
journal.cli.importer.tiktok.newchats = conversas do TikTok com mensagens a adicionar: { $value }
journal.cli.importer.tiktok.outside = entradas depois de hoje, deixadas de fora: { $value }
journal.cli.importer.tiktok.post = vídeo que você publicou
journal.cli.importer.tiktok.reach = desde quando importar as conversas do TikTok
journal.cli.importer.tiktok.saved = favorito
journal.cli.importer.tiktok.sections = seções que o seu diário deixou de fora: { $value }
journal.cli.importer.tiktok.several = este ZIP contém mais de uma exportação do TikTok. escolha um arquivo JSON por vez.
journal.cli.importer.tiktok.unreadable = entradas que o seu diário não conseguiu ler: { $value }
journal.cli.importer.tiktok.watch = importar o seu histórico de vídeos assistidos: { $value }
journal.cli.importer.tiktok.watched = vídeo que você assistiu
journal.cli.importer.tiktok.zone = alguns horários não têm fuso horário. o seu diário trata esses horários como UTC, então algumas entradas podem cair em outro dia.
journal.cli.importer.whatsapp.dates = como as datas estão escritas nesta conversa?
journal.cli.importer.whatsapp.held = você já importou esta conversa para o seu diário? { $value }
journal.cli.importer.whatsapp.invalid = escolha uma conversa exportada do WhatsApp em arquivo de texto ou um ZIP com uma conversa.
journal.cli.importer.whatsapp.legacy = esta é a mesma conversa que você importou como texto? se for, as mensagens correspondentes vão ficar onde estão, sem o horário original de envio.
journal.cli.importer.whatsapp.mixed = algumas datas começam pelo dia e outras, pelo mês. escolha uma ordem para todas. as mensagens com datas que não se encaixarem nela serão deixadas de fora.
journal.cli.importer.whatsapp.notices = avisos da conversa deixados de fora: { $value }
journal.cli.importer.whatsapp.omitted = mensagens com mídia ausente na exportação: { $value }
journal.cli.importer.whatsapp.partial = só as mensagens deste arquivo podem ser importadas. mensagens anteriores podem estar faltando.
journal.cli.importer.whatsapp.photos = imagens incluídas nesta conversa: { $value }
journal.cli.importer.whatsapp.skipped = mensagens fora das datas que você escolheu ou depois de hoje: { $value }
journal.cli.importer.whatsapp.untimed = mensagens que já estão no seu diário sem o horário original de envio: { $value }
journal.cli.importer.whatsapp.who = qual é o seu nome nesta conversa?
journal.cli.importer.whatsapp.zone = este arquivo não tem fuso horário. o seu diário vai usar { $value }.

journal.cli.setup.after.logout.keeps.running = seu diário continua em execução depois que você sai da sessão e inicia quando este computador liga. para isso, a configuração inicial ativou o lingering na sua conta, então seus outros serviços em segundo plano também continuam em execução, incluindo o app solstone. para desativar o lingering: { $command }

journal.cli.setup.after.logout.stops = seu diário para quando você sai da sessão deste computador e, depois de reiniciar, fica desativado até você entrar na sessão. para mantê-lo em execução: { $command }

journal.cli.think.sense.reprocess.kept.only.copy = { $quantity ->
        [one] manteve { $count } arquivo de saída que esta execução não geraria de novo
        [many] manteve { $count } de arquivos de saída que esta execução não geraria de novo
        *[other] manteve { $count } arquivos de saída que esta execução não geraria de novo
    }

journal.cli.doctor.durability.action.restored.v2 = procure ajuda para colocar de volta ou remover os arquivos que uma restauração não conseguiu associar a uma gravação: { $support_link }

journal.cli.doctor.journal.disk.space.available = { $free } livres onde seu diário fica ({ $path }; avisa abaixo de { $floor })

journal.cli.doctor.journal.disk.space.low = apenas { $free } livres onde seu diário fica ({ $path }; { $used }% usado; avisa abaixo de { $floor })

journal.cli.doctor.journal.disk.space.low.fix = libere espaço no disco onde seu diário fica

journal.cli.doctor.journal.disk.space.unknown = não foi possível verificar o espaço livre onde seu diário fica ({ $path })

journal.cli.doctor.journal.disk.space.unknown.error = não foi possível verificar o espaço livre onde seu diário fica ({ $path }): { $error }

journal.cli.doctor.journal.disk.space.unknown.fix = confira se { $path } está acessível e verifique o espaço livre diretamente nesse disco

journal.cli.setup.clean.confirm.detail.clear.if.present = limpa se estiver presente

journal.cli.setup.clean.confirm.detail.service.check = verifica e para qualquer serviço em execução

journal.cli.setup.clean.confirm.detail.service.linux = para e desativa o serviço

journal.cli.setup.clean.confirm.detail.service.macos = descarrega o serviço (se estiver carregado) e remove o arquivo plist

journal.cli.setup.clean.confirm.detail.updates.off = desativa as atualizações automáticas

journal.cli.setup.clean.confirm.detail.windows.task = para e exclui a tarefa

journal.cli.setup.clean.confirm.header.none = { $command } não encontrou itens para remover nesta instalação; tudo abaixo já está ausente ou marcado como [{ $keep_marker }].

journal.cli.setup.clean.confirm.header.remove = { $command } planeja remover os itens marcados como [{ $remove_marker }] abaixo e manter os marcados como [{ $keep_marker }].

journal.cli.setup.clean.confirm.label.agent.skill = skill de agente

journal.cli.setup.clean.confirm.label.config = configuração

journal.cli.setup.clean.confirm.label.launcher = iniciador de comando

journal.cli.setup.clean.confirm.label.launcher.older = iniciador de comando antigo

journal.cli.setup.clean.confirm.label.package.receipt = comprovante de instalação do pacote

journal.cli.setup.clean.confirm.label.rclone.cache = cache do { $tool }

journal.cli.setup.clean.confirm.label.service = serviço em segundo plano

journal.cli.setup.clean.confirm.label.setup.backups = backups do iniciador de configuração

journal.cli.setup.clean.confirm.label.setup.state = estado da configuração do diário

journal.cli.setup.clean.confirm.label.skills.lock = trava de skills

journal.cli.setup.clean.confirm.label.skills.state = estado de skills

journal.cli.setup.clean.confirm.label.update.service = serviço de atualizações automáticas

journal.cli.setup.clean.confirm.label.update.timer = temporizador de atualizações automáticas

journal.cli.setup.clean.confirm.label.windows.app.icon = ícone do app do diário

journal.cli.setup.clean.confirm.label.windows.app.settings = configurações do app do diário

journal.cli.setup.clean.confirm.label.windows.app.settings.temp = configurações temporárias do app do diário

journal.cli.setup.clean.confirm.label.windows.app.window = dados da janela do app do diário

journal.cli.setup.clean.confirm.label.windows.resume.entry = entrada de retomada ao entrar

journal.cli.setup.clean.confirm.label.windows.resume.script = script de retomada ao entrar

journal.cli.setup.clean.confirm.label.windows.task = tarefa agendada

journal.cli.setup.clean.confirm.label.windows.task.xml = definição da tarefa em segundo plano

journal.cli.setup.clean.confirm.label.windows.update.receipt = comprovante de atualização

journal.cli.setup.clean.confirm.marker.keep = manter

journal.cli.setup.clean.confirm.marker.remove = remover

journal.cli.setup.clean.confirm.note.none = o seu diário em si não é tocado. se alguma etapa falhar, a limpeza para e as etapas seguintes são puladas; se todas as etapas forem concluídas, esta instalação é marcada como desinstalada.

journal.cli.setup.clean.confirm.note.remove = o seu diário em si não é tocado. se alguma etapa falhar, a limpeza para e as etapas seguintes são puladas.

journal.cli.setup.clean.confirm.reason.journal = parte do seu diário

journal.cli.setup.clean.confirm.reason.launcher.other = não é o iniciador desta instalação

journal.cli.setup.clean.confirm.reason.launcher.step.skipped = pulado junto com o iniciador de comando

journal.cli.setup.clean.confirm.reason.mismatch = a verificação da instalação não correspondeu

journal.cli.setup.clean.confirm.reason.not.file = esperava-se um arquivo aqui

journal.cli.setup.clean.confirm.reason.not.folder = não é uma pasta comum

journal.cli.setup.clean.confirm.reason.other.install = outra instalação ainda usa isto

journal.cli.setup.clean.confirm.reason.other.install.unknown = não foi possível verificar outras instalações

journal.cli.setup.clean.confirm.reason.service.step.skipped = pulado junto com o serviço em segundo plano

journal.cli.setup.clean.confirm.reason.skill.modified = difere da skill desta instalação

journal.cli.setup.clean.confirm.reason.skill.other = não é a skill desta instalação

journal.cli.setup.clean.confirm.reason.unverified = não foi possível verificar este item; a etapa pode falhar

journal.cli.setup.clean.confirm.reason.worktree = pulado em uma árvore de trabalho git

journal.cli.setup.clean.confirm.row = { $indent }{ $marker } { $label }: { $target }

journal.cli.setup.clean.confirm.row.detail = { $indent }{ $marker } { $label }: { $target } ({ $detail })

journal.cli.setup.clean.confirm.target.windows.task = tarefa em segundo plano do windows

journal.cli.doctor.skill.state.conflict.fix = mova { $paths } para outro lugar se quiser a versão do { $brand } ali, depois execute { $command }

journal.cli.doctor.skill.state.install.project = execute { $command }

journal.cli.doctor.skill.state.link.outdated = { $skill } desatualizada em { $path }

journal.cli.doctor.skill.state.mixed.fix = execute { $command } para atualizar o restante; mova { $paths } para outro lugar antes se quiser a versão do { $brand } ali

journal.cli.setup.narrate.step.warning = solstone journal setup: { $name } aviso: { $message }

journal.cli.think.sense.reprocess.kept.waiting.speech = { $quantity ->
    [one] manteve { $count } transcrição que ainda não pode ser transcrita de novo. as configurações de transcrição mostram o que ela está aguardando. execute isto de novo quando ela estiver pronta
    [many] manteve { $count } de transcrições que ainda não podem ser transcritas de novo. as configurações de transcrição mostram o que elas estão aguardando. execute isto de novo quando elas estiverem prontas
   *[other] manteve { $count } transcrições que ainda não podem ser transcritas de novo. as configurações de transcrição mostram o que elas estão aguardando. execute isto de novo quando elas estiverem prontas
}

journal.cli.importer.body.apple.space.estimate = esta importação pode precisar de cerca de { $need } livres. o disco tem { $free } livres. a importação será executada mesmo assim.

journal.cli.signin.store.locked = o chaveiro no computador que executa seu diário está bloqueado. desbloqueie-o e tente novamente.

journal.cli.signin.store.unavailable = seu diário não consegue abrir o armazenamento de chaves no computador que executa seu diário agora. tente novamente em instantes.

journal.cli.think.plan.muted = pular { $name } nas facetas em pausa: { $facets }

journal.cli.think.plan.no.active = pular { $name } porque nenhuma faceta está ativa

journal.cli.doctor.parakeet.not.used = este diário não usa o Parakeet neste computador

journal.cli.setup.clean.confirm.label.recognition.files = arquivos de reconhecimento de fala e texto

journal.cli.setup.clean.reason.journal.running = seu diário ainda está em execução. encerre o app do diário, ou pare seu diário se você o iniciou em um terminal, depois execute este comando novamente
