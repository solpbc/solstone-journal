journal.cli.backup.config.canonical.recovery.characters = a chave de recuperação canônica contém caracteres { $Crockford } inválidos

journal.cli.backup.config.canonical.recovery.length = a chave de recuperação canônica deve ter exatamente 64 caracteres

journal.cli.backup.config.entropy = não foi possível gerar a chave de backup.

journal.cli.backup.config.hosted.delete = não foi possível excluir os detalhes salvos do seu backup criptografado.

journal.cli.backup.config.hosted.read = não foi possível ler os detalhes salvos do seu backup criptografado.

journal.cli.backup.config.hosted.write = não foi possível salvar os detalhes do seu backup criptografado.

journal.cli.backup.config.invalid.destination.shape = o destino do backup deve ser um objeto { $JSON }

journal.cli.backup.config.invalid.mode = o modo de backup deve ser { $byo } ou { $operated }

journal.cli.backup.config.invalid.offload.bytes = os valores em bytes da liberação de espaço do backup devem ser inteiros positivos ou null

journal.cli.backup.config.invalid.offload.enabled = a opção de ativação da liberação de espaço do backup deve ser um booleano

journal.cli.backup.config.invalid.offload.shape = a liberação de espaço do backup deve incluir { $enabled }, { $budget_bytes }, { $floor_bytes }

journal.cli.backup.config.invalid.offload.status = o estado da liberação de espaço do backup deve ser { $ok_value }, { $skipped_value }, { $stalled_value } ou { $error_value }

journal.cli.backup.config.invalid.restore.counters = os contadores de restauração do backup devem ser inteiros não negativos

journal.cli.backup.config.invalid.restore.scope = o escopo da restauração do backup deve ser { $day_value }, { $all_value } ou { $journal_value }

journal.cli.backup.config.invalid.restore.status = o estado da restauração do backup deve ser { $ok_value }, { $no_op_value }, { $refused_value }, { $degraded_value } ou { $error_value }

journal.cli.backup.config.invalid.retention.shape = a retenção do backup deve incluir { $hourly }, { $daily }, { $weekly }, { $monthly }

journal.cli.backup.config.invalid.retention.value = os valores de retenção do backup devem ser inteiros não negativos

journal.cli.backup.config.invalid.verification.status = o estado da verificação do backup deve ser { $ok_value }, { $skipped_value } ou { $error_value }

journal.cli.backup.config.lock.timeout = não foi possível obter a trava de { $path } em { $seconds } s

journal.cli.backup.config.missing.credential = falta a credencial de backup: { $key }

journal.cli.backup.config.recovery.parse = a chave de recuperação deve conter exatamente 64 caracteres { $Crockford } após a limpeza

journal.cli.backup.config.stored.keys = as chaves de backup, quando presentes, devem ser strings

journal.cli.backup.config.teardown.recovery.corrupt = o registro de desativação e exclusão do seu backup está danificado ou inválido.

journal.cli.backup.config.teardown.recovery.delete = não foi possível excluir o registro de desativação e exclusão do seu backup.

journal.cli.backup.config.teardown.recovery.read = não foi possível ler o registro de desativação e exclusão do seu backup.

journal.cli.backup.config.teardown.recovery.write = não foi possível salvar o registro de desativação e exclusão do seu backup.

journal.cli.backup.config.unsupported.backend = tipo de armazenamento de backup não aceito

journal.cli.backup.destination.backend.prefix = O repositório deve começar com { $backend }: (por exemplo, { $example }).

journal.cli.backup.destination.hosted = { $company } opera o armazenamento do seu backup, então não há destino para alterar aqui. gerencie-o no portal de serviços.

journal.cli.backup.destination.refused.auth.failed = o destino recusou as credenciais. nada foi salvo.

journal.cli.backup.destination.refused.bucket.not.found = estas credenciais não conseguem abrir um bucket com esse nome. verifique o nome do bucket no repositório. nada foi salvo.

journal.cli.backup.destination.refused.locked = o backup de lá está ocupado. tente novamente em instantes. nada foi salvo.

journal.cli.backup.destination.refused.other = não foi possível abrir o destino. verifique o repositório e as credenciais e tente novamente. nada foi salvo.

journal.cli.backup.destination.refused.repo.missing = nenhum backup foi encontrado lá com estas credenciais. nada foi salvo.

journal.cli.backup.destination.refused.repository.key.refused = já existe um backup lá que sua chave de recuperação não consegue abrir. escolha outro destino. nada foi salvo.

journal.cli.backup.destination.refused.timeout = o destino não respondeu a tempo. verifique o repositório e as credenciais e tente novamente. nada foi salvo.

journal.cli.backup.destination.setup.failed = não foi possível configurar um backup lá ({ $reason }). nada foi salvo.

journal.cli.backup.destination.switch.confirm = para trocar, execute novamente com { $confirm_new_repository_flag }.

journal.cli.backup.destination.switch.lead = esse é um repositório diferente. seu backup atual continua onde está, intacto, e seu diário não vai fazer backup nele nem restaurar a partir dele.

journal.cli.backup.enable.complete = Backup ativado.

journal.cli.backup.enable.complete.key = Backup ativado. Sua chave de recuperação:{ $line_break }{ $key_grid }

journal.cli.backup.enable.confirm.key = Sua chave de recuperação (anote-a - é a única forma de restaurar):{ $line_break }{ $key_grid }{ $line_break }Confirme enviando a chave de volta por pipe: { $command_enable }

journal.cli.backup.enable.destination.required = Defina um destino primeiro: { $command_destination_set }

journal.cli.backup.enable.key.mismatch = A chave de recuperação não correspondeu.

journal.cli.backup.enable.repository.missing = Repositório não encontrado; inicialize-o antes ou defina { $recovery_setting } na configuração.

journal.cli.backup.error = Erro: { $message }

journal.cli.backup.help.destination = usage: { $syntax }

journal.cli.backup.help.offload = usage: { $syntax }

journal.cli.backup.help.recovery.key = usage: { $syntax }

journal.cli.backup.help.root = usage: { $syntax }

journal.cli.backup.hosted.field = Falta { $name }.

journal.cli.backup.init.code = Falha na inicialização do repositório ({ $code_field }{ $returncode }).

journal.cli.backup.init.failed = falha na inicialização do repositório.

journal.cli.backup.init.retained = falha na inicialização do repositório; o estado retido da operação precisa de revisão.

journal.cli.backup.input.io = Erro de E/S em { $stdin_stream }.

journal.cli.backup.input.json = { $json_format } inválido em { $stdin_stream }: { $error }

journal.cli.backup.input.limit = a solicitação em { $stdin_stream } excede o limite de entrada { $json_format }.

journal.cli.backup.input.object = era esperado um objeto { $json_format } em { $stdin_stream }.

journal.cli.backup.offload.media.byte.overflow = estouro no total de bytes de mídia

journal.cli.backup.offload.media.file.overflow = estouro no total de arquivos de mídia

journal.cli.backup.offload.preview.held = não há uma prévia somente leitura da liberação de espaço disponível. nenhuma liberação de espaço foi iniciada.

journal.cli.backup.offload.restore.day.invalid = Dia inválido.

journal.cli.backup.offload.restore.day.or.all = Use um dia ou { $all_flag }, não os dois.

journal.cli.backup.offload.restore.day.required = Informe um dia ou { $all_flag }.

journal.cli.backup.offload.restore.heading = restauração da liberação de espaço do backup:

journal.cli.backup.offload.restore.reason.archive.unbound = seu diário não consegue identificar em qual backup alguns arquivos estão, então eles não foram restaurados

journal.cli.backup.offload.restore.reason.backup.not.ready = seu backup não está configurado, então os arquivos removidos para liberar espaço não podem ser recuperados

journal.cli.backup.offload.restore.reason.destination.admission.failed = seu diário não conseguiu abrir seu backup

journal.cli.backup.offload.restore.reason.failed = a restauração parou antes de terminar

journal.cli.backup.offload.restore.reason.insufficient.free.space = não há espaço livre suficiente neste computador para trazer os arquivos de volta

journal.cli.backup.offload.restore.reason.ledger.degraded = não foi possível ler parte do registro do que há no seu backup, então seu diário não consegue saber o que restaurar

journal.cli.backup.offload.restore.reason.legacy.read.failed = não foi possível ler a cópia de backup da mídia que uma versão anterior do seu diário removeu para liberar espaço, então ela não foi restaurada

journal.cli.backup.offload.restore.reason.legacy.review.held = não foi possível conferir com o seu backup a mídia que uma versão anterior do seu diário removeu para liberar espaço, então ela não foi restaurada

journal.cli.backup.offload.restore.reason.legacy.verification.failed = a cópia de backup da mídia que uma versão anterior do seu diário removeu para liberar espaço não correspondeu ao registro dela, então não foi restaurada

journal.cli.backup.offload.restore.reason.locked = seu diário ou seu backup estava ocupado, então a restauração parou. tente novamente em alguns minutos e, se acontecer de novo, procure ajuda

journal.cli.backup.offload.restore.reason.missing.file.after.restore = está faltando um arquivo que deveria ter voltado com a restauração

journal.cli.backup.offload.restore.reason.nothing.to.restore = não havia nada removido para liberar espaço que pudesse ser restaurado

journal.cli.backup.offload.restore.reason.rclone.unavailable = o programa { $rclone_program } não está disponível

journal.cli.backup.offload.restore.reason.repo.missing = seu diário não conseguiu encontrar seu backup no destino dele

journal.cli.backup.offload.restore.reason.restic.unavailable = o programa de backup { $restic_program } não está disponível

journal.cli.backup.offload.restore.reason.restore.conflict = já existe um arquivo diferente onde pelo menos um destes arquivos deveria ficar, então o arquivo que estava lá foi mantido e a cópia do backup não foi restaurada

journal.cli.backup.offload.restore.reason.restore.held = seu diário não conseguiu prosseguir com a restauração

journal.cli.backup.offload.restore.reason.restore.not.published = não foi possível colocar pelo menos um arquivo de volta no seu diário desta vez e nada foi posto no lugar dele, então tente novamente mais tarde

journal.cli.backup.offload.restore.reason.segment.identity = seu diário não conseguiu associar alguns arquivos a uma das gravações dele, então eles não foram restaurados

journal.cli.backup.offload.restore.reason.segment.missing = a gravação à qual alguns arquivos pertencem não está mais no seu diário, então eles não foram restaurados

journal.cli.backup.offload.restore.reason.stream.marker.failed = os arquivos foram restaurados, mas a atualização dos registros do diário depois disso falhou

journal.cli.backup.offload.restore.reason.timeout = seu backup demorou demais para responder, então a restauração parou

journal.cli.backup.offload.restore.reason.unknown.code = parou sem informar o motivo ({ $code })

journal.cli.backup.offload.restore.reason.verification.failed = um arquivo restaurado não correspondeu ao que deveria ser, então pode estar danificado

journal.cli.backup.offload.restore.unfinished = a restauração não terminou sem problemas, então tente novamente mais tarde.

journal.cli.backup.offload.status.heading = liberação de espaço do backup:

journal.cli.backup.offload.status.invalid = estado da liberação de espaço inválido.

journal.cli.backup.offload.status.overflow = estouro no total de estados de mídia

journal.cli.backup.offload.use.installed = execute `{ $command_offload_run }` com o comando { $program } instalado.

journal.cli.backup.output.json = não foi possível gerar a saída em { $json_format }.

journal.cli.backup.pause.already = o backup já está em pausa.

journal.cli.backup.pause.complete = backup em pausa. execute `{ $command_resume }` para iniciá-lo novamente.

journal.cli.backup.pause.off = o backup está desativado, então não há nada para pausar.

journal.cli.backup.payload.backend = Falta o tipo de armazenamento.

journal.cli.backup.payload.credential = Falta a credencial: { $key }.

journal.cli.backup.payload.credentials = Faltam as credenciais.

journal.cli.backup.payload.recovery.key = Falta { $key_field }.

journal.cli.backup.payload.repository = Falta o repositório.

journal.cli.backup.payload.unsupported = Tipo de armazenamento não aceito.

journal.cli.backup.prune.complete = Exclusão de instantâneos antigos pela retenção concluída.

journal.cli.backup.prune.detail.failure.rclone.unavailable = Falha ao excluir instantâneos antigos: o programa { $rclone_program } não está disponível. { $detail_field }{ $detail }

journal.cli.backup.prune.detail.failure.restic.unavailable = Falha ao excluir instantâneos antigos: o programa de backup { $restic_program } não está disponível. { $detail_field }{ $detail }

journal.cli.backup.prune.failure.access = Falha ao excluir instantâneos antigos: o destino negou permissão para esta gravação.

journal.cli.backup.prune.failure.auth.failed = Falha ao excluir instantâneos antigos: a chave de backup não conseguiu abrir o destino.

journal.cli.backup.prune.failure.binding.invalid = falha ao excluir instantâneos antigos: o vínculo do seu diário com o backup criptografado foi recusado.

journal.cli.backup.prune.failure.binding.superseded = Falha ao excluir instantâneos antigos: outra cópia do seu diário assumiu o backup criptografado.

journal.cli.backup.prune.failure.broker.error = Falha ao excluir instantâneos antigos: o serviço de backup operado por { $company } não conseguiu concluir a solicitação.

journal.cli.backup.prune.failure.broker.unreachable = Falha ao excluir instantâneos antigos: não foi possível conectar ao serviço de backup operado por { $company }.

journal.cli.backup.prune.failure.bucket.not.found = Falha ao excluir instantâneos antigos: suas credenciais não conseguem abrir o bucket indicado pelo repositório.

journal.cli.backup.prune.failure.failed = Falha ao excluir instantâneos antigos: parou com um erro.

journal.cli.backup.prune.failure.journal.path.unresolved = Falha ao excluir instantâneos antigos: não foi possível encontrar seu diário.

journal.cli.backup.prune.failure.locked = Falha ao excluir instantâneos antigos: o backup no destino está bloqueado, normalmente por uma execução que ainda está em andamento ou que foi interrompida.

journal.cli.backup.prune.failure.rclone.unavailable = Falha ao excluir instantâneos antigos: o programa { $rclone_program } não está disponível.

journal.cli.backup.prune.failure.repo.exists = Falha ao excluir instantâneos antigos: já existe um backup lá.

journal.cli.backup.prune.failure.repo.missing = Falha ao excluir instantâneos antigos: não foi possível encontrar seu destino de backup.

journal.cli.backup.prune.failure.repository.unsupported = Falha ao excluir instantâneos antigos: o repositório nas suas configurações de backup não começa com { $s3_backend } nem { $b2_backend } para corresponder ao tipo de armazenamento.

journal.cli.backup.prune.failure.restic.unavailable = Falha ao excluir instantâneos antigos: o programa de backup { $restic_program } não está disponível.

journal.cli.backup.prune.failure.timeout = Falha ao excluir instantâneos antigos: demorou demais e parou.

journal.cli.backup.prune.failure.unknown.code = Falha ao excluir instantâneos antigos: parou sem informar o motivo ({ $code }).

journal.cli.backup.prune.failure.unreachable = Falha ao excluir instantâneos antigos: não foi possível conectar ao destino.

journal.cli.backup.prune.skipped = Exclusão de instantâneos antigos ignorada (não ativada ou não configurada).

journal.cli.backup.recovery.key.missing = Nenhuma chave de recuperação está definida.

journal.cli.backup.restore.already.set.up = não foi possível iniciar a restauração: seu diário já está configurado, então não é possível restaurar por cima dele. para usar um backup, comece um novo diário e escolha restaurar durante a configuração inicial.

journal.cli.backup.restore.complete = restauração concluída: { $counters }, { $integrity_field }{ $integrity }, { $resume_field }{ $resumable }.

journal.cli.backup.restore.degraded.integrity.failed = a restauração terminou com um problema: { $counters }; o backup não passou na verificação de integridade e pode estar danificado, então seu diário não foi configurado para usar esse backup ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.integrity.unverified = a restauração terminou com um problema: { $counters }; a verificação logo depois não conseguiu confirmar que o backup está íntegro, então seu diário não está configurado para usar esse backup ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.other = a restauração terminou com um problema: { $counters }; a restauração foi concluída com indícios degradados ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.restore.summary.missing = a restauração terminou com um problema: { $counters }; o resumo da restauração estava ausente ou malformado ({ $reason_field }{ $code }).

journal.cli.backup.restore.failed.counters = falha na restauração: { $counters }.

journal.cli.backup.restore.failure.body.rebuild.failed = falha na restauração: não foi possível reconstruir seu diário a partir dos arquivos restaurados; { $counters }.

journal.cli.backup.restore.failure.destination.admission.failed = falha na restauração: não foi possível conectar ao destino do backup; { $counters }.

journal.cli.backup.restore.failure.destination.invalid = falha na restauração: o destino do backup não é válido; { $counters }.

journal.cli.backup.restore.failure.destination.publish.failed = falha na restauração: não foi possível salvar o diário restaurado no destino dele; { $counters }.

journal.cli.backup.restore.failure.full.scan.failed = falha na restauração: uma análise completa do diário restaurado falhou; { $counters }.

journal.cli.backup.restore.failure.insufficient.free.space = falha na restauração: não há espaço livre suficiente para esta restauração, então nada foi alterado; { $counters }.

journal.cli.backup.restore.failure.integrity.check.io.failed = falha na restauração: não foi possível verificar os arquivos restaurados; { $counters }.

journal.cli.backup.restore.failure.integrity.failed = falha na restauração: o backup não passou na verificação de integridade e pode estar danificado, então seu diário não foi configurado para usar esse backup; { $counters }.

journal.cli.backup.restore.failure.integrity.unverified = falha na restauração: a verificação logo depois não conseguiu confirmar que o backup está íntegro, então seu diário ainda não está pronto para uso; { $counters }. execute a mesma restauração novamente ou comece um novo diário.

journal.cli.backup.restore.failure.invalid.key = falha na restauração: a chave de recuperação informada não corresponde a este backup; { $counters }.

journal.cli.backup.restore.failure.journal.already.set.up = falha na restauração: seu diário já está configurado, então não é possível restaurar por cima dele. para usar um backup, comece um novo diário e escolha restaurar durante a configuração inicial; { $counters }.

journal.cli.backup.restore.failure.journal.snapshot.not.found = falha na restauração: nenhum backup do seu diário foi encontrado; { $counters }.

journal.cli.backup.restore.failure.recovery.confirmation.publish.failed = falha na restauração: não foi possível salvar a confirmação de recuperação; { $counters }.

journal.cli.backup.restore.failure.recovery.key.publish.failed = falha na restauração: não foi possível salvar a chave de recuperação; { $counters }.

journal.cli.backup.restore.failure.restic.unavailable = falha na restauração: o programa de backup { $restic_program } não está disponível; { $counters }.

journal.cli.backup.restore.failure.restore.failed = falha na restauração: a restauração não foi concluída; { $counters }.

journal.cli.backup.restore.failure.restore.io.failed = falha na restauração: não foi possível gravar arquivos durante a restauração; { $counters }.

journal.cli.backup.restore.failure.restore.record.failed = falha na restauração: não foi possível registrar o resultado da restauração; { $counters }.

journal.cli.backup.restore.failure.restore.summary.missing = falha na restauração: a restauração terminou, mas o resumo dela está ausente; { $counters }.

journal.cli.backup.restore.failure.snapshot.catalog.invalid = falha na restauração: a lista de backups é inválida; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.failed = falha na restauração: não foi possível obter a lista de backups; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.io.failed = falha na restauração: não foi possível ler a lista de backups; { $counters }.

journal.cli.backup.restore.failure.snapshot.selection.ambiguous = falha na restauração: mais de um backup correspondeu e nenhum pôde ser escolhido automaticamente; { $counters }.

journal.cli.backup.restore.failure.unknown.code = falha na restauração: parou sem informar o motivo ({ $code }); { $counters }.

journal.cli.backup.restore.hosted.choose.ambiguous = o instantâneo '{ $snapshot }' correspondeu a mais de um backup e não pode ser escolhido para a restauração.

journal.cli.backup.restore.hosted.choose.cancelled = restauração cancelada antes da escolha de um backup.

journal.cli.backup.restore.hosted.choose.empty = nenhum backup foi encontrado para esta restauração.

journal.cli.backup.restore.hosted.choose.heading = backups disponíveis:

journal.cli.backup.restore.hosted.choose.invalid = informe um número da lista, um ID de instantâneo ou { $quit } para cancelar.

journal.cli.backup.restore.hosted.choose.missing = nenhum backup correspondente foi encontrado para o instantâneo '{ $snapshot }'.

journal.cli.backup.restore.hosted.choose.noninteractive = há vários backups disponíveis. execute novamente com { $flag } para escolher um.

journal.cli.backup.restore.hosted.choose.prompt = informe o número do backup ou o ID do instantâneo (ou { $quit } para cancelar):

journal.cli.backup.restore.hosted.done = restauração concluída.

journal.cli.backup.restore.hosted.done.snapshot = backup { $snapshot } restaurado.

journal.cli.backup.restore.hosted.error.capability = seu diário não conseguiu iniciar a sessão de restauração.

journal.cli.backup.restore.hosted.error.degraded = a restauração terminou com um problema e precisa de atenção.

journal.cli.backup.restore.hosted.error.failed = falha na restauração.

journal.cli.backup.restore.hosted.error.operation.missing = a restauração parou de informar o estado antes de terminar.

journal.cli.backup.restore.hosted.error.portal.url = seu diário retornou uma URL de aprovação insegura ou ausente.

journal.cli.backup.restore.hosted.error.recovery.mismatch = o instantâneo ou a subárvore solicitados não correspondem à recuperação pendente ({ $snapshot }, { $subtree }).

journal.cli.backup.restore.hosted.error.recovery.not.hosted = seu diário está em pausa, recuperando do seu próprio armazenamento, e não de um backup criptografado operado por { $company }. execute { $cmd } em vez disso.

journal.cli.backup.restore.hosted.error.recovery.state = seu diário está em pausa na recuperação ({ $state }) e não pode começar a restaurar agora um backup criptografado operado por { $company }. execute { $cmd } para verificar.

journal.cli.backup.restore.hosted.error.refused = a restauração foi recusada.

journal.cli.backup.restore.hosted.error.subscription = o backup criptografado ainda não está ativado. termine de ativá-lo no portal de serviços e depois tente a restauração novamente.

journal.cli.backup.restore.hosted.error.timeout = o tempo se esgotou aguardando a aprovação da restauração.

journal.cli.backup.restore.hosted.help = usage: { $cmd }{ $line_break }{ $line_break }restaurar um backup criptografado operado por { $company } durante a configuração inicial ou a recuperação em pausa desse backup, pela conexão local do diário em execução.{ $line_break }{ $line_break }opções:{ $line_break }  { $flag_file }  ler a chave de recuperação de um arquivo{ $line_break }  { $flag_stdin }        ler a chave de recuperação da entrada padrão{ $line_break }  { $flag_snap }           ID do instantâneo a restaurar (ou verificar na recuperação){ $line_break }  { $flag_sub }       verificar a subárvore esperada{ $line_break }  { $flag_wait }       segundos de espera pela aprovação no portal de serviços (padrão 900){ $line_break }  { $flag_poll }      segundos entre as verificações de estado (padrão 2){ $line_break }  { $flag_no_qr }                     não exibir um QR code no terminal{ $line_break }  { $flag_ascii }                  desenhar o QR code do terminal com ASCII simples{ $line_break }  { $flag_json }                      imprimir um único resultado em JSON (o link de aprovação vai para o stderr)

journal.cli.backup.restore.hosted.portal = aprove a restauração no portal de serviços (qualquer navegador): { $url }

journal.cli.backup.restore.hosted.prompt.key = chave de recuperação:

journal.cli.backup.restore.hosted.usage.missing.value = falta o valor de { $flag }.

journal.cli.backup.restore.hosted.usage.positive.int = { $flag } deve ser um número inteiro positivo de segundos.

journal.cli.backup.restore.hosted.usage.unknown = opção ou argumento desconhecido para { $cmd }: { $arg }

journal.cli.backup.restore.hosted.waiting = aguardando aprovação no portal de serviços…

journal.cli.backup.restore.recording.failure.body.rebuild.failed = Também não foi possível registrar o resultado: não foi possível reconstruir seu diário a partir dos arquivos restaurados.

journal.cli.backup.restore.recording.failure.destination.admission.failed = Também não foi possível registrar o resultado: não foi possível conectar ao destino do backup.

journal.cli.backup.restore.recording.failure.destination.invalid = Também não foi possível registrar o resultado: o destino do backup não é válido.

journal.cli.backup.restore.recording.failure.destination.publish.failed = Também não foi possível registrar o resultado: não foi possível salvar o diário restaurado no destino dele.

journal.cli.backup.restore.recording.failure.full.scan.failed = Também não foi possível registrar o resultado: uma análise completa do diário restaurado falhou.

journal.cli.backup.restore.recording.failure.insufficient.free.space = Também não foi possível registrar o resultado: não há espaço livre suficiente para esta restauração, então nada foi alterado.

journal.cli.backup.restore.recording.failure.integrity.check.io.failed = Também não foi possível registrar o resultado: não foi possível verificar os arquivos restaurados.

journal.cli.backup.restore.recording.failure.integrity.failed = Também não foi possível registrar o resultado: o backup não passou na verificação de integridade e pode estar danificado, então seu diário não foi configurado para usar esse backup.

journal.cli.backup.restore.recording.failure.integrity.unverified = Também não foi possível registrar o resultado: a verificação logo depois não conseguiu confirmar que o backup está íntegro, então seu diário ainda não está pronto para uso.

journal.cli.backup.restore.recording.failure.invalid.key = Também não foi possível registrar o resultado: a chave de recuperação informada não corresponde a este backup.

journal.cli.backup.restore.recording.failure.journal.already.set.up = Também não foi possível registrar o resultado: seu diário já está configurado, então não é possível restaurar por cima dele. para usar um backup, comece um novo diário e escolha restaurar durante a configuração inicial.

journal.cli.backup.restore.recording.failure.journal.snapshot.not.found = Também não foi possível registrar o resultado: nenhum backup do seu diário foi encontrado.

journal.cli.backup.restore.recording.failure.recovery.confirmation.publish.failed = Também não foi possível registrar o resultado: não foi possível salvar a confirmação de recuperação.

journal.cli.backup.restore.recording.failure.recovery.key.publish.failed = Também não foi possível registrar o resultado: não foi possível salvar a chave de recuperação.

journal.cli.backup.restore.recording.failure.restic.unavailable = Também não foi possível registrar o resultado: o programa de backup { $restic_program } não está disponível.

journal.cli.backup.restore.recording.failure.restore.failed = Também não foi possível registrar o resultado: a restauração não foi concluída.

journal.cli.backup.restore.recording.failure.restore.io.failed = Também não foi possível registrar o resultado: não foi possível gravar arquivos durante a restauração.

journal.cli.backup.restore.recording.failure.restore.record.failed = Também não foi possível registrar o resultado: não foi possível registrar o resultado da restauração.

journal.cli.backup.restore.recording.failure.restore.summary.missing = Também não foi possível registrar o resultado: a restauração terminou, mas o resumo dela está ausente.

journal.cli.backup.restore.recording.failure.snapshot.catalog.invalid = Também não foi possível registrar o resultado: a lista de backups é inválida.

journal.cli.backup.restore.recording.failure.snapshot.list.failed = Também não foi possível registrar o resultado: não foi possível obter a lista de backups.

journal.cli.backup.restore.recording.failure.snapshot.list.io.failed = Também não foi possível registrar o resultado: não foi possível ler a lista de backups.

journal.cli.backup.restore.recording.failure.snapshot.selection.ambiguous = Também não foi possível registrar o resultado: mais de um backup correspondeu e nenhum pôde ser escolhido automaticamente.

journal.cli.backup.restore.recording.failure.unknown.code = Também não foi possível registrar o resultado: parou sem informar o motivo ({ $code }).

journal.cli.backup.restore.unrecorded = restauração concluída, mas não foi possível registrar o resultado: { $counters } ({ $reason_field }{ $restore_record }).

journal.cli.backup.resume.complete = backup retomado. o próximo backup segue a programação de sempre.

journal.cli.backup.resume.not.paused = o backup não está em pausa.

journal.cli.backup.rotation.failed = Falha na rotação da chave: falha.

journal.cli.backup.rotation.failure.access = Falha na rotação da chave: o destino negou permissão para esta gravação.

journal.cli.backup.rotation.failure.auth.failed = Falha na rotação da chave: a chave de backup não conseguiu abrir o destino.

journal.cli.backup.rotation.failure.binding.invalid = falha na rotação da chave: o vínculo do seu diário com o backup criptografado foi recusado.

journal.cli.backup.rotation.failure.binding.superseded = Falha na rotação da chave: outra cópia do seu diário assumiu o backup criptografado.

journal.cli.backup.rotation.failure.broker.error = Falha na rotação da chave: o serviço de backup operado por { $company } não conseguiu concluir a solicitação.

journal.cli.backup.rotation.failure.broker.unreachable = Falha na rotação da chave: não foi possível conectar ao serviço de backup operado por { $company }.

journal.cli.backup.rotation.failure.bucket.not.found = Falha na rotação da chave: suas credenciais não conseguem abrir o bucket indicado pelo repositório.

journal.cli.backup.rotation.failure.failed = Falha na rotação da chave: parou com um erro.

journal.cli.backup.rotation.failure.journal.path.unresolved = Falha na rotação da chave: não foi possível encontrar seu diário.

journal.cli.backup.rotation.failure.locked = Falha na rotação da chave: o backup no destino está bloqueado, normalmente por uma execução que ainda está em andamento ou que foi interrompida.

journal.cli.backup.rotation.failure.rclone.unavailable = Falha na rotação da chave: o programa { $rclone_program } não está disponível.

journal.cli.backup.rotation.failure.repo.exists = Falha na rotação da chave: já existe um backup lá.

journal.cli.backup.rotation.failure.repo.missing = Falha na rotação da chave: não foi possível encontrar seu destino de backup.

journal.cli.backup.rotation.failure.repository.unsupported = Falha na rotação da chave: o repositório nas suas configurações de backup não começa com { $s3_backend } nem { $b2_backend } para corresponder ao tipo de armazenamento.

journal.cli.backup.rotation.failure.restic.unavailable = Falha na rotação da chave: o programa de backup { $restic_program } não está disponível.

journal.cli.backup.rotation.failure.timeout = Falha na rotação da chave: demorou demais e parou.

journal.cli.backup.rotation.failure.unknown.code = Falha na rotação da chave: parou sem informar o motivo ({ $code }).

journal.cli.backup.rotation.failure.unreachable = Falha na rotação da chave: não foi possível conectar ao destino.

journal.cli.backup.rotation.key = Nova chave de recuperação (anote-a):{ $line_break }{ $key_grid }

journal.cli.backup.rotation.skipped = Rotação da chave de recuperação ignorada (backup não configurado).

journal.cli.backup.run.complete = Backup concluído (instantâneo { $snapshot }).

journal.cli.backup.run.failure.access = Falha no backup: o destino negou permissão para esta gravação.

journal.cli.backup.run.failure.auth.failed = Falha no backup: a chave de backup não conseguiu abrir o destino.

journal.cli.backup.run.failure.binding.invalid = falha no backup: o vínculo do seu diário com o backup criptografado foi recusado.

journal.cli.backup.run.failure.binding.superseded = Falha no backup: outra cópia do seu diário assumiu o backup criptografado.

journal.cli.backup.run.failure.broker.error = Falha no backup: o serviço de backup operado por { $company } não conseguiu concluir a solicitação.

journal.cli.backup.run.failure.broker.unreachable = Falha no backup: não foi possível conectar ao serviço de backup operado por { $company }.

journal.cli.backup.run.failure.bucket.not.found = Falha no backup: suas credenciais não conseguem abrir o bucket indicado pelo repositório.

journal.cli.backup.run.failure.failed = Falha no backup: parou com um erro.

journal.cli.backup.run.failure.journal.path.unresolved = Falha no backup: não foi possível encontrar seu diário.

journal.cli.backup.run.failure.locked = Falha no backup: o backup no destino está bloqueado, normalmente por uma execução que ainda está em andamento ou que foi interrompida.

journal.cli.backup.run.failure.rclone.unavailable = Falha no backup: o programa { $rclone_program } não está disponível.

journal.cli.backup.run.failure.repo.exists = Falha no backup: já existe um backup lá.

journal.cli.backup.run.failure.repo.missing = Falha no backup: não foi possível encontrar seu destino de backup.

journal.cli.backup.run.failure.repository.unsupported = Falha no backup: o repositório nas suas configurações de backup não começa com { $s3_backend } nem { $b2_backend } para corresponder ao tipo de armazenamento.

journal.cli.backup.run.failure.restic.unavailable = Falha no backup: o programa de backup { $restic_program } não está disponível.

journal.cli.backup.run.failure.timeout = Falha no backup: demorou demais e parou.

journal.cli.backup.run.failure.unknown.code = Falha no backup: parou sem informar o motivo ({ $code }).

journal.cli.backup.run.failure.unreachable = Falha no backup: não foi possível conectar ao destino.

journal.cli.backup.run.partial.snapshot.count = { $quantity ->
    [one] Backup parcial (instantâneo { $snapshot }). { $count } arquivo não pôde ser lido, então não está nele. Execute `{ $command }` novamente quando isso for corrigido.
    [many] Backup parcial (instantâneo { $snapshot }). { $count } de arquivos não puderam ser lidos, então não estão nele. Execute `{ $command }` novamente quando isso for corrigido.
   *[other] Backup parcial (instantâneo { $snapshot }). { $count } arquivos não puderam ser lidos, então não estão nele. Execute `{ $command }` novamente quando isso for corrigido.
}

journal.cli.backup.run.partial.snapshot.count.reason = { $quantity ->
    [one] Backup parcial (instantâneo { $snapshot }). { $count } arquivo não pôde ser lido, então não está nele. O primeiro: { $reason }. Execute `{ $command }` novamente quando isso for corrigido.
    [many] Backup parcial (instantâneo { $snapshot }). { $count } de arquivos não puderam ser lidos, então não estão nele. O primeiro: { $reason }. Execute `{ $command }` novamente quando isso for corrigido.
   *[other] Backup parcial (instantâneo { $snapshot }). { $count } arquivos não puderam ser lidos, então não estão nele. O primeiro: { $reason }. Execute `{ $command }` novamente quando isso for corrigido.
}

journal.cli.backup.run.partial.snapshot.unmeasured = Backup parcial (instantâneo { $snapshot }). alguns arquivos não puderam ser lidos, então não estão nele. Execute `{ $command_run }` novamente quando isso for corrigido.

journal.cli.backup.run.partial.unconfirmed.count = { $quantity ->
    [one] Backup parcial. { $count } arquivo não pôde ser lido, então não está nele, e não foi possível confirmar o instantâneo. Execute `{ $command }` novamente quando isso for corrigido.
    [many] Backup parcial. { $count } de arquivos não puderam ser lidos, então não estão nele, e não foi possível confirmar o instantâneo. Execute `{ $command }` novamente quando isso for corrigido.
   *[other] Backup parcial. { $count } arquivos não puderam ser lidos, então não estão nele, e não foi possível confirmar o instantâneo. Execute `{ $command }` novamente quando isso for corrigido.
}

journal.cli.backup.run.partial.unconfirmed.count.reason = { $quantity ->
    [one] Backup parcial. { $count } arquivo não pôde ser lido, então não está nele, e não foi possível confirmar o instantâneo. O primeiro: { $reason }. Execute `{ $command }` novamente quando isso for corrigido.
    [many] Backup parcial. { $count } de arquivos não puderam ser lidos, então não estão nele, e não foi possível confirmar o instantâneo. O primeiro: { $reason }. Execute `{ $command }` novamente quando isso for corrigido.
   *[other] Backup parcial. { $count } arquivos não puderam ser lidos, então não estão nele, e não foi possível confirmar o instantâneo. O primeiro: { $reason }. Execute `{ $command }` novamente quando isso for corrigido.
}

journal.cli.backup.run.partial.unconfirmed.unmeasured = Backup parcial. alguns arquivos não puderam ser lidos, então não estão nele, e não foi possível confirmar o instantâneo. Execute `{ $command_run }` novamente quando isso for corrigido.

journal.cli.backup.run.skipped = Backup ignorado (não ativado ou não configurado).

journal.cli.backup.teardown.backup.only.held = seu backup guarda a única cópia de parte da sua mídia, então nenhuma alteração foi feita no backup. primeiro restaure tudo pela página de backup e depois tente novamente.

journal.cli.backup.teardown.confirm = Recusando excluir o backup sem { $yes_flag }. Isso faz o backup esquecer todos os instantâneos.

journal.cli.backup.teardown.prelaunch.held = não é possível desativar e excluir seu backup por aqui. nenhuma alteração foi feita no backup.

journal.cli.backup.usage.destination = { $command }: erro: argumentos não reconhecidos: { $arguments }

journal.cli.backup.usage.missing.destination = { $command }: erro: os seguintes argumentos são obrigatórios: { $required }

journal.cli.backup.usage.missing.offload = { $command }: erro: os seguintes argumentos são obrigatórios: { $required }

journal.cli.backup.usage.missing.recovery.key = { $command }: erro: os seguintes argumentos são obrigatórios: { $required }

journal.cli.backup.usage.missing.root = { $command }: erro: os seguintes argumentos são obrigatórios: { $required }

journal.cli.backup.usage.offload = { $command }: erro: argumentos não reconhecidos: { $arguments }

journal.cli.backup.usage.recovery.key = { $command }: erro: argumentos não reconhecidos: { $arguments }

journal.cli.backup.usage.root = { $command }: erro: argumentos não reconhecidos: { $arguments }

journal.cli.brain.arguments.invalid = { $command }: erro: argumentos inválidos

journal.cli.brain.busy = Pensamento ocupado: já há uma verificação em andamento

journal.cli.brain.check.config = a verificação do pensamento falhou: não foi possível ler a configuração do diário: { $detail }

journal.cli.brain.check.failure = a verificação do pensamento falhou: { $detail }

journal.cli.brain.check.fingerprint.options = a impressão digital ativa esperada e a ausência esperada são mutuamente exclusivas

journal.cli.brain.check.key.missing = o provedor precisa de uma chave, e seu diário não conseguiu confirmar que o resultado foi salvo.

journal.cli.brain.check.key.rejected = o provedor recusou esta chave, e seu diário não conseguiu confirmar que o resultado foi salvo.

journal.cli.brain.check.open.directory = falha ao abrir o item descendente de diretório plano em { $path }: { $reason }

journal.cli.brain.check.random = não foi possível gerar bytes aleatórios seguros

journal.cli.brain.heading.blocked = Pensamento bloqueado: { $reason }

journal.cli.brain.heading.blocked.component = Pensamento bloqueado: { $reason } ({ $component })

journal.cli.brain.heading.checking = Pensamento em verificação: { $reason }

journal.cli.brain.heading.checking.component = Pensamento em verificação: { $reason } ({ $component })

journal.cli.brain.heading.other = Pensamento { $state }: { $reason }

journal.cli.brain.heading.other.component = Pensamento { $state }: { $reason } ({ $component })

journal.cli.brain.heading.unhealthy = Pensamento sem funcionar: { $reason }

journal.cli.brain.heading.unhealthy.component = Pensamento sem funcionar: { $reason } ({ $component })

journal.cli.brain.heading.unknown = Estado do pensamento desconhecido: { $reason }

journal.cli.brain.heading.unknown.component = Estado do pensamento desconhecido: { $reason } ({ $component })

journal.cli.brain.help.refresh = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }Emitir { $json_format } em vez da saída em texto simples{ $line_break }{ $syntax_continuation_7 }{ $line_break }{ $syntax_continuation_8 }{ $line_break }{ $syntax_continuation_9 }

journal.cli.brain.help.renew = usage: { $syntax }{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }exibir esta mensagem de ajuda e sair

journal.cli.brain.help.root = usage: { $syntax }{ $line_break }{ $line_break }CLI de estado e atualização limitada do cérebro ativo.{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $status }Exibir o estado do cérebro ativo{ $line_break }    { $refresh }Executar uma verificação limitada do cérebro ativo{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_10 }exibir esta mensagem de ajuda e sair

journal.cli.brain.help.status = usage: { $syntax }{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }exibir esta mensagem de ajuda e sair{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }Emitir { $json_format } em vez da saída em texto simples

journal.cli.brain.hold.capacity = a capacidade de suspensão das credenciais está indisponível

journal.cli.brain.hold.invalid.provider = provedor de suspensão das credenciais não aceito

journal.cli.brain.hold.root.changed = a raiz do diário admitida mudou

journal.cli.brain.hold.superseded = a validação da credencial foi substituída por outra

journal.cli.brain.hold.unavailable = o estado da suspensão das credenciais está indisponível

journal.cli.brain.ready.byo = Pensamento pronto: seu próprio modelo

journal.cli.brain.ready.byo.checked = Pensamento pronto: seu próprio modelo, verificado há { $age }

journal.cli.brain.ready.byo.model = Pensamento pronto: seu próprio modelo { $model }

journal.cli.brain.ready.byo.model.checked = Pensamento pronto: seu próprio modelo { $model }, verificado há { $age }

journal.cli.brain.ready.local = Pensamento pronto: pensamento local

journal.cli.brain.ready.local.checked = Pensamento pronto: pensamento local, verificado há { $age }

journal.cli.brain.ready.local.model = Pensamento pronto: pensamento local { $model }

journal.cli.brain.ready.local.model.checked = Pensamento pronto: pensamento local { $model }, verificado há { $age }

journal.cli.brain.ready.other = Pensamento pronto: { $lane }

journal.cli.brain.ready.other.checked = Pensamento pronto: { $lane }, verificado há { $age }

journal.cli.brain.ready.other.model = Pensamento pronto: { $lane } { $model }

journal.cli.brain.ready.other.model.checked = Pensamento pronto: { $lane } { $model }, verificado há { $age }

journal.cli.brain.ready.spp = Pensamento pronto: processamento confidencial

journal.cli.brain.ready.spp.checked = Pensamento pronto: processamento confidencial, prontidão verificada há { $age }

journal.cli.brain.ready.spp.model = Pensamento pronto: processamento confidencial { $model }

journal.cli.brain.ready.spp.model.checked = Pensamento pronto: processamento confidencial { $model }, prontidão verificada há { $age }

journal.cli.brain.ready.unknown = Pensamento pronto: desconhecido

journal.cli.brain.ready.unknown.checked = Pensamento pronto: desconhecido, verificado há { $age }

journal.cli.brain.ready.unknown.model = Pensamento pronto: desconhecido { $model }

journal.cli.brain.ready.unknown.model.checked = Pensamento pronto: desconhecido { $model }, verificado há { $age }

journal.cli.brain.settlement.fingerprint.changed = a chave protegida da impressão digital mudou depois da validação

journal.cli.brain.settlement.publication.changed = a validação da credencial mudou depois da publicação

journal.cli.brain.settlement.root.changed = o caminho admitido do diário mudou

journal.cli.brain.settlement.selection.changed = a seleção de credencial mudou durante a atualização

journal.cli.brain.settlement.unconfirmed = a publicação da validação da credencial não foi confirmada

journal.cli.brain.settlement.validation.changed = a validação da credencial mudou depois da atualização

journal.cli.brain.usage = usage: { $syntax }

journal.cli.brain.validation.checking.aggregate.requires.matching.checking.marker = o agregado em verificação exige um marcador de verificação correspondente

journal.cli.brain.validation.checking.reason.is.not.valid.component.evidence = o motivo da verificação não é um indício de componente válido

journal.cli.brain.validation.component.status.does.not.match.reason.aggregate = o estado do componente não corresponde ao agregado do motivo

journal.cli.brain.validation.detail = { $field }: { $reason }

journal.cli.brain.validation.diagnostic.enum.value.not.allowed = valor de enum de diagnóstico não permitido

journal.cli.brain.validation.diagnostic.key.not.allowed = chave de diagnóstico não permitida

journal.cli.brain.validation.diagnostic.value.must.be.an.enum.string = o valor de diagnóstico deve ser uma string de enum

journal.cli.brain.validation.does.not.match.aggregate.state = não corresponde a { $token_aggregate_state }

journal.cli.brain.validation.expected.sha256.hex.string = era esperada uma string hexadecimal { $token_sha_256 }

journal.cli.brain.validation.is.required.when.status.is.ok = é obrigatório quando o estado é ok

journal.cli.brain.validation.missing.lane.applicable.evidence.without.higher.priority.cause = falta um indício aplicável à faixa sem uma causa de prioridade maior

journal.cli.brain.validation.must.be.a.non.negative.integer = deve ser um inteiro não negativo

journal.cli.brain.validation.must.be.a.sha256.hex.digest = deve ser um digest hexadecimal { $token_sha_256 }

journal.cli.brain.validation.must.be.a.string = deve ser uma string

journal.cli.brain.validation.must.be.a.string.or.null = deve ser uma string ou null

journal.cli.brain.validation.must.be.an.integer = deve ser um inteiro

journal.cli.brain.validation.must.be.an.iso8601.timestamp = deve ser uma data e hora { $token_iso_8601 }

journal.cli.brain.validation.must.be.an.object = deve ser um objeto

journal.cli.brain.validation.must.be.evidence.recordable = deve ser registrável como indício

journal.cli.brain.validation.must.be.non.empty = não pode estar vazio

journal.cli.brain.validation.must.be.null.when.aggregate.state.is.ready = deve ser null quando { $token_aggregate_state } é ready

journal.cli.brain.validation.must.be.provider.key.invalid = deve ser { $token_provider_key_invalid }

journal.cli.brain.validation.must.be.set.when.aggregate.state.is.not.ready = deve ser definido quando { $token_aggregate_state } não é ready

journal.cli.brain.validation.non.ok.evidence.requires.reason = um indício diferente de ok exige um motivo

journal.cli.brain.validation.not.attempted.is.only.valid.for.generate = { $token_not_attempted } só é válido para generate

journal.cli.brain.validation.not.attempted.reason.must.repeat.causal.prerequisite.reason = o motivo de { $token_not_attempted } deve repetir o motivo do pré-requisito causador

journal.cli.brain.validation.not.attempted.requires.a.non.ok.prerequisite = { $token_not_attempted } exige um pré-requisito diferente de ok

journal.cli.brain.validation.ok.evidence.requires.null.reason = um indício ok exige motivo null

journal.cli.brain.validation.prerequisite.renewal.requires.ok.or.declared.failure = a renovação do pré-requisito exige ok ou uma falha declarada

journal.cli.brain.validation.reason.not.allowed.for.evidence.component = motivo não permitido para o componente do indício

journal.cli.brain.validation.record.aggregate.reason.does.not.match.evidence = o agregado/motivo do registro não corresponde ao indício

journal.cli.brain.validation.unknown.field = campo desconhecido

journal.cli.brain.validation.unknown.top.level.field = campo de primeiro nível desconhecido

journal.cli.brain.validation.unknown.value = valor desconhecido

journal.cli.brain.validation.unsupported.binding.version = versão de vínculo não aceita

journal.cli.brain.validation.unsupported.schema.version = versão de esquema não aceita

journal.cli.brain.writer.active.brain.fingerprint.is.unavailable = a impressão digital do cérebro ativo está indisponível

journal.cli.brain.writer.brain.abandon.reason.is.not.recordable.evidence = o motivo do abandono do cérebro não é um indício registrável

journal.cli.brain.writer.brain.fingerprint.changed = a impressão digital do cérebro mudou

journal.cli.brain.writer.brain.fingerprint.key.is.unavailable = a chave da impressão digital do cérebro está indisponível

journal.cli.brain.writer.brain.lane.changed = a faixa do cérebro mudou

journal.cli.brain.writer.brain.prerequisite.evidence.is.unsafe = o indício de pré-requisito do cérebro não é seguro

journal.cli.brain.writer.brain.record.changed.during.inspection = O registro do cérebro mudou durante o exame

journal.cli.brain.writer.brain.refresh.checking.marker.is.absent = o marcador de verificação da atualização do cérebro está ausente

journal.cli.brain.writer.brain.refresh.permit.expired = a permissão de atualização do cérebro expirou

journal.cli.brain.writer.brain.refresh.record.revision.changed = a revisão do registro da atualização do cérebro mudou

journal.cli.brain.writer.brain.refresh.revision.changed = a revisão da atualização do cérebro mudou

journal.cli.brain.writer.brain.refresh.run.id.changed = o id da execução da atualização do cérebro mudou

journal.cli.brain.writer.brain.runtime.failure.marker.changed = o marcador de falha do ambiente de execução do cérebro mudou

journal.cli.brain.writer.configuration.rejection.changed.after.publication = a recusa da configuração mudou depois da publicação

journal.cli.brain.writer.credential.authority.changed.during.inspection = o registro da credencial mudou durante o exame

journal.cli.brain.writer.credential.authority.changed.during.observation = o registro da credencial mudou durante a observação

journal.cli.brain.writer.credential.authority.is.not.an.object = o registro da credencial não é um objeto

journal.cli.brain.writer.credential.authority.is.unreadable = o registro da credencial está ilegível

journal.cli.brain.writer.credential.binding.authority.could.not.be.read.error = não foi possível ler o registro do vínculo da credencial: { $error }

journal.cli.brain.writer.credential.hold.authority.changed = o registro da suspensão da credencial mudou

journal.cli.brain.writer.credential.hold.authority.is.not.an.object = o registro da suspensão da credencial não é um objeto

journal.cli.brain.writer.credential.hold.authority.is.unreadable.error = o registro da suspensão da credencial está ilegível: { $error }

journal.cli.brain.writer.credential.observation.authority.is.not.an.object = o registro da observação da credencial não é um objeto

journal.cli.brain.writer.credential.observation.authority.is.unreadable = o registro da observação da credencial está ilegível

journal.cli.brain.writer.credential.observation.changed.during.refresh = a observação da credencial mudou durante a atualização

journal.cli.brain.writer.credential.observation.changed.during.work = a observação da credencial mudou durante o trabalho

journal.cli.brain.writer.credential.observation.identity.is.invalid = a identidade da observação da credencial é inválida

journal.cli.brain.writer.credential.observation.lacks.original.binding = a observação da credencial não tem o vínculo original

journal.cli.brain.writer.credential.observations.are.not.an.object = as observações da credencial não são um objeto

journal.cli.brain.writer.credential.process.state.changed.during.inspection = o estado do processo da credencial mudou durante o exame

journal.cli.brain.writer.credential.publication.reservation.is.absent = a reserva de publicação da credencial está ausente

journal.cli.brain.writer.credential.rejection.changed.after.publication = a recusa da credencial mudou depois da publicação

journal.cli.brain.writer.credential.rejection.changed.during.refresh = a recusa da credencial mudou durante a atualização

journal.cli.brain.writer.credential.rejection.changed.during.validation = a recusa da credencial mudou durante a validação

journal.cli.brain.writer.field.must.be.an.object = { $field } deve ser um objeto

journal.cli.brain.writer.protected.fingerprint.key.changed.after.rejection = a chave protegida da impressão digital mudou depois da recusa

journal.cli.brain.writer.protected.fingerprint.key.changed.during.admission = a chave protegida da impressão digital mudou durante a admissão

journal.cli.brain.writer.protected.fingerprint.key.changed.during.inspection = a chave protegida da impressão digital mudou durante o exame

journal.cli.brain.writer.protected.fingerprint.key.changed.during.validation = a chave protegida da impressão digital mudou durante a validação

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.a.credential.binding.exists = a chave protegida da impressão digital está ausente enquanto existe um vínculo de credencial

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.credential.authority.exists = a chave protegida da impressão digital está ausente enquanto existe um registro de credencial

journal.cli.brain.writer.protected.fingerprint.key.is.unavailable = a chave protegida da impressão digital está indisponível

journal.cli.brain.writer.reason.is.not.recordable.evidence = o motivo não é um indício registrável

journal.cli.brain.writer.rejected.refresh.receipt.does.not.match.its.probe = o comprovante da atualização recusada não corresponde à sondagem dela

journal.cli.brain.writer.rejection.receipt.root.provider.changed = a raiz/o provedor do comprovante de recusa mudou

journal.cli.brain.writer.settled.credential.observation.changed.during.work = a observação da credencial já confirmada mudou durante o trabalho

journal.cli.brain.writer.validation.result.does.not.match.its.credential = o resultado da validação não corresponde à credencial dele

journal.cli.brain.writer.validation.result.is.not.an.object = o resultado da validação não é um objeto

journal.cli.offload.guidance.changed.retry = a liberação de espaço parou porque seu diário mudou enquanto ela estava em andamento. nada foi removido deste computador. execute-a novamente.

journal.cli.offload.guidance.changed.review = a liberação de espaço parou porque seu diário mudou enquanto ela estava em andamento. nada foi removido deste computador. procure ajuda com este problema.

journal.cli.offload.guidance.clock = não foi possível confirmar o relógio da operação.

journal.cli.offload.guidance.journal = não foi possível confirmar a pasta do seu diário, então a liberação de espaço parou. execute novamente e, se parar de novo, procure ajuda.

journal.cli.offload.guidance.platform = a execução da liberação de espaço não está disponível nesta plataforma.

journal.cli.offload.guidance.start = a liberação de espaço não começou.

journal.cli.offload.guidance.tool = use o comando { $solstone } instalado com a ferramenta de backup que vem no pacote dele.

journal.cli.offload.guidance.unfinished = a liberação de espaço parou antes de terminar. ela não remove um arquivo original até que a cópia dele no seu backup seja verificada. execute novamente e, se parar de novo, procure ajuda.

journal.cli.offload.stopped.archive.activity.busy = liberação de espaço interrompida: outra operação de backup ou restauração já está em andamento.

journal.cli.offload.stopped.archive.activity.unavailable = liberação de espaço interrompida: não foi possível preparar o trabalho de backup ou restauração.

journal.cli.offload.stopped.archive.cancelled = liberação de espaço interrompida: a operação de arquivamento foi cancelada.

journal.cli.offload.stopped.archive.clock.changed = liberação de espaço interrompida: o relógio do arquivamento voltou no tempo.

journal.cli.offload.stopped.archive.configuration.changed = liberação de espaço interrompida: a configuração do arquivamento mudou.

journal.cli.offload.stopped.archive.configuration.unavailable = liberação de espaço interrompida: não foi possível ler a configuração do arquivamento.

journal.cli.offload.stopped.archive.credentials.expired = liberação de espaço interrompida: as credenciais do arquivamento expiraram.

journal.cli.offload.stopped.archive.deadline.exceeded = liberação de espaço interrompida: o prazo da operação de arquivamento foi atingido.

journal.cli.offload.stopped.archive.invalid.credential.expiry = liberação de espaço interrompida: as credenciais do arquivamento têm uma data de expiração inválida.

journal.cli.offload.stopped.archive.invalid.selection = liberação de espaço interrompida: as origens do arquivamento devem ser uma seleção não vazia de caminhos absolutos.

journal.cli.offload.stopped.archive.journal.identity.changed = liberação de espaço interrompida: não foi possível confirmar seu diário.

journal.cli.offload.stopped.archive.not.configured = liberação de espaço interrompida: o backup de arquivamento não está configurado.

journal.cli.offload.stopped.archive.repository.identity.changed = liberação de espaço interrompida: o backup não corresponde mais.

journal.cli.offload.stopped.archive.repository.identity.invalid = liberação de espaço interrompida: não foi possível identificar o backup.

journal.cli.offload.stopped.archive.snapshot.identity.invalid = liberação de espaço interrompida: o arquivamento não retornou uma identidade completa do instantâneo.

journal.cli.offload.stopped.archive.source.unavailable = liberação de espaço interrompida: não foi possível confirmar os arquivos preparados para o arquivamento.

journal.cli.offload.stopped.archive.tool.unavailable = liberação de espaço interrompida: uma ferramenta de arquivamento não está disponível.

journal.cli.offload.stopped.archive.unresolved.activity = liberação de espaço interrompida: seu diário ainda tem trabalhos de backup ou restauração não concluídos.

journal.cli.offload.stopped.creation = liberação de espaço interrompida: a criação das propostas não terminou.

journal.cli.offload.stopped.inputs.io = liberação de espaço interrompida: não foi possível abrir ou ler um arquivo no seu diário.

journal.cli.offload.stopped.inputs.space = liberação de espaço interrompida: não há espaço livre suficiente neste computador ({ $available } livres, { $required } necessários).

journal.cli.offload.stopped.native.start = liberação de espaço interrompida: o início do arquivamento foi recusado (estado { $status }).

journal.cli.offload.stopped.plan.incomplete = liberação de espaço interrompida: a preparação das propostas não terminou.

journal.cli.offload.stopped.planning = liberação de espaço interrompida: não foi possível preparar as propostas dela.

journal.cli.offload.stopped.readback = liberação de espaço interrompida: a leitura da cópia de volta do seu backup falhou.

journal.cli.offload.stopped.readback.credentials.unavailable = liberação de espaço interrompida: as credenciais de leitura do arquivamento não estão disponíveis.

journal.cli.offload.stopped.readback.incomplete.discovery = liberação de espaço interrompida: a varredura do arquivamento não contabilizou todos os nós.

journal.cli.offload.stopped.readback.invalid.selection = liberação de espaço interrompida: o arquivo de arquivamento selecionado é inválido.

journal.cli.offload.stopped.readback.native.failure = liberação de espaço interrompida: não foi possível preparar o arquivo arquivado.

journal.cli.offload.stopped.readback.not.configured = liberação de espaço interrompida: a leitura de arquivos arquivados não está configurada.

journal.cli.offload.stopped.readback.snapshot.node.unavailable = liberação de espaço interrompida: não foi possível confirmar o arquivo arquivado.

journal.cli.offload.stopped.readback.target.root.changed = liberação de espaço interrompida: não foi possível preparar o arquivo no seu diário.

journal.cli.offload.stopped.readback.tool.changed = liberação de espaço interrompida: a ferramenta de arquivamento instalada mudou; tente novamente.

journal.cli.offload.stopped.readback.tool.failed = liberação de espaço interrompida: o comando de leitura do arquivamento falhou.

journal.cli.offload.stopped.readback.tool.unavailable = liberação de espaço interrompida: a ferramenta de arquivamento instalada não está disponível.

journal.cli.offload.stopped.readback.unsupported = liberação de espaço interrompida: a leitura de arquivos arquivados não está disponível nesta plataforma.

journal.cli.offload.stopped.readback.unsupported.backend = liberação de espaço interrompida: este destino de backup não aceita a leitura de arquivos arquivados.

journal.cli.offload.stopped.readback.unsupported.tool.version = liberação de espaço interrompida: a versão da ferramenta de arquivamento instalada não é aceita.

journal.cli.offload.stopped.record = liberação de espaço interrompida: não foi possível salvar o registro dela.

journal.cli.offload.stopped.selection = liberação de espaço interrompida: não foi possível confirmar as gravações selecionadas.

journal.cli.offload.stopped.temporary.copy = liberação de espaço interrompida: não foi possível fazer uma cópia temporária.

journal.cli.offload.stopped.unfinished.work = liberação de espaço interrompida: seu diário ainda tem trabalhos não concluídos.

journal.cli.retention.proposal.eligible = elegibilidade pela política: Eligible { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.proposal.forever = elegibilidade pela política: KeptForever

journal.cli.retention.proposal.no.anchor = elegibilidade pela política: AnchorMissing { $open_brace } anchor: { $anchor } { $close_brace }

journal.cli.retention.proposal.unrecorded = a remoção falhou antes que uma proposta fosse registrada

journal.cli.retention.proposal.young = elegibilidade pela política: TooYoung { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.recovery.activity.binding = não foi possível verificar seu diário, então esta exclusão parou

journal.cli.retention.recovery.activity.busy = seu diário está ocupado com outra tarefa

journal.cli.retention.recovery.activity.hold = outra operação do diário precisa de atenção antes que esta remoção possa continuar

journal.cli.retention.recovery.activity.reserved = este local está reservado para uma operação do diário e não pode ser removido

journal.cli.retention.recovery.path.directory = há uma pasta onde se esperava uma gravação

journal.cli.retention.recovery.path.invalid = o local não indica um arquivo dentro do seu diário

journal.cli.retention.recovery.path.outside = isto não está dentro do seu diário, então foi deixado como estava

journal.cli.retention.recovery.path.permission = não foi possível ler ou remover o arquivo, o que normalmente indica um problema de permissão

journal.cli.retention.recovery.path.unavailable = não foi possível remover o arquivo; o diário ficou sem alterações

journal.cli.retention.recovery.record.prepare = não foi possível preparar o registro desta remoção

journal.cli.retention.recovery.record.write = não foi possível gravar o registro desta remoção

journal.cli.retention.recovery.segment.busy = outro processo está trabalhando neste segmento

journal.cli.retention.recovery.segment.gone = este segmento já foi removido

journal.cli.retention.recovery.segment.live.occupied = algo novo foi gravado onde este segmento estava, então ele foi deixado separado em vez de ser sobrescrito

journal.cli.retention.recovery.segment.missing = não existe esse segmento no seu diário

journal.cli.retention.recovery.segment.staged = este segmento está no meio da remoção e foi separado; ele não aparece na lista com os seus outros segmentos até ela terminar

journal.cli.retention.recovery.segment.unconfirmed = não foi possível confirmar que isto sumiu, então não está sendo informado como removido

journal.cli.retention.recovery.segment.unfinished = uma remoção anterior deste segmento não terminou; é preciso examiná-la antes de tentar esta de novo

journal.cli.retention.removal.uncertain = não foi possível concluir ou confirmar a exclusão. é necessário fazer uma recuperação.

journal.cli.segment.argument.missing = usage: { $syntax }{ $line_break }{ $command }: erro: os seguintes argumentos são obrigatórios: { $input }

journal.cli.segment.argument.unknown = usage: { $syntax }{ $line_break }{ $command }: erro: argumentos não reconhecidos: { $arguments }

journal.cli.segment.check.backward = cadeia para trás

journal.cli.segment.check.chain.no.day = { $prev_segment_key } definido sem { $prev_day_key }

journal.cli.segment.check.chain.no.successor = próximo segmento não encontrado, mas não é o fim do fluxo

journal.cli.segment.check.chain.previous = segmento anterior encontrado

journal.cli.segment.check.chain.start = não há segmento anterior

journal.cli.segment.check.chain.tail = fim do fluxo

journal.cli.segment.check.content.empty = não há { $audio_file }, { $screen_file } nem { $browser_files }

journal.cli.segment.check.content.present = arquivos de conteúdo presentes

journal.cli.segment.check.directory.absent = falta o diretório do segmento

journal.cli.segment.check.directory.exists = o diretório existe

journal.cli.segment.check.directory.missing = falta o diretório

journal.cli.segment.check.forward = cadeia para a frente

journal.cli.segment.check.index = presença no índice

journal.cli.segment.check.index.absent = índice do diário não disponível

journal.cli.segment.check.index.error = erro no índice do diário: { $error } (execute: { $index_command })

journal.cli.segment.check.index.missing = segmento não indexado

journal.cli.segment.check.index.present = segmento indexado

journal.cli.segment.check.marker.exists = { $stream_file } existe

journal.cli.segment.check.marker.invalid = { $stream_file } { $json_format } inválido

journal.cli.segment.check.marker.missing = { $stream_file } ausente

journal.cli.segment.check.marker.no.stream = { $stream_file } sem o campo stream

journal.cli.segment.check.marker.valid = { $stream_file } válido

journal.cli.segment.check.next = próximo segmento { $path }

journal.cli.segment.check.previous.missing = falta o segmento anterior { $path }

journal.cli.segment.day.empty = Nenhum segmento encontrado em { $day }

journal.cli.segment.guard.activity = outra operação do diário precisa de atenção antes que esta alteração possa continuar

journal.cli.segment.guard.binding = não foi possível verificar o diário, então esta alteração está em espera

journal.cli.segment.guard.reserved = este local está reservado para uma operação do diário e não pode ser alterado

journal.cli.segment.help.inspect = usage: { $syntax }{ $break }{ $break }argumentos posicionais:{ $break }{ $option_3 }Caminho do segmento: { $example_path } (por exemplo,{ $break }{ $syntax_line_4 }{ $break }{ $break }opções:{ $break }{ $option_7 }exibir esta mensagem de ajuda e sair{ $break }{ $option_8 }Saída em { $json_format }

journal.cli.segment.help.list = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $break }argumentos posicionais:{ $break }{ $option_5 }Dia no formato { $day_format }{ $break }{ $break }opções:{ $break }{ $option_8 }exibir esta mensagem de ajuda e sair{ $break }{ $option_9 }Filtrar por um fluxo específico{ $break }{ $option_10 }Saída em { $json_format }

journal.cli.segment.help.move = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $syntax_line_3 }{ $break }{ $break }argumentos posicionais:{ $break }{ $option_6 }Caminho do segmento: { $example_path } (por exemplo,{ $break }{ $syntax_line_7 }{ $break }{ $break }opções:{ $break }{ $option_10 }exibir esta mensagem de ajuda e sair{ $break }{ $option_11 }Dia de destino ({ $day_format }){ $break }{ $option_12 }Novo horário ({ $time_format }), mantendo a duração original{ $break }{ $option_13 }Mostrar o plano sem fazer alterações{ $break }{ $option_14 }Mostrar o progresso detalhado

journal.cli.segment.help.top = usage: { $syntax }{ $break }{ $break }Examinar e gerenciar os segmentos do diário{ $break }{ $break }argumentos posicionais:{ $break }{ $syntax_line_5 }{ $break }{ $option_6 }Listar os segmentos de um dia{ $break }{ $option_7 }Mostrar os metadados do segmento{ $break }{ $option_8 }Verificar a integridade do segmento{ $break }{ $option_9 }Mover o segmento para outro dia ou horário{ $break }{ $break }opções:{ $break }{ $option_12 }exibir esta mensagem de ajuda e sair{ $break }{ $option_13 }Ativar a saída detalhada{ $break }{ $option_14 }Ativar o registro de depuração

journal.cli.segment.help.verify = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $break }argumentos posicionais:{ $break }{ $option_4 }Caminho do segmento: { $example_path }{ $break }{ $break }opções:{ $break }{ $option_7 }exibir esta mensagem de ajuda e sair{ $break }{ $option_8 }Verificar todos os segmentos de um dia{ $break }{ $option_9 }Saída em { $json_format }

journal.cli.segment.identity.default = lista de segmentos recusada: o diretório de fluxo nomeado "{ $default_stream }" não pode ser escrito como identidade de registro: { $path }

journal.cli.segment.identity.duplicate = lista de segmentos recusada: vários segmentos compartilham o fluxo { $stream } e a chave { $key }

journal.cli.segment.identity.encoding = lista de segmentos recusada: o caminho do segmento não pode ser representado em { $encoding }: { $path }

journal.cli.segment.identity.refused = lista de segmentos recusada: { $detail }

journal.cli.segment.inspect.chain = Cadeia:

journal.cli.segment.inspect.events = { $quantity ->
    [one] Eventos: { $entries } entrada
    [many] Eventos: { $entries } de entradas
   *[other] Eventos: { $entries } entradas
}

journal.cli.segment.inspect.events.tracts = { $quantity ->
    [one] Eventos: { $entries } entrada ({ $tracts })
    [many] Eventos: { $entries } de entradas ({ $tracts })
   *[other] Eventos: { $entries } entradas ({ $tracts })
}

journal.cli.segment.inspect.files = Arquivos ({ $count }):

journal.cli.segment.inspect.index.error = Índice: erro ({ $error }) - execute: { $index_command }

journal.cli.segment.inspect.index.missing = Índice: não indexado

journal.cli.segment.inspect.index.unavailable = Índice: indisponível

journal.cli.segment.inspect.indexed = { $quantity ->
    [one] Índice: indexado ({ $chunks } bloco)
    [many] Índice: indexado ({ $chunks } de blocos)
   *[other] Índice: indexado ({ $chunks } blocos)
}

journal.cli.segment.inspect.next = próximo: { $next }

journal.cli.segment.inspect.next.none = próximo: (nenhum)

journal.cli.segment.inspect.next.tail = próximo: (fim)

journal.cli.segment.inspect.path = Segmento: { $path }

journal.cli.segment.inspect.prev = anterior: { $previous }

journal.cli.segment.inspect.prev.missing = anterior: { $path } [AUSENTE]

journal.cli.segment.inspect.prev.none = anterior: (nenhum)

journal.cli.segment.inspect.size = Tamanho: { $size }

journal.cli.segment.inspect.stream = Fluxo:    { $stream }

journal.cli.segment.inspect.stream.seq = Fluxo:    { $stream } (seq { $sequence })

journal.cli.segment.inspect.talents = Tarefas de processamento ({ $count }):

journal.cli.segment.inspect.time = Horário:  { $range } ({ $seconds } s)

journal.cli.segment.list.heading.dur = DUR

journal.cli.segment.list.heading.files = ARQS

journal.cli.segment.list.heading.segment = SEGMENTO

journal.cli.segment.list.heading.size = TAMANHO

journal.cli.segment.list.heading.stream = FLUXO

journal.cli.segment.list.heading.talents = TAREFAS

journal.cli.segment.list.heading.time = HORÁRIO

journal.cli.segment.missing = Segmento não encontrado: { $path }

journal.cli.segment.move.day.format = Formato de { $to_day_flag } inválido: { $to_day } (era esperado { $date_format })

journal.cli.segment.move.directory.created = diretório criado: { $path }

journal.cli.segment.move.directory.exists = O destino { $destination } já existe; nenhuma alteração foi feita

journal.cli.segment.move.directory.failed = a etapa 1, de mover o diretório, falhou: { $error }; a origem e o índice continuam sendo a referência

journal.cli.segment.move.directory.moved = diretório movido: { $source } -> { $destination }

journal.cli.segment.move.dry = [simulação] Nenhuma alteração foi feita

journal.cli.segment.move.events.none = não há { $event_file } para reescrever

journal.cli.segment.move.events.rewritten = { $quantity ->
    [one] { $count } linha de { $event_file } reescrita (dia: { $source_day }->{ $destination_day }, segmento: { $source }->{ $destination })
    [many] { $count } de linhas de { $event_file } reescritas (dia: { $source_day }->{ $destination_day }, segmento: { $source }->{ $destination })
   *[other] { $count } linhas de { $event_file } reescritas (dia: { $source_day }->{ $destination_day }, segmento: { $source }->{ $destination })
}

journal.cli.segment.move.exists = O segmento { $segment } já existe em { $day }/{ $stream }. Use { $to_time_flag } para indicar outro horário.

journal.cli.segment.move.fail.ambiguous = { $quantity ->
    [one] a correção do sucessor na etapa 3 ficou inconsistente depois da movimentação: cadeia ambígua: { $count } sucessor ficou sem correção
    [many] a correção do sucessor na etapa 3 ficou inconsistente depois da movimentação: cadeia ambígua: { $count } de sucessores ficaram sem correção
   *[other] a correção do sucessor na etapa 3 ficou inconsistente depois da movimentação: cadeia ambígua: { $count } sucessores ficaram sem correção
}

journal.cli.segment.move.fail.events = a reescrita dos eventos na etapa 2 ficou inconsistente depois da movimentação: { $detail }

journal.cli.segment.move.fail.health.marker = a atualização do marcador de estado na etapa 6 ficou inconsistente depois da movimentação: { $detail }

journal.cli.segment.move.fail.search = a atualização da busca na etapa 5 ficou inconsistente depois da movimentação: não foi possível colocar a atualização da busca na fila: { $error }

journal.cli.segment.move.fail.successor = a correção do sucessor na etapa 3 ficou inconsistente depois da movimentação: { $detail }

journal.cli.segment.move.fail.tail.locked = o reparo do fim do fluxo na etapa 4 ficou inconsistente depois da movimentação: não foi possível bloquear o registro do fluxo

journal.cli.segment.move.fail.tail.malformed = o reparo do fim do fluxo na etapa 4 ficou inconsistente depois da movimentação: registro do fluxo malformado

journal.cli.segment.move.fail.tail.no.record = o reparo do fim do fluxo na etapa 4 ficou inconsistente depois da movimentação: não há registro do fluxo; a identidade não foi reescrita

journal.cli.segment.move.fail.tail.write = o reparo do fim do fluxo na etapa 4 ficou inconsistente depois da movimentação: a publicação atômica falhou

journal.cli.segment.move.markers.touched = marcadores de estado atualizados: { $days }

journal.cli.segment.move.no.duration = A chave do segmento de origem não tem duração

journal.cli.segment.move.no.marker = Não há { $stream_file } no segmento de origem

journal.cli.segment.move.no.slot = Nenhuma posição de segmento disponível perto de { $destination_segment } em { $to_day }

journal.cli.segment.move.plan = Mover: { $source } -> { $destination }

journal.cli.segment.move.plan.ambiguous = { $quantity ->
    [one] sucessor a corrigir: (ambíguo: { $count } sucessor)
    [many] sucessor a corrigir: (ambíguo: { $count } de sucessores)
   *[other] sucessor a corrigir: (ambíguo: { $count } sucessores)
}

journal.cli.segment.move.plan.events = linhas de { $event_file }: { $count }

journal.cli.segment.move.plan.index = blocos do índice: { $chunks }

journal.cli.segment.move.plan.index.error = erro de leitura do índice: { $error } (será feita uma tentativa de excluir e reindexar; execute: { $index_command })

journal.cli.segment.move.plan.markers = marcadores de estado: { $source_day }, { $destination_day }

journal.cli.segment.move.plan.successor = sucessor a corrigir: { $path }

journal.cli.segment.move.plan.tail = sucessor a corrigir: (nenhum - fim do fluxo)

journal.cli.segment.move.running = Executando a movimentação...

journal.cli.segment.move.same = A origem e o destino são iguais

journal.cli.segment.move.search.queued = atualizações da busca na fila

journal.cli.segment.move.stream.mismatch = Fluxo divergente: o caminho diz '{ $path_stream }', mas { $stream_file } diz '{ $marker_stream }'

journal.cli.segment.move.stream.rebuilt = estado do fluxo reconstruído: { $stream }

journal.cli.segment.move.successor.none = nenhum sucessor a corrigir (fim do fluxo)

journal.cli.segment.move.successor.patched = sucessor { $path } corrigido

journal.cli.segment.move.talents = { $command } vai executar de novo as tarefas de processamento diárias nos dias afetados

journal.cli.segment.move.time.format = Formato de { $to_time_flag } inválido: { $time } (era esperado { $time_format })

journal.cli.segment.path.syntax = O caminho do segmento deve ser { $path_form } (por exemplo, { $example })

journal.cli.segment.relocation.deleted = o segmento foi excluído pelo titular

journal.cli.segment.relocation.location = o local do segmento não corresponde à movimentação planejada

journal.cli.segment.relocation.marker = não foi possível ler o marcador

journal.cli.segment.status.pass = OK

journal.cli.segment.verify.day.result = { $quantity ->
    [one] Resumo: { $passed }/{ $total } verificação aprovada
    [many] Resumo: { $passed }/{ $total } de verificações aprovadas
   *[other] Resumo: { $passed }/{ $total } verificações aprovadas
}

journal.cli.segment.verify.input = { $verb } exige um caminho de segmento ou { $day_flag }

journal.cli.segment.verify.result = { $quantity ->
    [one] { $passed }/{ $total } verificação aprovada
    [many] { $passed }/{ $total } de verificações aprovadas
   *[other] { $passed }/{ $total } verificações aprovadas
}

journal.cli.sol.call.activities.day.invalid = Erro: dia inválido '{ $value }'

journal.cli.sol.call.activities.day.missing = Erro: o dia é obrigatório (passe como argumento ou defina { $literal_1 }).

journal.cli.sol.call.activities.empty = Nenhuma atividade encontrada.

journal.cli.sol.call.activities.exists = Erro: a atividade já existe: { $detail }

journal.cli.sol.call.activities.facet.missing = Erro: a faceta é obrigatória (passe como argumento ou defina { $literal_1 }).

journal.cli.sol.call.activities.facet.unknown = Erro: atividade desconhecida para a faceta '{ $facet }': { $activity_type }

journal.cli.sol.call.activities.kind.option = Erro: { $literal_1 } é obrigatório.

journal.cli.sol.call.activities.kind.required = Erro: a atividade é obrigatória.

journal.cli.sol.call.activities.participation.array = Erro: { $literal_1 } deve ser um array

journal.cli.sol.call.activities.participation.confidence = Erro: { $literal_1 }[{ $index }] '{ $literal_2 }' deve ser um número

journal.cli.sol.call.activities.participation.context = Erro: { $literal_1 }[{ $index }] '{ $literal_2 }' deve ser uma string

journal.cli.sol.call.activities.participation.name = Erro: { $literal_1 }[{ $index }] exige uma string não vazia '{ $literal_2 }'

journal.cli.sol.call.activities.participation.object = Erro: { $literal_1 }[{ $index }] deve ser um objeto

journal.cli.sol.call.activities.participation.role = Erro: { $literal_1 }[{ $index }] tem um papel inválido '{ $role }' (deve ser um destes: ['{ $literal_2 }', '{ $literal_3 }', '{ $literal_4 }', '{ $literal_5 }'])

journal.cli.sol.call.activities.participation.source = Erro: { $literal_1 }[{ $index }] tem uma fonte inválida '{ $source }' (deve ser uma destas: ['{ $literal_2 }', '{ $literal_3 }', '{ $literal_4 }', '{ $literal_5 }', '{ $literal_6 }'])

journal.cli.sol.call.activities.patch.disallowed = Erro: campos de atualização não permitidos: { $fields }

journal.cli.sol.call.activities.patch.empty = Erro: a carga de atualização deve incluir pelo menos um campo alterável.

journal.cli.sol.call.activities.range.options = Erro: { $literal_1 } é incompatível com { $literal_2 }/{ $literal_3 }.

journal.cli.sol.call.activities.range.reversed = Erro: { $literal_1 } ({ $end_day }) não pode ser anterior a { $literal_2 } ({ $start_day })

journal.cli.sol.call.activities.segment.invalid = Erro: { $literal_1 } '{ $segment }' inválido (era esperado { $literal_2 })

journal.cli.sol.call.activities.source.create = Erro: { $literal_1 } deve ser '{ $literal_2 }'.

journal.cli.sol.call.activities.source.list = Erro: { $literal_1 } deve ser '{ $literal_2 }' ou '{ $literal_3 }'.

journal.cli.sol.call.activities.span.absent = atividade não encontrada: { $span_id }

journal.cli.sol.call.activities.span.missing = Erro: falta o argumento '{ $literal_1 }'.

journal.cli.sol.call.activities.stdin.json = Erro: { $literal_1 } inválido em stdin: { $error }

journal.cli.sol.call.activities.stdin.object = Erro: era esperado um objeto { $literal_1 } em stdin.

journal.cli.sol.call.activities.title.option = Erro: { $literal_1 } é obrigatório.

journal.cli.sol.call.activities.title.required = Erro: o título é obrigatório.

journal.cli.sol.call.body.coverage = cobertura: { $start } a { $end }

journal.cli.sol.call.body.day = dia: { $day }

journal.cli.sol.call.body.days = dias: { $days }

journal.cli.sol.call.body.entries = entradas: { $count }

journal.cli.sol.call.body.imports = importações: { $imported }

journal.cli.sol.call.body.range = intervalo: { $start } a { $end }

journal.cli.sol.call.body.sources = fontes: { $sources }

journal.cli.sol.call.body.unreadable = não foi possível ler a resposta do app Corpo.

journal.cli.sol.call.facets.accepted = Candidato a faceta '{ $name_key }' aceito como '{ $facet }'.

journal.cli.sol.call.facets.action = resultado de { $action } para '{ $name_key }': { $result }

journal.cli.sol.call.facets.already.accepted = O candidato a faceta '{ $name_key }' já tinha sido aceito.

journal.cli.sol.call.facets.already.dismissed = O candidato a faceta '{ $name_key }' já tinha sido dispensado.

journal.cli.sol.call.facets.candidate = { $name }  [{ $status }]  count={ $count }  last={ $day }

journal.cli.sol.call.facets.dismissed = Candidato a faceta '{ $name_key }' dispensado.

journal.cli.sol.call.facets.empty = Nenhum candidato a faceta encontrado.

journal.cli.sol.call.thinking.attestation.expires = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.observed = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.reason = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.state = { $field_key }: { $value }

journal.cli.sol.call.thinking.continuing = a operação continua no servidor; { $literal_1 } mostra o andamento.

journal.cli.sol.call.thinking.enabled = { $field_key }: { $value }

journal.cli.sol.call.thinking.ended = a operação terminou sem ativar o processamento confidencial; verifique com { $literal_1 }.

journal.cli.sol.call.thinking.lane = faixa ativa: { $lane }

journal.cli.sol.call.thinking.next = próximo: { $literal_1 }

journal.cli.sol.call.thinking.not.ready = não está pronto

journal.cli.sol.call.thinking.operation = operação: { $operation_phase }

journal.cli.sol.call.thinking.portal = continue no navegador { $arrow } { $url }

journal.cli.sol.call.thinking.provenance = { $field_key }: { $value }

journal.cli.sol.call.thinking.ready = pronto

journal.cli.sol.call.thinking.subscribe = { $field_key }: { $url }

journal.cli.sol.call.transcripts.actionable = { $marker } acionável: { $literal_1 }

journal.cli.sol.call.transcripts.day.totals = { $day }  transcripts:{ $n_transcripts } percepts:{ $n_percepts }

journal.cli.sol.call.transcripts.full.raw = Erro: não é possível usar { $literal_1 } e { $literal_2 } juntos.

journal.cli.sol.call.transcripts.heading.percepts = Percepções:

journal.cli.sol.call.transcripts.heading.transcripts = Transcrições:

journal.cli.sol.call.transcripts.length.integer = Erro: a opção { $literal_1 } exige um número inteiro.

journal.cli.sol.call.transcripts.max.integer = Erro: a opção { $literal_1 } exige um número inteiro.

journal.cli.sol.call.transcripts.month.empty = Sem dados para { $month }.

journal.cli.sol.call.transcripts.none = (nenhum)

journal.cli.sol.call.transcripts.pending = { $count ->
    [one] { $indent }{ $start } - { $end } ({ $display_count } segmento pendente em { $starts })
    [many] { $indent }{ $start } - { $end } ({ $display_count } de segmentos pendentes em { $starts })
   *[other] { $indent }{ $start } - { $end } ({ $display_count } segmentos pendentes em { $starts })
    }

journal.cli.sol.call.transcripts.range.flags = Erro: não é possível misturar { $literal_1 }, { $literal_2 } e { $literal_3 }/{ $literal_4 }.

journal.cli.sol.call.transcripts.segments.empty = Nenhum segmento.

journal.cli.sol.call.transcripts.source.flags = Erro: não é possível misturar { $literal_1 }/{ $literal_2 } com opções de fontes individuais.

journal.cli.sol.call.transcripts.speakers.heading = Falantes de { $day }/{ $stream }/{ $segment }:

journal.cli.sol.call.transcripts.start.invalid = Erro: o horário de início deve ser { $literal_1 }.

journal.cli.sol.call.transcripts.tag.owner = { $marker } não acionável: { $literal_1 }

journal.cli.sol.call.transcripts.total.days = { $count ->
    [one] Total: { $display_count } dia com dados
    [many] Total: { $display_count } de dias com dados
   *[other] Total: { $display_count } dias com dados
    }

journal.cli.sol.call.transcripts.truncated = [truncado: { $total } bytes no total, { $literal_1 } { $maximum }]

journal.cli.sol.call.transcripts.unknown.voice = voz desconhecida

journal.cli.sol.call.typer.error = Erro

journal.cli.sol.call.typer.missing.argument = Falta o argumento '{ $name }'.

journal.cli.sol.call.typer.missing.option = Falta a opção '{ $option }'.

journal.cli.sol.call.typer.try = Tente '{ $command } { $literal_1 }' para ver a ajuda.

journal.cli.sol.dispatch.unsupported.command = comando não aceito.

journal.cli.sol.entities.accept.merge.candidate.accept.result.for = resultado da aceitação de { $source_slug } -> { $target_slug }: { $status }

journal.cli.sol.entities.accept.merge.candidate.accepted.merge.candidate = Candidato a mesclagem aceito: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.candidate.already.accepted = O candidato a mesclagem já tinha sido aceito: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.is.permanent = A mesclagem { $merge_id } é permanente.

journal.cli.sol.entities.aka.added.alias.to = Alias '{ $aka_value }' adicionado a '{ $resolved_name }'.

journal.cli.sol.entities.aka.alias.already.exists.for = O alias '{ $aka_value }' já existe para '{ $resolved_name }'.

journal.cli.sol.entities.aka.alias.is.the.first.word = O alias '{ $aka_value }' é a primeira palavra de '{ $resolved_name }' (ignorado).

journal.cli.sol.entities.ambiguities.error.status.must.be.open = Erro: { $option_status } deve ser open ou resolved.

journal.cli.sol.entities.ambiguities.from = { $spacing_2 }de: { $sources }

journal.cli.sol.entities.ambiguities.no.entity.ambiguities.found = Nenhuma ambiguidade de entidade encontrada.

journal.cli.sol.entities.ambiguities.scope.tier = { $ambiguity_id }{ $spacing_2 }{ $name }{ $spacing_2 }[{ $status }]{ $spacing_2 }scope={ $scope }{ $spacing_2 }tier={ $tier }

journal.cli.sol.entities.ambiguities.score = { $spacing_2 }- { $candidate } score={ $score }

journal.cli.sol.entities.attach.entity.already.attached = A entidade '{ $entity }' já estava associada.

journal.cli.sol.entities.attach.entity.attached = Entidade '{ $entity }' associada.

journal.cli.sol.entities.busy = não foi possível atualizar essa entidade agora porque ela estava ocupada. tente novamente em instantes.

journal.cli.sol.entities.delete.approval = Excluir move a entidade e os vínculos dela com facetas para a lixeira; { $option_erase } a apaga de vez. Depois que o titular aprovar, execute novamente com { $option_yes }.

journal.cli.sol.entities.delete.entity.erased = '{ $entity_id }' foi apagada.

journal.cli.sol.entities.delete.entity.error.wasn.t.deleted = Erro: '{ $entity_id }' não foi excluída: { $reason }.

journal.cli.sol.entities.delete.failed.without.reason.error.wasn.t.deleted.it = Erro: '{ $entity_id }' não foi excluída.

journal.cli.sol.entities.detect.entity.detected.for = Entidade '{ $entity_name }' detectada em { $day }.

journal.cli.sol.entities.dismiss.merge.candidate.dismiss.result.for = resultado da dispensa de { $source_slug } -> { $target_slug }: { $status }

journal.cli.sol.entities.dismiss.merge.candidate.dismissed.merge.candidate = Candidato a mesclagem dispensado: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.dismiss.merge.candidate.merge.candidate.already.dismissed = O candidato a mesclagem já tinha sido dispensado: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found = Erro: a entidade '{ $query }' não foi encontrada.

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found.did = Erro: a entidade '{ $query }' não foi encontrada. Você quis dizer: { $labels }

journal.cli.sol.entities.edge.resolution.without.query.empty.error.entity.entity.not.found = Erro: a entidade 'entity' não foi encontrada.

journal.cli.sol.entities.edge.resolution.without.query.suggestions.error.entity.entity.not.found = Erro: a entidade 'entity' não foi encontrada. Você quis dizer: { $labels }

journal.cli.sol.entities.edges.unavailable = Os vínculos não estão disponíveis agora.

journal.cli.sol.entities.entity.error.error.entity.is.hidden = Erro: a entidade '{ $name }' está oculta.

journal.cli.sol.entities.entity.error.error.entity.not.found = Erro: a entidade '{ $name }' não foi encontrada.

journal.cli.sol.entities.entity.error.error.invalid.entity.type = Erro: tipo de entidade inválido '{ $entity_type }'.

journal.cli.sol.entities.entity.versions.merge = { $spacing_2 }merge={ $merge_id } ({ $description })

journal.cli.sol.entities.entity.versions.no.identity.history.for = Não há histórico de identidade de { $entity }.

journal.cli.sol.entities.entity.versions.unknown.no.identity.history.for.entity = Não há histórico de identidade da entidade.

journal.cli.sol.entities.error.without.name.hidden.error.entity.entity.is.hidden = Erro: a entidade 'entity' está oculta.

journal.cli.sol.entities.evidence.default.day.unknown.day = dia-desconhecido

journal.cli.sol.entities.evidence.kind.missing.unknown = desconhecido

journal.cli.sol.entities.history.all.evidence.rows.for = { $quantity ->
    [one] { $total } linha de indícios para { $entity_id } <-> { $peer }:
    [many] { $total } de linhas de indícios para { $entity_id } <-> { $peer }:
   *[other] { $total } linhas de indícios para { $entity_id } <-> { $peer }:
    }

journal.cli.sol.entities.history.no.recorded.connection.history.between = Não há histórico de vínculos registrado entre { $entity_id } e { $peer }.

journal.cli.sol.entities.history.no.visible.rows = { $quantity ->
    [one] { $total } linha de indícios para { $entity_id } <-> { $peer } (mostrando 0):
    [many] { $total } de linhas de indícios para { $entity_id } <-> { $peer } (mostrando 0):
   *[other] { $total } linhas de indícios para { $entity_id } <-> { $peer } (mostrando 0):
    }

journal.cli.sol.entities.history.range.evidence.rows.for.showing = { $quantity ->
    [one] { $total } linha de indícios para { $entity_id } <-> { $peer } (mostrando { $first }-{ $last }):
    [many] { $total } de linhas de indícios para { $entity_id } <-> { $peer } (mostrando { $first }-{ $last }):
   *[other] { $total } linhas de indícios para { $entity_id } <-> { $peer } (mostrando { $first }-{ $last }):
    }

journal.cli.sol.entities.list.attached.attached.entities = { $quantity ->
    [one] { $count } entidade associada:
    [many] { $count } de entidades associadas:
   *[other] { $count } entidades associadas:
    }

journal.cli.sol.entities.list.detected.detected.for.entities = { $quantity ->
    [one] { $count } entidade detectada em { $day }:
    [many] { $count } de entidades detectadas em { $day }:
   *[other] { $count } entidades detectadas em { $day }:
    }

journal.cli.sol.entities.list.hidden.hidden = { $spacing_2 }- { $name } oculta ({ $entity_type }): { $description }

journal.cli.sol.entities.list.no.entities.found = Nenhuma entidade encontrada.

journal.cli.sol.entities.list.visible.row = { $spacing_2 }- { $name } ({ $entity_type }): { $description }

journal.cli.sol.entities.merge.approval = Uma mesclagem não pode ser desfeita. Veja uma prévia sem { $option_commit } e, depois que o titular aprovar, execute novamente com { $option_commit } { $option_yes }.

journal.cli.sol.entities.merge.candidates.facet.detections.needs.last = { $source } -> { $target }{ $spacing_2 }[{ $status }]{ $spacing_2 }facet={ $facet }{ $spacing_2 }detections={ $detections }{ $spacing_2 }needs={ $needs }{ $spacing_2 }last={ $last }

journal.cli.sol.entities.merge.candidates.no.merge.candidates.found = Nenhum candidato a mesclagem encontrado.

journal.cli.sol.entities.merge.failure.default.error.operation.failed = Erro: a operação falhou

journal.cli.sol.entities.merge.preview.aliases.added = { $spacing_2 }aliases adicionados: { $aliases }

journal.cli.sol.entities.merge.preview.emails.added = { $spacing_2 }e-mails adicionados: { $emails }

journal.cli.sol.entities.merge.preview.facet.links.moved.merged = { $spacing_2 }vínculos com facetas: { $moved } movidos, { $merged } mesclados

journal.cli.sol.entities.merge.preview.merge.preview = Prévia da mesclagem:

journal.cli.sol.entities.merge.preview.observations.moved = { $spacing_2 }observações movidas: { $observations }

journal.cli.sol.entities.merge.preview.segment.update.errors = { $spacing_2 }erros na atualização de segmentos: { $errors }

journal.cli.sol.entities.merge.preview.speaker.labels.updated.labels.corrections = { $quantity ->
    [one] { $corrections_quantity ->
        [one] { $spacing_2 }rótulos de falante atualizados: { $labels } rótulo, { $corrections } correção
        [many] { $spacing_2 }rótulos de falante atualizados: { $labels } rótulo, { $corrections } de correções
       *[other] { $spacing_2 }rótulos de falante atualizados: { $labels } rótulo, { $corrections } correções
    }
    [many] { $corrections_quantity ->
        [one] { $spacing_2 }rótulos de falante atualizados: { $labels } de rótulos, { $corrections } correção
        [many] { $spacing_2 }rótulos de falante atualizados: { $labels } de rótulos, { $corrections } de correções
       *[other] { $spacing_2 }rótulos de falante atualizados: { $labels } de rótulos, { $corrections } correções
    }
   *[other] { $corrections_quantity ->
        [one] { $spacing_2 }rótulos de falante atualizados: { $labels } rótulos, { $corrections } correção
        [many] { $spacing_2 }rótulos de falante atualizados: { $labels } rótulos, { $corrections } de correções
       *[other] { $spacing_2 }rótulos de falante atualizados: { $labels } rótulos, { $corrections } correções
    }
    }

journal.cli.sol.entities.merge.preview.this.preview.covers.alias.and = { $spacing_2 }Esta prévia mostra os aliases e e-mails adicionados; a mesclagem também pode mudar vínculos com facetas, notas, rótulos de falante e amostras de voz.

journal.cli.sol.entities.merge.preview.voice.samples.moved.added.total = { $spacing_2 }amostras de voz movidas: { $added } adicionadas, { $total } no total

journal.cli.sol.entities.move.entity.error.facet.from.does.not = Erro: a faceta '{ $from_facet }' ({ $option_from }) não existe.

journal.cli.sol.entities.move.entity.error.facet.to.does.not = Erro: a faceta '{ $to_facet }' ({ $option_to }) não existe.

journal.cli.sol.entities.move.entity.moved.entity.from.to = Entidade '{ $entity_name }' movida de '{ $from_facet }' para '{ $to_facet }'.

journal.cli.sol.entities.neighbor.count = count={ $count }

journal.cli.sol.entities.neighbor.kinds = kinds={ $kinds }

journal.cli.sol.entities.neighbor.score = score={ $score }

journal.cli.sol.entities.network.all.recorded.connections.for = { $quantity ->
    [one] { $total } vínculo registrado para { $entity_id }:
    [many] { $total } de vínculos registrados para { $entity_id }:
   *[other] { $total } vínculos registrados para { $entity_id }:
    }

journal.cli.sol.entities.network.directed.both.directed.out.in = directed=out:{ $out_count }, in:{ $in_count }

journal.cli.sol.entities.network.directed.in.directed.in = directed=in:{ $in_count }

journal.cli.sol.entities.network.directed.out.directed.out = directed=out:{ $out_count }

journal.cli.sol.entities.network.limited.recorded.connections.for.showing = { $quantity ->
    [one] { $total } vínculo registrado para { $entity_id } (mostrando { $shown }):
    [many] { $total } de vínculos registrados para { $entity_id } (mostrando { $shown }):
   *[other] { $total } vínculos registrados para { $entity_id } (mostrando { $shown }):
    }

journal.cli.sol.entities.network.no.recorded.connections.for = Não há vínculos registrados para { $entity_id }.

journal.cli.sol.entities.network.seen.range.seen = seen={ $first }..{ $last }

journal.cli.sol.entities.network.seen.seen = seen={ $day }

journal.cli.sol.entities.observation.error.couldn.t.read.the.moments = não foi possível ler os momentos salvos de '{ $name }': a linha { $line_str } do arquivo não é válida. nada foi alterado.

journal.cli.sol.entities.observations.newest.moments.for.in.newest.first = { $quantity ->
    [one] { $total } momento de '{ $name }' em '{ $facet }', do mais recente para o mais antigo:
    [many] { $total } de momentos de '{ $name }' em '{ $facet }', do mais recente para o mais antigo:
   *[other] { $total } momentos de '{ $name }' em '{ $facet }', do mais recente para o mais antigo:
    }

journal.cli.sol.entities.observations.nothing.with.yet = nada com { $resolved_name } ainda.

journal.cli.sol.entities.observations.oldest.moments.for.in.oldest.first = { $quantity ->
    [one] { $total } momento de '{ $name }' em '{ $facet }', do mais antigo para o mais recente:
    [many] { $total } de momentos de '{ $name }' em '{ $facet }', do mais antigo para o mais recente:
   *[other] { $total } momentos de '{ $name }' em '{ $facet }', do mais antigo para o mais recente:
    }

journal.cli.sol.entities.observations.partial.most.recent.showing.the.most.recent.of = mostrando os { $shown } mais recentes de um total de { $total } momentos de '{ $name }'. adicione { $option_all } para ver todos.

journal.cli.sol.entities.observations.partial.oldest.showing.the.oldest.of.moments = mostrando os { $shown } mais antigos de um total de { $total } momentos de '{ $name }'. adicione { $option_all } para ver todos.

journal.cli.sol.entities.observe.added.added.moments.for.in = { $quantity ->
    [one] adicionado. { $count } momento de '{ $name }' em '{ $facet }'.
    [many] adicionado. { $count } de momentos de '{ $name }' em '{ $facet }'.
   *[other] adicionado. { $count } momentos de '{ $name }' em '{ $facet }'.
    }

journal.cli.sol.entities.observe.your.journal.already.holds.that = seu diário já guarda esse momento de '{ $resolved_name }'. nada foi adicionado.

journal.cli.sol.entities.overview.all.network.overview.edges.across.entities = { $quantity ->
    [one] { $entities_quantity ->
        [one] Visão geral da rede: { $edges } aresta entre { $entities } entidade:
        [many] Visão geral da rede: { $edges } aresta entre { $entities } de entidades:
       *[other] Visão geral da rede: { $edges } aresta entre { $entities } entidades:
    }
    [many] { $entities_quantity ->
        [one] Visão geral da rede: { $edges } de arestas entre { $entities } entidade:
        [many] Visão geral da rede: { $edges } de arestas entre { $entities } de entidades:
       *[other] Visão geral da rede: { $edges } de arestas entre { $entities } entidades:
    }
   *[other] { $entities_quantity ->
        [one] Visão geral da rede: { $edges } arestas entre { $entities } entidade:
        [many] Visão geral da rede: { $edges } arestas entre { $entities } de entidades:
       *[other] Visão geral da rede: { $edges } arestas entre { $entities } entidades:
    }
    }

journal.cli.sol.entities.overview.kinds = Tipos: { $kinds }

journal.cli.sol.entities.overview.limited.network.overview.edges.across.entities = { $quantity ->
    [one] { $entities_quantity ->
        [one] Visão geral da rede: { $edges } aresta entre { $entities } entidade (mostrando { $shown }):
        [many] Visão geral da rede: { $edges } aresta entre { $entities } de entidades (mostrando { $shown }):
       *[other] Visão geral da rede: { $edges } aresta entre { $entities } entidades (mostrando { $shown }):
    }
    [many] { $entities_quantity ->
        [one] Visão geral da rede: { $edges } de arestas entre { $entities } entidade (mostrando { $shown }):
        [many] Visão geral da rede: { $edges } de arestas entre { $entities } de entidades (mostrando { $shown }):
       *[other] Visão geral da rede: { $edges } de arestas entre { $entities } entidades (mostrando { $shown }):
    }
   *[other] { $entities_quantity ->
        [one] Visão geral da rede: { $edges } arestas entre { $entities } entidade (mostrando { $shown }):
        [many] Visão geral da rede: { $edges } arestas entre { $entities } de entidades (mostrando { $shown }):
       *[other] Visão geral da rede: { $edges } arestas entre { $entities } entidades (mostrando { $shown }):
    }
    }

journal.cli.sol.entities.overview.no.recorded.connections.in.the = Não há vínculos registrados no índice de arestas.

journal.cli.sol.entities.overview.type = type={ $entity_type }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.recorded = candidato a mesclagem registrado: { $source } -> { $target }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.updated.status = candidato a mesclagem atualizado: { $source } -> { $target } (estado: { $status })

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.member = Erro: falta a opção obrigatória { $option_member_id }

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.revision = Erro: falta a opção obrigatória { $option_revision }

journal.cli.sol.entities.resolve.ambiguity.group.refusing.to.resolve.this.ambiguity = Recusando resolver este grupo de ambiguidade sem { $option_yes }.

journal.cli.sol.entities.resolve.ambiguity.group.resolved.ambiguities.to = { $quantity ->
    [one] { $count } ambiguidade resolvida para { $entity_id }.
    [many] { $count } de ambiguidades resolvidas para { $entity_id }.
   *[other] { $count } ambiguidades resolvidas para { $entity_id }.
    }

journal.cli.sol.entities.resolve.ambiguity.refusing.to.resolve.this.ambiguity = Recusando resolver esta ambiguidade sem { $option_yes }.

journal.cli.sol.entities.resolve.ambiguity.resolved.to.at = { $ambiguity_id } resolvida para { $entity_id } em { $resolved_at }.

journal.cli.sol.entities.resolve.day.error.day.is.required.pass = Erro: o dia é obrigatório (passe como argumento ou defina { $literal_sol_day }).

journal.cli.sol.entities.resolve.error.error.entity.is.hidden = Erro: a entidade '{ $blocked_name }' está oculta.

journal.cli.sol.entities.resolve.error.error.entity.not.found.did = Erro: a entidade '{ $entity }' não foi encontrada. Você quis dizer: { $names }

journal.cli.sol.entities.resolve.error.error.entity.not.found.in = Erro: a entidade '{ $entity }' não foi encontrada na faceta '{ $facet }'.

journal.cli.sol.entities.resolve.facet.error.facet.is.required.pass = Erro: a faceta é obrigatória (passe como argumento ou defina { $literal_sol_facet }).

journal.cli.sol.entities.restore.review.error.missing.required.option.ambiguity = Erro: falta a opção obrigatória { $option_ambiguity_id }

journal.cli.sol.entities.restore.review.error.missing.required.option.facet = Erro: falta a opção obrigatória { $option_facet }

journal.cli.sol.entities.restore.review.error.missing.required.option.source = Erro: falta a opção obrigatória { $option_source_slug }

journal.cli.sol.entities.restore.review.error.missing.required.option.target = Erro: falta a opção obrigatória { $option_target_slug }

journal.cli.sol.entities.restore.review.error.target.must.be.ambiguity = Erro: { $literal_target } deve ser ambiguity ou merge_candidate

journal.cli.sol.entities.restore.review.refusing.to.restore.review.item = Recusando restaurar o item de revisão sem { $option_yes }.

journal.cli.sol.entities.restore.review.restored.review.item = Item de revisão { $target } restaurado.

journal.cli.sol.entities.restore.version.refusing.to.restore.this.identity = Recusando restaurar esta versão da identidade sem { $option_yes }.

journal.cli.sol.entities.restore.version.restored.from.new.history.version = { $entity_id } restaurada a partir de { $version_id }; nova versão do histórico: { $version }.

journal.cli.sol.entities.review.review.items.ambiguity.card.s = { $quantity ->
    [one] { $ambiguities_quantity ->
    [one] { $candidates_quantity ->
    [one] Itens para revisão: { $cards } cartão de ambiguidade, { $ambiguities } ambiguidade separada, { $candidates } candidato a mesclagem separado.
    [many] Itens para revisão: { $cards } cartão de ambiguidade, { $ambiguities } ambiguidade separada, { $candidates } de candidatos a mesclagem separados.
   *[other] Itens para revisão: { $cards } cartão de ambiguidade, { $ambiguities } ambiguidade separada, { $candidates } candidatos a mesclagem separados.
    }
    [many] { $candidates_quantity ->
    [one] Itens para revisão: { $cards } cartão de ambiguidade, { $ambiguities } de ambiguidades separadas, { $candidates } candidato a mesclagem separado.
    [many] Itens para revisão: { $cards } cartão de ambiguidade, { $ambiguities } de ambiguidades separadas, { $candidates } de candidatos a mesclagem separados.
   *[other] Itens para revisão: { $cards } cartão de ambiguidade, { $ambiguities } de ambiguidades separadas, { $candidates } candidatos a mesclagem separados.
    }
   *[other] { $candidates_quantity ->
    [one] Itens para revisão: { $cards } cartão de ambiguidade, { $ambiguities } ambiguidades separadas, { $candidates } candidato a mesclagem separado.
    [many] Itens para revisão: { $cards } cartão de ambiguidade, { $ambiguities } ambiguidades separadas, { $candidates } de candidatos a mesclagem separados.
   *[other] Itens para revisão: { $cards } cartão de ambiguidade, { $ambiguities } ambiguidades separadas, { $candidates } candidatos a mesclagem separados.
    }
    }
    [many] { $ambiguities_quantity ->
    [one] { $candidates_quantity ->
    [one] Itens para revisão: { $cards } de cartões de ambiguidade, { $ambiguities } ambiguidade separada, { $candidates } candidato a mesclagem separado.
    [many] Itens para revisão: { $cards } de cartões de ambiguidade, { $ambiguities } ambiguidade separada, { $candidates } de candidatos a mesclagem separados.
   *[other] Itens para revisão: { $cards } de cartões de ambiguidade, { $ambiguities } ambiguidade separada, { $candidates } candidatos a mesclagem separados.
    }
    [many] { $candidates_quantity ->
    [one] Itens para revisão: { $cards } de cartões de ambiguidade, { $ambiguities } de ambiguidades separadas, { $candidates } candidato a mesclagem separado.
    [many] Itens para revisão: { $cards } de cartões de ambiguidade, { $ambiguities } de ambiguidades separadas, { $candidates } de candidatos a mesclagem separados.
   *[other] Itens para revisão: { $cards } de cartões de ambiguidade, { $ambiguities } de ambiguidades separadas, { $candidates } candidatos a mesclagem separados.
    }
   *[other] { $candidates_quantity ->
    [one] Itens para revisão: { $cards } de cartões de ambiguidade, { $ambiguities } ambiguidades separadas, { $candidates } candidato a mesclagem separado.
    [many] Itens para revisão: { $cards } de cartões de ambiguidade, { $ambiguities } ambiguidades separadas, { $candidates } de candidatos a mesclagem separados.
   *[other] Itens para revisão: { $cards } de cartões de ambiguidade, { $ambiguities } ambiguidades separadas, { $candidates } candidatos a mesclagem separados.
    }
    }
   *[other] { $ambiguities_quantity ->
    [one] { $candidates_quantity ->
    [one] Itens para revisão: { $cards } cartões de ambiguidade, { $ambiguities } ambiguidade separada, { $candidates } candidato a mesclagem separado.
    [many] Itens para revisão: { $cards } cartões de ambiguidade, { $ambiguities } ambiguidade separada, { $candidates } de candidatos a mesclagem separados.
   *[other] Itens para revisão: { $cards } cartões de ambiguidade, { $ambiguities } ambiguidade separada, { $candidates } candidatos a mesclagem separados.
    }
    [many] { $candidates_quantity ->
    [one] Itens para revisão: { $cards } cartões de ambiguidade, { $ambiguities } de ambiguidades separadas, { $candidates } candidato a mesclagem separado.
    [many] Itens para revisão: { $cards } cartões de ambiguidade, { $ambiguities } de ambiguidades separadas, { $candidates } de candidatos a mesclagem separados.
   *[other] Itens para revisão: { $cards } cartões de ambiguidade, { $ambiguities } de ambiguidades separadas, { $candidates } candidatos a mesclagem separados.
    }
   *[other] { $candidates_quantity ->
    [one] Itens para revisão: { $cards } cartões de ambiguidade, { $ambiguities } ambiguidades separadas, { $candidates } candidato a mesclagem separado.
    [many] Itens para revisão: { $cards } cartões de ambiguidade, { $ambiguities } ambiguidades separadas, { $candidates } de candidatos a mesclagem separados.
   *[other] Itens para revisão: { $cards } cartões de ambiguidade, { $ambiguities } ambiguidades separadas, { $candidates } candidatos a mesclagem separados.
    }
    }
    }

journal.cli.sol.entities.search.activity.unreadable = Não é possível ler a atividade das entidades detectadas. Execute `{ $command }`, repare o registro informado e tente novamente.

journal.cli.sol.entities.search.entities = { $quantity ->
    [one] { $count } entidade:
    [many] { $count } de entidades:
   *[other] { $count } entidades:
    }

journal.cli.sol.entities.search.facets = { $spacing_4 }facetas: { $facets }

journal.cli.sol.entities.search.index.busy = A busca de entidades não está disponível durante a indexação. Tente novamente quando ela terminar.

journal.cli.sol.entities.search.index.stale = O índice de busca de entidades está desatualizado. Execute `{ $command }` e tente novamente.

journal.cli.sol.entities.search.index.unavailable = O índice de busca de entidades não está disponível. Execute `{ $command }` e tente novamente.

journal.cli.sol.entities.sweep.review.completed.entity.review.sweep = Varredura de revisão de entidades concluída.

journal.cli.sol.entities.sweep.review.refusing.to.run.review.sweep = Recusando executar a varredura de revisão sem { $option_yes }.

journal.cli.sol.entities.update.entity.updated = Entidade '{ $resolved_name }' atualizada.

journal.cli.sol.entities.update.entity.updated.for = Entidade '{ $entity }' atualizada em { $day }.

journal.cli.sol.health.activities.count = { $space_2 }{ $activities_count }: { $value }

journal.cli.sol.health.activities.user.edited = { $space_2 }{ $activities_user_edited }: { $value }

journal.cli.sol.health.activities.with.participation = { $space_2 }{ $activities_with_participation }: { $value }

journal.cli.sol.health.activities.with.story = { $space_2 }{ $activities_with_story }: { $value }

journal.cli.sol.health.argument.unexpected = Erro: argumento inesperado { $token }.

journal.cli.sol.health.backlog.days = { $days_quantity ->
    [one] { $space_3 }em { $days } dia
    [many] { $space_3 }em { $days } de dias
   *[other] { $space_3 }em { $days } dias
    }

journal.cli.sol.health.backlog.days.incomplete = { $days_quantity ->
    [one] { $space_3 }em { $days } dia (estado incompleto)
    [many] { $space_3 }em { $days } de dias (estado incompleto)
   *[other] { $space_3 }em { $days } dias (estado incompleto)
    }

journal.cli.sol.health.backlog.media.days = { $media_quantity ->
    [one] { $days_quantity ->
    [one] { $space_2 }{ $media } segmento aguardando o processamento de mídia em { $days } dia
    [many] { $space_2 }{ $media } segmento aguardando o processamento de mídia em { $days } de dias
   *[other] { $space_2 }{ $media } segmento aguardando o processamento de mídia em { $days } dias
    }
    [many] { $days_quantity ->
    [one] { $space_2 }{ $media } de segmentos aguardando o processamento de mídia em { $days } dia
    [many] { $space_2 }{ $media } de segmentos aguardando o processamento de mídia em { $days } de dias
   *[other] { $space_2 }{ $media } de segmentos aguardando o processamento de mídia em { $days } dias
    }
   *[other] { $days_quantity ->
    [one] { $space_2 }{ $media } segmentos aguardando o processamento de mídia em { $days } dia
    [many] { $space_2 }{ $media } segmentos aguardando o processamento de mídia em { $days } de dias
   *[other] { $space_2 }{ $media } segmentos aguardando o processamento de mídia em { $days } dias
    }
    }

journal.cli.sol.health.backlog.media.days.incomplete = { $media_quantity ->
    [one] { $days_quantity ->
    [one] { $space_2 }pelo menos { $media } segmento aguardando o processamento de mídia em { $days } dia (estado incompleto)
    [many] { $space_2 }pelo menos { $media } segmento aguardando o processamento de mídia em { $days } de dias (estado incompleto)
   *[other] { $space_2 }pelo menos { $media } segmento aguardando o processamento de mídia em { $days } dias (estado incompleto)
    }
    [many] { $days_quantity ->
    [one] { $space_2 }pelo menos { $media } de segmentos aguardando o processamento de mídia em { $days } dia (estado incompleto)
    [many] { $space_2 }pelo menos { $media } de segmentos aguardando o processamento de mídia em { $days } de dias (estado incompleto)
   *[other] { $space_2 }pelo menos { $media } de segmentos aguardando o processamento de mídia em { $days } dias (estado incompleto)
    }
   *[other] { $days_quantity ->
    [one] { $space_2 }pelo menos { $media } segmentos aguardando o processamento de mídia em { $days } dia (estado incompleto)
    [many] { $space_2 }pelo menos { $media } segmentos aguardando o processamento de mídia em { $days } de dias (estado incompleto)
   *[other] { $space_2 }pelo menos { $media } segmentos aguardando o processamento de mídia em { $days } dias (estado incompleto)
    }
    }

journal.cli.sol.health.backlog.thinking.days = { $thinking_quantity ->
    [one] { $days_quantity ->
    [one] { $space_2 }{ $thinking } segmento aguardando o pensamento em { $days } dia
    [many] { $space_2 }{ $thinking } segmento aguardando o pensamento em { $days } de dias
   *[other] { $space_2 }{ $thinking } segmento aguardando o pensamento em { $days } dias
    }
    [many] { $days_quantity ->
    [one] { $space_2 }{ $thinking } de segmentos aguardando o pensamento em { $days } dia
    [many] { $space_2 }{ $thinking } de segmentos aguardando o pensamento em { $days } de dias
   *[other] { $space_2 }{ $thinking } de segmentos aguardando o pensamento em { $days } dias
    }
   *[other] { $days_quantity ->
    [one] { $space_2 }{ $thinking } segmentos aguardando o pensamento em { $days } dia
    [many] { $space_2 }{ $thinking } segmentos aguardando o pensamento em { $days } de dias
   *[other] { $space_2 }{ $thinking } segmentos aguardando o pensamento em { $days } dias
    }
    }

journal.cli.sol.health.backlog.thinking.days.incomplete = { $thinking_quantity ->
    [one] { $days_quantity ->
    [one] { $space_2 }pelo menos { $thinking } segmento aguardando o pensamento em { $days } dia (estado incompleto)
    [many] { $space_2 }pelo menos { $thinking } segmento aguardando o pensamento em { $days } de dias (estado incompleto)
   *[other] { $space_2 }pelo menos { $thinking } segmento aguardando o pensamento em { $days } dias (estado incompleto)
    }
    [many] { $days_quantity ->
    [one] { $space_2 }pelo menos { $thinking } de segmentos aguardando o pensamento em { $days } dia (estado incompleto)
    [many] { $space_2 }pelo menos { $thinking } de segmentos aguardando o pensamento em { $days } de dias (estado incompleto)
   *[other] { $space_2 }pelo menos { $thinking } de segmentos aguardando o pensamento em { $days } dias (estado incompleto)
    }
   *[other] { $days_quantity ->
    [one] { $space_2 }pelo menos { $thinking } segmentos aguardando o pensamento em { $days } dia (estado incompleto)
    [many] { $space_2 }pelo menos { $thinking } segmentos aguardando o pensamento em { $days } de dias (estado incompleto)
   *[other] { $space_2 }pelo menos { $thinking } segmentos aguardando o pensamento em { $days } dias (estado incompleto)
    }
    }

journal.cli.sol.health.backlog.thinking.media.days = { $thinking_quantity ->
    [one] { $media_quantity ->
    [one] { $days_quantity ->
    [one] { $space_2 }{ $thinking } segmento aguardando o pensamento, { $media } segmento aguardando o processamento de mídia em { $days } dia
    [many] { $space_2 }{ $thinking } segmento aguardando o pensamento, { $media } segmento aguardando o processamento de mídia em { $days } de dias
   *[other] { $space_2 }{ $thinking } segmento aguardando o pensamento, { $media } segmento aguardando o processamento de mídia em { $days } dias
    }
    [many] { $days_quantity ->
    [one] { $space_2 }{ $thinking } segmento aguardando o pensamento, { $media } de segmentos aguardando o processamento de mídia em { $days } dia
    [many] { $space_2 }{ $thinking } segmento aguardando o pensamento, { $media } de segmentos aguardando o processamento de mídia em { $days } de dias
   *[other] { $space_2 }{ $thinking } segmento aguardando o pensamento, { $media } de segmentos aguardando o processamento de mídia em { $days } dias
    }
   *[other] { $days_quantity ->
    [one] { $space_2 }{ $thinking } segmento aguardando o pensamento, { $media } segmentos aguardando o processamento de mídia em { $days } dia
    [many] { $space_2 }{ $thinking } segmento aguardando o pensamento, { $media } segmentos aguardando o processamento de mídia em { $days } de dias
   *[other] { $space_2 }{ $thinking } segmento aguardando o pensamento, { $media } segmentos aguardando o processamento de mídia em { $days } dias
    }
    }
    [many] { $media_quantity ->
    [one] { $days_quantity ->
    [one] { $space_2 }{ $thinking } de segmentos aguardando o pensamento, { $media } segmento aguardando o processamento de mídia em { $days } dia
    [many] { $space_2 }{ $thinking } de segmentos aguardando o pensamento, { $media } segmento aguardando o processamento de mídia em { $days } de dias
   *[other] { $space_2 }{ $thinking } de segmentos aguardando o pensamento, { $media } segmento aguardando o processamento de mídia em { $days } dias
    }
    [many] { $days_quantity ->
    [one] { $space_2 }{ $thinking } de segmentos aguardando o pensamento, { $media } de segmentos aguardando o processamento de mídia em { $days } dia
    [many] { $space_2 }{ $thinking } de segmentos aguardando o pensamento, { $media } de segmentos aguardando o processamento de mídia em { $days } de dias
   *[other] { $space_2 }{ $thinking } de segmentos aguardando o pensamento, { $media } de segmentos aguardando o processamento de mídia em { $days } dias
    }
   *[other] { $days_quantity ->
    [one] { $space_2 }{ $thinking } de segmentos aguardando o pensamento, { $media } segmentos aguardando o processamento de mídia em { $days } dia
    [many] { $space_2 }{ $thinking } de segmentos aguardando o pensamento, { $media } segmentos aguardando o processamento de mídia em { $days } de dias
   *[other] { $space_2 }{ $thinking } de segmentos aguardando o pensamento, { $media } segmentos aguardando o processamento de mídia em { $days } dias
    }
    }
   *[other] { $media_quantity ->
    [one] { $days_quantity ->
    [one] { $space_2 }{ $thinking } segmentos aguardando o pensamento, { $media } segmento aguardando o processamento de mídia em { $days } dia
    [many] { $space_2 }{ $thinking } segmentos aguardando o pensamento, { $media } segmento aguardando o processamento de mídia em { $days } de dias
   *[other] { $space_2 }{ $thinking } segmentos aguardando o pensamento, { $media } segmento aguardando o processamento de mídia em { $days } dias
    }
    [many] { $days_quantity ->
    [one] { $space_2 }{ $thinking } segmentos aguardando o pensamento, { $media } de segmentos aguardando o processamento de mídia em { $days } dia
    [many] { $space_2 }{ $thinking } segmentos aguardando o pensamento, { $media } de segmentos aguardando o processamento de mídia em { $days } de dias
   *[other] { $space_2 }{ $thinking } segmentos aguardando o pensamento, { $media } de segmentos aguardando o processamento de mídia em { $days } dias
    }
   *[other] { $days_quantity ->
    [one] { $space_2 }{ $thinking } segmentos aguardando o pensamento, { $media } segmentos aguardando o processamento de mídia em { $days } dia
    [many] { $space_2 }{ $thinking } segmentos aguardando o pensamento, { $media } segmentos aguardando o processamento de mídia em { $days } de dias
   *[other] { $space_2 }{ $thinking } segmentos aguardando o pensamento, { $media } segmentos aguardando o processamento de mídia em { $days } dias
    }
    }
    }

journal.cli.sol.health.backlog.thinking.media.days.incomplete = { $thinking_quantity ->
    [one] { $media_quantity ->
    [one] { $days_quantity ->
    [one] { $space_2 }pelo menos { $thinking } segmento aguardando o pensamento, pelo menos { $media } segmento aguardando o processamento de mídia em { $days } dia (estado incompleto)
    [many] { $space_2 }pelo menos { $thinking } segmento aguardando o pensamento, pelo menos { $media } segmento aguardando o processamento de mídia em { $days } de dias (estado incompleto)
   *[other] { $space_2 }pelo menos { $thinking } segmento aguardando o pensamento, pelo menos { $media } segmento aguardando o processamento de mídia em { $days } dias (estado incompleto)
    }
    [many] { $days_quantity ->
    [one] { $space_2 }pelo menos { $thinking } segmento aguardando o pensamento, pelo menos { $media } de segmentos aguardando o processamento de mídia em { $days } dia (estado incompleto)
    [many] { $space_2 }pelo menos { $thinking } segmento aguardando o pensamento, pelo menos { $media } de segmentos aguardando o processamento de mídia em { $days } de dias (estado incompleto)
   *[other] { $space_2 }pelo menos { $thinking } segmento aguardando o pensamento, pelo menos { $media } de segmentos aguardando o processamento de mídia em { $days } dias (estado incompleto)
    }
   *[other] { $days_quantity ->
    [one] { $space_2 }pelo menos { $thinking } segmento aguardando o pensamento, pelo menos { $media } segmentos aguardando o processamento de mídia em { $days } dia (estado incompleto)
    [many] { $space_2 }pelo menos { $thinking } segmento aguardando o pensamento, pelo menos { $media } segmentos aguardando o processamento de mídia em { $days } de dias (estado incompleto)
   *[other] { $space_2 }pelo menos { $thinking } segmento aguardando o pensamento, pelo menos { $media } segmentos aguardando o processamento de mídia em { $days } dias (estado incompleto)
    }
    }
    [many] { $media_quantity ->
    [one] { $days_quantity ->
    [one] { $space_2 }pelo menos { $thinking } de segmentos aguardando o pensamento, pelo menos { $media } segmento aguardando o processamento de mídia em { $days } dia (estado incompleto)
    [many] { $space_2 }pelo menos { $thinking } de segmentos aguardando o pensamento, pelo menos { $media } segmento aguardando o processamento de mídia em { $days } de dias (estado incompleto)
   *[other] { $space_2 }pelo menos { $thinking } de segmentos aguardando o pensamento, pelo menos { $media } segmento aguardando o processamento de mídia em { $days } dias (estado incompleto)
    }
    [many] { $days_quantity ->
    [one] { $space_2 }pelo menos { $thinking } de segmentos aguardando o pensamento, pelo menos { $media } de segmentos aguardando o processamento de mídia em { $days } dia (estado incompleto)
    [many] { $space_2 }pelo menos { $thinking } de segmentos aguardando o pensamento, pelo menos { $media } de segmentos aguardando o processamento de mídia em { $days } de dias (estado incompleto)
   *[other] { $space_2 }pelo menos { $thinking } de segmentos aguardando o pensamento, pelo menos { $media } de segmentos aguardando o processamento de mídia em { $days } dias (estado incompleto)
    }
   *[other] { $days_quantity ->
    [one] { $space_2 }pelo menos { $thinking } de segmentos aguardando o pensamento, pelo menos { $media } segmentos aguardando o processamento de mídia em { $days } dia (estado incompleto)
    [many] { $space_2 }pelo menos { $thinking } de segmentos aguardando o pensamento, pelo menos { $media } segmentos aguardando o processamento de mídia em { $days } de dias (estado incompleto)
   *[other] { $space_2 }pelo menos { $thinking } de segmentos aguardando o pensamento, pelo menos { $media } segmentos aguardando o processamento de mídia em { $days } dias (estado incompleto)
    }
    }
   *[other] { $media_quantity ->
    [one] { $days_quantity ->
    [one] { $space_2 }pelo menos { $thinking } segmentos aguardando o pensamento, pelo menos { $media } segmento aguardando o processamento de mídia em { $days } dia (estado incompleto)
    [many] { $space_2 }pelo menos { $thinking } segmentos aguardando o pensamento, pelo menos { $media } segmento aguardando o processamento de mídia em { $days } de dias (estado incompleto)
   *[other] { $space_2 }pelo menos { $thinking } segmentos aguardando o pensamento, pelo menos { $media } segmento aguardando o processamento de mídia em { $days } dias (estado incompleto)
    }
    [many] { $days_quantity ->
    [one] { $space_2 }pelo menos { $thinking } segmentos aguardando o pensamento, pelo menos { $media } de segmentos aguardando o processamento de mídia em { $days } dia (estado incompleto)
    [many] { $space_2 }pelo menos { $thinking } segmentos aguardando o pensamento, pelo menos { $media } de segmentos aguardando o processamento de mídia em { $days } de dias (estado incompleto)
   *[other] { $space_2 }pelo menos { $thinking } segmentos aguardando o pensamento, pelo menos { $media } de segmentos aguardando o processamento de mídia em { $days } dias (estado incompleto)
    }
   *[other] { $days_quantity ->
    [one] { $space_2 }pelo menos { $thinking } segmentos aguardando o pensamento, pelo menos { $media } segmentos aguardando o processamento de mídia em { $days } dia (estado incompleto)
    [many] { $space_2 }pelo menos { $thinking } segmentos aguardando o pensamento, pelo menos { $media } segmentos aguardando o processamento de mídia em { $days } de dias (estado incompleto)
   *[other] { $space_2 }pelo menos { $thinking } segmentos aguardando o pensamento, pelo menos { $media } segmentos aguardando o processamento de mídia em { $days } dias (estado incompleto)
    }
    }
    }

journal.cli.sol.health.backlog.unavailable = { $space_2 }Estado da análise de segmentos indisponível

journal.cli.sol.health.consumer = Sinais de quem usa os dados

journal.cli.sol.health.coverage.ratio = { $space_2 }{ $coverage_ratio }: { $value }

journal.cli.sol.health.facets.silent.past.day = { $space_2 }{ $facets_silent_24h }: { $value }

journal.cli.sol.health.facets.with.recent.capture = { $space_2 }{ $facets_with_recent_capture }: { $value }

journal.cli.sol.health.hours.total = { $space_2 }{ $hours_total }: { $value }

journal.cli.sol.health.hours.with.capture = { $space_2 }{ $hours_with_capture }: { $value }

journal.cli.sol.health.index = { $space_2 }search_index: { $state } (stale { $stale }, missing { $missing }, orphaned { $orphaned }, failed { $failed })

journal.cli.sol.health.index.activity.at = { $space_2 }{ $index_activity_at }: { $value }

journal.cli.sol.health.intake = Recepção

journal.cli.sol.health.last.segment.at = { $space_2 }{ $last_segment_at }: { $value }

journal.cli.sol.health.none = { $space_2 }nenhum

journal.cli.sol.health.notes = Notas

journal.cli.sol.health.profile.entities.total = { $space_2 }{ $profile_entities_total }: { $value }

journal.cli.sol.health.range = Intervalo: { $start } -> { $end }

journal.cli.sol.health.silent = Detalhes das facetas sem atividade

journal.cli.sol.health.synthesis = Síntese

journal.cli.sol.health.talent.degraded.outputs.past.day = { $space_2 }{ $talent_degraded_outputs_24h }: { $value }

journal.cli.sol.health.talent.run.failures.past.day = { $space_2 }{ $talent_run_failures_24h }: { $value }

journal.cli.sol.help.apps = Apps ({ $invocation }):

journal.cli.sol.help.authority = Autoridade: { $path }

journal.cli.sol.help.command.activities.create = Criar um novo registro sintético de atividade a partir de opções { $argv } ou de { $json } em { $stdin }.

journal.cli.sol.help.command.activities.get = Buscar um registro de atividade pelo ID.

journal.cli.sol.help.command.activities.list = Listar os registros de atividade de um dia ou de um intervalo de dias, incluindo o primeiro e o último.

journal.cli.sol.help.command.activities.mute = Ocultar um registro de atividade sem excluí-lo.

journal.cli.sol.help.command.activities.unmute = Restaurar um registro de atividade ocultado anteriormente.

journal.cli.sol.help.command.activities.update = Aplicar uma opção { $argv } ou um patch { $json } por { $stdin } a um registro de atividade.

journal.cli.sol.help.command.awareness.imports = Ler ou atualizar o estado do acompanhamento das importações.

journal.cli.sol.help.command.awareness.log = Acrescentar uma entrada ao registro de percepção do dia.

journal.cli.sol.help.command.awareness.log.read = Ler as entradas do registro de percepção do dia.

journal.cli.sol.help.command.awareness.status = Mostrar o estado atual da percepção.

journal.cli.sol.help.command.body.day = Mostrar um dia de dados corporais importados.

journal.cli.sol.help.command.body.status = Mostrar o estado dos dados corporais importados.

journal.cli.sol.help.command.body.window = Mostrar o contexto corporal importado de um intervalo de tempo.

journal.cli.sol.help.command.entities.accept.merge.candidate = Ver a prévia ou aceitar um candidato a mesclagem de entidades registrado.

journal.cli.sol.help.command.entities.aka = Adicionar um alias a uma entidade associada.

journal.cli.sol.help.command.entities.ambiguities = Listar as ambiguidades de resolução de entidades que podem ser revisadas.

journal.cli.sol.help.command.entities.attach = Associar uma entidade permanentemente a uma faceta.

journal.cli.sol.help.command.entities.delete = Mover uma entidade e os vínculos dela com facetas para a lixeira; { $erase_flag } a apaga imediatamente. Com { $erase_flag }, { $from_backups_flag } também a remove dos seus backups e { $not_from_backups_flag } a mantém lá. Sem nenhuma dessas duas, quem decide é a configuração da lixeira.

journal.cli.sol.help.command.entities.detect = Registrar uma entidade detectada em um dia de uma faceta.

journal.cli.sol.help.command.entities.dismiss.merge.candidate = Dispensar um candidato a mesclagem de entidades registrado.

journal.cli.sol.help.command.entities.entity.history = Mostrar as versões persistentes da identidade (não o histórico de relações).

journal.cli.sol.help.command.entities.history = Mostrar os indícios de vínculo registrados para um par de entidades.

journal.cli.sol.help.command.entities.list = Listar as entidades de uma faceta.

journal.cli.sol.help.command.entities.merge = Planejar ou efetivar uma mesclagem de entidades do diário.

journal.cli.sol.help.command.entities.merge.candidates = Listar os candidatos a mesclagem de entidades registrados.

journal.cli.sol.help.command.entities.move = Mover uma entidade de uma faceta para outra.

journal.cli.sol.help.command.entities.network = Mostrar os vínculos registrados a um passo de uma entidade.

journal.cli.sol.help.command.entities.observations = Listar as observações de uma entidade associada.

journal.cli.sol.help.command.entities.observe = Adicionar uma observação a uma entidade associada.

journal.cli.sol.help.command.entities.overview = Mostrar uma visão geral de todos os vínculos registrados.

journal.cli.sol.help.command.entities.record.merge.candidate = Registrar uma proposta de mesclagem de entidades (variante de origem -> destino canônico).

journal.cli.sol.help.command.entities.resolve.ambiguity = Resolver ou substituir uma escolha de ambiguidade salva.

journal.cli.sol.help.command.entities.resolve.ambiguity.group = Resolver um grupo de cartões de ambiguidade de um candidato a entidade.

journal.cli.sol.help.command.entities.restore.review = Restaurar um item de revisão separado ou desfazer uma escolha automática.

journal.cli.sol.help.command.entities.restore.version = Restaurar uma versão comum da identidade.

journal.cli.sol.help.command.entities.review = Listar os cartões de revisão de entidades agrupados e os itens separados.

journal.cli.sol.help.command.entities.search = Buscar entidades por texto, tipo, faceta ou atividade.

journal.cli.sol.help.command.entities.sweep.review = Executar a varredura da política de revisão de entidades.

journal.cli.sol.help.command.entities.update = Atualizar a descrição de uma entidade.

journal.cli.sol.help.command.facets.accept = Aceitar um candidato a faceta em revisão.

journal.cli.sol.help.command.facets.dismiss = Dispensar um candidato a faceta em revisão.

journal.cli.sol.help.command.facets.list.candidates = Listar os candidatos a faceta registrados para revisão.

journal.cli.sol.help.command.health.for.range = Gerar o relatório de confiança dos dados do diário para um intervalo de dias, incluindo o primeiro e o último.

journal.cli.sol.help.command.health.full = Gerar o relatório completo de confiança dos dados do diário de um dia.

journal.cli.sol.help.command.health.pipeline = Camada fina sobre { $pipeline_module }. Para verificações de confiança dos dados do diário, use `{ $summary_verb }` / `{ $full_verb }` / `{ $for_range_verb }`.

journal.cli.sol.help.command.health.summary = Resumir os sinais de confiança dos dados do diário de um dia.

journal.cli.sol.help.command.import.top.level = Importar mídia pelo diário

journal.cli.sol.help.command.journal.agents = Listar as saídas de agentes disponíveis de um dia.

journal.cli.sol.help.command.journal.facet.create = Criar uma nova faceta.{ $line_break }{ $line_break }{ $consent_flag } registra no registro de auditoria da faceta que o titular aprovou isso. Um{ $line_break }agente passa essa opção depois que o titular aprova uma alteração proposta pelo agente, e não{ $line_break }numa alteração pedida pelo titular. Ela não muda o que é criado.

journal.cli.sol.help.command.journal.facet.delete = Mover uma faceta e tudo o que há nela para a lixeira, de onde é possível recuperar até que seja apagada.{ $line_break }{ $line_break }{ $yes_flag } é obrigatória; sem ela, o comando se recusa a executar. Toda exclusão é registrada no{ $line_break }registro de ações do diário como aprovada pelo titular, e { $consent_flag } é aceita, mas não muda{ $line_break }nada.

journal.cli.sol.help.command.journal.facet.mute = Pausar uma faceta (ocultar das listagens padrão).

journal.cli.sol.help.command.journal.facet.rename = Renomear uma faceta.{ $line_break }{ $line_break }{ $consent_flag } registra no registro de auditoria da faceta que o titular aprovou isso. Um{ $line_break }agente passa essa opção depois que o titular aprova uma alteração proposta pelo agente, e não{ $line_break }numa alteração pedida pelo titular. Ela não muda a renomeação.

journal.cli.sol.help.command.journal.facet.show = Mostrar o resumo da faceta.

journal.cli.sol.help.command.journal.facet.unmute = Reativar uma faceta (mostrar nas listagens padrão).

journal.cli.sol.help.command.journal.facet.update = Atualizar a configuração da faceta.

journal.cli.sol.help.command.journal.facets = Listar as facetas.

journal.cli.sol.help.command.journal.import = Mostrar todos os metadados de uma única importação.

journal.cli.sol.help.command.journal.imports = Listar as importações recentes com os metadados.

journal.cli.sol.help.command.journal.read = Ler o conteúdo completo de uma saída de agente.

journal.cli.sol.help.command.journal.retention.config = Mostrar ou atualizar a configuração de retenção.

journal.cli.sol.help.command.journal.retention.list = Listar a mídia original pronta para remoção.

journal.cli.sol.help.command.journal.search = Buscar no índice do diário.{ $line_break }{ $line_break }Use de 2 a 4 termos de conteúdo em vez de perguntas em linguagem natural; palavras interrogativas{ $line_break }como { $example_terms } só geram ruído neste índice de palavras-chave/{ $bm25 }. Sintaxe: { $or_operator } para{ $line_break }qualquer um dos termos, frases entre aspas para o texto exato e { $wildcard } para buscar por prefixo.{ $line_break }{ $n_flag }/{ $limit_flag } é o máximo de resultados por dia. Os resultados são agrupados por dia,{ $line_break }do mais recente para o mais antigo, com até 20 dias por página. { $offset_flag } pula dias. { $d_flag }/{ $day_flag } é um único{ $line_break }dia exato e não pode ser combinado com { $day_from_flag } nem { $day_to_flag }. Quando nada{ $line_break }corresponde a todos os termos dentro dos outros filtros (faceta, agente, fluxo, faixa{ $line_break }de horário) no diário inteiro, a resposta é marcada como { $relaxed } e esses{ $line_break }resultados são correspondências mais fracas; essa avaliação acontece antes do filtro de data, então um{ $line_break }dia ou intervalo vazio não significa que o intervalo nunca mencione os termos. Amplie a busca{ $line_break }retirando termos, depois com { $or_operator }, depois com { $wildcard }. { $json_flag } não muda a saída,{ $line_break }porque ela é { $json } de qualquer forma.{ $line_break }Leia um resultado conforme a última indexação com `{ $command }`. Copie os três campos do mesmo resultado; não use o id de exibição dele como caminho de arquivo.

journal.cli.sol.help.command.journal.storage.summary = Mostrar o resumo do armazenamento do diário.

journal.cli.sol.help.command.link.authorized.clients = Listar todos os certificados de cliente autorizados: impressão digital, rótulo, visto pela última vez (lista simples).

journal.cli.sol.help.command.link.confirm = confirmar a marca do diário de um pareamento que está esperando por isso

journal.cli.sol.help.command.link.join = conectar-se a um { $solstone } com um código curto ou link de pareamento

journal.cli.sol.help.command.link.list = Exibir cada dispositivo pareado com o horário em que foi visto pela última vez.

journal.cli.sol.help.command.link.local.network.close = Fechar o seu diário para os dispositivos da sua rede.

journal.cli.sol.help.command.link.local.network.open = Abrir o seu diário para os dispositivos da sua rede.

journal.cli.sol.help.command.link.local.network.status = Mostrar se o seu diário está aberto para os dispositivos da sua rede.

journal.cli.sol.help.command.link.observer.pause = pausar os dispositivos pareados (ainda não disponível).

journal.cli.sol.help.command.link.open = abrir no navegador um diário que está sendo servido

journal.cli.sol.help.command.link.pair = Iniciar um link de pareamento, exibir credenciais prontas para a conexão e, opcionalmente, aguardar.

journal.cli.sol.help.command.link.private.link.disable = Desativar a rede privada.

journal.cli.sol.help.command.link.private.link.setup = Configurar a rede privada.

journal.cli.sol.help.command.link.private.link.status = Mostrar o estado da rede privada.

journal.cli.sol.help.command.link.serve = servir um diário pareado pela ponte local do link

journal.cli.sol.help.command.link.set.label = Definir ou limpar o rótulo que o titular deu a um dispositivo pareado.

journal.cli.sol.help.command.link.status = Informar a inscrição, o estado do { $listen_ws }, o número de túneis ativos e o endpoint do retransmissor.

journal.cli.sol.help.command.link.top.level.status = mostrar o estado do link e a versão observada do diário remoto

journal.cli.sol.help.command.link.unpair = Revogar um dispositivo pareado. A próxima reconexão desse dispositivo falha no handshake { $tls }.

journal.cli.sol.help.command.moved.navigate = Movido para `{ $command }`.

journal.cli.sol.help.command.settings.convey.status = Mostrar o estado da rede do { $convey } e da URL do painel.

journal.cli.sol.help.command.settings.identity.set = Atualizar a identidade do titular do diário.

journal.cli.sol.help.command.settings.identity.show = Mostrar a configuração de identidade do diário.

journal.cli.sol.help.command.settings.keys.clear = Limpar uma chave de API da configuração do diário.

journal.cli.sol.help.command.settings.keys.set = Definir uma chave de API na configuração do diário.

journal.cli.sol.help.command.settings.keys.show = Mostrar o estado das chaves de API configuradas.

journal.cli.sol.help.command.settings.keys.validate = Validar todas as chaves de API configuradas sem salvar os resultados por padrão.

journal.cli.sol.help.command.settings.processing.set = Definir o modo de processamento adiado e a janela para esvaziar a fila.

journal.cli.sol.help.command.settings.processing.show = Mostrar as configurações de processamento adiado em vigor.

journal.cli.sol.help.command.settings.show = Mostrar um resumo das configurações do diário.

journal.cli.sol.help.command.settings.transcribe.set.backend = Definir o mecanismo de transcrição.

journal.cli.sol.help.command.settings.transcribe.show = Mostrar a configuração do mecanismo de transcrição.

journal.cli.sol.help.command.speakers.attribute.segment = Executar a atribuição de falantes (camadas 1-3) em um único segmento.{ $line_break }{ $line_break }Classifica cada frase usando a detecção do titular, heurísticas estruturais{ $line_break }e a comparação acústica de impressões de voz.  Opcionalmente, grava { $labels_file }{ $line_break }e acumula impressões de voz de alta confiança.

journal.cli.sol.help.command.speakers.backfill = Executar a atribuição de falantes em todos os segmentos que têm representações vetoriais.{ $line_break }{ $line_break }Processa os segmentos do mais antigo para o mais recente, para formar impressões de voz progressivamente.{ $line_break }Pula os segmentos que já têm { $labels_file } (é seguro executar de novo).

journal.cli.sol.help.command.speakers.backfill.last.seen = Processar o que ficou para trás em { $last_seen_field } nas linhas de metadados de impressões de voz que já existem.

journal.cli.sol.help.command.speakers.backfill.resume = Retomar, na atribuição de falantes, uma operação de processar o que ficou para trás que foi interrompida ou falhou.

journal.cli.sol.help.command.speakers.backfill.status = Mostrar o estado de uma operação de processar o que ficou para trás na atribuição de falantes.

journal.cli.sol.help.command.speakers.bootstrap = Inicializar impressões de voz a partir de segmentos com um único falante.{ $line_break }{ $line_break }Procura no diário inteiro os segmentos em que { $speakers_file } lista exatamente{ $line_break }um falante. Nesses segmentos, todas as representações vetoriais que não são do titular pertencem a esse{ $line_break }falante. Salva essas representações como impressões de voz, usando o centroide do titular para{ $line_break }subtrair a voz do titular.

journal.cli.sol.help.command.speakers.build.from.tags = Criar o centroide da voz do titular a partir das etiquetas manuais validadas do titular.

journal.cli.sol.help.command.speakers.confirm.owner = Confirmar no navegador o candidato à voz do titular.{ $line_break }{ $line_break }O { $confirm_verb } nativo não salva um centroide. Revise e confirme os candidatos no navegador, em { $speakers_page }.

journal.cli.sol.help.command.speakers.correct = Corrigir imediatamente uma atribuição de falante.

journal.cli.sol.help.command.speakers.day.segments = Listar os segmentos de um dia para revisão de falantes.

journal.cli.sol.help.command.speakers.detect = Executar a detecção de candidato à voz do titular.

journal.cli.sol.help.command.speakers.discover = Descobrir falantes desconhecidos que se repetem entre segmentos.

journal.cli.sol.help.command.speakers.dismiss.cluster = Dispensar das listagens um agrupamento descoberto atual.

journal.cli.sol.help.command.speakers.dismissals = Listar as dispensas consolidadas de agrupamentos de falantes.

journal.cli.sol.help.command.speakers.identify = Identificar um agrupamento descoberto de falante desconhecido.

journal.cli.sol.help.command.speakers.identify.operation = Mostrar uma operação de identificação de falante, com dados omitidos.

journal.cli.sol.help.command.speakers.identify.operations = Listar as operações de identificação de falantes, com dados omitidos.

journal.cli.sol.help.command.speakers.identify.undo = Desfazer uma operação de identificação de falante já efetivada.

journal.cli.sol.help.command.speakers.keep.separate.list = Listar as afirmações consolidadas de manter falantes separados.

journal.cli.sol.help.command.speakers.link.import = Associar o nome de um participante de importação como alias de uma entidade existente.

journal.cli.sol.help.command.speakers.merge.names = Mesclar uma variante de nome de falante em uma entidade canônica.

journal.cli.sol.help.command.speakers.owner.ready = verificar se a detecção da voz do titular está pronta para ser mostrada.

journal.cli.sol.help.command.speakers.presence = Mostrar quem estava por perto de um agrupamento descoberto de voz desconhecida.

journal.cli.sol.help.command.speakers.propagate.correction = Ver a prévia ou aplicar a propagação de uma correção em um escopo definido.{ $line_break }{ $line_break }A reversão usa o mesmo comando, com os dois ids de falante trocados.

journal.cli.sol.help.command.speakers.rebuild.owner = Recriar o centroide da voz do titular a partir das etiquetas manuais atuais do titular.

journal.cli.sol.help.command.speakers.reject.owner = Rejeitar a geração exibida do candidato à voz do titular.

journal.cli.sol.help.command.speakers.repair = Reparar a contaminação de falantes que não são { $person_type }, sem reaprender com ela.{ $line_break }{ $line_break }Examina identidades e impressões de voz, remove a contaminação de impressões de voz que não são { $person_type }{ $line_break }e atualiza os rótulos dos segmentos com uma nova atribuição, no estado atual.

journal.cli.sol.help.command.speakers.repair.resume = Retomar uma operação de reparo de falantes interrompida ou com falha.

journal.cli.sol.help.command.speakers.repair.status = Mostrar o estado de uma operação de reparo de falantes.

journal.cli.sol.help.command.speakers.resolve.names = Resolver variantes de nomes de falantes pela semelhança das impressões de voz.{ $line_break }{ $line_break }Compara os centroides das impressões de voz de todas as entidades. Pares com semelhança{ $line_break }de cosseno > 0,90 são marcados como a mesma pessoa. Variantes sem ambiguidade{ $line_break }(o nome curto é a primeira palavra do nome completo) são mescladas automaticamente, adicionando o{ $line_break }nome curto como alias da entidade canônica.

journal.cli.sol.help.command.speakers.seed.from.imports = Semear impressões de voz a partir de segmentos importados com transcrições atribuídas a falantes.{ $line_break }{ $line_break }Procura, nos fluxos de importação, os segmentos que têm tanto { $transcript_file }{ $line_break }(com rótulos de falante) quanto representações vetoriais de áudio. Associa cada representação a um falante{ $line_break }pelo alinhamento no tempo, relaciona os falantes a entidades existentes e salva{ $line_break }as representações como impressões de voz, com proteção contra a mistura da voz do titular.

journal.cli.sol.help.command.speakers.sentences = Listar os ids das frases de uma fonte para revisão de falantes.

journal.cli.sol.help.command.speakers.status = Mostrar o estado do subsistema de falantes em { $json }.

journal.cli.sol.help.command.speakers.suggest = Sugerir oportunidades de seleção de falantes.

journal.cli.sol.help.command.speakers.tag.owner = Etiquetar uma frase como voz do titular.

journal.cli.sol.help.command.speakers.wipe = Mover para a lixeira todos os arquivos de voz de falantes do diário.{ $line_break }{ $line_break }Sem { $commit_flag }, exibe um relatório do que seria movido. Com{ $line_break }{ $commit_flag }, move os arquivos NPZ de representações vetoriais dos segmentos, os rótulos e as correções de falantes,{ $line_break }as impressões de voz por entidade, os centroides do titular, o instantâneo do candidato à voz do titular{ $line_break }e o grupo de possíveis falantes para a lixeira, de onde é possível recuperar tudo até que{ $line_break }seja apagado. { $erase_flag } apaga tudo imediatamente, em vez disso.{ $line_break }{ $line_break }Com { $erase_flag }, { $from_backups_flag } também remove tudo dos seus backups e{ $line_break }{ $not_from_backups_flag } deixa tudo lá. Sem nenhuma dessas duas, quem decide é a{ $line_break }configuração da lixeira.

journal.cli.sol.help.command.status.top.level = Mostrar o estado da rede do diário.

journal.cli.sol.help.command.thinking.clear.local.endpoint = Limpar o endpoint do provedor local próprio (BYO).

journal.cli.sol.help.command.thinking.confidential.disable = Desativar o processamento confidencial.

journal.cli.sol.help.command.thinking.confidential.enable = Ativar o processamento confidencial.

journal.cli.sol.help.command.thinking.confidential.recheck = Verificar novamente o processamento confidencial.

journal.cli.sol.help.command.thinking.confidential.status = Mostrar o estado do processamento confidencial.

journal.cli.sol.help.command.thinking.keys.clear = Limpar uma chave de IA da configuração do diário.

journal.cli.sol.help.command.thinking.keys.set = Definir uma chave de IA na configuração do diário.

journal.cli.sol.help.command.thinking.keys.show = Mostrar o estado das chaves de IA configuradas.

journal.cli.sol.help.command.thinking.keys.validate = Validar as chaves de IA configuradas.

journal.cli.sol.help.command.thinking.local.availability = Mostrar a disponibilidade dos modelos locais.

journal.cli.sol.help.command.thinking.local.bootstrap = Iniciar a configuração do modelo local.

journal.cli.sol.help.command.thinking.local.bootstrap.cancel = Cancelar a configuração do modelo local.

journal.cli.sol.help.command.thinking.local.bootstrap.status = Mostrar o estado da configuração local.

journal.cli.sol.help.command.thinking.local.models = Listar os modelos locais.

journal.cli.sol.help.command.thinking.local.readiness = Mostrar a prontidão do provedor local.

journal.cli.sol.help.command.thinking.local.status = Mostrar o estado do provedor local.

journal.cli.sol.help.command.thinking.providers.set.active = Definir o provedor e o modelo usados em todo o pensamento.

journal.cli.sol.help.command.thinking.providers.show = Mostrar a configuração de provedores.

journal.cli.sol.help.command.thinking.set.local.endpoint = Definir o endpoint do provedor local próprio (BYO).

journal.cli.sol.help.command.transcripts.read = Ler o conteúdo das transcrições de um dia, segmento ou intervalo de tempo.

journal.cli.sol.help.command.transcripts.scan = Listar os intervalos de cobertura das transcrições de um dia.

journal.cli.sol.help.command.transcripts.segments = Listar os segmentos de um dia.

journal.cli.sol.help.command.transcripts.speakers = Listar as linhas de correção de falante de um segmento de transcrição.

journal.cli.sol.help.command.transcripts.stats = Mostrar as contagens diárias de cobertura das transcrições de um mês.

journal.cli.sol.help.command.usage = Uso: { $syntax }

journal.cli.sol.help.computer = Este computador

journal.cli.sol.help.desc.about = mostrar a versão e as informações do build do diário

journal.cli.sol.help.desc.call = chamar uma { $api_term } de um app do diário (para scripts e uso administrativo)

journal.cli.sol.help.desc.import = importar arquivos ou arquivos compactados para o seu diário

journal.cli.sol.help.desc.journal = iniciar, parar, abrir ou examinar o diário neste computador

journal.cli.sol.help.desc.link = parear este computador como dispositivo com um diário em outro computador

journal.cli.sol.help.desc.mcp = conectar agentes de programação ({ $claude_code }, { $codex }, { $gemini_cli }) ao seu diário

journal.cli.sol.help.desc.skills = gerenciar os arquivos locais de skill dos agentes de programação

journal.cli.sol.help.desc.status = mostrar o estado da rede e do pareamento do diário

journal.cli.sol.help.desc.update = buscar e instalar atualizações do { $solstone_name }

journal.cli.sol.help.journal = Seu diário

journal.cli.sol.help.operation = Operação: { $operation }

journal.cli.sol.help.parameter = { $shape ->
    *[count] { $syntax } [contagem]
    [multiple] { $syntax } [múltiplo]
    [multiple_count] { $syntax } [múltiplo, contagem]
    [required] { $syntax } [obrigatório]
    [required_count] { $syntax } [obrigatório, contagem]
    [required_multiple] { $syntax } [obrigatório, múltiplo]
    [required_multiple_count] { $syntax } [obrigatório, múltiplo, contagem]
    }

journal.cli.sol.help.parameter.default = { $shape ->
    *[plain] { $syntax } [padrão: { $default_value }]
    [count] { $syntax } [padrão: { $default_value }, contagem]
    [multiple] { $syntax } [padrão: { $default_value }, múltiplo]
    [multiple_count] { $syntax } [padrão: { $default_value }, múltiplo, contagem]
    [required] { $syntax } [obrigatório, padrão: { $default_value }]
    [required_count] { $syntax } [obrigatório, padrão: { $default_value }, contagem]
    [required_multiple] { $syntax } [obrigatório, padrão: { $default_value }, múltiplo]
    [required_multiple_count] { $syntax } [obrigatório, padrão: { $default_value }, múltiplo, contagem]
    }

journal.cli.sol.help.parameter.default.flag = { $shape ->
    *[plain] { $syntax } [padrão: { $default_value }, valor da opção: { $flag_value }]
    [count] { $syntax } [padrão: { $default_value }, valor da opção: { $flag_value }, contagem]
    [multiple] { $syntax } [padrão: { $default_value }, valor da opção: { $flag_value }, múltiplo]
    [multiple_count] { $syntax } [padrão: { $default_value }, valor da opção: { $flag_value }, múltiplo, contagem]
    [required] { $syntax } [obrigatório, padrão: { $default_value }, valor da opção: { $flag_value }]
    [required_count] { $syntax } [obrigatório, padrão: { $default_value }, valor da opção: { $flag_value }, contagem]
    [required_multiple] { $syntax } [obrigatório, padrão: { $default_value }, valor da opção: { $flag_value }, múltiplo]
    [required_multiple_count] { $syntax } [obrigatório, padrão: { $default_value }, valor da opção: { $flag_value }, múltiplo, contagem]
    }

journal.cli.sol.help.parameter.flag = { $shape ->
    *[plain] { $syntax } [valor da opção: { $flag_value }]
    [count] { $syntax } [valor da opção: { $flag_value }, contagem]
    [multiple] { $syntax } [valor da opção: { $flag_value }, múltiplo]
    [multiple_count] { $syntax } [valor da opção: { $flag_value }, múltiplo, contagem]
    [required] { $syntax } [obrigatório, valor da opção: { $flag_value }]
    [required_count] { $syntax } [obrigatório, valor da opção: { $flag_value }, contagem]
    [required_multiple] { $syntax } [obrigatório, valor da opção: { $flag_value }, múltiplo]
    [required_multiple_count] { $syntax } [obrigatório, valor da opção: { $flag_value }, múltiplo, contagem]
    }

journal.cli.sol.help.section.arguments = Argumentos:

journal.cli.sol.help.section.commands = Comandos:

journal.cli.sol.help.section.options = Opções:

journal.cli.sol.help.title = { $solstone_name } - o seu diário, pela linha de comando

journal.cli.sol.help.tools = Ferramentas

journal.cli.sol.import.already.started = já iniciado{ $line_break }

journal.cli.sol.import.argument.media = os seguintes argumentos são obrigatórios: media

journal.cli.sol.import.argument.unexpected = argumento(s) inesperado(s): { $arguments }

journal.cli.sol.import.argument.unknown = argumentos não reconhecidos: { $token }

journal.cli.sol.import.duplicate.entries = { $entries_quantity ->
    [one] { $solstone_import }: já importado em { $date } ({ $entries } entrada); pulando
    [many] { $solstone_import }: já importado em { $date } ({ $entries } de entradas); pulando
   *[other] { $solstone_import }: já importado em { $date } ({ $entries } entradas); pulando
    }

journal.cli.sol.import.duplicate.entries.literal = { $solstone_import }: já importado em { $date } (entradas: { $entries }); pulando{ $line_break }

journal.cli.sol.import.duplicate.entries.literal.unknown = { $solstone_import }: já importado em data desconhecida (entradas: { $entries }); pulando{ $line_break }

journal.cli.sol.import.duplicate.entries.unknown = { $entries_quantity ->
    [one] { $solstone_import }: já importado em data desconhecida ({ $entries } entrada); pulando
    [many] { $solstone_import }: já importado em data desconhecida ({ $entries } de entradas); pulando
   *[other] { $solstone_import }: já importado em data desconhecida ({ $entries } entradas); pulando
    }

journal.cli.sol.import.duplicate.imported = { $solstone_import }: já importado em { $date }; pulando{ $line_break }

journal.cli.sol.import.duplicate.imported.unknown = { $solstone_import }: já importado em data desconhecida; pulando{ $line_break }

journal.cli.sol.import.duplicate.skipping = { $solstone_import }: importação duplicada; pulando{ $line_break }

journal.cli.sol.import.duplicate.staged = { $solstone_import }: já preparado como { $import_id }; pulando{ $line_break }

journal.cli.sol.import.duplicate.staged.unknown = { $solstone_import }: já preparado como desconhecido; pulando{ $line_break }

journal.cli.sol.import.help = usage: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }Importar mídia pelo diário{ $line_break }

journal.cli.sol.import.host.option = `{ $option }` só funciona com `{ $solstone_journal_importer }` onde fica o seu diário.

journal.cli.sol.import.journal.unreachable = { $solstone_import }: não foi possível conectar ao diário. Inicie-o com '{ $solstone_journal_up }' e tente novamente.{ $line_break }

journal.cli.sol.import.notice.failed = não foi possível mostrar o aviso do dia da importação: { $error }

journal.cli.sol.import.queued = processamento na fila{ $line_break }

journal.cli.sol.import.response.malformed = { $solstone_import }: não foi possível ler a resposta do diário{ $line_break }

journal.cli.sol.import.size.failed = não foi possível mostrar o tamanho da importação: { $error }

journal.cli.sol.import.size.skipped = pulados: { $skipped }{ $line_break }

journal.cli.sol.import.size.total = { $recordings_quantity ->
    [one] { $recordings } gravação em { $days_quantity ->
    [one] { $days } dia
    [many] { $days } de dias
   *[other] { $days } dias
    }
    [many] { $recordings } de gravações em { $days_quantity ->
    [one] { $days } dia
    [many] { $days } de dias
   *[other] { $days } dias
    }
   *[other] { $recordings } gravações em { $days_quantity ->
    [one] { $days } dia
    [many] { $days } de dias
   *[other] { $days } dias
    }
    }

journal.cli.sol.import.stage.failed = { $solstone_import }: falha ao preparar a importação: { $error }{ $line_break }

journal.cli.sol.import.staged.failed = { $solstone_import }: { $staged_path } foi preparado, mas o processamento não entrou na fila: { $error }{ $line_break }

journal.cli.sol.import.staged.malformed = { $solstone_import }: { $staged_path } foi preparado, mas o processamento não entrou na fila: não foi possível ler a resposta do diário{ $line_break }

journal.cli.sol.import.staged.path = preparado { $path }{ $line_break }

journal.cli.sol.import.staged.timestamp = data e hora { $timestamp }{ $line_break }

journal.cli.sol.import.staged.unreachable = { $solstone_import }: { $staged_path } foi preparado, mas o processamento não entrou na fila: não foi possível conectar ao diário{ $line_break }

journal.cli.sol.import.task.queued = tarefa { $task_id } de processamento colocada na fila{ $line_break }

journal.cli.sol.import.task.started = já iniciado como a tarefa { $task_id }{ $line_break }

journal.cli.sol.import.usage.error = usage: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }Importar mídia pelo diário{ $line_break }{ $solstone_import }: erro: { $error }{ $line_break }

journal.cli.sol.journal.facet.delete.yes = Erro: { $yes } é obrigatória para excluir uma faceta.

journal.cli.sol.launcher.cycle.mac = { $solstone_name }: ciclo detectado no link simbólico do iniciador nativo. Reinstale o app do diário.

journal.cli.sol.launcher.cycle.unix = { $solstone_name }: ciclo detectado no link simbólico do iniciador nativo. Reinstale { $solstone_name } e { $sibling }.

journal.cli.sol.launcher.dangling.mac = { $solstone_name }: o link simbólico do iniciador nativo está quebrado: { $path }. Reinstale o app do diário.

journal.cli.sol.launcher.dangling.unix = { $solstone_name }: o link simbólico do iniciador nativo está quebrado: { $path }. Reinstale { $solstone_name } e { $sibling }.

journal.cli.sol.launcher.executable.mac = { $solstone_name }: o programa irmão nativo { $sibling } não é executável: { $path }. Reinstale o app do diário.

journal.cli.sol.launcher.executable.unix = { $solstone_name }: o programa irmão nativo { $sibling } não é executável: { $path }. Reinstale { $solstone_name } e { $sibling }.

journal.cli.sol.launcher.missing.mac = { $solstone_name }: o programa irmão nativo { $sibling } está ausente: { $path }. Reinstale o app do diário.

journal.cli.sol.launcher.missing.unix = { $solstone_name }: o programa irmão nativo { $sibling } está ausente: { $path }. Reinstale { $solstone_name } e { $sibling }.

journal.cli.sol.link.argument.expected = argumento { $option }: era esperado um argumento

journal.cli.sol.link.argument.unrecognized = argumentos não reconhecidos: { $unknown }

journal.cli.sol.link.bundle.chain.empty = { $chain_pem } não contém certificados

journal.cli.sol.link.bundle.chain.incomplete = { $chain_pem } contém um certificado incompleto

journal.cli.sol.link.bundle.endpoint.ip = endpoint { $lan } sem ip

journal.cli.sol.link.bundle.endpoint.port = endpoint { $lan } com porta inválida

journal.cli.sol.link.bundle.endpoints.list = { $local_endpoints } em { $peer_json } deve ser uma lista

journal.cli.sol.link.bundle.endpoints.objects = as entradas de { $local_endpoints } em { $peer_json } devem ser objetos

journal.cli.sol.link.bundle.exists = O caminho das credenciais já existe: { $path }. Se for parear de novo, remova-o e execute novamente.

journal.cli.sol.link.bundle.exists.spent = O caminho das credenciais já existe: { $path }. O código de pareamento já foi usado; gere um novo, remova o caminho e execute novamente.

journal.cli.sol.link.bundle.files.incomplete = o conjunto de arquivos do pacote de credenciais está incompleto

journal.cli.sol.link.bundle.files.missing = falta um arquivo do pacote { $pl }: { $paths }

journal.cli.sol.link.bundle.home.missing = não foi possível resolver o diretório pessoal para as credenciais de pareamento deste dispositivo.

journal.cli.sol.link.bundle.invalid = pacote de link inválido para o rótulo '{ $label }' em { $path }: { $error }. Execute `{ $solstone_link_join }` para parear este dispositivo.

journal.cli.sol.link.bundle.multiple = vários pacotes de link encontrados: { $labels }. passe { $label } para escolher um.

journal.cli.sol.link.bundle.none = nenhum pacote de link encontrado em { $path }. execute `{ $solstone_link_join }` para parear este dispositivo.

journal.cli.sol.link.bundle.path.missing = pacote { $pl } não encontrado: { $path }

journal.cli.sol.link.bundle.peer.invalid = { $peer_json } inválido em { $path }: { $error }

journal.cli.sol.link.confirm.done = a marca do seu diário já está confirmada. não há nada a fazer.{ $line_break }

journal.cli.sol.link.confirm.error = { $solstone_link_confirm }: erro: { $error }{ $line_break }

journal.cli.sol.link.confirm.help = usage: { $solstone_link_confirm_h_label_ }{ $line_break }{ $line_break }Confirmar a marca do diário de um pareamento que está esperando por isso.{ $line_break }{ $line_break }opções:{ $line_break }{ $h_help }{ $space_5 }exibir esta mensagem de ajuda e sair{ $line_break }{ $label_label }{ $space_2 }Rótulo do pacote de link (padrão: o único link pareado){ $line_break }{ $mark_mark }{ $space_4 }as duas palavras da marca que a página de rede do seu diário mostra.{ $line_break }{ $space_17 }necessário quando não há um terminal para perguntar a você.{ $line_break }

journal.cli.sol.link.confirm.success = pareado.{ $line_break }

journal.cli.sol.link.confirm.usage.error = usage: { $solstone_link_confirm_h_label_ }{ $line_break }{ $solstone_link_confirm }: erro: { $error }{ $line_break }

journal.cli.sol.link.held = aguardando você confirmar a marca do seu diário. nada do que está esperando entra no seu diário até você confirmar.{ $line_break }quando quiser, execute: { $solstone_link_confirm } { $label_1 } { $label }{ $line_break }

journal.cli.sol.link.join.code.insecure = este link usa um endereço de retransmissor sem HTTPS. obtenha um novo link de pareamento no seu diário.

journal.cli.sol.link.join.code.invalid = O código de pareamento não está em um formato aceito. Use um link de pareamento como { $https_go_solstone_app_p }... obtido com '{ $solstone_call_link_pair }'.

journal.cli.sol.link.join.code.malformed = Link de pareamento malformado. Use o valor completo { $https_go_solstone_app_p }... mostrado na saída do pareamento.

journal.cli.sol.link.join.code.nonlocal = O link de pareamento aponta para um endereço fora da rede local que este cliente acessa.

journal.cli.sol.link.join.help = usage: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $line_break }opções:{ $line_break }{ $h_help }{ $space_5 }exibir esta mensagem de ajuda e sair{ $line_break }{ $home_home }{ $space_4 }{ $url } base do receptor{ $line_break }{ $code_code }{ $space_4 }{ $url } do link de pareamento{ $line_break }{ $as_as_role }{ $space_3 }Etiqueta opcional para entrar como{ $line_break }{ $label_label }{ $space_2 }Rótulo das credenciais locais (padrão: o nome de host desta máquina){ $line_break }{ $mark_mark }{ $space_4 }as duas palavras da marca que a página de rede do seu diário mostra.{ $line_break }{ $space_17 }necessário quando não há um terminal para perguntar a você.{ $line_break }

journal.cli.sol.link.join.invalid.role = papel inválido; era esperado um destes: { $phone }, { $observer }{ $line_break }

journal.cli.sol.link.join.lock.error = { $solstone_link_join }: erro: { $err }{ $line_break }

journal.cli.sol.link.join.paired = pareado.{ $line_break }credenciais: { $path }{ $line_break }

journal.cli.sol.link.join.pairing.unavailable = O ponto de integração do pareamento do link não está disponível.{ $line_break }

journal.cli.sol.link.join.required.code = os seguintes argumentos são obrigatórios: { $code }

journal.cli.sol.link.join.response.large = { $local_endpoints } da resposta de pareamento é grande demais.{ $line_break }

journal.cli.sol.link.join.scope = { $join } e { $confirm } usam apenas a conexão antiga. use um link de pareamento para um app antigo, gerado no seu diário.

journal.cli.sol.link.join.target.host = O destino do link de pareamento está sem host.

journal.cli.sol.link.join.target.port = O destino do link de pareamento está sem uma porta explícita.

journal.cli.sol.link.join.usage.error = usage: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $solstone_link_join }: erro: { $error }{ $line_break }

journal.cli.sol.link.label.character = { $label } só pode conter letras, números, '-', '_' e '.'

journal.cli.sol.link.label.empty = { $label } não pode ficar vazio

journal.cli.sol.link.label.length = { $label } deve ter no máximo 80 caracteres

journal.cli.sol.link.label.separator = { $label } não pode conter separadores de caminho

journal.cli.sol.link.label.start = { $label } não pode começar com '.'

journal.cli.sol.link.label.traversal = { $label } não pode conter '..'

journal.cli.sol.link.mark.ask.identified = isto corresponde ao seu diário? digite { $yes } ou { $no }:

journal.cli.sol.link.mark.ask.unavailable = digite { $continue } para parear mesmo assim, ou { $cancel } para parar:

journal.cli.sol.link.mark.confirm.cancel = pareamento cancelado. obtenha um novo link de pareamento no seu diário e execute { $solstone_link_join } de novo quando quiser.{ $line_break }

journal.cli.sol.link.mark.confirm.mismatch = não pareado.{ $line_break }você disse que esta marca não corresponde à que o seu diário mostra, então este computador não está pareado. talvez você tenha colado o link errado, ou algo não esteja certo. obtenha um novo link de pareamento no seu diário e execute { $solstone_link_join } de novo, ou envie um e-mail para { $support_solstone_app } e vamos ajudar.{ $line_break }

journal.cli.sol.link.mark.confirm.terminal = { $solstone_link_confirm } não consegue perguntar a você sobre a marca do seu diário aqui. execute em um terminal ou informe as duas palavras da marca com { $mark_word_word }.{ $line_break }

journal.cli.sol.link.mark.confirm.unavailable = este computador não conseguiu calcular a marca do diário, então não é possível comparar as palavras que você informou. aguardando você confirmar a marca do seu diário. nada do que está esperando entra no seu diário até você confirmar. execute { $solstone_link_confirm } em um terminal para decidir por conta própria.{ $line_break }

journal.cli.sol.link.mark.confirm.wrong = não pareado.{ $line_break }as palavras da marca que você informou não correspondem à marca do diário, então este computador não está pareado. confira as palavras, obtenha um novo link de pareamento no seu diário e execute { $solstone_link_join } de novo.{ $line_break }

journal.cli.sol.link.mark.join.cancel = pareamento cancelado. nada do que este computador guardou foi para esse diário por este link. obtenha um novo link de pareamento no seu diário e execute { $solstone_link_join } de novo quando quiser.{ $line_break }

journal.cli.sol.link.mark.join.mismatch = não pareado.{ $line_break }você disse que esta marca não corresponde à que o seu diário mostra, então este computador não está pareado, e nada do que ele guardou foi para esse diário por este link. talvez você tenha colado o link errado, ou algo não esteja certo. obtenha um novo link de pareamento no seu diário e execute { $solstone_link_join } de novo, ou envie um e-mail para { $support_solstone_app } e vamos ajudar.{ $line_break }

journal.cli.sol.link.mark.join.unverifiable = não foi possível verificar.{ $line_break }este computador não conseguiu calcular a marca do diário, então não é possível comparar as palavras que você informou. este computador não está pareado, e nada do que ele guardou foi para esse diário por este link. obtenha um novo link de pareamento no seu diário e execute { $solstone_link_join } em um terminal para decidir por conta própria.{ $line_break }

journal.cli.sol.link.mark.join.wrong = não pareado.{ $line_break }as palavras da marca que você informou não correspondem à marca do diário, então este computador não está pareado, e nada do que ele guardou foi para esse diário por este link. confira as palavras, obtenha um novo link de pareamento no seu diário e execute { $solstone_link_join } de novo.{ $line_break }

journal.cli.sol.link.mark.prompt.identified = mais um passo: confira a marca do seu diário.{ $line_break }{ $line_break }{ $space_2 }marca do seu diário: { $spoken }{ $line_break }{ $line_break }o seu diário mostra essa mesma marca na página de rede. ela deve ser exatamente igual.{ $line_break }isto corresponde ao seu diário? digite { $yes } ou { $no }:{ $line_break }

journal.cli.sol.link.mark.prompt.unavailable = mais um passo: confira a marca do seu diário.{ $line_break }{ $line_break }{ $space_2 }marca do seu diário: indisponível no momento{ $line_break }{ $line_break }não foi possível verificar.{ $line_break }este computador não conseguiu calcular a marca do seu diário, então não há o que comparar. digite { $continue } apenas se você tiver certeza de que o link veio do seu diário.{ $line_break }digite { $continue } para parear mesmo assim, ou { $cancel } para parar:{ $line_break }

journal.cli.sol.link.mark.terminal.required = { $solstone_link_join } não consegue perguntar a você sobre a marca do seu diário aqui. execute em um terminal ou informe as duas palavras da marca com { $mark_word_word }.{ $line_break }

journal.cli.sol.link.mark.usage = informe as duas palavras da marca do seu diário, como { $mark_bramble_quokka }.{ $line_break }

journal.cli.sol.link.open.error = { $solstone_link_open }: erro: { $error }{ $line_break }

journal.cli.sol.link.open.failed = não foi possível obter um link para o navegador com { $solstone_link_serve }. tente novamente.{ $line_break }

journal.cli.sol.link.open.help = usage: { $solstone_link_open_usage }{ $line_break }{ $line_break }Abrir no navegador o seu diário que está sendo servido.{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $path_arg }{ $space_13 }Página a abrir (padrão: { $slash }){ $line_break }{ $line_break }opções:{ $line_break }{ $h_help }{ $space_5 }exibir esta mensagem de ajuda e sair{ $line_break }{ $label_label }{ $space_2 }Rótulo do pacote de link (padrão: o único link pareado){ $line_break }

journal.cli.sol.link.open.manual = abra este link no navegador em até 30 segundos. ele funciona uma única vez:{ $line_break }{ $url }{ $line_break }

journal.cli.sol.link.open.manual.open = abra este link no navegador:{ $line_break }{ $url }{ $line_break }

journal.cli.sol.link.open.old.serve = este link está sendo servido por uma versão mais antiga. reinicie { $solstone_link_serve } e tente novamente.{ $line_break }

journal.cli.sol.link.open.opened = o seu diário foi aberto no navegador.{ $line_break }

journal.cli.sol.link.open.path.invalid = { $path } deve começar com { $slash }

journal.cli.sol.link.open.stopped = este link não está sendo servido. inicie-o com { $solstone_link_serve } e tente novamente.{ $line_break }

journal.cli.sol.link.open.unverified = não foi possível confirmar que é a sua conta que está servindo este link, então nenhum link para o navegador foi solicitado.{ $line_break }

journal.cli.sol.link.open.usage.error = usage: { $solstone_link_open_usage }{ $line_break }{ $solstone_link_open }: erro: { $error }{ $line_break }

journal.cli.sol.link.pair.closed = Falha no pareamento: o período de pareamento está encerrado ou expirou. Gere um novo código de pareamento e tente novamente.

journal.cli.sol.link.pair.enrollment = O retransmissor recusou a inscrição do dispositivo ({ $endpoint } { $http } { $status }).

journal.cli.sol.link.pair.failed = Falha no pareamento ({ $code }). Gere um novo código de pareamento e tente novamente.

journal.cli.sol.link.pair.listener = Não foi possível conectar ao receptor de pareamento.

journal.cli.sol.link.pair.rejected = Falha no pareamento ({ $http } { $status }): o período de pareamento está encerrado ou o código já foi usado.

journal.cli.sol.link.relay.abnormal = A conexão com o retransmissor foi encerrada de forma anormal. Tente novamente ou use { $direct } em { $lan_vpn }.

journal.cli.sol.link.relay.closed = O período de pareamento do retransmissor está encerrado. Execute { $solstone_link_join } de novo com um código novo.

journal.cli.sol.link.relay.offline = o retransmissor informa que o seu diário está offline. inicie o diário ou use { $direct } em lan/vpn.

journal.cli.sol.link.relay.overflow = O retransmissor está temporariamente sobrecarregado. Tente novamente ou use { $direct } em { $lan_vpn }.

journal.cli.sol.link.relay.stalled = A conexão com o retransmissor travou. Tente novamente ou use { $direct } em { $lan_vpn }.

journal.cli.sol.link.relay.unauthorized = o retransmissor recusou o token deste dispositivo. execute { $solstone_link_join } de novo neste dispositivo.

journal.cli.sol.link.relay.unknown = o retransmissor não conhece este diário. execute { $solstone_link_join } de novo.

journal.cli.sol.link.relay.unpaid = o retransmissor recusou a conexão. se você conseguir conectar diretamente ao seu diário, mude para { $direct }.

journal.cli.sol.link.relay.upgrade = O retransmissor recusou o upgrade para WebSocket. Verifique { $relay_url } e tente novamente.

journal.cli.sol.link.response.attestation = Falta { $home_attestation } na resposta de pareamento

journal.cli.sol.link.response.cert = Falta { $client_cert } na resposta de pareamento

journal.cli.sol.link.response.chain = Falta { $ca_chain } na resposta de pareamento

journal.cli.sol.link.response.endpoints = { $local_endpoints } da resposta de pareamento deve ser um array.

journal.cli.sol.link.response.instance = Falta { $instance_id } na resposta de pareamento

journal.cli.sol.link.response.key = Falta a chave de cliente gerada na resposta de pareamento

journal.cli.sol.link.serve.bind.failed = não foi possível vincular { $value_127_0_0_1 }{ $port }: a vinculação falhou

journal.cli.sol.link.serve.bind.in.use = não foi possível vincular { $value_127_0_0_1 }{ $port }: o endereço já está em uso. Outro `{ $solstone_link_serve }` ou o Convey talvez já esteja usando essa porta.

journal.cli.sol.link.serve.bridge.failed = A configuração da ponte nativa do link falhou antes de começar a servir. Reinstale { $solstone_core } e tente novamente.

journal.cli.sol.link.serve.credentials.invalid = As credenciais do link são inválidas. Execute { $solstone_link_join } antes de { $solstone_link_serve }.

journal.cli.sol.link.serve.endpoint.failed = não foi possível criar o endpoint privado deste link, então { $solstone_link_serve } não foi iniciado. tente novamente em instantes.

journal.cli.sol.link.serve.endpoint.in.use = outro { $solstone_link_serve } já está em execução para este link. pare-o e tente novamente.

journal.cli.sol.link.serve.forward.direct = encaminhando { $value_127_0_0_1 }{ $port } -> { $mark } por conexão direta{ $line_break }

journal.cli.sol.link.serve.forward.direct.unnamed = encaminhando { $value_127_0_0_1 }{ $port } -> seu diário por conexão direta{ $line_break }

journal.cli.sol.link.serve.forward.either = encaminhando { $value_127_0_0_1 }{ $port } -> { $mark } por conexão direta ou pelo retransmissor{ $line_break }

journal.cli.sol.link.serve.forward.either.unnamed = encaminhando { $value_127_0_0_1 }{ $port } -> seu diário por conexão direta ou pelo retransmissor{ $line_break }

journal.cli.sol.link.serve.forward.relay = encaminhando { $value_127_0_0_1 }{ $port } -> { $mark } somente pelo retransmissor{ $line_break }

journal.cli.sol.link.serve.forward.relay.unnamed = encaminhando { $value_127_0_0_1 }{ $port } -> seu diário somente pelo retransmissor{ $line_break }

journal.cli.sol.link.serve.help.access = usage: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $open_usage }{ $line_break }{ $line_break }opções:{ $line_break }{ $h_help }{ $space_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $label_label }{ $space_9 }Rótulo do pacote de link{ $line_break }{ $port_port }{ $space_11 }Porta de loopback em que servir (padrão: 5015){ $line_break }{ $relay_url_relay_url }{ $line_break }{ $space_24 }Substituir a { $url } do retransmissor{ $line_break }{ $direct }{ $space_14 }Somente direto: conectar ao diário por uma conexão{ $line_break }{ $space_24 }direta, nunca pelo retransmissor. use quando o seu diário{ $line_break }{ $space_24 }puder ser alcançado diretamente (mesma rede/vpn), para{ $line_break }{ $space_24 }não depender do retransmissor.{ $line_break }{ $relay_only }{ $space_10 }Somente retransmissor: conectar ao diário pelo retransmissor,{ $line_break }{ $space_24 }nunca por conexão direta. use quando conexões diretas{ $line_break }{ $space_24 }não devem ser tentadas, mesmo que o seu diário possa ser{ $line_break }{ $space_24 }alcançado localmente.{ $line_break }{ $open }{ $space_16 }Acesso aberto: qualquer conta neste computador pode usar{ $line_break }{ $space_24 }a porta. sem essa opção, { $solstone_link_serve }{ $line_break }{ $space_24 }responde apenas à sua conta: os comandos { $solstone }{ $line_break }{ $space_24 }pelo endpoint privado, e o seu navegador{ $line_break }{ $space_24 }por { $solstone_link_open }.{ $line_break }

journal.cli.sol.link.serve.mark.unnamed = este pacote de link não tem id de diário, então não é possível nomeá-lo. execute { $solstone_link_join } de novo.{ $line_break }

journal.cli.sol.link.serve.policy.conflict = argumento { $direct }: não permitido com o argumento { $relay_only }

journal.cli.sol.link.serve.port.invalid = argumento { $port }: valor inteiro inválido: '{ $value }'

journal.cli.sol.link.serve.port.range = { $port } deve estar entre 1 e 65535

journal.cli.sol.link.serve.private = esta porta responde apenas à sua conta. para abrir o seu diário no navegador, execute { $solstone_link_open }.

journal.cli.sol.link.serve.runtime.unavailable = O ambiente de execução nativo do link não está disponível. Reinstale { $solstone_core } e tente novamente.

journal.cli.sol.link.serve.unavailable = O ponto de integração para servir o link não está disponível.{ $line_break }

journal.cli.sol.link.serve.usage.error = usage: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $line_break }{ $solstone_link_serve }: erro: { $error }{ $line_break }

journal.cli.sol.link.serve.warning = aviso: uso de desenvolvimento apenas em sistemas confiáveis.{ $line_break }esta ponte dá a quem fizer chamadas locais a autoridade total de { $api } do diário do titular pareado.{ $line_break }execute-a somente onde você confia em todo o software que roda neste sistema.

journal.cli.sol.link.sighting.certainty = { $line_break }{ $line_break }isto é menos certo do que uma conexão direta.

journal.cli.sol.link.sighting.claim.unshown = o que respondeu:{ $space_2 }não foi possível mostrar a identidade declarada (declarada, não verificada)

journal.cli.sol.link.sighting.claimed = o que respondeu:{ $space_2 }{ $spoken } (declarado, não verificado)

journal.cli.sol.link.sighting.direct = diário desconhecido visto em { $addr }:

journal.cli.sol.link.sighting.journal = seu diário:{ $space_3 }{ $spoken }

journal.cli.sol.link.sighting.no.identity = o que respondeu:{ $space_2 }nenhuma identidade apresentada

journal.cli.sol.link.sighting.relay = diário desconhecido visto pelo retransmissor:

journal.cli.sol.link.sighting.reset = { $line_break }{ $line_break }se você redefiniu o seu diário recentemente, pareie este dispositivo de novo.

journal.cli.sol.link.status.access.open = Acesso: qualquer conta neste computador; endpoint privado em { $endpoint }{ $line_break }

journal.cli.sol.link.status.access.private = Acesso: apenas a sua conta, em { $endpoint }{ $line_break }

journal.cli.sol.link.status.error = { $solstone_link_status }: erro: { $error }{ $line_break }

journal.cli.sol.link.status.help = usage: { $solstone_link_status_h_label_l }{ $line_break }{ $line_break }Mostrar o estado do link e a versão observada do diário remoto.{ $line_break }{ $line_break }opções:{ $line_break }{ $h_help }{ $space_5 }exibir esta mensagem de ajuda e sair{ $line_break }{ $label_label }{ $space_2 }Rótulo do pacote de link (padrão: o único link pareado){ $line_break }

journal.cli.sol.link.status.label = Rótulo: { $label }{ $line_break }

journal.cli.sol.link.status.live = Estado: { $state }{ $line_break }

journal.cli.sol.link.status.persist.warning = Aviso: as alterações da conexão podem não ter sido salvas. guarde as suas credenciais; o estado anterior ainda pode estar no disco.{ $line_break }

journal.cli.sol.link.status.stopped = Estado: parado{ $line_break }

journal.cli.sol.link.status.unverified = Estado: não verificado: há algo no endpoint privado dele, mas não foi possível confirmar que é seu{ $line_break }

journal.cli.sol.link.status.usage.error = usage: { $solstone_link_status_h_label_l }{ $line_break }{ $solstone_link_status }: erro: { $error }{ $line_break }

journal.cli.sol.link.status.version.fresh = Versão do diário: { $version }{ $line_break }

journal.cli.sol.link.status.version.last = Versão do diário: { $version } (última conhecida){ $line_break }

journal.cli.sol.link.status.version.unknown = Versão do diário: desconhecida{ $line_break }

journal.cli.sol.link.transport.credential = o material das credenciais do link é inválido. execute { $solstone_link_join } de novo neste dispositivo.

journal.cli.sol.link.transport.enroll.rejected = A inscrição no retransmissor foi recusada com { $http } { $status }. Execute { $solstone_link_join } de novo se a atestação do pacote estiver desatualizada.

journal.cli.sol.link.transport.enrollment = Falha na credencial do link ou na inscrição no retransmissor. Execute { $solstone_link_join } de novo se tentar novamente não resolver.

journal.cli.sol.link.transport.framing = O enquadramento do fluxo { $spl } falhou enquanto o link estava sendo servido. Tente novamente; se continuar, pareie de novo.

journal.cli.sol.link.transport.http = Não foi possível interpretar a resposta do diário pelo link. Atualize os dois lados ou tente novamente.

journal.cli.sol.link.transport.io = Falha de E/S no transporte do link enquanto ele estava sendo servido. Verifique se é possível alcançar o diário por { $lan_vpn } ou pelo retransmissor e tente novamente.

journal.cli.sol.link.transport.json = Não foi possível interpretar o { $json } do retransmissor ou da ponte. Verifique a { $url } do retransmissor e tente novamente.

journal.cli.sol.link.transport.no.endpoint = Nenhum endpoint do diário está disponível. Execute { $solstone_link_join } de novo ou passe { $relay_url }, a menos que o uso de { $direct } seja intencional.

journal.cli.sol.link.transport.not.paired = Faltam as credenciais do link. Execute { $solstone_link_join } antes de { $solstone_link_serve }.

journal.cli.sol.link.transport.offset = Falha ao consultar o deslocamento do fuso horário local. Verifique o relógio do sistema e tente novamente.

journal.cli.sol.link.transport.pair.data = os dados de pareamento armazenados são inválidos. execute { $solstone_link_join } de novo neste dispositivo.

journal.cli.sol.link.transport.refresh.rejected = a renovação do token do retransmissor foi recusada com { $http } { $status }. execute { $solstone_link_join } de novo neste dispositivo.

journal.cli.sol.link.transport.rejected = O diário pareado recusou a solicitação do link com { $http } { $status }.

journal.cli.sol.link.transport.tls = O handshake seguro do link falhou. Execute { $solstone_link_join } de novo se o certificado do diário ou o pareamento tiver mudado.

journal.cli.sol.link.unpaired.instructions = Este dispositivo não consegue se conectar ao seu diário com o pareamento salvo. Para parear de novo, pare '{ $solstone_link_serve }', remova a pasta { $path }, execute '{ $solstone_link_join_code_new_pa }' e depois inicie '{ $solstone_link_serve }' novamente.{ $line_break }

journal.cli.sol.moved = '{ $command }' mudou para '{ $journal_command } { $command }'; execute esse no lugar.{ $line_break }(os comandos que executam o diário neste computador ficam em '{ $journal_command }'; veja '{ $journal_help }'.)

journal.cli.sol.moved.navigate = Movido para `{ $solstone_journal_navigate }` — execute esse no lugar.{ $line_break }

journal.cli.sol.profile.cadence = Frequência de contato:

journal.cli.sol.profile.description = descrição: { $value }

journal.cli.sol.profile.detached = facetas desassociadas: { $detached_label }

journal.cli.sol.profile.entity.id = entity_id: { $value }

journal.cli.sol.profile.full.interactions = { $space_2 }recent_interactions_count_30d: { $value }

journal.cli.sol.profile.full.interval = { $space_2 }avg_interval_days: { $value }

journal.cli.sol.profile.full.last.seen = { $space_2 }last_seen: { $value }

journal.cli.sol.profile.full.quiet = { $space_2 }gone_quiet_days: { $value }

journal.cli.sol.profile.identity = { $name } · { $kind } · facets={ $facets } · self={ $self_value } · hidden={ $hidden }

journal.cli.sol.profile.interactions = recent_interactions_count_30d: { $value }

journal.cli.sol.profile.interval = avg_interval_days: { $value }

journal.cli.sol.profile.last.seen = last_seen: { $value }

journal.cli.sol.profile.name = nome: { $value }

journal.cli.sol.profile.not.found = perfil não encontrado: { $name }

journal.cli.sol.profile.quiet = gone_quiet_days: { $value }

journal.cli.sol.profile.type = tipo: { $value }

journal.cli.sol.resident.platform = os sinais de encerramento não estão disponíveis nesta plataforma

journal.cli.sol.resident.signal = falha ao configurar os sinais do residente nativo do { $solstone_name }: { $error }

journal.cli.sol.resident.startup = falha na gravação inicial das pendências do residente nativo do { $solstone_name }: { $error }

journal.cli.sol.root.inspect = falha ao resolver a raiz do projeto nativo do { $solstone_name }: não foi possível examinar o executável atual: { $error }

journal.cli.sol.root.package = falha ao resolver a raiz do projeto nativo do { $solstone_name }: não foi possível localizar uma árvore de trabalho do código-fonte nem o pacote do { $solstone_name } instalado a partir de { $path }

journal.cli.sol.skills.agent.invalid = { $skill_command }: erro: { $agent_flag } { $agent } não é aceito

journal.cli.sol.skills.agent.required = { $skill_command }: erro: { $agent_flag } exige um valor

journal.cli.sol.skills.argument.invalid = { $skill_command }: erro: argumento não reconhecido { $argument }

journal.cli.sol.skills.bundle.linked = a skill incluída contém entradas vinculadas ou especiais

journal.cli.sol.skills.cleanup.failed = atualização das skills pessoais: instalada em { $path }; a limpeza da skill antiga em { $backup } falhou: { $error }

journal.cli.sol.skills.config.decode = erro de decodificação da configuração do diário: { $kind }

journal.cli.sol.skills.config.not.directory = { $path } não é um diretório

journal.cli.sol.skills.copy.special = arquivos especiais não são permitidos nas árvores de skills pessoais

journal.cli.sol.skills.copy.symlink = links simbólicos não são permitidos nas árvores de skills pessoais

journal.cli.sol.skills.cwd.failed = { $solstone }: o diretório de trabalho das skills nativas não está disponível: { $error }. Execute este comando a partir de um diretório acessível.

journal.cli.sol.skills.exe.current = não é possível determinar o executável atual: { $error }

journal.cli.sol.skills.exe.parent = o executável atual não tem um diretório pai

journal.cli.sol.skills.file.utf = { $skill_file } não é um { $encoding } válido: { $error }

journal.cli.sol.skills.home.absolute = o diretório pessoal deve ser um caminho absoluto

journal.cli.sol.skills.home.missing = { $solstone }: o diretório pessoal das skills nativas não está disponível. Defina { $home } como o seu diretório pessoal.

journal.cli.sol.skills.identity.census = falha ao ler o inventário: { $detail }

journal.cli.sol.skills.identity.home.must.be.absolute = o diretório pessoal deve ser absoluto

journal.cli.sol.skills.identity.installation.identity.is.unsupported.for.android = a identidade da instalação não é aceita no Android

journal.cli.sol.skills.identity.io.clone.namespace.directory = duplicar o diretório de namespaces: { $error }

journal.cli.sol.skills.identity.io.clone.namespace.registry = duplicar o registro de namespaces: { $error }

journal.cli.sol.skills.identity.io.open.home.directory = abrir o diretório pessoal: { $error }

journal.cli.sol.skills.identity.io.open.namespace.directory = abrir o diretório de namespaces: { $error }

journal.cli.sol.skills.identity.io.open.namespace.registry = abrir o registro de namespaces: { $error }

journal.cli.sol.skills.identity.io.read.namespace.registry = ler o registro de namespaces: { $error }

journal.cli.sol.skills.identity.io.stat.storage.directory = consultar o diretório de armazenamento: { $error }

journal.cli.sol.skills.identity.io.stat.storage.file = consultar o arquivo de armazenamento: { $error }

journal.cli.sol.skills.identity.namespace.entry.is.not.lowercase.hex = a entrada de namespace não é hexadecimal em minúsculas

journal.cli.sol.skills.identity.namespace.registry.entries.limit = o registro de namespaces excede 1024 entradas

journal.cli.sol.skills.identity.namespace.registry.size.limit = o registro de namespaces excede 16 MiB

journal.cli.sol.skills.identity.path.escapes.its.absolute.root = o caminho escapa da sua raiz absoluta

journal.cli.sol.skills.identity.path.must.be.absolute.and.nul.free = o caminho deve ser absoluto e sem caracteres NUL

journal.cli.sol.skills.identity.root = não é possível derivar o token de raiz a partir de { $path }: { $detail }

journal.cli.sol.skills.identity.storage.directory.does.not.have.private.mode = o diretório de armazenamento não está no modo { $mode }

journal.cli.sol.skills.identity.storage.directory.is.not.owned.by.the.current.user = não é possível usar esta instalação a partir deste perfil do computador.

journal.cli.sol.skills.identity.storage.file.does.not.have.private.mode = o arquivo de armazenamento não está no modo { $mode }

journal.cli.sol.skills.identity.storage.file.is.not.owned.by.the.current.user = não é possível usar esta instalação a partir deste perfil do computador.

journal.cli.sol.skills.install.done = instalada: { $agent } { $skill } -> { $path }

journal.cli.sol.skills.journal.absolute = o diário selecionado deve ser um caminho absoluto

journal.cli.sol.skills.journal.resolved = o caminho resolvido do diário não é absoluto

journal.cli.sol.skills.operation.error = erro: { $operation } { $path }: { $detail }

journal.cli.sol.skills.owner.base = não foi possível usar { $path } como seu diretório pessoal: { $detail }

journal.cli.sol.skills.path.absolute = o caminho deve ser absoluto

journal.cli.sol.skills.path.ancestor.absent = nenhum ancestral existente encontrado para { $path }

journal.cli.sol.skills.path.canonical = falha ao obter o caminho canônico do ancestral { $path }: { $error }

journal.cli.sol.skills.path.inspect = falha ao examinar o ancestral { $path }: { $error }

journal.cli.sol.skills.path.overlap = o caminho { $path } se sobrepõe ao diário protegido

journal.cli.sol.skills.path.resolved.overlap = o caminho resolvido do ancestral { $path } se sobrepõe ao diário protegido

journal.cli.sol.skills.payload.failed = { $solstone }: a raiz do conteúdo das skills nativas não está disponível: { $detail }. Reinstale { $solstone } e { $core }.

journal.cli.sol.skills.payload.project = erro: era esperada uma skill de projeto em { $path }

journal.cli.sol.skills.payload.umbrella = erro: era esperada a skill de entrada incluída em { $skill_file } ({ $path })

journal.cli.sol.skills.project.agent = erro: { $agent_flag } { $agent } não é aceito com { $project_flag }; use { $all_option } ou { $claude_option }

journal.cli.sol.skills.project.agent.v2 = erro: { $agent_flag } { $agent } não é aceito com { $project_flag }; use { $all_option }, { $claude_option } ou { $agents_option }

journal.cli.sol.skills.project.missing = era esperada uma skill de projeto em { $path }

journal.cli.sol.skills.publish.rollback = falha ao publicar a skill: { $error }; a restauração falhou: { $restore }; caminho do backup: { $path }

journal.cli.sol.skills.registry.unknown = o registro de instalação é desconhecido

journal.cli.sol.skills.remove.directory = recusando remover o que não é um diretório

journal.cli.sol.skills.remove.done = removida: { $agent } { $skill } -> { $path }

journal.cli.sol.skills.remove.retired = removida: { $agent } { $skill } (skill de produto descontinuada) -> { $path }

journal.cli.sol.skills.remove.stale = removida: { $agent } { $skill } (desatualizada) -> { $path }

journal.cli.sol.skills.remove.symlink = recusando remover o que não é um link simbólico

journal.cli.sol.skills.replace.done = substituída: { $agent } { $skill } -> { $path }

journal.cli.sol.skills.skip.absent = ignorada: { $agent } { $skill } (nada a remover)

journal.cli.sol.skills.skip.all = nenhum diretório de configuração de agente de programação com IA encontrado — pulando o registro das skills

journal.cli.sol.skills.skip.config = ignorado: { $agent } (diretório de configuração ausente em { $path })

journal.cli.sol.skills.status.absent = { $agent } { $skill } não instalada

journal.cli.sol.skills.status.header = agente     skill                estado

journal.cli.sol.skills.status.installed = { $agent } { $skill } instalada

journal.cli.sol.skills.subcommand.invalid = { $skill_command }: erro: subcomando desconhecido { $command_name }

journal.cli.sol.skills.subcommand.missing = { $skill_command }: erro: falta o subcomando

journal.cli.sol.skills.symlink.unsupported = a criação de links simbólicos não é aceita

journal.cli.sol.skills.target.ineligible = o destino não pode receber a instalação

journal.cli.sol.skills.target.parent = o destino não tem um diretório pai

journal.cli.sol.skills.target.preserved = o caminho de destino se sobrepõe ao diário protegido ou é preservado

journal.cli.sol.skills.tree.directory = a árvore da skill exige um diretório comum

journal.cli.sol.skills.tree.linked = entradas vinculadas não são permitidas nas árvores de skills pessoais

journal.cli.sol.skills.tree.reference = a referência à skill incluída exige um diretório com um { $skill_file } comum

journal.cli.sol.skills.tree.special = entradas especiais não são permitidas nas árvores de skills pessoais

journal.cli.sol.skills.usage = Uso: { $syntax }

journal.cli.sol.skills.warning.existing = aviso { $agent } { $skill } -> { $path } (o conteúdo que já existia no destino foi preservado)

journal.cli.sol.skills.warning.retired = aviso { $agent } { $skill } -> { $path } (não corresponde à skill { $retired_skill } descontinuada; o conteúdo que já existia em { $path } foi preservado)

journal.cli.sol.skills.warning.stale = aviso { $agent } { $skill } -> { $path } (o conteúdo que já existia no destino desatualizado foi preservado)

journal.cli.sol.skills.warnings = Avisos:

journal.cli.sol.speakers.attribute.segment.accumulated.voiceprints = { $line_break }Impressões de voz acumuladas:

journal.cli.sol.speakers.attribute.segment.by.method = { $line_break }Por método:

journal.cli.sol.speakers.attribute.segment.embeddings = { $quantity ->
    [one] { $spacing_2 }{ $entity_id }: { $embeddings } representação vetorial
    [many] { $spacing_2 }{ $entity_id }: { $embeddings } de representações vetoriais
   *[other] { $spacing_2 }{ $entity_id }: { $embeddings } representações vetoriais
    }

journal.cli.sol.speakers.attribute.segment.resolved = Resolvidas:{ $spacing_2 }{ $resolved }

journal.cli.sol.speakers.attribute.segment.sentences = Frases: { $count }

journal.cli.sol.speakers.attribute.segment.unmatched = Sem correspondência: { $count }

journal.cli.sol.speakers.attribute.segment.wrote = { $line_break }Gravado: { $path }

journal.cli.sol.speakers.backfill.completed.count = Total concluído:{ $spacing_11 }{ $count }

journal.cli.sol.speakers.backfill.elapsed.s = Tempo decorrido:{ $spacing_19 }{ $elapsed } s

journal.cli.sol.speakers.backfill.error.count = Total de erros:{ $spacing_15 }{ $count }

journal.cli.sol.speakers.backfill.errors.and.more = { $spacing_2 }... e mais { $count }

journal.cli.sol.speakers.backfill.failure.detail = Detalhe da falha:{ $spacing_12 }{ $detail }

journal.cli.sol.speakers.backfill.failure.stage = Etapa da falha:{ $spacing_13 }{ $stage }

journal.cli.sol.speakers.backfill.last.seen.entities.seen = Entidades vistas:{ $spacing_12 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.pending.by.entity = { $line_break }Pendências por entidade:

journal.cli.sol.speakers.backfill.last.seen.rows.pending = Linhas pendentes:{ $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.rows.written = Linhas gravadas:{ $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.speaker.label.files.read = Arquivos de rótulos de falante lidos: { $count }

journal.cli.sol.speakers.backfill.last.seen.voiceprint.rows.scanned = Linhas de impressão de voz examinadas:{ $spacing_2 }{ $count }

journal.cli.sol.speakers.backfill.note.backfill.operation.has.immutable = Observação: a operação { $id } de processar o que ficou para trás tem opções que não podem ser alteradas.{ $line_break }Para retomar com configurações compatíveis, tente:{ $line_break }{ $spacing_2 }{ $command } { $option_operation_id } { $id } { $option_commit }{ $line_break }

journal.cli.sol.speakers.backfill.operation.id = ID da operação:{ $spacing_14 }{ $op_id }

journal.cli.sol.speakers.backfill.pending.count = Total pendente:{ $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.protected.skipped = Protegidos (pulados):{ $spacing_7 }{ $count }

journal.cli.sol.speakers.backfill.selected.for.backfill = Selecionados para processar:{ $spacing_5 }{ $count }

journal.cli.sol.speakers.backfill.starting.speaker.attribution.backfill = Começando a processar o que ficou para trás na atribuição de falantes...

journal.cli.sol.speakers.backfill.status = Estado:{ $spacing_20 }{ $status }

journal.cli.sol.speakers.backfill.total.planned.count = Total planejado:{ $spacing_7 }{ $count }

journal.cli.sol.speakers.backfill.total.segments.scanned = Total de segmentos examinados:{ $spacing_4 }{ $count }

journal.cli.sol.speakers.bootstrap.bootstrapping.voiceprints.from.single.speaker = Inicializando impressões de voz a partir de segmentos com um único falante...

journal.cli.sol.speakers.bootstrap.stats.embeddings.saved = Representações vetoriais salvas: { $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.duplicate = Representações vetoriais puladas (duplicatas): { $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.owner = Representações vetoriais puladas (titular): { $count }

journal.cli.sol.speakers.bootstrap.stats.entities.created = Entidades criadas: { $count }

journal.cli.sol.speakers.bootstrap.stats.segments.scanned = Segmentos examinados: { $count }

journal.cli.sol.speakers.bootstrap.stats.single.speaker.segments = Segmentos com um único falante: { $count }

journal.cli.sol.speakers.bootstrap.stats.top.speakers.by.embedding.count = Principais falantes por número de representações vetoriais:

journal.cli.sol.speakers.bootstrap.stats.unique.speakers = Falantes distintos: { $count }

journal.cli.sol.speakers.build.from.tags.guidance = Orientação: { $guidance }

journal.cli.sol.speakers.build.from.tags.manual.tags = Etiquetas manuais: { $tags }

journal.cli.sol.speakers.build.from.tags.next.step = Próximo passo: { $step }

journal.cli.sol.speakers.build.from.tags.observed = Observado: { $observed }

journal.cli.sol.speakers.build.from.tags.owner.centroid.already.confirmed = O centroide do titular já está confirmado.

journal.cli.sol.speakers.build.from.tags.owner.centroid.confirmed.from.manual = Centroide do titular confirmado a partir das etiquetas manuais (principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.build.from.tags.owner.manual.tags.are.not = As etiquetas manuais do titular não estão prontas.

journal.cli.sol.speakers.build.from.tags.reason = Motivo: { $reason }

journal.cli.sol.speakers.build.from.tags.threshold = Limite: { $threshold }

journal.cli.sol.speakers.confirm.owner.review.error.owner.voice.candidates.must = erro: Os candidatos à voz do titular precisam ser confirmados no navegador.{ $line_break }Revise e confirme em { $review_entry }

journal.cli.sol.speakers.correct.line.corrected = Corrigido { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }: { $new_speaker }

journal.cli.sol.speakers.day.segments.showing.of.segments.limit = { $quantity ->
    [one] Mostrando { $shown } de { $total } segmento (limite: { $limit })
    [many] Mostrando { $shown } de { $total } de segmentos (limite: { $limit })
   *[other] Mostrando { $shown } de { $total } segmentos (limite: { $limit })
    }

journal.cli.sol.speakers.discover.cluster.samples.across.segments = { $quantity ->
    [one] { $segments_quantity ->
    [one] { $spacing_2 }Agrupamento { $cluster }: { $samples } amostra em { $segments } segmento
    [many] { $spacing_2 }Agrupamento { $cluster }: { $samples } amostra em { $segments } de segmentos
   *[other] { $spacing_2 }Agrupamento { $cluster }: { $samples } amostra em { $segments } segmentos
    }
    [many] { $segments_quantity ->
    [one] { $spacing_2 }Agrupamento { $cluster }: { $samples } de amostras em { $segments } segmento
    [many] { $spacing_2 }Agrupamento { $cluster }: { $samples } de amostras em { $segments } de segmentos
   *[other] { $spacing_2 }Agrupamento { $cluster }: { $samples } de amostras em { $segments } segmentos
    }
   *[other] { $segments_quantity ->
    [one] { $spacing_2 }Agrupamento { $cluster }: { $samples } amostras em { $segments } segmento
    [many] { $spacing_2 }Agrupamento { $cluster }: { $samples } amostras em { $segments } de segmentos
   *[other] { $spacing_2 }Agrupamento { $cluster }: { $samples } amostras em { $segments } segmentos
    }
    }

journal.cli.sol.speakers.discover.found.unknown.speaker.cluster.s = { $quantity ->
    [one] { $clusters } agrupamento de falante desconhecido encontrado:{ $line_break }
    [many] { $clusters } de agrupamentos de falantes desconhecidos encontrados:{ $line_break }
   *[other] { $clusters } agrupamentos de falantes desconhecidos encontrados:{ $line_break }
    }

journal.cli.sol.speakers.discover.no.recurring.unknown.speakers.found = Nenhum falante desconhecido recorrente encontrado.

journal.cli.sol.speakers.discover.sid = { $spacing_4 }- { $day }/{ $stream }/{ $segment } sid={ $sentence_id }: { $text }

journal.cli.sol.speakers.discovery.error.try.again = tente novamente

journal.cli.sol.speakers.discovery.warnings.warning = Aviso: { $reason_code }: { $message }

journal.cli.sol.speakers.discovery.warnings.warning.count = Aviso: { $reason_code }: { $message } count={ $count }

journal.cli.sol.speakers.errors.errors = { $line_break }Erros ({ $count }):

journal.cli.sol.speakers.follow.backfill.backfill.in.progress.status.completed = Processando o que ficou para trás: status={ $status_kind }, completed={ $completed }/{ $total }, pending={ $pending }

journal.cli.sol.speakers.follow.backfill.backfill.not.completed.status.to = { $line_break }O processamento do que ficou para trás não foi concluído (estado: { $status_kind }).{ $line_break }Para verificar o estado:{ $line_break }{ $spacing_2 }{ $command_1 } { $operation_id }{ $line_break }Para retomar:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.follow.repair.start.repair.in.progress.segments.repaired = Reparo em andamento, segmentos reparados até agora: { $count }

journal.cli.sol.speakers.follow.repair.start.repair.running = Reparo em execução: { $operation_id }

journal.cli.sol.speakers.identify.error.inspect.operations.with.solstone.call = Examine as operações com: { $command }

journal.cli.sol.speakers.identify.error.inspect.this.operation.with.solstone = Examine esta operação com: { $command } { $operation_id }

journal.cli.sol.speakers.identify.error.retry.with.the.same.request = Tente novamente com o mesmo { $option_request_id } { $request_id }.

journal.cli.sol.speakers.identify.name.required.usage = Uso: { $command } { $syntax }{ $line_break }Tente '{ $help_command }' para ver a ajuda.{ $line_break }{ $box_left } Erro { $box_top }{ $line_break }{ $box_edge } Valor inválido: name ou { $entity_option } é obrigatório{ $box_padding }{ $box_edge }{ $line_break }{ $box_bottom }{ $line_break }

journal.cli.sol.speakers.parse.stream.layout.option.error.invalid.value.for.stream = Erro: valor inválido para { $option_stream_layout }

journal.cli.sol.speakers.presence.candidate.meeting.unvoiced.screen.meeting.days.voice.no = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.meeting.voiced.screen.meeting.days.voice.yes = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.candidate.mention.unvoiced.setting.speakers.voice.no = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.mention.voiced.setting.speakers.voice.yes = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.cluster.statements.segments.conversations = { $quantity ->
    [one] { $segments_quantity ->
    [one] { $conversations_quantity ->
    [one] Agrupamento { $cluster }: { $statements } fala, { $segments } segmento, { $conversations } conversa
    [many] Agrupamento { $cluster }: { $statements } fala, { $segments } segmento, { $conversations } de conversas
   *[other] Agrupamento { $cluster }: { $statements } fala, { $segments } segmento, { $conversations } conversas
    }
    [many] { $conversations_quantity ->
    [one] Agrupamento { $cluster }: { $statements } fala, { $segments } de segmentos, { $conversations } conversa
    [many] Agrupamento { $cluster }: { $statements } fala, { $segments } de segmentos, { $conversations } de conversas
   *[other] Agrupamento { $cluster }: { $statements } fala, { $segments } de segmentos, { $conversations } conversas
    }
   *[other] { $conversations_quantity ->
    [one] Agrupamento { $cluster }: { $statements } fala, { $segments } segmentos, { $conversations } conversa
    [many] Agrupamento { $cluster }: { $statements } fala, { $segments } segmentos, { $conversations } de conversas
   *[other] Agrupamento { $cluster }: { $statements } fala, { $segments } segmentos, { $conversations } conversas
    }
    }
    [many] { $segments_quantity ->
    [one] { $conversations_quantity ->
    [one] Agrupamento { $cluster }: { $statements } de falas, { $segments } segmento, { $conversations } conversa
    [many] Agrupamento { $cluster }: { $statements } de falas, { $segments } segmento, { $conversations } de conversas
   *[other] Agrupamento { $cluster }: { $statements } de falas, { $segments } segmento, { $conversations } conversas
    }
    [many] { $conversations_quantity ->
    [one] Agrupamento { $cluster }: { $statements } de falas, { $segments } de segmentos, { $conversations } conversa
    [many] Agrupamento { $cluster }: { $statements } de falas, { $segments } de segmentos, { $conversations } de conversas
   *[other] Agrupamento { $cluster }: { $statements } de falas, { $segments } de segmentos, { $conversations } conversas
    }
   *[other] { $conversations_quantity ->
    [one] Agrupamento { $cluster }: { $statements } de falas, { $segments } segmentos, { $conversations } conversa
    [many] Agrupamento { $cluster }: { $statements } de falas, { $segments } segmentos, { $conversations } de conversas
   *[other] Agrupamento { $cluster }: { $statements } de falas, { $segments } segmentos, { $conversations } conversas
    }
    }
   *[other] { $segments_quantity ->
    [one] { $conversations_quantity ->
    [one] Agrupamento { $cluster }: { $statements } falas, { $segments } segmento, { $conversations } conversa
    [many] Agrupamento { $cluster }: { $statements } falas, { $segments } segmento, { $conversations } de conversas
   *[other] Agrupamento { $cluster }: { $statements } falas, { $segments } segmento, { $conversations } conversas
    }
    [many] { $conversations_quantity ->
    [one] Agrupamento { $cluster }: { $statements } falas, { $segments } de segmentos, { $conversations } conversa
    [many] Agrupamento { $cluster }: { $statements } falas, { $segments } de segmentos, { $conversations } de conversas
   *[other] Agrupamento { $cluster }: { $statements } falas, { $segments } de segmentos, { $conversations } conversas
    }
   *[other] { $conversations_quantity ->
    [one] Agrupamento { $cluster }: { $statements } falas, { $segments } segmentos, { $conversations } conversa
    [many] Agrupamento { $cluster }: { $statements } falas, { $segments } segmentos, { $conversations } de conversas
   *[other] Agrupamento { $cluster }: { $statements } falas, { $segments } segmentos, { $conversations } conversas
    }
    }
    }

journal.cli.sol.speakers.presence.cluster.was.not.found.run = O agrupamento { $cluster_id } não foi encontrado.{ $line_break }Execute '{ $command }' para gerar ids de agrupamento válidos.{ $line_break }

journal.cli.sol.speakers.presence.co.presence = { $line_break }Copresença:

journal.cli.sol.speakers.presence.evidence.complete = Indícios: completos

journal.cli.sol.speakers.presence.evidence.gap.s = { $quantity ->
    [one] Indícios: { $gaps } lacuna
    [many] Indícios: { $gaps } de lacunas
   *[other] Indícios: { $gaps } lacunas
    }

journal.cli.sol.speakers.presence.mentions = { $line_break }Menções:

journal.cli.sol.speakers.presence.no.candidate.entities.found = Nenhuma entidade candidata encontrada.

journal.cli.sol.speakers.propagate.applied.applied.statements.in.segments = { $quantity ->
    [one] { $segment_count_quantity ->
    [one] Aplicado: { $statement_count } fala em { $segment_count } segmento
    [many] Aplicado: { $statement_count } fala em { $segment_count } de segmentos
   *[other] Aplicado: { $statement_count } fala em { $segment_count } segmentos
    }
    [many] { $segment_count_quantity ->
    [one] Aplicado: { $statement_count } de falas em { $segment_count } segmento
    [many] Aplicado: { $statement_count } de falas em { $segment_count } de segmentos
   *[other] Aplicado: { $statement_count } de falas em { $segment_count } segmentos
    }
   *[other] { $segment_count_quantity ->
    [one] Aplicado: { $statement_count } falas em { $segment_count } segmento
    [many] Aplicado: { $statement_count } falas em { $segment_count } de segmentos
   *[other] Aplicado: { $statement_count } falas em { $segment_count } segmentos
    }
    }

journal.cli.sol.speakers.propagate.errors = { $line_break }Erros:

journal.cli.sol.speakers.propagate.nothing.else.would.change = Nada mais mudaria.

journal.cli.sol.speakers.propagate.reverse.with.solstone.call.commit = Para reverter, use: { $command } { $operation } { $old_speaker } { $new_speaker } { $option_commit }

journal.cli.sol.speakers.propagate.would.change.would.change.statements.in.segments = { $quantity ->
    [one] { $segment_count_quantity ->
    [one] Mudaria: { $statement_count } fala em { $segment_count } segmento
    [many] Mudaria: { $statement_count } fala em { $segment_count } de segmentos
   *[other] Mudaria: { $statement_count } fala em { $segment_count } segmentos
    }
    [many] { $segment_count_quantity ->
    [one] Mudaria: { $statement_count } de falas em { $segment_count } segmento
    [many] Mudaria: { $statement_count } de falas em { $segment_count } de segmentos
   *[other] Mudaria: { $statement_count } de falas em { $segment_count } segmentos
    }
   *[other] { $segment_count_quantity ->
    [one] Mudaria: { $statement_count } falas em { $segment_count } segmento
    [many] Mudaria: { $statement_count } falas em { $segment_count } de segmentos
   *[other] Mudaria: { $statement_count } falas em { $segment_count } segmentos
    }
    }

journal.cli.sol.speakers.rebuild.owner.guidance = Orientação: { $step }

journal.cli.sol.speakers.rebuild.owner.next.step = Próximo passo: { $next_step }

journal.cli.sol.speakers.rebuild.owner.override.applied.true = Substituição aplicada: true

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuild.did.not = A recriação do centroide do titular não gravou nada.

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuilt.principal.cluster = Centroide do titular recriado (principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.rebuild.owner.owner.centroid.unchanged.evidence.already = O centroide do titular não mudou; os indícios já correspondem.

journal.cli.sol.speakers.reject.owner.error.version.is.required = Erro: { $option_version } é obrigatória.

journal.cli.sol.speakers.repair.check.status.advice.to.check.status.solstone.call = { $line_break }Para verificar o estado:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.dry.run.complete = Completo:{ $spacing_2 }{ $complete }

journal.cli.sol.speakers.repair.dry.run.entities.with.voiceprints.to.remove = { $line_break }Entidades com impressões de voz a remover: { $entities }

journal.cli.sol.speakers.repair.dry.run.gaps.detected = { $line_break }Lacunas detectadas ({ $gaps }):

journal.cli.sol.speakers.repair.dry.run.mode.dry.run = Modo:{ $spacing_6 }simulação

journal.cli.sol.speakers.repair.dry.run.rows = { $quantity ->
    [one] { $spacing_2 }- { $id } ({ $rows } linha)
    [many] { $spacing_2 }- { $id } ({ $rows } de linhas)
   *[other] { $spacing_2 }- { $id } ({ $rows } linhas)
    }

journal.cli.sol.speakers.repair.dry.run.segments.to.repair = { $line_break }Segmentos a reparar: { $segments }

journal.cli.sol.speakers.repair.in.progress.status.advice = { $line_break }O reparo ainda pode estar em execução no diário. Não inicie outro.{ $line_break }Para verificar o estado:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.refused.run.again = depois que isso for corrigido, execute o reparo novamente.

journal.cli.sol.speakers.repair.starting.speaker.contamination.repair = Iniciando o reparo da contaminação de falantes...

journal.cli.sol.speakers.repair.status.clean = Limpo:{ $spacing_5 }{ $clean }

journal.cli.sol.speakers.repair.status.last.failure = Última falha: { $stage } ({ $code })

journal.cli.sol.speakers.repair.status.left.older.transcript = { $quantity ->
    [one] deixado como estava: { $count } segmento em que as suas respostas sobre quem falou pertencem a uma transcrição anterior
    [many] deixados como estavam: { $count } de segmentos em que as suas respostas sobre quem falou pertencem a uma transcrição anterior
   *[other] deixados como estavam: { $count } segmentos em que as suas respostas sobre quem falou pertencem a uma transcrição anterior
    }

journal.cli.sol.speakers.repair.status.left.recording.unusable = { $quantity ->
    [one] deixado como estava: { $count } segmento com algo que não pode ser usado: um arquivo ou uma escolha anterior sobre a quem um nome se refere
    [many] deixados como estavam: { $count } de segmentos com algo que não pode ser usado: um arquivo ou uma escolha anterior sobre a quem um nome se refere
   *[other] deixados como estavam: { $count } segmentos com algo que não pode ser usado: um arquivo ou uma escolha anterior sobre a quem um nome se refere
    }

journal.cli.sol.speakers.repair.status.left.rerun = executar o reparo novamente não vai alterar esses itens. os registros do seu diário identificam cada um e dizem por quê.

journal.cli.sol.speakers.repair.status.left.samples.unusable = { $quantity ->
    [one] deixado como estava: { $count } arquivo de impressão de voz que o reparo não consegue editar
    [many] deixados como estavam: { $count } de arquivos de impressão de voz que o reparo não consegue editar
   *[other] deixados como estavam: { $count } arquivos de impressão de voz que o reparo não consegue editar
    }

journal.cli.sol.speakers.repair.status.segments.repaired = Segmentos reparados: { $count }

journal.cli.sol.speakers.repair.status.status = Estado:{ $spacing_4 }{ $status }

journal.cli.sol.speakers.repair.stopped.advice.to.resume.solstone.call.speakers = { $line_break }Para retomar:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.report.only = APENAS RELATÓRIO — passe { $option_commit } para gravar.{ $line_break }

journal.cli.sol.speakers.resolve.names.ambiguous = { $line_break }Ambíguos ({ $count }):

journal.cli.sol.speakers.resolve.names.auto.merged = { $line_break }Mesclados automaticamente ({ $count }):

journal.cli.sol.speakers.resolve.names.entities.with.voiceprints = Entidades com impressões de voz: { $count }

journal.cli.sol.speakers.resolve.names.high.similarity.pairs = Pares muito semelhantes: { $count }

journal.cli.sol.speakers.resolve.names.kept.separate = { $line_break }pulados porque você escolheu mantê-los separados ({ $count }):

journal.cli.sol.speakers.resolve.names.merging.name.variants.can.t = A mesclagem de variantes de nome não pode ser desfeita. Revise o relatório sem { $option_commit } e, depois que o titular aprovar, execute novamente com { $option_commit } { $option_yes }.

journal.cli.sol.speakers.resolve.names.pairs.compared = Pares comparados: { $count }

journal.cli.sol.speakers.resolve.names.resolving.speaker.name.variants = Resolvendo variantes de nomes de falantes...

journal.cli.sol.speakers.seed.from.imports.seeding.voiceprints.from.import.segments = Semeando impressões de voz a partir de segmentos importados...

journal.cli.sol.speakers.seed.from.imports.segments.with.speakers = Segmentos com falantes: { $count }

journal.cli.sol.speakers.seed.from.imports.speakers.by.embedding.count = Falantes por número de representações vetoriais:

journal.cli.sol.speakers.seed.from.imports.unmatched.speakers = { $line_break }Falantes sem correspondência ({ $count }):

journal.cli.sol.speakers.sentences.sentences.for = Frases de { $day }/{ $stream }/{ $segment }/{ $source }:

journal.cli.sol.speakers.tag.owner.owner.sentence.already.tagged = Frase do titular já etiquetada: { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.tagged.owner.sentence = Frase do titular etiquetada: { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.voice.saved.updating = a sua voz está salva. o seu diário está agora atualizando os rótulos das conversas passadas de todos os meses.

journal.cli.sol.speakers.tag.owner.voice.saved.waiting = a sua voz está salva. as conversas passadas serão atualizadas em até um dia.

journal.cli.sol.speakers.tag.owner.voice.unsaved = a sua voz ainda não está salva. execute { $command } para ver o motivo.

journal.cli.sol.speakers.wipe.couldn.t.erase.now.it = não foi possível apagar agora; fica aguardando na lixeira

journal.cli.sol.speakers.wipe.erase.needs.commit = { $option_erase } exige { $option_commit }

journal.cli.sol.speakers.wipe.erased.erased = apagado

journal.cli.sol.speakers.wipe.files.b = { $quantity ->
    [one] { $label }: { $files } arquivo ({ $bytes } B)
    [many] { $label }: { $files } de arquivos ({ $bytes } B)
   *[other] { $label }: { $files } arquivos ({ $bytes } B)
    }

journal.cli.sol.speakers.wipe.in.the.trash = na lixeira

journal.cli.sol.speakers.wipe.in.the.trash.erases = na lixeira; será apagado em { $day }

journal.cli.sol.speakers.wipe.total.files.b = { $quantity ->
    [one] total{ $spacing_14 }: { $files } arquivo ({ $bytes } B)
    [many] total{ $spacing_14 }: { $files } de arquivos ({ $bytes } B)
   *[other] total{ $spacing_14 }: { $files } arquivos ({ $bytes } B)
    }

journal.cli.sol.unsupported = Comando nativo do { $solstone_name } não aceito.

journal.cli.sol.update.argument.automatic.conflict = { $automatic_flag } e { $unattended_flag } só podem ser combinadas com { $json_flag }

journal.cli.sol.update.argument.automatic.missing = { $automatic_flag } exige { $automatic_values }

journal.cli.sol.update.argument.automatic.value = { $automatic_flag } aceita { $automatic_values }, e não '{ $value }'

journal.cli.sol.update.argument.lane.missing = { $lane_flag } exige um valor

journal.cli.sol.update.argument.lane.utf8 = { $lane_flag } deve ser { $encoding } válido

journal.cli.sol.update.argument.lane.value = faixa de lançamento inválida '{ $lane }'; escolha { $lane_values }

journal.cli.sol.update.argument.mode.conflict.v2 = escolha apenas uma entre { $check_flag }, { $hold_flag } ou { $unhold_flag }

journal.cli.sol.update.argument.unknown = opção não reconhecida: { $flag }

journal.cli.sol.update.argument.utf8 = os argumentos devem ser { $encoding } válido

journal.cli.sol.update.argument.version.conflict = { $version_flag } não pode ser combinada com { $check_flag }, { $hold_flag } ou { $unhold_flag }

journal.cli.sol.update.argument.version.format = formato de versão inválido '{ $version }'; deve ser { $version_format } ou { $revision_format }

journal.cli.sol.update.argument.version.missing = { $version_flag } exige um valor

journal.cli.sol.update.argument.version.numeric = formato de versão inválido '{ $version }'; os componentes devem ser numéricos

journal.cli.sol.update.argument.version.revision = revisão de plataforma inválida em '{ $version }'; a revisão deve ter apenas dígitos

journal.cli.sol.update.argument.version.utf8 = { $version_flag } deve ser { $encoding } válido

journal.cli.sol.update.argument.yes.conflict = { $yes_flag } não pode ser combinada com { $check_flag }, { $hold_flag } ou { $unhold_flag }

journal.cli.sol.update.automatic.choice = não foi possível salvar a sua escolha.

journal.cli.sol.update.automatic.home = não foi possível encontrar o seu diretório de dados.

journal.cli.sol.update.automatic.ineligible = esta instalação não pode se atualizar sozinha. as atualizações automáticas funcionam em uma instalação feita a partir de { $install_url }.

journal.cli.sol.update.automatic.ineligible.generic = esta instalação não pode se atualizar sozinha.

journal.cli.sol.update.automatic.linux = { $automatic_command } funciona no linux.

journal.cli.sol.update.automatic.mixed = se você instalou apenas parte do { $brand } como pacote do sistema, as atualizações automáticas não estão disponíveis. para atualizar, execute { $update_command }.

journal.cli.sol.update.automatic.off = as atualizações automáticas estão desativadas. para atualizar, execute { $update_command }.

journal.cli.sol.update.automatic.on = as atualizações automáticas estão ativadas. o seu diário nunca reinicia por conta própria; uma nova versão começa a rodar na próxima vez que ele reiniciar.

journal.cli.sol.update.automatic.package.add = instalado a partir de um pacote. para receber atualizações pelo atualizador do seu sistema, adicione o repositório do { $brand }: { $package_url }

journal.cli.sol.update.automatic.prefix = o nome do diretório de instalação não pode ser usado em um arquivo de serviço.

journal.cli.sol.update.automatic.run = { $result ->
    [up-to-date] atualização automática: tudo atualizado
    [installed] atualização automática: uma nova versão foi instalada
    [off] atualização automática: as atualizações automáticas estão desativadas
    [paused] atualização automática: interrompida após duas tentativas que não deram certo
    [held] atualização automática: as atualizações estão retidas
    [hold-unknown] atualização automática: não é possível ler a retenção de atualizações
    [offline] atualização automática: não foi possível conectar ao serviço de atualização
    [metered] atualização automática: aguardando uma conexão que não seja limitada
    [waiting-for-signed-installer] atualização automática: aguardando a próxima versão
    [busy] atualização automática: outra atualização estava em execução
    [not-eligible] atualização automática: esta instalação não pode se atualizar sozinha
    *[failed] atualização automática: a atualização não deu certo ({ $code })
    }

journal.cli.sol.update.automatic.session = não foi possível configurar a verificação diária de atualizações. a sessão do systemd da sua conta talvez não esteja em execução.

journal.cli.sol.update.automatic.status = { $choice ->
    [on] atualizações automáticas: ativadas
    [off] atualizações automáticas: desativadas
    [unasked] atualizações automáticas: não ativadas
    *[paused] atualizações automáticas: interrompidas após duas tentativas que não deram certo
    }

journal.cli.sol.update.automatic.status.checked = { $choice ->
    [on] atualizações automáticas: ativadas · última verificação: { $date }
    [off] atualizações automáticas: desativadas · última verificação: { $date }
    [unasked] atualizações automáticas: não ativadas · última verificação: { $date }
    *[paused] atualizações automáticas: interrompidas após duas tentativas que não deram certo · última verificação: { $date }
    }

journal.cli.sol.update.automatic.status.off.result = { $result ->
    [up-to-date] atualizações automáticas: desativadas · tudo atualizado
    [installed] atualizações automáticas: desativadas · uma nova versão foi instalada
    [off] atualizações automáticas: desativadas · as atualizações automáticas estão desativadas
    [paused] atualizações automáticas: desativadas · interrompidas após duas tentativas que não deram certo
    [held] atualizações automáticas: desativadas · as atualizações estão retidas
    [hold-unknown] atualizações automáticas: desativadas · não é possível ler a retenção de atualizações
    [offline] atualizações automáticas: desativadas · não foi possível conectar ao serviço de atualização
    [metered] atualizações automáticas: desativadas · aguardando uma conexão que não seja limitada
    [waiting-for-signed-installer] atualizações automáticas: desativadas · aguardando a próxima versão
    [busy] atualizações automáticas: desativadas · outra atualização estava em execução
    [not-eligible] atualizações automáticas: desativadas · esta instalação não pode se atualizar sozinha
    *[failed] atualizações automáticas: desativadas · a atualização não deu certo ({ $code })
    }

journal.cli.sol.update.automatic.status.off.result.checked = { $result ->
    [up-to-date] atualizações automáticas: desativadas · última verificação: { $date } · tudo atualizado
    [installed] atualizações automáticas: desativadas · última verificação: { $date } · uma nova versão foi instalada
    [off] atualizações automáticas: desativadas · última verificação: { $date } · as atualizações automáticas estão desativadas
    [paused] atualizações automáticas: desativadas · última verificação: { $date } · interrompidas após duas tentativas que não deram certo
    [held] atualizações automáticas: desativadas · última verificação: { $date } · as atualizações estão retidas
    [hold-unknown] atualizações automáticas: desativadas · última verificação: { $date } · não é possível ler a retenção de atualizações
    [offline] atualizações automáticas: desativadas · última verificação: { $date } · não foi possível conectar ao serviço de atualização
    [metered] atualizações automáticas: desativadas · última verificação: { $date } · aguardando uma conexão que não seja limitada
    [waiting-for-signed-installer] atualizações automáticas: desativadas · última verificação: { $date } · aguardando a próxima versão
    [busy] atualizações automáticas: desativadas · última verificação: { $date } · outra atualização estava em execução
    [not-eligible] atualizações automáticas: desativadas · última verificação: { $date } · esta instalação não pode se atualizar sozinha
    *[failed] atualizações automáticas: desativadas · última verificação: { $date } · a atualização não deu certo ({ $code })
    }

journal.cli.sol.update.automatic.status.on.result = { $result ->
    [up-to-date] atualizações automáticas: ativadas · tudo atualizado
    [installed] atualizações automáticas: ativadas · uma nova versão foi instalada
    [off] atualizações automáticas: ativadas · as atualizações automáticas estão desativadas
    [paused] atualizações automáticas: ativadas · interrompidas após duas tentativas que não deram certo
    [held] atualizações automáticas: ativadas · as atualizações estão retidas
    [hold-unknown] atualizações automáticas: ativadas · não é possível ler a retenção de atualizações
    [offline] atualizações automáticas: ativadas · não foi possível conectar ao serviço de atualização
    [metered] atualizações automáticas: ativadas · aguardando uma conexão que não seja limitada
    [waiting-for-signed-installer] atualizações automáticas: ativadas · aguardando a próxima versão
    [busy] atualizações automáticas: ativadas · outra atualização estava em execução
    [not-eligible] atualizações automáticas: ativadas · esta instalação não pode se atualizar sozinha
    *[failed] atualizações automáticas: ativadas · a atualização não deu certo ({ $code })
    }

journal.cli.sol.update.automatic.status.on.result.checked = { $result ->
    [up-to-date] atualizações automáticas: ativadas · última verificação: { $date } · tudo atualizado
    [installed] atualizações automáticas: ativadas · última verificação: { $date } · uma nova versão foi instalada
    [off] atualizações automáticas: ativadas · última verificação: { $date } · as atualizações automáticas estão desativadas
    [paused] atualizações automáticas: ativadas · última verificação: { $date } · interrompidas após duas tentativas que não deram certo
    [held] atualizações automáticas: ativadas · última verificação: { $date } · as atualizações estão retidas
    [hold-unknown] atualizações automáticas: ativadas · última verificação: { $date } · não é possível ler a retenção de atualizações
    [offline] atualizações automáticas: ativadas · última verificação: { $date } · não foi possível conectar ao serviço de atualização
    [metered] atualizações automáticas: ativadas · última verificação: { $date } · aguardando uma conexão que não seja limitada
    [waiting-for-signed-installer] atualizações automáticas: ativadas · última verificação: { $date } · aguardando a próxima versão
    [busy] atualizações automáticas: ativadas · última verificação: { $date } · outra atualização estava em execução
    [not-eligible] atualizações automáticas: ativadas · última verificação: { $date } · esta instalação não pode se atualizar sozinha
    *[failed] atualizações automáticas: ativadas · última verificação: { $date } · a atualização não deu certo ({ $code })
    }

journal.cli.sol.update.automatic.status.paused.result = { $result ->
    [up-to-date] atualizações automáticas: interrompidas após duas tentativas que não deram certo · tudo atualizado
    [installed] atualizações automáticas: interrompidas após duas tentativas que não deram certo · uma nova versão foi instalada
    [off] atualizações automáticas: interrompidas após duas tentativas que não deram certo · as atualizações automáticas estão desativadas
    [paused] atualizações automáticas: interrompidas após duas tentativas que não deram certo · interrompidas após duas tentativas que não deram certo
    [held] atualizações automáticas: interrompidas após duas tentativas que não deram certo · as atualizações estão retidas
    [hold-unknown] atualizações automáticas: interrompidas após duas tentativas que não deram certo · não é possível ler a retenção de atualizações
    [offline] atualizações automáticas: interrompidas após duas tentativas que não deram certo · não foi possível conectar ao serviço de atualização
    [metered] atualizações automáticas: interrompidas após duas tentativas que não deram certo · aguardando uma conexão que não seja limitada
    [waiting-for-signed-installer] atualizações automáticas: interrompidas após duas tentativas que não deram certo · aguardando a próxima versão
    [busy] atualizações automáticas: interrompidas após duas tentativas que não deram certo · outra atualização estava em execução
    [not-eligible] atualizações automáticas: interrompidas após duas tentativas que não deram certo · esta instalação não pode se atualizar sozinha
    *[failed] atualizações automáticas: interrompidas após duas tentativas que não deram certo · a atualização não deu certo ({ $code })
    }

journal.cli.sol.update.automatic.status.paused.result.checked = { $result ->
    [up-to-date] atualizações automáticas: interrompidas após duas tentativas que não deram certo · última verificação: { $date } · tudo atualizado
    [installed] atualizações automáticas: interrompidas após duas tentativas que não deram certo · última verificação: { $date } · uma nova versão foi instalada
    [off] atualizações automáticas: interrompidas após duas tentativas que não deram certo · última verificação: { $date } · as atualizações automáticas estão desativadas
    [paused] atualizações automáticas: interrompidas após duas tentativas que não deram certo · última verificação: { $date } · interrompidas após duas tentativas que não deram certo
    [held] atualizações automáticas: interrompidas após duas tentativas que não deram certo · última verificação: { $date } · as atualizações estão retidas
    [hold-unknown] atualizações automáticas: interrompidas após duas tentativas que não deram certo · última verificação: { $date } · não é possível ler a retenção de atualizações
    [offline] atualizações automáticas: interrompidas após duas tentativas que não deram certo · última verificação: { $date } · não foi possível conectar ao serviço de atualização
    [metered] atualizações automáticas: interrompidas após duas tentativas que não deram certo · última verificação: { $date } · aguardando uma conexão que não seja limitada
    [waiting-for-signed-installer] atualizações automáticas: interrompidas após duas tentativas que não deram certo · última verificação: { $date } · aguardando a próxima versão
    [busy] atualizações automáticas: interrompidas após duas tentativas que não deram certo · última verificação: { $date } · outra atualização estava em execução
    [not-eligible] atualizações automáticas: interrompidas após duas tentativas que não deram certo · última verificação: { $date } · esta instalação não pode se atualizar sozinha
    *[failed] atualizações automáticas: interrompidas após duas tentativas que não deram certo · última verificação: { $date } · a atualização não deu certo ({ $code })
    }

journal.cli.sol.update.automatic.status.unasked.result = { $result ->
    [up-to-date] atualizações automáticas: não ativadas · tudo atualizado
    [installed] atualizações automáticas: não ativadas · uma nova versão foi instalada
    [off] atualizações automáticas: não ativadas · as atualizações automáticas estão desativadas
    [paused] atualizações automáticas: não ativadas · interrompidas após duas tentativas que não deram certo
    [held] atualizações automáticas: não ativadas · as atualizações estão retidas
    [hold-unknown] atualizações automáticas: não ativadas · não é possível ler a retenção de atualizações
    [offline] atualizações automáticas: não ativadas · não foi possível conectar ao serviço de atualização
    [metered] atualizações automáticas: não ativadas · aguardando uma conexão que não seja limitada
    [waiting-for-signed-installer] atualizações automáticas: não ativadas · aguardando a próxima versão
    [busy] atualizações automáticas: não ativadas · outra atualização estava em execução
    [not-eligible] atualizações automáticas: não ativadas · esta instalação não pode se atualizar sozinha
    *[failed] atualizações automáticas: não ativadas · a atualização não deu certo ({ $code })
    }

journal.cli.sol.update.automatic.status.unasked.result.checked = { $result ->
    [up-to-date] atualizações automáticas: não ativadas · última verificação: { $date } · tudo atualizado
    [installed] atualizações automáticas: não ativadas · última verificação: { $date } · uma nova versão foi instalada
    [off] atualizações automáticas: não ativadas · última verificação: { $date } · as atualizações automáticas estão desativadas
    [paused] atualizações automáticas: não ativadas · última verificação: { $date } · interrompidas após duas tentativas que não deram certo
    [held] atualizações automáticas: não ativadas · última verificação: { $date } · as atualizações estão retidas
    [hold-unknown] atualizações automáticas: não ativadas · última verificação: { $date } · não é possível ler a retenção de atualizações
    [offline] atualizações automáticas: não ativadas · última verificação: { $date } · não foi possível conectar ao serviço de atualização
    [metered] atualizações automáticas: não ativadas · última verificação: { $date } · aguardando uma conexão que não seja limitada
    [waiting-for-signed-installer] atualizações automáticas: não ativadas · última verificação: { $date } · aguardando a próxima versão
    [busy] atualizações automáticas: não ativadas · última verificação: { $date } · outra atualização estava em execução
    [not-eligible] atualizações automáticas: não ativadas · última verificação: { $date } · esta instalação não pode se atualizar sozinha
    *[failed] atualizações automáticas: não ativadas · última verificação: { $date } · a atualização não deu certo ({ $code })
    }

journal.cli.sol.update.catalogue.download = não foi possível obter o catálogo de versões.

journal.cli.sol.update.catalogue.key = não é possível ler a chave de lançamento deste build.

journal.cli.sol.update.catalogue.lane = faixa de lançamento desconhecida: { $lane }

journal.cli.sol.update.catalogue.latest = o marcador da versão mais recente está malformado.

journal.cli.sol.update.catalogue.pin = o catálogo de versões indica outra chave de lançamento.

journal.cli.sol.update.catalogue.release = o catálogo de versões não corresponde à versão solicitada.

journal.cli.sol.update.catalogue.schema.bad.catalogue.revision = o catálogo de versões é inválido: revisão do catálogo incorreta.

journal.cli.sol.update.catalogue.schema.bad.desktop.version = o catálogo de versões é inválido: versão de desktop incorreta.

journal.cli.sol.update.catalogue.schema.bad.installer = o catálogo de versões é inválido: instalador incorreto.

journal.cli.sol.update.catalogue.schema.bad.version = o catálogo de versões é inválido: versão incorreta.

journal.cli.sol.update.catalogue.schema.installer.in.an.unsupported.schema = o catálogo de versões é inválido: instalador em um esquema não aceito.

journal.cli.sol.update.catalogue.schema.key.id = o catálogo de versões é inválido: id da chave.

journal.cli.sol.update.catalogue.schema.no.journal.version = o catálogo de versões é inválido: sem versão do diário.

journal.cli.sol.update.catalogue.schema.no.version = o catálogo de versões é inválido: sem versão.

journal.cli.sol.update.catalogue.schema.not.json = o catálogo de versões é inválido: não é json.

journal.cli.sol.update.catalogue.schema.unsupported.protocol = o catálogo de versões é inválido: protocolo não aceito.

journal.cli.sol.update.catalogue.schema.unsupported.schema = o catálogo de versões é inválido: esquema não aceito.

journal.cli.sol.update.catalogue.signature = a verificação de assinatura do catálogo de versões falhou.

journal.cli.sol.update.catalogue.version = a versão de plataforma solicitada é inválida.

journal.cli.sol.update.help.v2 = usage: { $syntax }{ $line_break }{ $line_break }atualizar o diário e os apps do { $brand } que estão instalados.{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $check_option }{ $gap_6 }verificar se há uma atualização disponível, sem mudar nada{ $line_break }{ $indent_2 }{ $json_option }{ $gap_7 }emitir a saída em json{ $line_break }{ $indent_2 }{ $lane_option }{ $gap_7 }faixa de lançamento a acompanhar ({ $lane_values }){ $line_break }{ $indent_2 }{ $version_option }{ $gap_4 }versão específica a instalar{ $line_break }{ $indent_2 }{ $hold_option }{ $gap_7 }reter as atualizações, para que uma atualização posterior não as instale{ $line_break }{ $indent_2 }{ $unhold_option }{ $gap_5 }liberar a retenção de atualizações{ $line_break }{ $indent_2 }{ $yes_option }{ $gap_8 }aceitar as confirmações de atualização sem supervisão{ $line_break }{ $indent_2 }{ $automatic_option }{ $gap_2 }{ $automatic_values }: se o seu diário se atualiza sozinho uma vez por dia{ $line_break }{ $indent_2 }{ $help_option }{ $gap_7 }exibir esta mensagem de ajuda

journal.cli.sol.update.receipt.claimed.twice = o componente { $component } aparece tanto no comprovante de árvore quanto no de pacote

journal.cli.sol.update.receipt.duplicate.roles = há registro dos componentes do diário e da cli ao mesmo tempo

journal.cli.sol.update.receipt.incomplete = o comprovante de instalação está incompleto ou não é aceito. use o instalador original para recuperá-lo.

journal.cli.sol.update.receipt.key.duplicate = chave duplicada { $key }

journal.cli.sol.update.receipt.key.outside = chave fora de uma seção

journal.cli.sol.update.receipt.line.invalid = linha malformada: { $line }

journal.cli.sol.update.receipt.line.pair = não é key=value

journal.cli.sol.update.receipt.native.file = o { $receipt_file } nativo não é um arquivo comum

journal.cli.sol.update.receipt.native.malformed = { $receipt_file } nativo malformado: { $detail }

journal.cli.sol.update.receipt.native.route = a rota do comprovante nativo deve ser tree

journal.cli.sol.update.receipt.native.schema = { $schema_field } do comprovante nativo deve ser 1

journal.cli.sol.update.receipt.native.version = a versão instalada não corresponde a { $journal_field } do comprovante

journal.cli.sol.update.receipt.package.file = o { $config_file } do pacote não é um arquivo comum

journal.cli.sol.update.receipt.package.malformed = { $config_file } do pacote malformado: { $detail }

journal.cli.sol.update.receipt.section.duplicate = seção duplicada [{ $section }]

journal.cli.sol.update.receipt.section.key.duplicate = chave duplicada { $key } na seção [{ $section }]

journal.cli.sol.update.receipt.section.unclosed = cabeçalho de seção não fechado

journal.cli.sol.update.receipt.section.unknown = seção não reconhecida em { $config_file }: { $section }

journal.cli.sol.update.receipt.unrecorded = este diário foi instalado a partir de um pacote sem o instalador do { $brand }, então { $update_command } ainda não consegue atualizá-lo. execute { $install_command } uma vez. isso confere os arquivos instalados com a versão assinada, e depois disso { $update_command } passa a atualizá-lo.

journal.cli.sol.update.receipt.user.file = o { $config_file } pessoal não é um arquivo comum

journal.cli.sol.update.receipt.user.malformed = { $config_file } pessoal malformado: { $detail }

journal.cli.sol.update.report.available = há uma atualização disponível.

journal.cli.sol.update.report.available.package.add = há uma atualização disponível. instalado a partir de um pacote. para receber atualizações pelo atualizador do seu sistema, adicione o repositório do { $brand }: { $package_url }

journal.cli.sol.update.report.available.package.configured = há uma atualização disponível. instalado a partir de um pacote. as atualizações chegam pelo atualizador do seu sistema.

journal.cli.sol.update.report.catalogue.invalid = os metadados da versão selecionada são inválidos.

journal.cli.sol.update.report.checkout = esta cópia é uma árvore de trabalho do código-fonte. instale o diário publicado para atualizá-la.

journal.cli.sol.update.report.current = o seu diário está atualizado.

journal.cli.sol.update.report.current.package.add = o seu diário está atualizado. instalado a partir de um pacote. para receber atualizações pelo atualizador do seu sistema, adicione o repositório do { $brand }: { $package_url }

journal.cli.sol.update.report.current.package.configured = o seu diário está atualizado. instalado a partir de um pacote. as atualizações chegam pelo atualizador do seu sistema.

journal.cli.sol.update.report.held = as atualizações estão retidas. execute { $unhold_command } para liberá-las.

journal.cli.sol.update.report.hold.changed = não é possível ler a retenção de atualizações. nada foi alterado.

journal.cli.sol.update.report.hold.off = as atualizações não estão mais retidas.

journal.cli.sol.update.report.hold.on = as atualizações estão retidas.

journal.cli.sol.update.report.hold.save = não foi possível salvar a retenção de atualizações. verifique as permissões do seu diretório de dados.

journal.cli.sol.update.report.hold.unreadable = não é possível ler a retenção de atualizações.

journal.cli.sol.update.report.install.directory = não foi possível identificar o diretório de instalação.

journal.cli.sol.update.report.installer.arguments = argumentos do instalador inválidos.

journal.cli.sol.update.report.installer.failed = a instalação não deu certo. use o instalador original para recuperar.

journal.cli.sol.update.report.installer.fetch = não foi possível obter o instalador.

journal.cli.sol.update.report.installer.run = não foi possível executar o instalador.

journal.cli.sol.update.report.installer.tookover = o seu diário foi atualizado. agora ele se atualiza com o instalador do { $brand }, no mesmo lugar onde está.

journal.cli.sol.update.report.installer.updated = o seu diário foi atualizado.

journal.cli.sol.update.report.linux = { $update_command } está disponível no linux.

journal.cli.sol.update.report.mode = este modo não é uma atualização.

journal.cli.sol.update.report.owner.unknown = não foi possível identificar como esta cópia do { $brand } foi instalada. para atualizá-la, use o instalador que a instalou.

journal.cli.sol.update.report.unknown = o estado da atualização é desconhecido.

journal.cli.sol.update.summary.failure = { $code }: { $message }

journal.cli.sol.update.summary.hold.held = retenção: retidas

journal.cli.sol.update.summary.hold.unheld = retenção: liberadas

journal.cli.sol.update.summary.hold.unknown = retenção: desconhecida

journal.cli.sol.update.summary.journal = diário: { $value }

journal.cli.sol.update.summary.lane = faixa: { $value }

journal.cli.sol.update.summary.platform = plataforma: { $value }

journal.cli.sol.update.summary.route = rota: { $value }

journal.cli.sol.update.summary.target = disponível: { $available } (diário { $journal })

journal.cli.sol.usage = Uso: { $syntax }

journal.cli.top.crashed.attempts = { $name } (tentativas: { $attempts })

journal.cli.top.crashed.crashed = { $name } (Parou de repente; tentativas: { $attempts })

journal.cli.top.crashed.heading.attention = Serviços que precisam de atenção:

journal.cli.top.crashed.heading.crashed = Pararam de repente:

journal.cli.top.crashed.retrying = { $name } (Tentando de novo; tentativas: { $attempts })

journal.cli.top.error.apply = falha ao aplicar o modo do terminal: { $detail }

journal.cli.top.error.journal.config = configuração do diário: { $detail }

journal.cli.top.error.screen = falha ao abrir a tela do terminal: { $detail }

journal.cli.top.error.stdin.not.tty = stdin não é um terminal

journal.cli.top.error.stdout.not.tty = stdout não é um terminal

journal.cli.top.error.terminal = falha do terminal: { $detail }

journal.cli.top.error.transport = falha de transporte: { $detail }

journal.cli.top.error.width = falha ao obter a largura do terminal: { $detail }

journal.cli.top.error.width.unavailable = largura do terminal indisponível

journal.cli.top.footer.empty = q: Sair

journal.cli.top.footer.multi = ↑/↓: Navegar  q: Sair

journal.cli.top.header.last.log = Último log

journal.cli.top.header.mb = MB

journal.cli.top.header.percent = %

journal.cli.top.header.pid = PID

journal.cli.top.header.runtime = Duração

journal.cli.top.header.service = Serviço

journal.cli.top.header.task = Tarefa

journal.cli.top.header.uptime = Tempo ativo

journal.cli.top.malformed.events = eventos malformados: { $count } ({ $reason })

journal.cli.top.observe.describe = descrição

journal.cli.top.observe.idle = [INATIVO]

journal.cli.top.observe.idle.locked = [INATIVO] bloqueado

journal.cli.top.observe.live.badge = [AO VIVO]

journal.cli.top.observe.recent = Recentes: { $segments }

journal.cli.top.observe.screencast = gravação da tela { $elapsed }

journal.cli.top.observe.tmux.badge = [TMUX]

journal.cli.top.observe.tmux.captures = { $quantity ->
    [one] { $count } quadro
    [many] { $count } de quadros
    *[other] { $count } quadros
    }

journal.cli.top.observe.transcribe = transcrição

journal.cli.top.observe.voice = voz { $hits }

journal.cli.top.queued = na fila: { $commands }

journal.cli.top.reconnecting = (reconectando)

journal.cli.top.section.observe = Observação

journal.cli.top.section.think = Pensamento

journal.cli.top.section.thinking.health = Estado do pensamento

journal.cli.top.task.status.failed = falha

journal.cli.top.task.status.gone = sumiu

journal.cli.top.task.status.ok = ok

journal.cli.top.think.agents = { $total_quantity ->
    [one] { $completed }/{ $total } execução
    [many] { $completed }/{ $total } de execuções
    *[other] { $completed }/{ $total } execuções
    }

journal.cli.top.think.last.failed = { $failed } com falha

journal.cli.top.think.last.prefix = Última: { $success } ok

journal.cli.top.think.segments = segm { $completed }/{ $total }

journal.cli.top.thinking.checking = (verificando)

journal.cli.top.thinking.unavailable = (estado indisponível)

journal.cli.top.title = gerenciador de atividades do solstone

journal.cli.top.unknown = desconhecido

journal.cli.top.waiting.services = (aguardando os serviços)

journal.cli.top.waiting.status = (aguardando o estado)

journal.cli.top.waiting.think = (aguardando o pensamento)

journal.cli.backup.restore.begun.backup.not.found = falha na restauração: uma restauração anterior parou na metade, e o backup que ela estava copiando não está no armazenamento que você informou. se você informou os dados do armazenamento da primeira vez, informe os mesmos. se não informou, execute `solstone journal recovery retry`. ou comece um novo diário e escolha restaurar durante a configuração inicial.

journal.cli.backup.skipped.turning.off = seu backup está sendo desativado e excluído, então isto não foi executado.

journal.cli.backup.destination.refused.setup.cut.short = uma configuração inicial anterior nesse destino foi interrompida e não pode ser concluída. use uma pasta vazia no seu bucket. nada foi salvo.

journal.cli.backup.enable.refused.auth.failed = o destino recusou as credenciais. nada foi ativado.

journal.cli.backup.enable.refused.bucket.not.found = estas credenciais não conseguem abrir um bucket com esse nome. verifique o nome do bucket no repositório. nada foi ativado.

journal.cli.backup.enable.refused.locked = o backup nesse destino está ocupado. tente novamente em instantes. nada foi ativado.

journal.cli.backup.enable.refused.other = não foi possível abrir o destino. verifique o repositório e as credenciais e tente novamente. nada foi ativado.

journal.cli.backup.enable.refused.repository.key.refused = já existe um backup lá que sua chave de recuperação não consegue abrir. escolha outro destino. nada foi ativado.

journal.cli.backup.enable.refused.setup.cut.short = uma configuração inicial anterior nesse destino foi interrompida e não pode ser concluída. use uma pasta vazia no seu bucket. nada foi ativado.

journal.cli.backup.enable.refused.timeout = o destino não respondeu a tempo. verifique o repositório e as credenciais e tente novamente. nada foi ativado.

journal.cli.backup.existing.enable = o backup continua desativado. para usar esse backup, execute { $command_enable } { $use_existing_backup_flag }.

journal.cli.backup.existing.lead = seu diário já tem um backup lá. se você o usar, as novas cópias serão adicionadas às que já estão nele. se uma cópia do seu diário em outro computador também fizer backup lá, os dois computadores compartilham um único backup: desativar e excluir o backup em qualquer um deles exclui para os dois.

journal.cli.backup.existing.switch = nada foi salvo. para usar esse backup, execute novamente com { $confirm_new_repository_flag } { $use_existing_backup_flag }.

journal.cli.backup.offload.restore.reason.file.unreadable = { $quantity ->
    [one] não foi possível ler { $count } arquivo do seu backup
    [many] não foi possível ler { $count } de arquivos do seu backup
   *[other] não foi possível ler { $count } arquivos do seu backup
}

journal.cli.backup.offload.restore.step.unreadable = execute a mesma restauração de novo. se isso não trouxer tudo de volta, procure ajuda. até tudo estar de volta, deixe seu backup como está: não o desative nem altere o destino dele. ele pode guardar a única cópia do que não voltou.

journal.cli.backup.paused = o backup está em pausa, então nada foi executado. execute `{ $resume }` para retomá-lo.

journal.cli.backup.prune.busy = uma verificação do backup ou outra limpeza está em andamento, então isto não foi executado. tente novamente mais tarde.

journal.cli.backup.prune.damaged = uma verificação encontrou danos no seu backup, então a limpeza está suspensa. procure ajuda com este problema e deixe o backup como está até lá: não o desative nem altere o destino dele.

journal.cli.backup.run.failure.not.turned.on.in.portal = Falha no backup: o backup criptografado não está ativado no portal de serviços.

journal.cli.backup.run.taken.over = Falha no backup: outra cópia do seu diário assumiu o backup criptografado, então ele está desativado aqui.

journal.cli.backup.step.check.storage = se o seu armazenamento ou as credenciais dele mudaram, escolha "alterar destino" no seu diário. para qualquer outra coisa, procure ajuda.

journal.cli.backup.step.find.storage = verifique se seu bucket e sua pasta ainda estão lá. se mudaram de lugar, escolha "alterar destino" no seu diário. se sumiram, procure ajuda antes de configurar um novo.

journal.cli.backup.step.if.this.stays = se isto continuar, procure ajuda.

journal.cli.backup.step.link.again = se esta for uma cópia antiga do seu diário, pare-a e não a vincule. caso contrário, abra a página de backup no seu diário e escolha "configurar backup" para vincular de novo. se sol pbc não guardar mais seu backup antigo, isso começa um novo. se o vínculo for recusado de novo, procure ajuda.

journal.cli.backup.step.support = procure ajuda: { $support_link }

journal.cli.backup.step.try.by.hand = execute `{ $command_run }` para tentar novamente. se isto acontecer de novo, procure ajuda.

journal.cli.backup.step.turn.on.in.portal.then.try = ative lá e depois escolha "fazer backup agora" no seu diário. 30 dias depois de o backup criptografado parar, sol pbc exclui o backup que guarda.

journal.cli.backup.teardown.question.command = para desativar seu backup e excluir tudo isto também, execute: { $command }

journal.cli.offload.stopped.binding.invalid = a liberação de espaço parou: o vínculo do seu diário com o backup criptografado foi recusado.

journal.cli.offload.stopped.binding.superseded = a liberação de espaço parou: outra cópia do seu diário assumiu o backup criptografado.

journal.cli.offload.stopped.broker.error = a liberação de espaço parou: o serviço de backup operado por { $company } não conseguiu concluir a solicitação.

journal.cli.offload.stopped.broker.unreachable = a liberação de espaço parou: não foi possível conectar ao serviço de backup operado por { $company }.

journal.cli.backup.destination.refused.access = seu armazenamento recusou o acesso. verifique o nome do bucket e se estas credenciais podem ler, gravar e excluir arquivos lá. nada foi salvo.

journal.cli.backup.destination.refused.backup.key.refused = seu armazenamento aceitou estas credenciais, mas a própria chave do seu diário não conseguiu abrir o backup lá, então nada foi salvo. procure ajuda com este problema.

journal.cli.backup.enable.refused.access = seu armazenamento recusou o acesso. verifique o nome do bucket e se estas credenciais podem ler, gravar e excluir arquivos lá. nada foi ativado.

journal.cli.backup.offload.restore.reason.auth.failed = a chave que seu diário usa não conseguiu abrir seu backup

journal.cli.backup.offload.restore.reason.hosted.entitlement.inactive = o backup criptografado não está ativado no portal de serviços, então a restauração parou

journal.cli.backup.prune.failure.not.turned.on.in.portal = Falha ao excluir instantâneos antigos: o backup criptografado não está ativado no portal de serviços.

journal.cli.backup.restore.failure.access = falha na restauração: o destino recusou o acesso com estas credenciais; { $counters }.

journal.cli.backup.restore.failure.auth.failed = falha na restauração: a chave de recuperação informada não abre este backup; { $counters }.

journal.cli.backup.restore.failure.bucket.not.found = falha na restauração: estas credenciais não conseguem abrir o bucket indicado pelo repositório; { $counters }.

journal.cli.backup.restore.failure.credentials.refused = falha na restauração: o destino recusou as credenciais; { $counters }.

journal.cli.backup.restore.failure.locked = falha na restauração: o backup no destino está ocupado; { $counters }.

journal.cli.backup.restore.failure.repo.missing = falha na restauração: não há backup no destino; { $counters }.

journal.cli.backup.restore.failure.timeout = falha na restauração: demorou demais e parou; { $counters }.

journal.cli.backup.rotation.failure.backup.setup.changed = a configuração do seu backup mudou antes de a substituição por uma nova chave de recuperação terminar, então substituir a chave novamente não consegue concluir isso. execute `{ $command_show }` e salve a nova chave, e guarde a antiga também. depois procure ajuda.

journal.cli.backup.rotation.failure.credentials.refused = Falha na rotação da chave: o destino recusou as credenciais.

journal.cli.backup.rotation.failure.journal.busy = outra alteração no seu diário ainda está em andamento. tente novamente em breve.

journal.cli.backup.rotation.failure.not.turned.on.in.portal = Falha na rotação da chave: o backup criptografado não está ativado no portal de serviços.

journal.cli.backup.rotation.failure.pds.recovery.bound = sua chave de recuperação não pode ser substituída porque o servidor de dados pessoais do seu diário depende dela.

journal.cli.backup.rotation.failure.recovery.key.refused = a chave de recuperação que seu diário tem não abre este backup, então a chave não pode ser substituída aqui. procure ajuda com este problema.

journal.cli.backup.rotation.keys.changing = a substituição por uma nova chave de recuperação não terminou. execute `{ $command_show }` e salve a nova chave, e guarde a antiga também. substitua a chave novamente para terminar com a mesma nova chave. se isso não funcionar, procure ajuda.

journal.cli.backup.rotation.keys.replaced = execute `{ $command_show }` e salve a chave que aparecer. é ela que abre seu backup agora.

journal.cli.backup.rotation.keys.unchanged = sua chave de recuperação não foi substituída. guarde a que você salvou.

journal.cli.backup.teardown.already.off = o backup já está desativado, então não há nada para desativar.

journal.cli.sol.call.thinking.key.set = chave definida

journal.cli.segment.help.move.limits = uma gravação com originais enviados para o seu backup para liberar espaço não pode ser movida até que eles voltem: execute primeiro `{ $command }` com o dia dela. um glow não pode ser movido para um lugar novo, só de volta para onde estava primeiro.

journal.cli.segment.move.held.changed = outra gravação chegou depois desta enquanto a movimentação começava, ou a próxima foi movida. nada foi alterado. execute o mesmo comando novamente.

journal.cli.segment.move.held.destination = seu backup ainda guarda originais de uma gravação em { $path }, removidos para liberar espaço, então nada pode ser movido para lá. nada foi alterado. escolha outro dia ou horário. se você está movendo uma gravação de volta para cá, peça ajuda antes e deixe seu backup como está até lá: não o desative nem altere o destino dele.

journal.cli.segment.move.held.source = alguns originais de { $path } foram enviados para o seu backup para liberar espaço, e mover esta gravação a separaria deles. nada foi alterado. para trazer de volta os originais daquele dia, execute `{ $command } { $day }` e depois mova a gravação.

journal.cli.segment.move.held.unknown = parte do registro do que está no seu backup para { $day } está faltando ou não pode ser lida, então seu diário não consegue saber se é seguro mover esta gravação. nada foi alterado. peça ajuda com esta e deixe seu backup como está até lá: não o desative nem altere o destino dele.

journal.cli.segment.relocation.glow = isto é um glow, e um glow não pode ser movido para um lugar novo, só de volta para onde estava primeiro. nada foi alterado.

journal.cli.segment.relocation.successor = a próxima gravação não segue mais esta, então a próxima ficou como estava

journal.cli.backup.step.guide = quando o backup não está funcionando: { $guide_link }

journal.cli.offload.stopped.hosted.entitlement.inactive.v2 = a liberação de espaço parou: o backup criptografado não está ativado no portal de serviços.

journal.cli.backup.offload.restore.storage.elsewhere = seu diário fez backup de algumas gravações de { $dates } em um armazenamento anterior. mantenha esse armazenamento. se puder voltar para ele, você pode tentar restaurar essas gravações lá.

journal.cli.backup.offload.restore.storage.skipped = algumas gravações das quais seu diário fez backup em um armazenamento anterior não voltaram.

journal.cli.backup.offload.restore.storage.unknown = seu diário não consegue dizer qual backup guarda algumas gravações de { $dates }. mantenha qualquer armazenamento de backup anterior até saber.

journal.cli.backup.offload.restore.storage.elsewhere.days = { $days_quantity ->
    [one] seu diário fez backup de algumas gravações de { $days } dia em um armazenamento anterior. mantenha esse armazenamento. se puder voltar para ele, você pode tentar restaurar essas gravações lá.
    [many] seu diário fez backup de algumas gravações de { $days } de dias diferentes em um armazenamento anterior. mantenha esse armazenamento. se puder voltar para ele, você pode tentar restaurar essas gravações lá.
   *[other] seu diário fez backup de algumas gravações de { $days } dias diferentes em um armazenamento anterior. mantenha esse armazenamento. se puder voltar para ele, você pode tentar restaurar essas gravações lá.
}

journal.cli.backup.offload.restore.storage.unknown.days = { $days_quantity ->
    [one] seu diário não consegue dizer qual backup guarda algumas gravações de { $days } dia. mantenha qualquer armazenamento de backup anterior até saber.
    [many] seu diário não consegue dizer qual backup guarda algumas gravações de { $days } de dias diferentes. mantenha qualquer armazenamento de backup anterior até saber.
   *[other] seu diário não consegue dizer qual backup guarda algumas gravações de { $days } dias diferentes. mantenha qualquer armazenamento de backup anterior até saber.
}

journal.cli.sol.import.host.guidance.v2 = `{ $auto } { $guidance }` não é aceito. use `{ $timestamp }` em vez disso.

journal.cli.sol.journal.retention.older = seu diário em execução é mais antigo que este comando, então nada foi alterado. reinicie seu diário no computador em que ele é executado e tente novamente. se você vir isto de novo, a versão nesse computador também é mais antiga, então atualize o { $brand } lá e reinicie seu diário mais uma vez.

journal.cli.sol.skills.setup.warning.fix = mova { $paths } para outro lugar se quiser a versão do { $brand } ali, depois execute { $command }

journal.cli.sol.skills.setup.warning.message = o que já estava em { $paths } foi preservado

journal.cli.sol.skills.status.conflict = { $agent } { $skill } conflito

journal.cli.sol.skills.status.outdated = { $agent } { $skill } desatualizada

journal.cli.sol.skills.warning.conflict = aviso { $agent } { $skill } -> { $path } (link existente preservado; mova { $path } para outro lugar se quiser a versão do { $brand } no lugar dele, depois execute { $command })

journal.cli.sol.skills.warning.uninstall.conflict = aviso { $agent } { $skill } -> { $path } (aponta para outro lugar; mantido)

journal.cli.backup.destination.concurrent = o backup foi ativado durante a verificação, então este destino não foi salvo. { $error }

journal.cli.backup.destination.saved.unchecked = seu destino de backup foi salvo, mas seu diário não conseguiu verificá-lo. { $error }

journal.cli.sol.health.backlog.checking = verificando quais segmentos ainda precisam de processamento…

journal.cli.sol.health.backlog.refresh = a última verificação de segmentos começou { $age }. verificando de novo…

journal.cli.sol.health.index.checking = verificando a busca…

journal.cli.sol.health.index.refresh = a última verificação da busca começou { $age }. verificando de novo…

journal.cli.sol.speakers.voice.changed = esta voz mudou. execute `solstone call speakers presence { $cluster_id }` de novo.

journal.cli.sol.speakers.voice.code = código da voz

journal.cli.sol.speakers.voice.empty = não há amostras disponíveis para esta voz.

journal.cli.sol.speakers.voice.required = execute `solstone call speakers presence { $cluster_id }`. depois, tente nomear ou dispensar a voz de novo com `--lines-digest CODE`.

journal.cli.sol.settings.region.help = use { $flag } com um código ISO de país de duas letras, como { $example } ou { $kosovo }. use { $reset } para voltar a seguir a configuração do computador do diário.

journal.cli.sol.settings.region.unconfirmed = não foi possível confirmar o país. verifique com { $command }. se o país não mudou, atualize seu diário e tente novamente, alterando apenas o país.
