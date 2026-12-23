journal.cli.check.disk.error = não foi possível verificar o espaço livre em { $path }: { $message }

journal.cli.check.disk.free = { $gb } GB livres em { $path } (são necessários 20 GB)

journal.cli.check.disk.low = o diário e os modelos locais precisam de pelo menos 20 GB livres — { $path } tem { $gb } GB

journal.cli.check.disk.overflow = estouro no espaço livre

journal.cli.check.feedback = Acha que esta leitura está errada para o seu computador? Adoraríamos receber uma correção — { $url }

journal.cli.check.gpu.absent = nenhuma GPU utilizável encontrada — os modelos locais incluídos precisam de uma GPU de hardware

journal.cli.check.gpu.absent.linux = nenhuma GPU utilizável encontrada — os modelos locais incluídos precisam de uma GPU de hardware com pelo menos 6 GB

journal.cli.check.gpu.cuda.integrity = falha de integridade do ambiente de execução CUDA

journal.cli.check.gpu.low.linux = a GPU { $gpu } tem { $gb } GB — os modelos locais incluídos precisam de pelo menos 6 GB

journal.cli.check.gpu.low.windows = a GPU { $gpu } tem { $gb } GB; os modelos locais incluídos precisam de pelo menos 6 GB

journal.cli.check.gpu.nvidia = GPU NVIDIA com { $gb } GB

journal.cli.check.gpu.nvidia.cpu = GPU NVIDIA com { $gb } GB; um modelo é executado na sua GPU; a transcrição é executada na sua CPU neste computador

journal.cli.check.gpu.nvidia.low = a GPU NVIDIA tem { $gb } GB — os modelos locais incluídos precisam de pelo menos 6 GB

journal.cli.check.gpu.nvidia.unknown = GPU NVIDIA detectada, mas não foi possível ler a memória dela — a prontidão da GPU é desconhecida

journal.cli.check.gpu.readiness.unknown = não foi possível determinar a prontidão da GPU: { $error }

journal.cli.check.gpu.render.permission = há um nó de renderização da GPU em { $path }, mas esta conta do sistema não consegue abri-lo — adicione sua conta ao grupo render com `{ $repair }`, depois saia da sessão, entre novamente e execute `{ $command }` de novo

journal.cli.check.gpu.unified = GPU NVIDIA com { $gb } GB (memória unificada)

journal.cli.check.gpu.unified.cpu = GPU NVIDIA com { $gb } GB (memória unificada); um modelo é executado na sua GPU; a transcrição é executada na sua CPU neste computador

journal.cli.check.gpu.unknown = não foi possível ler a memória de GPU. o pensamento local precisa de pelo menos 6 GB

journal.cli.check.gpu.vulkan = GPU Vulkan { $gpu } com { $gb } GB

journal.cli.check.gpu.vulkan.cpu = GPU Vulkan { $gpu } com { $gb } GB; um modelo é executado na sua GPU; a transcrição é executada na sua CPU neste computador

journal.cli.check.gpu.vulkan.incomplete = nenhuma GPU NVIDIA encontrada e a sondagem Vulkan não terminou — a prontidão da GPU é desconhecida

journal.cli.check.label.ced = ced

journal.cli.check.label.disk = disco

journal.cli.check.label.gpu = gpu

journal.cli.check.label.memory = memória

journal.cli.check.label.platform = plataforma

journal.cli.check.label.ram = ram

journal.cli.check.label.rfdetr = rfdetr

journal.cli.check.marker.blocked = [bloqueado]

journal.cli.check.marker.ok = [ok]

journal.cli.check.marker.unknown = [desconhecido]

journal.cli.check.marker.warn = [aviso]

journal.cli.check.memory.available = há memória total suficiente, mas só { $gb } GB livres no momento — feche alguns apps antes de os modelos locais carregarem

journal.cli.check.memory.eligible = { $gb } GB de memória atendem ao mínimo de 16 GB

journal.cli.check.memory.minimum = Apple Silicon precisa de pelo menos 16 GB de memória para os modelos locais incluídos (este Mac tem { $gb } GB)

journal.cli.check.memory.unknown = não foi possível verificar a memória disponível

journal.cli.check.overall.blocked = Não está pronto — este computador ainda não consegue executar os modelos locais incluídos.

journal.cli.check.overall.ready = Pronto — agora instale o diário:  consulte { $file }

journal.cli.check.overall.warning = Praticamente pronto (veja os avisos acima) — você pode instalar o diário:  consulte { $file }

journal.cli.check.platform.apple = macOS com Apple Silicon (arm64)

journal.cli.check.platform.intel = Macs com Intel não são aceitos — use um Mac com Apple Silicon ou execute o diário em um Linux compatível.

journal.cli.check.platform.linux = Linux ({ $arch })

journal.cli.check.platform.unsupported = { $os }/{ $arch } ainda não consegue executar os modelos locais incluídos. as plataformas compatíveis são macos com apple silicon, linux x86_64/aarch64 e windows x86_64/aarch64.

journal.cli.check.platform.windows = Windows ({ $arch })

journal.cli.check.ram.low = { $gb } GB de memória do sistema é pouco — recomenda-se 8 GB ou mais

journal.cli.check.ram.total = { $gb } GB de memória do sistema

journal.cli.check.ram.unknown = não foi possível verificar a memória do sistema

journal.cli.check.title = { $command } — este computador consegue executar o diário com os modelos locais incluídos?

journal.cli.depict.admission = falha na admissão do processo do diário: { $detail }

journal.cli.depict.admission.binding.mismatch = o vínculo da instalação na inicialização não corresponde

journal.cli.depict.admission.birth.invalid = a criação do processo { $linux } tem um { $boot } malformado

journal.cli.depict.admission.birth.position = a criação do processo { $linux } tem um { $boot } malformado na linha { $line }, coluna { $column }

journal.cli.depict.admission.byte.count = o pipe de inicialização retornou um número de bytes inválido

journal.cli.depict.admission.cleanup.pending = a limpeza de { $io } da inicialização anterior continua incompleta

journal.cli.depict.admission.commit.mismatch = a confirmação da admissão na inicialização não corresponde

journal.cli.depict.admission.deadline.elapsed = o prazo de inicialização se esgotou

journal.cli.depict.admission.deadline.invalid = prazo de inicialização do { $windows } expirado ou inválido

journal.cli.depict.admission.descriptor.encoding = descritor de inicialização do { $windows } que não é { $unicode }

journal.cli.depict.admission.descriptor.size = descritor de inicialização do { $windows } grande demais

journal.cli.depict.admission.endpoint = endpoint de inicialização inválido

journal.cli.depict.admission.entry.hosted = tarefa instalada no ponto de entrada hospedado

journal.cli.depict.admission.entry.mismatch = a variante de inicialização ou a ação instalada não corresponde

journal.cli.depict.admission.frame.size = tamanho de quadro de inicialização inválido

journal.cli.depict.admission.grant.access = o acesso ou o tipo do handle de inicialização não corresponde à permissão dele

journal.cli.depict.admission.grant.disk = a permissão de inicialização não é um arquivo em disco

journal.cli.depict.admission.grant.duplicate = handle de inicialização ou tipo de permissão duplicado

journal.cli.depict.admission.grant.ordinary = a permissão de inicialização não é um arquivo comum em disco

journal.cli.depict.admission.guard.duplicate = proteção da instalação: proteção de identidade duplicada { $field }

journal.cli.depict.admission.guard.encoding = proteção da instalação que não é { $unicode }

journal.cli.depict.admission.guard.invalid = proteção da instalação: proteção de identidade inválida { $field }

journal.cli.depict.admission.guard.mismatch = a tupla de proteção da inicialização difere da proteção herdada

journal.cli.depict.admission.guard.missing = proteção da instalação: os campos da proteção de identidade estão incompletos

journal.cli.depict.admission.handle.invalid = handle transferido inválido

journal.cli.depict.admission.identity.io.local.folder = resolver a pasta conhecida { $local_data }: { $error }

journal.cli.depict.admission.identity.io.marker.clone = clonar o marcador de adoção: { $error }

journal.cli.depict.admission.identity.io.marker.read = ler o marcador de adoção: { $error }

journal.cli.depict.admission.identity.io.marker.stat = consultar os metadados do marcador de adoção: { $error }

journal.cli.depict.admission.identity.io.namespace.read = ler o diretório do namespace: { $error }

journal.cli.depict.admission.identity.io.owner.open = abrir o diretório do usuário: { $error }

journal.cli.depict.admission.identity.io.record.read = ler o registro de identidade: { $error }

journal.cli.depict.admission.identity.io.record.stat = consultar os metadados do registro de identidade: { $error }

journal.cli.depict.admission.identity.io.root = canonicalizar a raiz: { $error }

journal.cli.depict.admission.identity.io.storage.attrs = consultar os atributos do armazenamento: { $error }

journal.cli.depict.admission.identity.io.storage.file = abrir o arquivo de armazenamento: { $error }

journal.cli.depict.admission.identity.io.storage.identity = consultar a identidade do armazenamento: { $error }

journal.cli.depict.admission.identity.io.storage.lock = bloquear o armazenamento de identidade: { $error }

journal.cli.depict.admission.identity.io.storage.open = abrir o diretório de armazenamento: { $error }

journal.cli.depict.admission.identity.local.encoding = a pasta conhecida { $local_data } não é { $utf } válido

journal.cli.depict.admission.identity.marker.content = o marcador de adoção tem conteúdo inválido

journal.cli.depict.admission.identity.marker.missing = o registro confirmado não tem marcador de adoção

journal.cli.depict.admission.identity.marker.orphan = marcador de adoção órfão

journal.cli.depict.admission.identity.marker.size = o marcador de adoção tem tamanho inválido

journal.cli.depict.admission.identity.namespace.child = item filho desconhecido no namespace

journal.cli.depict.admission.identity.owner.poisoned = o coordenador do usuário está envenenado

journal.cli.depict.admission.identity.path.device = caminhos verbatim e de dispositivo do { $windows } não são aceitos

journal.cli.depict.admission.identity.path.encoding = o caminho do { $windows } não é { $utf } válido

journal.cli.depict.admission.identity.path.escape = o caminho do { $windows } sai da raiz absoluta dele

journal.cli.depict.admission.identity.path.nul = o caminho do { $windows } contém um { $nul } interno

journal.cli.depict.admission.identity.path.relative = o caminho do { $windows } precisa ser totalmente qualificado

journal.cli.depict.admission.identity.path.server = o caminho { $unc } do { $windows } não tem servidor

journal.cli.depict.admission.identity.path.share = o caminho { $unc } do { $windows } não tem compartilhamento

journal.cli.depict.admission.identity.path.size = o caminho excede { $limit } bytes

journal.cli.depict.admission.identity.prepared = o registro de identidade da instalação está preparado

journal.cli.depict.admission.identity.record.missing = falta o registro do namespace

journal.cli.depict.admission.identity.record.size = o registro de identidade excede os limites

journal.cli.depict.admission.identity.root.mismatch = o registro não vincula a raiz solicitada

journal.cli.depict.admission.identity.storage.directory = o caminho de armazenamento não é um diretório

journal.cli.depict.admission.identity.storage.file = o caminho de armazenamento não é um arquivo comum

journal.cli.depict.admission.identity.storage.reparse = o caminho de armazenamento é um ponto de nova análise

journal.cli.depict.admission.identity.tombstoned = o registro de identidade da instalação está marcado como excluído

journal.cli.depict.admission.nonce = nonce do endpoint de inicialização inválido

journal.cli.depict.admission.obsolete = marcador de inicialização do { $windows } obsoleto

journal.cli.depict.admission.offer.mismatch = a proveniência da oferta de inicialização não corresponde

journal.cli.depict.admission.parent.mismatch = o servidor de inicialização não é o processo pai direto exato

journal.cli.depict.admission.parent.provenance = proveniência de inicialização do processo pai inválida

journal.cli.depict.admission.peer.unverified = não é possível confirmar que o par do pipe de inicialização está ativo

journal.cli.depict.admission.process.creation = o { $filetime } de criação do processo atual do { $windows } está indisponível

journal.cli.depict.admission.process.signaled = o processo atual do { $windows } está sinalizado

journal.cli.depict.admission.provenance = proveniência de inicialização inválida

journal.cli.depict.admission.record.ascii = o registro de identidade não é { $ascii }

journal.cli.depict.admission.record.checksum = o checksum do registro de identidade não corresponde

journal.cli.depict.admission.record.field = campo { $field } inválido no registro de identidade

journal.cli.depict.admission.record.lines = o registro de identidade não tem exatamente oito linhas { $linefeed }

journal.cli.depict.admission.record.size = o registro de identidade excede { $size }

journal.cli.depict.admission.root.missing = o executável de inicialização não tem raiz de instalação

journal.cli.depict.admission.server.mismatch = a identidade do servidor do pipe de inicialização não corresponde

journal.cli.depict.admission.snapshot.absent = o processo atual não aparece no instantâneo do processo pai

journal.cli.depict.admission.task.provenance = proveniência da tarefa instalada inválida

journal.cli.depict.admission.wait.complete = falha na espera de { $io } da inicialização: { $error }; o cancelamento de { $io } foi concluído

journal.cli.depict.admission.wait.deadline.complete = o prazo de inicialização se esgotou; o cancelamento de { $io } foi concluído

journal.cli.depict.admission.wait.deadline.incomplete = o prazo de inicialização se esgotou; limpeza de { $io } incompleta e retida

journal.cli.depict.admission.wait.incomplete = falha na espera de { $io } da inicialização: { $error }; limpeza de { $io } incompleta e retida

journal.cli.depict.detection.unavailable = A detecção de objetos está indisponível. Execute `{ $command }` para verificar ou reparar os arquivos do { $engine }.

journal.cli.depict.detection.unavailable.windows = a detecção de objetos está indisponível. repare ou reinstale seu diário.

journal.cli.depict.help = usage: { $syntax }

journal.cli.depict.metadata.invalid = depict nativo: { $format } inválido em { $variable }

journal.cli.describe.cancelled = descrição cancelada

journal.cli.describe.decode.failed = falha ao decodificar o vídeo: { $path }

journal.cli.describe.deferred = descrição adiada

journal.cli.describe.deferred.reason = descrição adiada: { $reason }

journal.cli.describe.faces.skipped = enriquecimento de rostos ignorado: { $kind }

journal.cli.describe.file.encoding = o caminho do vídeo precisa ter um nome de arquivo { $encoding }

journal.cli.describe.output.encode = falha ao codificar a saída: { $error }

journal.cli.describe.output.write = falha ao gravar a saída: { $error }

journal.cli.describe.path.config = não foi possível ler o caminho do diário: { $reason }

journal.cli.describe.path.home = não foi possível resolver o diretório pessoal: { $reason }

journal.cli.describe.pipeline.flat.bound = o nome de diretório vinculado existe e não é um diretório

journal.cli.describe.pipeline.flat.create.flat.directory.child = falha ao criar item filho no diretório plano para { $path }: { $detail }

journal.cli.describe.pipeline.flat.normal = o nome precisa ser um único componente normal

journal.cli.describe.pipeline.flat.read.flat.directory.identity = falha ao ler a identidade do diretório plano para { $path }: { $detail }

journal.cli.describe.pipeline.flat.relative = o caminho precisa ser uma sequência não vazia de componentes normais e portáveis

journal.cli.describe.pipeline.flat.revalidate.flat.directory = falha ao revalidar o diretório plano para { $path }: { $detail }

journal.cli.describe.pipeline.flat.stat.flat.directory.descendant = falha ao consultar os metadados do descendente do diretório plano para { $path }: { $detail }

journal.cli.describe.pipeline.flat.stat.opened.flat.directory.descendant = falha ao consultar os metadados do descendente aberto do diretório plano para { $path }: { $detail }

journal.cli.describe.pipeline.flat.utf8 = o nome não é um texto { $encoding } válido

journal.cli.describe.pipeline.frames.failed = todas as solicitações de descrição de quadros falharam

journal.cli.describe.pipeline.install.observe.installed.destination.after.move = { $path }: verificar o destino instalado após a movimentação: { $detail }

journal.cli.describe.pipeline.install.reconcile.install.after.failed.move = { $path }: conciliar a instalação após a falha na movimentação: { $detail }

journal.cli.describe.pipeline.install.revalidate.install.paths.after.move = { $path }: revalidar os caminhos da instalação após a movimentação: { $detail }

journal.cli.describe.pipeline.jobs = { $flag } precisa ser positivo

journal.cli.describe.pipeline.merge.frame = falta o quadro de mesclagem

journal.cli.describe.pipeline.metadata.object = { $segment_meta } precisa ser um objeto

journal.cli.describe.pipeline.ocr.coverage = a cobertura de { $ocr } da tela está incompleta; os diagnósticos privados de quadros registram o intervalo em falta

journal.cli.describe.pipeline.ocr.publication = falha na publicação do { $ocr } da tela: { $kind }

journal.cli.describe.pipeline.ocr.retire = não foi possível descartar o agregado desatualizado de { $ocr } da tela: { $kind }

journal.cli.describe.pipeline.parent = o vídeo não tem diretório pai

journal.cli.describe.pipeline.progress = a janela de quadros da descrição não teve progresso

journal.cli.describe.pipeline.publish.anchor.is.not.a.mount.manager.volume.guid.path = a âncora não é um caminho { $guid } de volume do { $manager }

journal.cli.describe.pipeline.publish.changed = a publicação preparada mudou

journal.cli.describe.pipeline.publish.component = a folha da publicação não é um componente simples

journal.cli.describe.pipeline.publish.current.directory.is.not.valid.utf = o diretório atual não é { $encoding } válido

journal.cli.describe.pipeline.publish.destination = o destino da publicação não é um arquivo simples

journal.cli.describe.pipeline.publish.destination.already.identifies.the.source.file = o destino já identifica o arquivo de origem

journal.cli.describe.pipeline.publish.destination.changed.during.publication = o destino mudou durante a publicação

journal.cli.describe.pipeline.publish.destination.has.no.normal.name = o destino não tem um nome normal

journal.cli.describe.pipeline.publish.destination.is.a.reparse.point = o destino é um ponto de nova análise

journal.cli.describe.pipeline.publish.destination.is.not.a.regular.file = o destino não é um arquivo comum

journal.cli.describe.pipeline.publish.identity = a identidade da publicação preparada mudou

journal.cli.describe.pipeline.publish.identity.value.out.of.range = valor de identidade fora do intervalo

journal.cli.describe.pipeline.publish.install.publication.exhausted = publicação da instalação esgotada

journal.cli.describe.pipeline.publish.leaf = falta a folha da publicação

journal.cli.describe.pipeline.publish.mode.exceeds.o = o modo excede { $octal }

journal.cli.describe.pipeline.publish.move.spelling.contains.an.interior.nul = a grafia da movimentação contém um { $nul } interno

journal.cli.describe.pipeline.publish.parent = falta o diretório pai da publicação

journal.cli.describe.pipeline.publish.path = { $path }: { $detail }

journal.cli.describe.pipeline.publish.publication.path.is.not.valid.utf = o caminho da publicação não é { $encoding } válido

journal.cli.describe.pipeline.publish.published.destination.identity.does.not.match.the.live.source = a identidade do destino publicado não corresponde à origem ativa

journal.cli.describe.pipeline.publish.published.destination.is.not.a.regular.file = o destino publicado não é um arquivo comum

journal.cli.describe.pipeline.publish.published.destination.name.is.absent = o nome do destino publicado está ausente

journal.cli.describe.pipeline.publish.source.and.destination.are.on.different.volumes = a origem e o destino estão em volumes diferentes

journal.cli.describe.pipeline.publish.source.and.destination.name.the.same.file = a origem e o destino nomeiam o mesmo arquivo

journal.cli.describe.pipeline.publish.source.has.no.normal.name = a origem não tem um nome normal

journal.cli.describe.pipeline.publish.source.identity.changed.before.publication = a identidade da origem mudou antes da publicação

journal.cli.describe.pipeline.publish.source.identity.is.negative = a identidade da origem é negativa

journal.cli.describe.pipeline.publish.source.name.changed.before.publication = o nome da origem mudou antes da publicação

journal.cli.describe.pipeline.publish.source.name.is.absent.before.publication = o nome da origem está ausente antes da publicação

journal.cli.describe.pipeline.publish.sync = falha ao sincronizar o diretório pai da publicação da descrição: { $error }

journal.cli.describe.pipeline.publish.uncertain = { $path }: { $operation }: { $detail }

journal.cli.describe.pipeline.reappear = o quadro de descrição { $frame } não reapareceu com a mesma data e hora

journal.cli.describe.pipeline.record.parent.changed = o diretório pai do texto da tela mudou

journal.cli.describe.pipeline.record.parent.plain = o diretório pai do texto da tela não é um diretório simples

journal.cli.describe.pipeline.reopen = a descrição não conseguiu reabrir o vídeo para materializar as cargas dos quadros

journal.cli.describe.pipeline.resize = falha ao redimensionar o quadro de categorização

journal.cli.describe.pipeline.response.id = a resposta da sessão veio sem o id

journal.cli.describe.pipeline.response.unmatched = resposta não correlacionada

journal.cli.describe.pipeline.retry.binding = o vínculo do quadro na nova tentativa de { $ocr } mudou

journal.cli.describe.pipeline.retry.evidence.missing = faltam indícios para a nova tentativa

journal.cli.describe.pipeline.retry.handler = o manipulador nativo de falhas mudou

journal.cli.describe.pipeline.retry.id = a identidade da nova tentativa nativa não é { $encoding }

journal.cli.describe.pipeline.retry.incomplete = a nova tentativa de { $ocr } não chegou ao último quadro qualificado

journal.cli.describe.pipeline.retry.input.changed = a entrada da nova tentativa mudou durante a leitura

journal.cli.describe.pipeline.retry.input.regular = a entrada da nova tentativa não é um arquivo comum

journal.cli.describe.pipeline.retry.io.allocate = não foi possível alocar a área de preparação

journal.cli.describe.pipeline.retry.io.dest.namespace = o namespace de destino mudou antes da publicação

journal.cli.describe.pipeline.retry.io.file.kind = a entrada não é um arquivo comum

journal.cli.describe.pipeline.retry.io.file.reparse = a entrada é um ponto de nova análise

journal.cli.describe.pipeline.retry.io.fsync = fsync do diretório pai degradado para { $path }: { $error }

journal.cli.describe.pipeline.retry.io.parent.identity = a identidade do diretório pai vinculado mudou antes da publicação

journal.cli.describe.pipeline.retry.io.parent.kind = o diretório pai não é um diretório real

journal.cli.describe.pipeline.retry.io.parent.rename = o nome de caminho do diretório pai mudou antes da publicação

journal.cli.describe.pipeline.retry.io.parent.reparse = o diretório pai é um ponto de nova análise

journal.cli.describe.pipeline.retry.io.prepare = a identidade da área de preparação mudou durante o preparo

journal.cli.describe.pipeline.retry.io.stage.identity = a identidade da área de preparação mudou antes da publicação

journal.cli.describe.pipeline.retry.io.stage.namespace = o namespace da área de preparação mudou antes da publicação

journal.cli.describe.pipeline.retry.io.tmp = não foi possível alocar um arquivo temporário único

journal.cli.describe.pipeline.retry.journal = o diário da nova tentativa nativa não corresponde

journal.cli.describe.pipeline.retry.open = não foi possível reabrir o vídeo para a nova tentativa de { $ocr }

journal.cli.describe.pipeline.retry.permission.changed = a permissão da nova tentativa nativa mudou

journal.cli.describe.pipeline.retry.permission.missing = falta a permissão da nova tentativa nativa

journal.cli.describe.pipeline.root.canonicalize.journal.root = canonicalizar a raiz do diário: { $detail }

journal.cli.describe.pipeline.root.cloud.files.sync.root.status.could.not.be.verified = não foi possível verificar o estado da raiz de sincronização do { $cloud_files }

journal.cli.describe.pipeline.root.filesystem.is.not.ntfs.or.refs = o sistema de arquivos não é { $ntfs } nem { $refs }

journal.cli.describe.pipeline.root.filesystem.type.could.not.be.verified = não foi possível verificar o tipo do sistema de arquivos

journal.cli.describe.pipeline.root.journal.root.contains.a.reparse.point = a raiz do diário contém um ponto de nova análise

journal.cli.describe.pipeline.root.journal.root.contains.an.interior.nul = a raiz do diário contém um { $nul } interno

journal.cli.describe.pipeline.root.journal.root.has.an.invalid.portable.name = a raiz do diário tem um nome portável inválido

journal.cli.describe.pipeline.root.journal.root.is.a.cloud.files.sync.root = a raiz do diário é uma raiz de sincronização do { $cloud_files }

journal.cli.describe.pipeline.root.journal.root.is.a.reparse.point = a raiz do diário é um ponto de nova análise

journal.cli.describe.pipeline.root.journal.root.is.on.a.non.local.volume = a raiz do diário está em um volume que não é local

journal.cli.describe.pipeline.root.journal.root.is.on.a.ram.disk = a raiz do diário está em um disco de { $ram }

journal.cli.describe.pipeline.root.journal.root.is.on.removable.or.optical.media = a raiz do diário está em mídia removível ou óptica

journal.cli.describe.pipeline.root.journal.root.must.be.lexically.canonical = a raiz do diário precisa ser lexicalmente canônica

journal.cli.describe.pipeline.root.journal.root.must.use.a.fully.qualified.drive.path = a raiz do diário precisa usar um caminho de unidade totalmente qualificado

journal.cli.describe.pipeline.root.journal.root.volume.type.is.unknown = o tipo do volume da raiz do diário é desconhecido

journal.cli.describe.pipeline.root.open.filesystem.root = abrir a raiz do sistema de arquivos: { $detail }

journal.cli.describe.pipeline.root.open.journal.directory = abrir o diretório do diário: { $detail }

journal.cli.describe.pipeline.root.open.journal.root = abrir a raiz do diário: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.ancestor = abrir o diretório acima da raiz do diário: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.namespace.watch = abrir o acompanhamento de nomes da raiz do diário: { $detail }

journal.cli.describe.pipeline.root.open.verified.drive.root = abrir a raiz de unidade verificada: { $detail }

journal.cli.describe.pipeline.root.open.verified.journal.root = abrir a raiz do diário verificada: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.ancestor.attributes = consultar os atributos do diretório acima da raiz do diário: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.attributes = consultar os atributos da raiz do diário: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.drive.type = consultar o tipo de unidade da raiz do diário: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.identity = consultar a identidade da raiz do diário: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.attributes = consultar os atributos do acompanhamento de nomes da raiz do diário: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.identity = consultar a identidade do acompanhamento de nomes da raiz do diário: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.attributes = consultar os atributos da raiz do diário retida: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.identity = consultar a identidade da raiz do diário retida: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.attributes = consultar os atributos da raiz de unidade verificada: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.identity = consultar a identidade da raiz de unidade verificada: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.attributes = consultar os atributos da raiz do diário verificada: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.identity = consultar a identidade da raiz do diário verificada: { $detail }

journal.cli.describe.pipeline.root.read.source.file.identity = ler a identidade do arquivo de origem: { $detail }

journal.cli.describe.pipeline.root.restat.acquired.journal.root = consultar novamente os metadados da raiz do diário adquirida: { $detail }

journal.cli.describe.pipeline.root.stat.acquired.journal.root = consultar os metadados da raiz do diário adquirida: { $detail }

journal.cli.describe.pipeline.root.stat.canonical.root.component = consultar os metadados do componente canônico da raiz: { $detail }

journal.cli.describe.pipeline.root.stat.opened.canonical.root.component = consultar os metadados do componente canônico aberto da raiz: { $detail }

journal.cli.describe.pipeline.root.stat.opened.filesystem.root = consultar os metadados da raiz do sistema de arquivos aberta: { $detail }

journal.cli.describe.pipeline.row.frame = a linha da descrição veio sem { $frame_key }

journal.cli.describe.pipeline.source.bytes = os bytes da origem de { $ocr } mudaram

journal.cli.describe.pipeline.source.changed = a origem de { $ocr } mudou antes da publicação

journal.cli.describe.pipeline.source.identity = a identidade da origem de { $ocr } mudou

journal.cli.describe.pipeline.source.open = a origem de { $ocr } mudou durante a abertura

journal.cli.describe.pipeline.source.plain = a origem de { $ocr } não é um arquivo simples

journal.cli.describe.pipeline.temp = não foi possível alocar o arquivo temporário da descrição

journal.cli.describe.pipeline.timestamp = o quadro de descrição { $frame } veio sem data e hora

journal.cli.describe.pipeline.windows.cleanup = { $detail }; não foi possível remover a área de preparação { $stage }: { $error }

journal.cli.describe.pipeline.windows.name.alternate.data.stream = o nome contém dois-pontos

journal.cli.describe.pipeline.windows.name.control = o nome contém um caractere de controle

journal.cli.describe.pipeline.windows.name.dot.component = '.' e '..' não são nomes válidos

journal.cli.describe.pipeline.windows.name.empty = o nome está vazio

journal.cli.describe.pipeline.windows.name.forbidden.character = o nome contém um caractere que o { $windows } não permite

journal.cli.describe.pipeline.windows.name.reserved.device = o nome é reservado pelo { $windows }

journal.cli.describe.pipeline.windows.name.root.or.prefix = o nome precisa ser um único componente relativo

journal.cli.describe.pipeline.windows.name.separator = o nome contém um separador de caminho

journal.cli.describe.pipeline.windows.name.too.long = o nome é maior que { $length_limit } bytes { $encoding }

journal.cli.describe.pipeline.windows.name.trailing.dot.or.space = o nome termina em ponto ou espaço

journal.cli.describe.pipeline.windows.path.already.exists = o diretório acima '{ $component }' no caminho de publicação apareceu durante a criação exclusiva

journal.cli.describe.pipeline.windows.path.classify.install.source = classificar a origem da instalação: { $detail }

journal.cli.describe.pipeline.windows.path.component = um componente do caminho de publicação não é portável: { $detail }

journal.cli.describe.pipeline.windows.path.create.publication.path.ancestor = criar um diretório acima no caminho de publicação: { $detail }

journal.cli.describe.pipeline.windows.path.dot.component = o caminho de publicação contém '.' ou '..'

journal.cli.describe.pipeline.windows.path.drive.relative = o caminho de publicação é relativo à unidade

journal.cli.describe.pipeline.windows.path.empty = o caminho de publicação está vazio

journal.cli.describe.pipeline.windows.path.identity.changed = a identidade do caminho de publicação mudou no nível retido { $level }

journal.cli.describe.pipeline.windows.path.identity.mismatch = a identidade do diretório acima '{ $component }' no caminho de publicação mudou entre a criação e a reabertura

journal.cli.describe.pipeline.windows.path.interior.nul = o caminho de publicação contém um { $nul } interno

journal.cli.describe.pipeline.windows.path.missing = o componente '{ $component }' do caminho de publicação não existe

journal.cli.describe.pipeline.windows.path.move.spelling.diverged = a grafia de movimentação do caminho de publicação não nomeia mais o diretório pai final

journal.cli.describe.pipeline.windows.path.not.directory = o diretório acima '{ $component }' no caminho de publicação não é um diretório

journal.cli.describe.pipeline.windows.path.not.regular.file = a folha '{ $component }' do caminho de publicação não é um arquivo comum

journal.cli.describe.pipeline.windows.path.open.install.source = abrir a origem da instalação: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.ancestor = abrir um diretório acima no caminho de publicação: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.anchor = abrir a âncora do caminho de publicação: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.move.spelling = abrir a grafia de movimentação do caminho de publicação: { $detail }

journal.cli.describe.pipeline.windows.path.path.too.long = o caminho de publicação excede o limite de comprimento estendido

journal.cli.describe.pipeline.windows.path.query.install.path.attributes = consultar os atributos do caminho de instalação: { $detail }

journal.cli.describe.pipeline.windows.path.query.install.source.identity = consultar a identidade da origem da instalação: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.attributes = consultar os atributos do caminho de publicação: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.identity = consultar a identidade do caminho de publicação: { $detail }

journal.cli.describe.pipeline.windows.path.reopen.publication.path.ancestor = reabrir um diretório acima no caminho de publicação: { $detail }

journal.cli.describe.pipeline.windows.path.reparse.point = o diretório acima '{ $component }' no caminho de publicação é um ponto de nova análise

journal.cli.describe.pipeline.windows.path.resolve.publication.path.current.directory = resolver o diretório atual do caminho de publicação: { $detail }

journal.cli.describe.pipeline.windows.path.revalidate.install.source.after.classification = revalidar a origem da instalação após a classificação: { $detail }

journal.cli.describe.pipeline.windows.path.root.only = o caminho de publicação é a raiz de uma unidade, sem destino

journal.cli.describe.pipeline.windows.path.rooted.without.drive = o caminho de publicação tem raiz, mas não tem unidade

journal.cli.describe.pipeline.windows.path.unc.or.device.prefix = o caminho de publicação tem um prefixo { $unc } ou de dispositivo

journal.cli.describe.pipeline.windows.path.unstable = o caminho de publicação não tem { $guid } de volume do { $manager }: { $detail }

journal.cli.describe.pipeline.withdraw = não foi possível preparar a retirada do { $ocr } da tela: { $detail }

journal.cli.describe.settings.finite = { $setting } precisa ser um número finito

journal.cli.describe.settings.importance = { $setting } precisa ser { $ignore }, { $low }, { $normal } ou { $high }

journal.cli.describe.settings.object = { $setting } precisa ser um objeto

journal.cli.describe.settings.string = { $setting } precisa ser uma string

journal.cli.describe.settings.strings = { $setting } precisa ser um array de strings

journal.cli.describe.settings.uint = { $setting } precisa ser um inteiro sem sinal de 32 bits

journal.cli.describe.stored.error.empty = Resposta em Markdown vazia para { $category }

journal.cli.describe.stored.error.incomplete = A extração nunca foi concluída

journal.cli.describe.stored.error.invalid = Resposta { $format } inválida

journal.cli.describe.stored.error.invalid.category = Resposta { $format } inválida para { $category }: { $error }

journal.cli.describe.stored.error.resize = falha ao redimensionar o quadro de extração

journal.cli.describe.stored.error.schema = Falha na validação do esquema para { $category }

journal.cli.describe.stored.error.schema.detail = Falha na validação do esquema para { $category }: { $errors }

journal.cli.describe.stored.error.truncated = Resposta em Markdown truncada para { $category }

journal.cli.describe.stored.note.bounded = [{ $mark }: a saída da extração foi limitada antes de entrar no diário - comprimento degenerado saneado/truncado]

journal.cli.describe.stored.note.ocr = texto reconhecido nas suas telas. ele pode conter erros de reconhecimento. isto diz o que estava visível, não o que você leu, digitou ou fez. o mascaramento de senhas e outros segredos é feito na medida do possível; suas regras de tarja não se aplicam.

journal.cli.describe.stored.ocr.heading = { $clock } · { $category }

journal.cli.describe.usage.argument.unknown = usage: { $syntax }{ $line_break }{ $command }: erro: argumento desconhecido: { $argument }

journal.cli.describe.usage.backfill.arguments = usage: { $syntax }{ $line_break }{ $command }: erro: processar os rostos que ficaram para trás exige { $arguments }

journal.cli.describe.usage.backfill.budget = usage: { $syntax }{ $line_break }{ $command }: erro: o limite para processar os rostos que ficaram para trás está fora do intervalo permitido

journal.cli.describe.usage.backfill.desktop = usage: { $syntax }{ $line_break }{ $command }: erro: processar os rostos que ficaram para trás só está disponível em diários de computador

journal.cli.describe.usage.describe.repeated = usage: { $syntax }{ $line_break }{ $command }: erro: { $describe_flag } foi informado mais de uma vez

journal.cli.describe.usage.file.extra = usage: { $syntax }{ $line_break }{ $command }: erro: só é possível informar um caminho de vídeo

journal.cli.describe.usage.file.required = usage: { $syntax }{ $line_break }{ $command }: erro: os seguintes argumentos são obrigatórios: { $file }

journal.cli.describe.usage.frames.repeated = usage: { $syntax }{ $line_break }{ $command }: erro: { $frames_only_flag } foi informado mais de uma vez

journal.cli.describe.usage.help = usage: { $syntax }

journal.cli.describe.usage.help.extra = usage: { $syntax }{ $line_break }{ $command }: erro: { $help_flag } não aceita outros argumentos

journal.cli.describe.usage.jobs.positive = usage: { $syntax }{ $line_break }{ $command }: erro: { $jobs_flag } exige um número inteiro positivo

journal.cli.describe.usage.jobs.repeated = usage: { $syntax }{ $line_break }{ $command }: erro: { $jobs_flag } foi informado mais de uma vez

journal.cli.describe.usage.journal.path = usage: { $syntax }{ $line_break }{ $command }: erro: { $journal_flag } exige um caminho

journal.cli.describe.usage.journal.repeated = usage: { $syntax }{ $line_break }{ $command }: erro: { $journal_flag } foi informado mais de uma vez

journal.cli.describe.usage.mode.required = usage: { $syntax }{ $line_break }{ $command }: erro: é obrigatório informar exatamente um entre { $frames_only_flag } e { $describe_flag }

journal.cli.describe.usage.redo.mode = usage: { $syntax }{ $line_break }{ $command }: erro: { $redo_flag } exige { $describe_flag }

journal.cli.describe.usage.redo.repeated = usage: { $syntax }{ $line_break }{ $command }: erro: { $redo_flag } foi informado mais de uma vez

journal.cli.describe.usage.registry.extra = usage: { $syntax }{ $line_break }{ $command }: erro: { $category_registry_flag } não aceita outros argumentos

journal.cli.describe.usage.version.extra = usage: { $syntax }{ $line_break }{ $command }: erro: { $version_flag } não aceita outros argumentos

journal.cli.host.arguments.invalid = { $command }: erro: argumentos inválidos

journal.cli.host.backfill.facet.ids.help = usage: { $syntax }{ $line_break }{ $line_break }Preencher os identificadores { $term } que faltam em todas as declarações de facetas.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_4 }Gravar no disco os identificadores de facetas preenchidos (o padrão é simulação){ $line_break }

journal.cli.host.backfill.facet.ids.solstone.journal.backfill.facet.ids.error = { $command_solstone_journal_backfill_facet_ids }: erro: { $error }

journal.cli.host.backfill.facet.ids.usage = usage: { $syntax }{ $line_break }

journal.cli.host.backfill.facets.applied = { $scanned_quantity ->
        [one] { $backfilled_quantity ->
            [one] { $scanned } faceta examinada; ID preenchido em { $backfilled } faceta.
            [many] { $scanned } faceta examinada; IDs preenchidos em { $backfilled } de facetas.
           *[other] { $scanned } faceta examinada; IDs preenchidos em { $backfilled } facetas.
        }
        [many] { $backfilled_quantity ->
            [one] { $scanned } de facetas examinadas; ID preenchido em { $backfilled } faceta.
            [many] { $scanned } de facetas examinadas; IDs preenchidos em { $backfilled } de facetas.
           *[other] { $scanned } de facetas examinadas; IDs preenchidos em { $backfilled } facetas.
        }
       *[other] { $backfilled_quantity ->
            [one] { $scanned } facetas examinadas; ID preenchido em { $backfilled } faceta.
            [many] { $scanned } facetas examinadas; IDs preenchidos em { $backfilled } de facetas.
           *[other] { $scanned } facetas examinadas; IDs preenchidos em { $backfilled } facetas.
        }
    }

journal.cli.host.backfill.facets.dry = { $scanned_quantity ->
        [one] { $backfilled_quantity ->
            [one] Simulação: { $scanned } faceta examinada; { $backfilled } faceta precisa de um ID (informe { $literal_commit } para aplicar).
            [many] Simulação: { $scanned } faceta examinada; { $backfilled } de facetas precisam de IDs (informe { $literal_commit } para aplicar).
           *[other] Simulação: { $scanned } faceta examinada; { $backfilled } facetas precisam de IDs (informe { $literal_commit } para aplicar).
        }
        [many] { $backfilled_quantity ->
            [one] Simulação: { $scanned } de facetas examinadas; { $backfilled } faceta precisa de um ID (informe { $literal_commit } para aplicar).
            [many] Simulação: { $scanned } de facetas examinadas; { $backfilled } de facetas precisam de IDs (informe { $literal_commit } para aplicar).
           *[other] Simulação: { $scanned } de facetas examinadas; { $backfilled } facetas precisam de IDs (informe { $literal_commit } para aplicar).
        }
       *[other] { $backfilled_quantity ->
            [one] Simulação: { $scanned } facetas examinadas; { $backfilled } faceta precisa de um ID (informe { $literal_commit } para aplicar).
            [many] Simulação: { $scanned } facetas examinadas; { $backfilled } de facetas precisam de IDs (informe { $literal_commit } para aplicar).
           *[other] Simulação: { $scanned } facetas examinadas; { $backfilled } facetas precisam de IDs (informe { $literal_commit } para aplicar).
        }
    }

journal.cli.host.check.help = usage: { $syntax }{ $line_break }{ $line_break }Veredito de prontidão dos modelos locais incluídos no diário.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }emitir o veredito de prontidão como { $term } para agentes{ $line_break }

journal.cli.host.check.usage = usage: { $syntax }{ $line_break }

journal.cli.host.config.admit.rewrite.identity.admission = solstone journal config: admissão de identidade recusada: { $error }

journal.cli.host.config.admit.rewrite.identity.owner = solstone journal config: usuário da identidade recusado: { $error }

journal.cli.host.config.admit.rewrite.identity.root = solstone journal config: raiz de identidade recusada: { $error }

journal.cli.host.config.admit.rewrite.path = solstone journal config: caminho do diário recusado: { $error }

journal.cli.host.config.corrupt.settings.file.at.path.couldn = não foi possível ler seu arquivo de configurações em { $path }. suas configurações não foram alteradas. repare o arquivo ou restaure { $literal_1 } de um backup e depois tente novamente.

journal.cli.host.config.cross.filesystem.cannot.move.across.filesystems.filesystem = solstone journal config: recusado: não é possível mover entre sistemas de arquivos (ids dos sistemas de arquivos { $source_device } e { $target_device }); pare seu diário com '{ $literal_1 }', copie a pasta do diário para o novo caminho, use { $literal_3 } e depois inicie-o novamente com '{ $literal_2 }'

journal.cli.host.config.decide.move.requires.not.active.target = solstone journal config: recusado: { $literal_3 } exige um destino que não esteja ativo; o atual está { $current_state } e o destino está { $target_state }; opções válidas: { $literal_1 }, { $literal_2 }

journal.cli.host.config.execute.already.set.path = solstone journal config: o diário já está definido como { $path }

journal.cli.host.config.execute.before.mutation = solstone journal config: recusado antes de qualquer alteração: { $error }

journal.cli.host.config.execute.warning.force.bypasses.confirmation.and = solstone journal config: aviso: { $literal_1 } ignora a confirmação e as verificações de atividade no destino

journal.cli.host.config.existing.target.move.target.already.exists.path = solstone journal config: recusado: o destino da movimentação já existe: { $path }

journal.cli.host.config.help = usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_10 }exibir o caminho configurado do diário e a origem dele{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_2 }alterar o caminho do diário usado por esta instalação{ $line_break }

journal.cli.host.config.identity.root.from.current.executable = solstone journal config: { $error }

journal.cli.host.config.journal.path.contains.shell.active.character = solstone journal config: recusado: o caminho do diário contém um caractere especial do shell: { $path }

journal.cli.host.config.journal.path.source.tree.fallback.path = solstone journal config: recusado: { $path } é o caminho de reserva da árvore de código-fonte, mas isto não é uma árvore de trabalho do código-fonte

journal.cli.host.config.maybe.restart.current.service.could.not.restart.service.at = não foi possível reiniciar o serviço na pasta original do diário

journal.cli.host.config.missing.current.move.source.does.not.exist = solstone journal config: recusado: a origem da movimentação não existe: { $path }

journal.cli.host.config.missing.parent.move.target.parent.does.not = solstone journal config: recusado: o diretório pai do destino não existe: { $directory }

journal.cli.host.config.overlap = solstone journal config: recusado: { $target } se sobrepõe à pasta atual do diário { $current }

journal.cli.host.config.plan.action.action = ação:    { $action }

journal.cli.host.config.plan.current.left.intact.re.adopt = o diário atual permanece intacto. para adotá-lo novamente mais tarde: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.plan.current.path.state = atual:   { $path } ({ $state })

journal.cli.host.config.plan.dry.run.yes.nothing.will = simulação: sim; nada será alterado

journal.cli.host.config.plan.filesystem.different.devices = sistema de arquivos: dispositivos diferentes

journal.cli.host.config.plan.filesystem.same.device = sistema de arquivos: mesmo dispositivo

journal.cli.host.config.plan.move = mover

journal.cli.host.config.plan.plan.summary = { $literal_1 } - resumo do plano

journal.cli.host.config.plan.proceed = prosseguir

journal.cli.host.config.plan.re.run.with.yes.proceed = execute novamente com { $literal_1 } para prosseguir

journal.cli.host.config.plan.switch = trocar

journal.cli.host.config.plan.target.path.state = destino: { $path } ({ $state })

journal.cli.host.config.preflight.coordinates.saved.location.not.recognized.or = o local salvo do diário não é reconhecido ou não pôde ser lido; as configurações não foram alteradas

journal.cli.host.config.preflight.coordinates.settings.could.not.be.read = não foi possível ler suas configurações; as configurações não foram alteradas: { $error }

journal.cli.host.config.prepare.folder.relocation.requires.managed.posix = mudar a pasta do diário de lugar exige uma instalação { $literal_1 } gerenciada

journal.cli.host.config.read.wrapper.targets.cannot.read.path.e = solstone journal config: recusado: não foi possível ler { $path }: { $e }

journal.cli.host.config.read.wrapper.targets.location.changed.while.this.command = o local do diário mudou enquanto este comando aguardava; tente alterar a pasta novamente

journal.cli.host.config.refusal.current.current.state.and.target = solstone journal config: recusado: o atual está { $current_state } e o destino está { $target_state }; opções válidas: { $flags }

journal.cli.host.config.rewrite.preflighted.with.path.not.utf8 = o caminho do diário não é { $literal_1 }

journal.cli.host.config.run.move.could.not.stop.service.before = solstone journal config: não foi possível parar o serviço antes da movimentação ({ $error })

journal.cli.host.config.run.move.could.not.stop.service.before.stop.service.before.move = solstone journal config: não foi possível parar o serviço antes da movimentação

journal.cli.host.config.run.move.move.failed.e = solstone journal config: a movimentação falhou: { $e }

journal.cli.host.config.run.move.moved.wrapper.updated.service.restarted = diário movido; iniciador atualizado; serviço reiniciado.

journal.cli.host.config.run.move.remains.at.target.could.not = o diário continua em { $target }; não foi possível terminar de salvar o novo local: { $e }; tente novamente: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.remains.at.target.retry.path = o diário continua em { $target }; tente novamente: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.service.installed.but.not.running = serviço instalado, mas não está em execução; diário movido; iniciador atualizado.

journal.cli.host.config.run.move.service.not.installed.moved.wrapper = serviço não instalado; diário movido; iniciador atualizado.

journal.cli.host.config.run.move.wrapper.updated.target.but.service = iniciador atualizado para { $target }, mas a inicialização do serviço falhou; reinicie manualmente

journal.cli.host.config.run.switch.cannot.create.path.e = solstone journal config: recusado: não foi possível criar { $path }: { $e }

journal.cli.host.config.run.switch.cannot.inspect.managed.wrappers = solstone journal config: recusado: não foi possível examinar os iniciadores gerenciados: { $error }

journal.cli.host.config.run.switch.cannot.lock.managed.wrappers = solstone journal config: recusado: não foi possível bloquear os iniciadores gerenciados: { $error }

journal.cli.host.config.run.switch.could.not.finish.saving.new = não foi possível terminar de salvar o novo local do diário: { $message }; tente novamente: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.finish.saving.new.journal.path.switch.yes = não foi possível terminar de salvar o novo local do diário: { $e }; tente novamente: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.stop.service.before = não foi possível parar o serviço antes de alterar a pasta do diário

journal.cli.host.config.run.switch.now.at.target.could.not = seu diário agora está em { $target }; não foi possível atualizar o serviço dele: { $error }; tente novamente: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.service.installed.but.not.running = serviço instalado, mas não está em execução; iniciador atualizado.

journal.cli.host.config.run.switch.service.not.installed.wrapper.updated = serviço não instalado; iniciador atualizado.

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service = solstone journal config: iniciador regravado para { $target }, mas não foi possível reiniciar o serviço do diário ({ $error }); reinicie manualmente

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service.investigate.and.restart.manually = solstone journal config: iniciador regravado para { $target }, mas '{ $literal_1 }' terminou com { $code }; investigue e reinicie manualmente

journal.cli.host.config.run.switch.wrapper.updated.service.restarted = iniciador atualizado; serviço reiniciado.

journal.cli.host.config.run.unsupported.folder.service.action = ação de serviço não aceita para a pasta do diário

journal.cli.host.config.service.summary.service.installed.and.running.will = serviço: instalado e em execução; vai parar, mover, regravar o iniciador e reiniciar

journal.cli.host.config.service.summary.service.installed.and.running.will.will.rewrite.wrapper.restart = serviço: instalado e em execução; vai regravar o iniciador e reiniciar

journal.cli.host.config.service.summary.service.installed.but.not.running = serviço: instalado, mas não está em execução; vai mover e regravar o iniciador

journal.cli.host.config.service.summary.service.installed.but.not.running.running.will.rewrite.wrapper = serviço: instalado, mas não está em execução; vai regravar o iniciador

journal.cli.host.config.service.summary.service.not.installed.will.move = serviço: não instalado; vai mover e regravar o iniciador

journal.cli.host.config.service.summary.service.not.installed.will.rewrite = serviço: não instalado; vai regravar o iniciador

journal.cli.host.config.show.next.next = próximo: { $next }

journal.cli.host.config.show.source.built.in.default = padrão integrado ({ $literal_1 })

journal.cli.host.config.show.source.source.tree.fallback = alternativa pela árvore de código-fonte

journal.cli.host.config.show.source.user.toml = configuração pessoal ({ $literal_1 })

journal.cli.host.config.state.active = ativo

journal.cli.host.config.state.not.active = não ativo

journal.cli.host.config.usage = usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }

journal.cli.host.config.wrapper.next.move.path.aside.then.run = mova { $path } para outro lugar e depois execute '{ $literal_1 }'

journal.cli.host.config.wrapper.refusal.wrapper.not.managed.wrapper.run = solstone journal config: recusado: { $wrapper } não é um iniciador gerenciado (execute '{ $literal_1 }' para instalar o iniciador primeiro)

journal.cli.host.contract.build.bundle.browser.schema.bytes.diverged.from = contract: os bytes do esquema do navegador divergiram de { $literal_1 }

journal.cli.host.contract.build.bundle.cannot.read.browser.schema.path = contract: não foi possível ler o esquema do navegador { $path }: { $error }

journal.cli.host.contract.build.bundle.invalid.json.schema.path = contract: { $literal_1 } Schema inválido em { $path }: { $error }

journal.cli.host.contract.build.bundle.missing.required.schema.sources.sources = contract: faltam fontes de esquema obrigatórias: { $sources }

journal.cli.host.contract.build.bundle.path.duplicate.format.id.format = contract: { $path }: id de formato do contrato do diário duplicado '{ $format_id }'

journal.cli.host.contract.build.bundle.path.format.id.must.be = contract: { $path }: { $literal_1 } precisa ser uma string

journal.cli.host.contract.build.bundle.schema.must.be.json.object = contract: o esquema precisa ser um objeto { $literal_1 }: { $path }

journal.cli.host.contract.build.help = usage: { $syntax }{ $line_break }{ $line_break }Compilar o pacote de contrato do diário.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_15 }Verificar se o pacote está atualizado, sem gravar nada.{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }Raiz da árvore de trabalho do contrato ou do pacote instalado.{ $line_break }

journal.cli.host.contract.build.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.check.help = usage: { $syntax }{ $line_break }{ $line_break }Verificar o pacote e os arquivos do diário com base nos esquemas deles.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }Outra raiz de diário para validar (pode ser repetida).{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }Raiz da árvore de trabalho do contrato ou do pacote instalado.{ $line_break }

journal.cli.host.contract.check.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.classify.breaking.changes.bundle.malformed = o pacote de contrato do diário do solstone está malformado

journal.cli.host.contract.classify.breaking.changes.format.removed.format = { $format }: formato removido

journal.cli.host.contract.classify.breaking.changes.format.removed.key.field.field = { $format }: campo-chave '{ $field }' removido

journal.cli.host.contract.classify.breaking.changes.format.removed.producer.path.path = { $format }: caminho do produtor '{ $path }' removido

journal.cli.host.contract.discover.schema.sources.path.missing.meta = contract: { $path }: falta { $contract_meta }

journal.cli.host.contract.fixture.journal.fixture.missing.path = contract: falta o diário de teste: { $path }

journal.cli.host.contract.format.errors.invalid.json.schema = { $literal_1 } Schema inválido: { $error }

journal.cli.host.contract.from.root.package.tree.not.found.path = contract: árvore do pacote do solstone não encontrada: { $path }

journal.cli.host.contract.help = usage: { $syntax }{ $line_break }{ $line_break }Compilar e validar o pacote de contrato do diário.{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_15 }Compilar o pacote de contrato.{ $line_break }{ $spaces_4 }{ $subcommand_8 }{ $spaces_15 }Verificar o pacote e os arquivos do diário.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }exibir esta mensagem de ajuda e sair{ $line_break }

journal.cli.host.contract.load.json.invalid.json.in.path = contract: { $literal_1 } inválido em { $path }: { $error }

journal.cli.host.contract.metadata.path.allowed.producers.must.be = contract: { $path }: { $literal_1 } precisa ser uma lista

journal.cli.host.contract.metadata.path.key.fields.must.be = contract: { $path }: { $literal_1 } precisa ser uma lista

journal.cli.host.contract.metadata.path.missing.metadata.key = contract: { $path }: faltam metadados do contrato: { $key }

journal.cli.host.contract.resolve.could.not.inspect.current.executable = contract: não foi possível examinar o executável atual: { $error }

journal.cli.host.contract.resolve.from.executable.could.not.locate.installed.package = contract: não foi possível localizar o pacote instalado do solstone nem a árvore de trabalho do código-fonte a partir de { $path }

journal.cli.host.contract.run.build.cannot.create.bundle.directory = contract: não foi possível criar o diretório do pacote: { $error }

journal.cli.host.contract.run.build.cannot.write.path = contract: não foi possível gravar { $path }: { $error }

journal.cli.host.contract.run.build.path.stale.run.build = { $path } está desatualizado; execute `{ $literal_1 }`

journal.cli.host.contract.run.build.wrote.path = { $path } gravado

journal.cli.host.contract.run.check.bundle.artifact.missing.path = contract: falta o artefato do pacote: { $path }

journal.cli.host.contract.run.check.no.covered.files.found.under = contract: nenhum arquivo coberto pelo contrato foi encontrado em { $path }

journal.cli.host.contract.run.check.tree.not.found.path.expected = contract: árvore do diário não encontrada: { $path } (esperado: { $expected })

journal.cli.host.contract.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.validate.contract.file.unsupported.file.kind.kind = tipo de arquivo de contrato não aceito: { $kind }

journal.cli.host.contract.validate.headered.jsonl.headered.jsonl.requires.header.line = { $literal_1 } exige uma linha de cabeçalho

journal.cli.host.contract.validate.headered.jsonl.invalid.utf8 = { $literal_1 } inválido: { $error }

journal.cli.host.contract.validate.headered.jsonl.line.must.be.json.object = a linha precisa ser um objeto { $literal_1 }

journal.cli.host.contract.validate.headered.jsonl.missing.schema.definition = falta a definição do esquema

journal.cli.host.contract.validate.json.invalid.json = { $literal_1 } inválido: { $error }

journal.cli.host.contract.validated = { $quantity ->
        [one] { $display_count } arquivo coberto pelo contrato validado em { $root }
        [many] { $display_count } de arquivos cobertos pelo contrato validados em { $root }
       *[other] { $display_count } arquivos cobertos pelo contrato validados em { $root }
    }

journal.cli.host.contract.walk.four.levels.cannot.read.entry = contract: não foi possível ler a entrada do diário: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.path = contract: não foi possível ler { $path }: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.schema.entry = contract: não foi possível ler a entrada do esquema: { $error }

journal.cli.host.convey.help = usage: { $syntax }{ $line_break }{ $line_break }Interface web do { $term }{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }Porta usada para servir{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_2 }Ativar saída detalhada{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_4 }Ativar registros de depuração{ $line_break }

journal.cli.host.convey.usage = usage: { $syntax }{ $line_break }

journal.cli.host.cortex.help = usage: { $syntax }{ $line_break }{ $line_break }Gerenciador de tarefas de processamento { $term } { $term_4 }{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_2 }Ativar saída detalhada{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_4 }Ativar registros de depuração{ $line_break }

journal.cli.host.cortex.service.cortex.service.failed = o serviço cortex falhou: { $error }

journal.cli.host.cortex.usage = usage: { $syntax }{ $line_break }

journal.cli.host.down.help = usage: { $syntax }{ $line_break }{ $line_break }Parar o serviço do diário.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }

journal.cli.host.facet.candidates.help = usage: { $syntax }{ $line_break }{ $line_break }Registrar candidatos recorrentes para revisão de facetas.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }Ativar saída detalhada{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }Ativar registros de depuração{ $line_break }

journal.cli.host.facet.candidates.recorded = { $quantity ->
        [one] { $display_count } candidato a faceta registrado/atualizado.
        [many] { $display_count } de candidatos a faceta registrados/atualizados.
       *[other] { $display_count } candidatos a faceta registrados/atualizados.
    }

journal.cli.host.facet.candidates.run.facet.candidates = solstone journal facet-candidates: erro: { $error }

journal.cli.host.facet.candidates.run.facet.candidates.root.path.not = solstone journal facet-candidates: erro: a raiz do diário { $path } não é um diretório

journal.cli.host.facet.candidates.usage = usage: { $syntax }{ $line_break }

journal.cli.host.grab.help = usage: { $syntax }{ $line_break }{ $line_break }Percorrer as imagens da tela recebidas e, opcionalmente, gravar imagens dos quadros.{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_11 }Tokens de caminho: { $path_tokens }{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_6 }Gravar aqui a imagem do quadro selecionado ({ $extension }, { $extension_12 }, { $extension_13 } ou{ $line_break }{ $spaces_17 }{ $extension_15 }).{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_8 }Substituir um caminho de saída existente.{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_9 }Emitir { $term } em vez de saída em tabela ou texto simples.{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_2 }Ativar saída detalhada{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_4 }Ativar registros de depuração{ $line_break }

journal.cli.host.grab.usage = usage: { $syntax }{ $line_break }

journal.cli.host.health.callosum.clients = { $quantity ->
        [one] Callosum: { $clients } cliente
        [many] Callosum: { $clients } de clientes
       *[other] Callosum: { $clients } clientes
    }

journal.cli.host.health.ced.ready = o mecanismo de etiquetas de som ced.cpp e o modelo estão prontos

journal.cli.host.health.ced.unsupported = instalação do ced: plataforma não aceita { $os }/{ $arch }; ignorando os arquivos de etiquetas de som do ced

journal.cli.host.health.crash.attempts = { $quantity ->
        [one] { $space_2 }{ $name } { $attempts } tentativa de reinício
        [many] { $space_2 }{ $name } { $attempts } de tentativas de reinício
       *[other] { $space_2 }{ $name } { $attempts } tentativas de reinício
    }

journal.cli.host.health.crash.reason = { $quantity ->
        [one] { $space_2 }{ $name } { $attempts } tentativa de reinício{ $space_2 }{ $reason }
        [many] { $space_2 }{ $name } { $attempts } de tentativas de reinício{ $space_2 }{ $reason }
       *[other] { $space_2 }{ $name } { $attempts } tentativas de reinício{ $space_2 }{ $reason }
    }

journal.cli.host.health.crashed = { $line_break }Pararam de repente:{ $line_break }

journal.cli.host.health.heartbeat.ok = Sinal de vida: ok{ $line_break }

journal.cli.host.health.heartbeat.stale = { $line_break }Sinal de vida: DESATUALIZADO ({ $stale })

journal.cli.host.health.held = { $space_2 }retido { $partition } { $reason }

journal.cli.host.health.help = usage: { $syntax }{ $line_break }{ $line_break }Exibir o estado dos serviços retido pelo supervisor.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }ativar saída detalhada{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }ativar saída de depuração{ $line_break }

journal.cli.host.health.logs.help = usage: { $syntax }{ $line_break }{ $line_break }Ver os registros operacionais dos serviços.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_18 }número de linhas a exibir (padrão: 5){ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_20 }acompanhar a saída dos registros{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }exibir linhas a partir de { $argument }{ $line_break }{ $spaces_2 }{ $option_13 }{ $spaces_8 }exibir as linhas de um serviço{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }exibir linhas que correspondam a { $argument_16 }{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }ativar saída detalhada{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }ativar saída de depuração{ $line_break }

journal.cli.host.health.logs.usage = usage: { $syntax }{ $line_break }

journal.cli.host.health.media.absent = Processador de mídia: não está informando

journal.cli.host.health.media.depth.stale = Processador de mídia: pendentes: { $depth } (desatualizado, { $seconds } s desde o último beacon)

journal.cli.host.health.media.idle = Processador de mídia: inativo

journal.cli.host.health.media.pending = Processador de mídia: pendentes: { $depth }

journal.cli.host.health.media.stale = Processador de mídia: desatualizado ({ $seconds } s desde o último beacon)

journal.cli.host.health.not.running = Não foi possível conectar: seu diário não está em execução{ $line_break }

journal.cli.host.health.queue = { $space_2 }na fila { $name } { $count }

journal.cli.host.health.queue.hold = { $space_2 }fila retida { $reason } { $details }

journal.cli.host.health.rfdetr.assets = A detecção de objetos está degradada porque os arquivos RF-DETR dela estão indisponíveis. As descrições da tela vão continuar. Use `{ $command }` para verificar ou reparar os arquivos RF-DETR.

journal.cli.host.health.rfdetr.package = a detecção de objetos está indisponível. repare ou reinstale seu diário.

journal.cli.host.health.rfdetr.ready = o mecanismo de detecção de objetos rf-detr.cpp e o modelo estão prontos

journal.cli.host.health.rfdetr.unsupported = instalação do rf-detr: plataforma não aceita { $os }/{ $arch }; ignorando os arquivos de detecção de objetos do rf-detr

journal.cli.host.health.runtime = Não foi possível conectar: ambiente de execução do estado do sistema indisponível: { $message }{ $line_break }

journal.cli.host.health.service.days = { $space_2 }{ $name } pid { $pid }{ $space_2 }tempo ativo { $days } d

journal.cli.host.health.service.days.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }tempo ativo { $days } d { $hours } h

journal.cli.host.health.service.days.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }tempo ativo { $days } d { $hours } h { $minutes } min

journal.cli.host.health.service.days.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }tempo ativo { $days } d { $minutes } min

journal.cli.host.health.service.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }tempo ativo { $hours } h

journal.cli.host.health.service.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }tempo ativo { $hours } h { $minutes } min

journal.cli.host.health.service.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }tempo ativo { $minutes } min

journal.cli.host.health.service.seconds = { $space_2 }{ $name } pid { $pid }{ $space_2 }tempo ativo { $seconds } s

journal.cli.host.health.services = Serviços:{ $line_break }

journal.cli.host.health.socket.encoding = Não foi possível conectar: o caminho do socket do callosum não é UTF-8 válido{ $line_break }

journal.cli.host.health.socket.inspect = Não foi possível conectar: não é possível examinar o socket do callosum: { $reason }{ $line_break }

journal.cli.host.health.socket.missing = Não foi possível conectar: socket do callosum não encontrado em { $path }{ $line_break }

journal.cli.host.health.socket.type = o caminho não é um socket Unix

journal.cli.host.health.status.error = Não foi possível conectar: erro de estado do supervisor: { $service }: { $reason }{ $line_break }

journal.cli.host.health.status.invalid = Não foi possível conectar: o supervisor enviou uma carga de estado inválida em { $path }

journal.cli.host.health.task.running = { $space_2 }{ $name } { $duration } s

journal.cli.host.health.task.slow = { $space_2 }{ $name } { $duration } s{ $space_2 }LENTO (limite { $limit } s)

journal.cli.host.health.task.stuck = { $space_2 }{ $name } { $duration } s{ $space_2 }TRAVADO (limite { $limit } s)

journal.cli.host.health.tasks = Tarefas:{ $line_break }

journal.cli.host.health.tasks.empty = Tarefas: nenhuma{ $line_break }

journal.cli.host.health.timeout = tempo esgotado ao aguardar o estado do supervisor (10 s){ $line_break }

journal.cli.host.health.timeout.malformed.frames = { $quantity ->
        [one] tempo esgotado ao aguardar o estado do supervisor (10 s; { $count } quadro malformado descartado){ $line_break }
        [many] tempo esgotado ao aguardar o estado do supervisor (10 s; { $count } de quadros malformados descartados){ $line_break }
       *[other] tempo esgotado ao aguardar o estado do supervisor (10 s; { $count } quadros malformados descartados){ $line_break }
    }

journal.cli.host.health.usage = usage: { $syntax }{ $line_break }

journal.cli.host.heartbeat.error = { $command }: { $detail }

journal.cli.host.heartbeat.help = usage: { $syntax }{ $line_break }{ $line_break }Executar uma passagem determinística de reparo do estado do sistema{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_5 }Executar a verificação completa, por mais recente que tenha sido a última{ $line_break }

journal.cli.host.heartbeat.oplog = falha ao criar o log operacional do sinal de vida: { $detail }

journal.cli.host.heartbeat.usage = usage: { $syntax }{ $line_break }

journal.cli.host.hosted.service.hosted.service.admission.refused = admissão do serviço hospedado { $service } recusada: { $error }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.day = não foi possível exibir o aviso do dia da importação: { $error }{ $line_break }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.size = não foi possível exibir o tamanho da importação: { $error }{ $line_break }

journal.cli.host.install.models.coreml.disclosure.parakeet.assets.downloading.parakeet.tdt = arquivos do parakeet: baixando o modelo { $literal_4 } { $model } ({ $literal_3 }) de { $literal_2 }. consulte { $literal_1 }.

journal.cli.host.install.models.help.v2 = usage: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }{ $line_break }instalar e verificar os modelos de { $argument } incluídos no { $term } ({ $argument_8 } local mais os{ $line_break }recursos { $term_9 }{ $path } incluídos). a ação padrão verifica os artefatos{ $line_break }locais de { $argument_8 } e baixa o que faltar; { $flag } baixa de novo; { $flag_12 } só{ $line_break }verifica e sai com código diferente de zero se houver qualquer problema.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_15 }verificar recursos incluídos e artefatos de { $argument_8 } locais,{ $line_break }{ $spaces_24 }sem baixar.{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_15 }ignorar a prontidão; baixar de novo os artefatos de { $argument_8 }{ $line_break }{ $spaces_24 }locais e verificá-los.{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_7 }instalar ou verificar só modelos incluídos necessários à{ $line_break }{ $spaces_24 }prontidão do diário; não baixar provedores opcionais.{ $line_break }{ $spaces_2 }{ $flag_23 } { $choices }{ $line_break }{ $spaces_24 }variante do diário a instalar ou verificar. { $literal } segue{ $line_break }{ $spaces_24 }{ $argument_26 } no { $literal_27 }{ $path_28 } e depois { $literal }detecta.{ $line_break }

journal.cli.host.install.models.install.required.rfdetr.rf.detr.install.unsupported.platform = instalação do { $literal_1 }: plataforma não aceita { $os }/{ $arch }; ignorando os arquivos de detecção de objetos do { $literal_1 }

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.percent = modelo parakeet { $model_name }: { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.verifying = modelo parakeet { $model_name }: verificando o download

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.download.starting = configuração do parakeet: iniciando o download

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.downloading.required.files = configuração do parakeet: baixando os arquivos obrigatórios { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.preparing.parakeet.speech.model.model = preparando o modelo de fala do parakeet: { $model_name }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.model = falha na verificação do { $literal_1 }: modelo ausente em { $path }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name = falha na verificação do { $literal_1 }: { $name } ausente em { $path }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name.not.executable.at.path = falha na verificação do { $literal_1 }: { $name } em { $path } não é executável

journal.cli.host.install.models.parakeet.ready.parakeet.model.path.missing = caminho do modelo parakeet ausente

journal.cli.host.install.models.parakeet.ready.parakeet.path.missing = caminho do parakeet ausente

journal.cli.host.install.models.parakeet.without.download.parakeet.install.unsupported.platform.os = instalação do parakeet: plataforma não aceita { $os }/{ $arch }; aceitas: { $literal_1 }, { $literal_2 }

journal.cli.host.install.models.parakeet.without.download.parakeet.speech.recognition.ships.inside = parakeet: o reconhecimento de fala vem dentro do app do diário no windows, então não há nada para baixar

journal.cli.host.install.models.ready.line.model.ready.path = modelo pronto: { $path }

journal.cli.host.install.models.resolve.variant.invalid.variant.cuda.use.cpu = { $literal_1 }={ $literal_2 } inválido; use { $literal_3 } em { $os }/{ $arch }

journal.cli.host.install.models.resolve.variant.invalid.variant.value.use.cpu = { $literal_1 }='{ $value }' inválido; use { $literal_3 } ou { $literal_2 }

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on = a variante { $literal_1 } não é aceita em { $os }

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on.supported.on.os.arch = a variante { $literal_1 } não é aceita em { $os }/{ $arch }

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on = a variante { $literal_1 } não é aceita em { $os }

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on.supported.on.os.arch = a variante { $literal_1 } não é aceita em { $os }/{ $arch }

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on = a variante { $literal_1 } não é aceita em { $os }

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on.supported.on.os.arch = a variante { $literal_1 } não é aceita em { $os }/{ $arch }

journal.cli.host.install.models.rfdetr.bundled.asset.disclosure.rf.detr.assets.verifying.bundled = arquivos do rf-detr: verificando o mecanismo { $literal_2 } { $version } incluído ({ $literal_3 }) e os pesos { $literal_4 } nano { $literal_5 } ({ $literal_3 }). consulte { $literal_1 }.

journal.cli.host.install.models.rfdetr.repair.object.detection.unavailable.repair.or = a detecção de objetos está indisponível. repare ou reinstale seu diário. { $error }

journal.cli.host.install.models.run.inner.speech.install.already.running.wait = a instalação de fala já está em andamento; aguarde até terminar

journal.cli.host.install.models.run.inner.with.bundled.asset.verification.failed = falha na verificação dos arquivos incluídos: { $error }

journal.cli.host.install.models.run.inner.with.observing.parakeet.install.state.suffix = acompanhando a instalação do parakeet: { $state }{ $suffix }

journal.cli.host.install.models.run.inner.with.parakeet.install.already.running.for = a instalação do parakeet já está em andamento para outro alvo

journal.cli.host.install.models.run.inner.with.parakeet.install.failed = a instalação do parakeet falhou

journal.cli.host.install.models.run.inner.with.timed.out.observing.parakeet.install = tempo esgotado ao acompanhar a instalação do parakeet

journal.cli.host.install.models.usage = usage: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }

journal.cli.host.install.provider.dispatch.message.provider.install.failed = a instalação do { $provider } falhou

journal.cli.host.install.provider.global.local.model.assets.downloading.llama = arquivos do modelo local: baixando o ambiente de execução { $literal_4 } ({ $literal_7 }; o build { $literal_6 } também traz componentes de execução sob licença da { $literal_5 }) e o modelo ({ $literal_3 }) de { $literal_2 }. consulte { $literal_1 }.

journal.cli.host.install.provider.global.local.thinking.downloads.model.and = o pensamento local baixa o modelo e o projetor de visão ({ $literal_3 }) de { $literal_2 } quando necessário. o ambiente de execução vem incluído no diário. consulte { $literal_1 }.

journal.cli.host.install.provider.global.local.thinking.downloads.model.apache = o pensamento local baixa o modelo ({ $literal_3 }) de { $literal_2 }. o ambiente de execução { $literal_4 } vem incluído no diário. consulte { $literal_1 }.

journal.cli.host.install.provider.global.parakeet.cpp.and.its.speech = o { $literal_2 } e o modelo de fala dele vêm com o diário no windows, então não há nada para instalar. consulte { $literal_1 }.

journal.cli.host.install.provider.global.parakeet.cpp.can.t.run = o { $literal_1 } não pode ser executado em um mac. um mac transcreve com o modelo { $literal_2 } dele.

journal.cli.host.install.provider.global.parakeet.cpp.fetches.speech.model = o { $literal_3 } vem com o diário. antes que ele possa ser executado, seu diário baixa o modelo de fala ({ $literal_4 }) de { $literal_2 } para o cache de provedor deste diário. consulte { $literal_1 }.

journal.cli.host.install.provider.help = usage: { $syntax }{ $line_break }{ $line_break }Instalar o ambiente de execução de um provedor ou tentar instalá-lo novamente.{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }Provedor a instalar: '{ $literal }' ou '{ $literal_7 }'.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }

journal.cli.host.install.provider.local.target.sha.local.fingerprint.dispatch.omitted.target = o envio da impressão digital local veio sem target_fingerprint_sha256

journal.cli.host.install.provider.observe.existing.with.provider.install.already.running.for = a instalação do { $provider } já está em andamento para outro alvo

journal.cli.host.install.provider.observe.existing.with.timed.out.observing.provider.install = tempo esgotado ao acompanhar a instalação do { $provider }

journal.cli.host.install.provider.progress.line.observing.provider.install.state.suffix = acompanhando a instalação do { $provider }: { $state }{ $suffix }

journal.cli.host.install.provider.run.inner.with.parakeet.already.installed = o parakeet já está instalado

journal.cli.host.install.provider.run.inner.with.unsupported.provider.provider.supported.local = provedor não aceito { $provider }; aceitos: { $literal_1 }

journal.cli.host.install.provider.run.local.inner.with.platform.and.target.sha.local.already.installed = local já está instalado

journal.cli.host.install.provider.unavailable.status.error.could.not.read.persisted.provider = não foi possível ler o estado salvo da instalação do { $provider }: { $error }

journal.cli.host.install.provider.usage = usage: { $syntax }{ $line_break }

journal.cli.host.installation.executable = não foi possível resolver o executável atual: { $error }

journal.cli.host.installation.executable.parent = o executável atual não está dentro de nenhum diretório

journal.cli.host.installation.recovery = não foi possível verificar esta instalação.{ $line_break }execute `{ $setup }` para verificá-la. se a configuração inicial terminar com sucesso, tente novamente.{ $line_break }detalhes: { $detail }

journal.cli.host.installation.root = não foi possível resolver a raiz da identidade da instalação a partir de { $directory }

journal.cli.host.logs.count = número inválido: { $detail }

journal.cli.host.logs.follow.descriptor = falha ao listar os registros em { $path }: o descritor do log operacional mudou durante o acompanhamento

journal.cli.host.logs.follow.empty = Nenhum arquivo de registro encontrado.

journal.cli.host.logs.follow.failed = { $operation } falhou em { $path }

journal.cli.host.logs.follow.root = falha ao listar os registros em { $path }: raiz do diário indisponível

journal.cli.host.logs.follow.source = { $operation } falhou em { $path }: { $source }

journal.cli.host.logs.grep.compile = não foi possível compilar o padrão de expressão regular

journal.cli.host.logs.grep.invalid = padrão de expressão regular inválido no deslocamento de byte { $offset }

journal.cli.host.logs.grep.unsupported = recurso de expressão regular não aceito '{ $family }' no deslocamento de byte { $offset }

journal.cli.host.logs.health.error = health logs: { $detail }

journal.cli.host.logs.health.usage = { $command }: erro: { $detail }

journal.cli.host.logs.service.empty = === registros dos serviços === (nenhum arquivo de log operacional)

journal.cli.host.logs.service.error = registros dos serviços: { $detail }

journal.cli.host.logs.service.heading = === registros dos serviços ===

journal.cli.host.logs.service.operation = { $operation } falhou: { $source }

journal.cli.host.logs.service.unsupported = Erro: plataforma não aceita '{ $platform }'

journal.cli.host.logs.since.invalid = Horário inválido: '{ $input }'. Use, por exemplo, { $examples }

journal.cli.host.logs.since.overflow = o int do Python é grande demais para ser convertido em int do C

journal.cli.host.main.windows.service.admission.failed = falha na admissão do serviço do windows: { $error }

journal.cli.host.malformed.jsonl.warning.solstone.observe.utils.invalid.json.at.line.in = { $literal_warning_solstone_observe_utils }:{ $literal_json } inválido na linha { $line } de { $path }: { $error }

journal.cli.host.mcp.activity.activity = { $command_solstone_journal_mcp_activity }: { $error }

journal.cli.host.mcp.activity.activity.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_activity } não foi compilado neste build

journal.cli.host.mcp.activity.activity.unknown.outcome = { $command_solstone_journal_mcp_activity }: resultado desconhecido { $value }

journal.cli.host.mcp.activity.activity.unknown.tool = { $command_solstone_journal_mcp_activity }: ferramenta desconhecida { $value }

journal.cli.host.mcp.activity.bytes = { $space_4 }bytes:{ $space_3 }{ $byte_count }

journal.cli.host.mcp.activity.created = { $space_4 }criado: { $created }

journal.cli.host.mcp.activity.help = usage: { $syntax }{ $line_break }{ $spaces_37 }{ $syntax_4 }{ $line_break }{ $spaces_37 }{ $syntax_5 }{ $line_break }{ $line_break }Exibir o que as conexões pediram e como cada solicitação terminou.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }somente uma conexão com token Bearer, pelo rótulo dela{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }somente uma conexão { $term }, pelo id de cliente dela{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }com { $flag }, qual concessão, quando um id de cliente tem várias{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_10 }somente solicitações a esta ferramenta{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_4 }somente solicitações que terminaram desta forma{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_2 }a partir deste dia{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_4 }até este dia, inclusive{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_12 }no máximo N solicitações, de 1 a 1000 (padrão: 20){ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_15 }exibir { $term_25 }{ $line_break }

journal.cli.host.mcp.activity.no.match = { $examined_quantity ->
        [one] Nenhuma correspondência no { $examined } registro examinado; pode haver outras mais para trás.
        [many] Nenhuma correspondência nos { $examined } de registros examinados; pode haver outras mais para trás.
       *[other] Nenhuma correspondência nos { $examined } registros examinados; pode haver outras mais para trás.
    }

journal.cli.host.mcp.activity.no.recorded.mcp.activity.matches = Nenhuma atividade { $literal_mcp } registrada corresponde.

journal.cli.host.mcp.activity.origin = { $space_4 }origem:{ $space_2 }{ $origin }

journal.cli.host.mcp.activity.raise.limit.or.narrow.day.from.day.to.to.see = Aumente { $literal_limit } ou restrinja { $literal_day_from }/{ $literal_day_to } para ver mais.

journal.cli.host.mcp.activity.reason = { $space_4 }motivo:{ $space_2 }{ $reason }

journal.cli.host.mcp.activity.record = { $space_4 }registro:{ $space_2 }{ $day }/{ $segment }

journal.cli.host.mcp.activity.request = { $space_4 }solicitação: { $rendered }

journal.cli.host.mcp.activity.request.arguments.exceeded.the.record.bound.and.were.not.stored = { $space_4 }solicitação: (os argumentos excederam o limite do registro e não foram armazenados)

journal.cli.host.mcp.activity.request.legacy = { $space_4 }solicitação: (esquema 1: não registrada)

journal.cli.host.mcp.activity.result = { $count_quantity ->
        [one] { $space_4 }resultado:{ $space_2 }{ $count } resultado, digest { $digest }
        [many] { $space_4 }resultado:{ $space_2 }{ $count } de resultados, digest { $digest }
       *[other] { $space_4 }resultado:{ $space_2 }{ $count } resultados, digest { $digest }
    }

journal.cli.host.mcp.activity.result.targets = { $count_quantity ->
        [one] { $space_4 }resultado:{ $space_2 }{ $count } resultado, digest { $digest }, alvos { $targets }
        [many] { $space_4 }resultado:{ $space_2 }{ $count } de resultados, digest { $digest }, alvos { $targets }
       *[other] { $space_4 }resultado:{ $space_2 }{ $count } resultados, digest { $digest }, alvos { $targets }
    }

journal.cli.host.mcp.activity.result.truncated = { $count_quantity ->
        [one] { $space_4 }resultado:{ $space_2 }{ $count } resultado, digest { $digest }, alvos { $targets }, ...
        [many] { $space_4 }resultado:{ $space_2 }{ $count } de resultados, digest { $digest }, alvos { $targets }, ...
       *[other] { $space_4 }resultado:{ $space_2 }{ $count } resultados, digest { $digest }, alvos { $targets }, ...
    }

journal.cli.host.mcp.activity.schema.connection = (esquema 1: nenhuma conexão registrada)

journal.cli.host.mcp.activity.shown.complete = { $shown_quantity ->
        [one] { $shown } registro exibido; examinados: { $examined }. { $counts }
        [many] { $shown } de registros exibidos; examinados: { $examined }. { $counts }
       *[other] { $shown } registros exibidos; examinados: { $examined }. { $counts }
    }

journal.cli.host.mcp.activity.shown.partial = { $shown_quantity ->
        [one] { $shown } registro exibido; examinados: { $examined } (pode haver outros mais para trás). { $counts }
        [many] { $shown } de registros exibidos; examinados: { $examined } (pode haver outros mais para trás). { $counts }
       *[other] { $shown } registros exibidos; examinados: { $examined } (pode haver outros mais para trás). { $counts }
    }

journal.cli.host.mcp.activity.unreadable = { $count_quantity ->
        [one] Não foi possível interpretar { $count } registro do intervalo, que não entra na contagem acima.
        [many] Não foi possível interpretar { $count } de registros do intervalo, que não entram na contagem acima.
       *[other] Não foi possível interpretar { $count } registros do intervalo, que não entram na contagem acima.
    }

journal.cli.host.mcp.connect.clients.footer = quando solicitado, digite o código de pareamento e escolha as permissões no navegador.

journal.cli.host.mcp.connect.clients.heading = conectar um agente de programação neste computador:

journal.cli.host.mcp.connect.help = usage: { $syntax }{ $line_break }{ $line_break }mostrar como conectar um agente de programação local e verificar a prontidão do { $term } local.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $json_option }{ $spaces_8 }emitir { $json_term } legível por máquina{ $line_break }

journal.cli.host.mcp.connect.local.config.error = { $term } local: { $url } (não foi possível ler a configuração do diário)

journal.cli.host.mcp.connect.local.disabled = { $term } local: { $url } (desativado na tela de agentes)

journal.cli.host.mcp.connect.local.listening = { $term } local: { $url } (escutando)

journal.cli.host.mcp.connect.local.not.running = { $term } local: { $url } (não está em execução. inicie seu diário com { $up_cmd } ou abra o app do diário.)

journal.cli.host.mcp.connect.local.port.in.use = { $term } local: { $url } (a porta { $port } está em uso por outro programa)

journal.cli.host.mcp.connect.local.unreachable = { $term } local: { $url } (consta como em execução, mas não respondeu)

journal.cli.host.mcp.connect.not.compiled = { $cmd } não foi compilado neste build

journal.cli.host.mcp.connect.pairing.closed = período de pareamento: fechado. abra a tela de agentes do seu diário para obter um código de pareamento:

journal.cli.host.mcp.connect.pairing.locked = período de pareamento: bloqueado após tentativas demais. abra a tela de agentes do seu diário para obter um novo código de pareamento:

journal.cli.host.mcp.connect.pairing.open = período de pareamento: aberto (expira em { $expires_at })

journal.cli.host.mcp.connect.pairing.other.door = período de pareamento: o código de pareamento atual é para outra rota. abra a tela de agentes do seu diário para obter um código de pareamento local:

journal.cli.host.mcp.connect.pairing.unavailable = período de pareamento: indisponível (não foi possível ler o armazenamento { $oauth_term })

journal.cli.host.mcp.connect.remote.heading = outras rotas { $term } ativas:

journal.cli.host.mcp.connect.uninitialized = seu diário ainda não está configurado neste computador. execute { $setup_cmd } primeiro.

journal.cli.host.mcp.help = usage: { $syntax }{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $line_break }subcomandos:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }Executar o endpoint { $term }{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }Executar a conexão para agentes neste computador{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }Exibir o estado do endpoint { $term }{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }Gerenciar os tokens Bearer do { $term }{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }Gerenciar o código de pareamento de agentes{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }Gerenciar os clientes { $term_16 } registrados{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }gerenciar as permissões das conexões{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }Exibir o que as conexões pediram e como cada solicitação terminou{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }Fazer uma leitura { $term } sem abrir uma porta{ $line_break }

journal.cli.host.mcp.help.v2 = usage: { $syntax }{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $line_break }subcomandos:{ $line_break }{ $spaces_2 }{ $subcommand_0 }{ $spaces_15 }mostrar como conectar um agente de programação local e verificar a prontidão do { $term } local{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }executar o endpoint { $term }{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }executar a conexão para agentes neste computador{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }exibir o estado do endpoint { $term }{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }gerenciar os tokens Bearer do { $term }{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }gerenciar o código de pareamento de agentes{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }gerenciar os clientes { $term_16 } registrados{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }gerenciar as permissões das conexões{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }exibir o que as conexões pediram e como cada solicitação terminou{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }fazer uma leitura { $term } sem abrir uma porta{ $line_break }

journal.cli.host.mcp.local.door.help = usage: { $syntax }{ $line_break }{ $line_break }Executar a conexão para agentes neste computador.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }

journal.cli.host.mcp.local.door.local.door.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_local_door } não foi compilado neste build

journal.cli.host.mcp.local.door.mcp.local.door.failed = mcp local-door falhou: { $class }

journal.cli.host.mcp.oauth.error.detail = { $command_solstone_journal_mcp } { $command } { $operation }: { $error }

journal.cli.host.mcp.oauth.help = usage: { $syntax }{ $line_break }{ $line_break }Gerenciar os clientes { $term } registrados.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }{ $line_break }subcomandos:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }Listar os clientes { $term } registrados{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_6 }Revogar um cliente { $term } registrado{ $line_break }

journal.cli.host.mcp.oauth.list.help = usage: { $syntax }{ $line_break }{ $line_break }Listar os clientes { $term } registrados.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }

journal.cli.host.mcp.oauth.oauth.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_oauth } não foi compilado neste build

journal.cli.host.mcp.oauth.oauth.revoke.no.such.oauth.client = { $command_solstone_journal_mcp_oauth_revoke }: esse cliente { $literal_oauth } não existe

journal.cli.host.mcp.oauth.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }Revogar um cliente { $term } registrado.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_13 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_2 }o cliente a revogar{ $line_break }

journal.cli.host.mcp.oauth.revoked.oauth.client = Cliente { $literal_oauth } { $client_id } revogado.

journal.cli.host.mcp.pairing.at.expires.at = Expira em { $expires_at }.

journal.cli.host.mcp.pairing.at.it.works.only.at.your.own.domain = Só funciona no seu próprio domínio.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer = Só funciona para um agente neste computador.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer.to = Só funciona para um agente neste computador. Para conectar um agente de outra forma, use { $literal_door } lan, { $literal_solstone_me } ou hostname.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.your.network = Só funciona para um agente na sua rede.

journal.cli.host.mcp.pairing.at.it.works.only.through.solstone.me = Só funciona por meio do { $literal_solstone_me }.

journal.cli.host.mcp.pairing.at.pairing.generate.no.hostname.is.set.up.for.this.journal = { $command_solstone_journal_mcp_pairing_generate }: nenhum nome de host está configurado para este diário. configure um primeiro na tela de agentes.

journal.cli.host.mcp.pairing.at.pairing.generate.this.journal.s.config.could.not.be.read = { $command_solstone_journal_mcp_pairing_generate }: não foi possível ler a configuração deste diário.

journal.cli.host.mcp.pairing.at.pairing.revoke.no.active.pairing.code.to.revoke = { $command_solstone_journal_mcp_pairing_revoke }: não há código de pareamento ativo para revogar

journal.cli.host.mcp.pairing.at.revoked.the.active.pairing.code = Código de pareamento ativo revogado.

journal.cli.host.mcp.pairing.at.save.this.now.it.will.not.be.shown.again.and = Guarde isto agora. Não será exibido de novo e não pode ser recuperado:

journal.cli.host.mcp.pairing.generate.help = usage: { $syntax }{ $line_break }{ $line_break }Gerar um código de pareamento para um agente, válido por 10 minutos e para um único uso. Ele é exibido uma vez.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $flag } { $choices }{ $line_break }{ $spaces_24 }onde o código funciona (padrão: { $literal }, um agente neste computador){ $line_break }

journal.cli.host.mcp.pairing.generated = Código de pareamento gerado, válido por 10 minutos e para um único uso.

journal.cli.host.mcp.pairing.help = usage: { $syntax }{ $line_break }{ $line_break }Gerenciar o código de pareamento de agentes.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }{ $line_break }subcomandos:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_4 }Gerar um código de pareamento{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_6 }Revogar o código de pareamento atual{ $line_break }

journal.cli.host.mcp.pairing.pairing.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_pairing } não foi compilado neste build

journal.cli.host.mcp.pairing.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }Revogar o código de pareamento atual.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }

journal.cli.host.mcp.permission.categories = Categorias: { $categories }

journal.cli.host.mcp.permission.clear.help = usage: { $syntax }{ $line_break }{ $line_break }limpar as permissões de uma conexão.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }uma conexão com token Bearer, pelo rótulo dela{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }uma conexão { $term }, pelo id de cliente dela{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }com { $flag }, qual concessão, quando um id de cliente tem várias{ $line_break }

journal.cli.host.mcp.permission.cleared.permission.for.connection = Permissão da conexão { $connection } removida.

journal.cli.host.mcp.permission.connection = Conexão: { $connection }

journal.cli.host.mcp.permission.evaluation = Avaliação: { $evaluation }

journal.cli.host.mcp.permission.generation = Geração: { $generation }

journal.cli.host.mcp.permission.help = usage: { $syntax }{ $line_break }{ $line_break }gerenciar as permissões das conexões.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }{ $line_break }subcomandos:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }exibir as permissões, de todas as conexões ou de uma{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_9 }definir as permissões de uma conexão{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_7 }limpar as permissões de uma conexão{ $line_break }

journal.cli.host.mcp.permission.list.facets = { $connection }{ $tab }geração: { $generation }{ $tab }avaliação: { $evaluation }{ $tab }leitura: facetas ({ $facets })

journal.cli.host.mcp.permission.list.none = { $connection }{ $tab }geração: { $generation }{ $tab }avaliação: { $evaluation }{ $tab }sem permissão de leitura

journal.cli.host.mcp.permission.list.tiles.off = tiles: desativados

journal.cli.host.mcp.permission.list.tiles.on = tiles: ativados

journal.cli.host.mcp.permission.list.tiles.only = { $connection }{ $tab }tiles: ativados (ler e sugerir)

journal.cli.host.mcp.permission.list.tiles.only.unreadable = { $connection }{ $tab }tiles: ilegíveis

journal.cli.host.mcp.permission.list.tiles.unreadable = tiles: ilegíveis

journal.cli.host.mcp.permission.list.whole = { $connection }{ $tab }geração: { $generation }{ $tab }avaliação: { $evaluation }{ $tab }leitura: { $literal_whole_journal }

journal.cli.host.mcp.permission.no.mcp.connection.permissions.configured = Nenhuma permissão de conexão { $literal_mcp } configurada.

journal.cli.host.mcp.permission.no.permission.was.configured.for.connection = Nenhuma permissão estava configurada para a conexão { $connection }.

journal.cli.host.mcp.permission.permission.clear = { $command_solstone_journal_mcp_permission_clear }: { $error }

journal.cli.host.mcp.permission.permission.management.is.not.compiled.into.this.build = o gerenciamento de { $command_solstone_journal_mcp_permission } não foi compilado neste build

journal.cli.host.mcp.permission.permission.no.permission.configured = Permissão: nenhuma permissão configurada

journal.cli.host.mcp.permission.permission.set = { $command_solstone_journal_mcp_permission_set }: { $error }

journal.cli.host.mcp.permission.permission.set.choose.a.category.from = { $command_solstone_journal_mcp_permission_set }: escolha uma categoria entre { $categories }

journal.cli.host.mcp.permission.permission.set.choose.places.precision = { $command_solstone_journal_mcp_permission_set }: escolha um nível de detalhe dos lugares entre { $levels }

journal.cli.host.mcp.permission.permission.set.places.precision.requires.places = { $command_solstone_journal_mcp_permission_set }: { $flag } exige { $category_flag }

journal.cli.host.mcp.permission.permission.show = { $command_solstone_journal_mcp_permission_show }: { $error }

journal.cli.host.mcp.permission.places.precision = Detalhe dos lugares: { $precision }

journal.cli.host.mcp.permission.read.no.read.permission.configured = Leitura:{ $space_7 }nenhuma permissão de leitura configurada

journal.cli.host.mcp.permission.scope.facets = Escopo de leitura: facetas ({ $facets })

journal.cli.host.mcp.permission.scope.whole = Escopo de leitura: { $literal_whole_journal }

journal.cli.host.mcp.permission.set.facet.requires.category = { $command_solstone_journal_mcp_permission_set }: { $flag_facet } exige { $flag_preset } ou pelo menos um { $flag_category }

journal.cli.host.mcp.permission.set.help.places.precision = { $spaces_2 }{ $option }{ $spaces_2 }detalhe de localização quando { $flag } está definido: { $values } (padrão: { $default }){ $line_break }

journal.cli.host.mcp.permission.set.help.tiles = { $spaces_2 }{ $opt_preset }{ $spaces_5 }aplicar { $val_everyday } ou { $val_everything } (inclui tiles quando disponíveis){ $line_break }{ $spaces_2 }{ $opt_tiles }{ $spaces_13 }permitir ler arquivos de tiles e sugerir tiles (desativado, a menos que você passe { $flag_preset } ou { $opt_tiles }; cada { $sub_set } substitui as permissões existentes){ $line_break }{ $spaces_2 }{ $opt_no_tiles }{ $spaces_10 }desativar os tiles ao usar { $flag_preset } ou { $flag_category } (use { $sub_clear } para remover todas as permissões){ $line_break }

journal.cli.host.mcp.permission.set.help.v3 = usage: { $syntax }{ $line_break }{ $spaces_43 }{ $syntax_4 }{ $line_break }{ $spaces_43 }{ $syntax_5 }{ $line_break }{ $line_break }definir as permissões de uma conexão.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }uma conexão com token Bearer, pelo rótulo dela{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }uma conexão { $term }, pelo id de cliente dela{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }com { $flag }, qual concessão, quando um id de cliente tem várias{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_2 }um tipo que esta conexão pode ler (repita para cada tipo){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_8 }nas leituras do diário, somente esta faceta, pelo nome; repita para incluir mais (padrão: o diário inteiro){ $line_break }

journal.cli.host.mcp.permission.set.mcp.read.permission.for.connection.generation = Permissão de leitura { $literal_mcp } definida para a conexão { $connection } (geração { $generation }).

journal.cli.host.mcp.permission.set.preset.conflict = { $command_solstone_journal_mcp_permission_set }: { $flag_preset } não pode ser combinado com { $flag_category } nem com { $flag_places_precision }

journal.cli.host.mcp.permission.set.preset.invalid = { $command_solstone_journal_mcp_permission_set }: escolha uma predefinição entre { $values }

journal.cli.host.mcp.permission.set.tiles.only = permissão de tiles { $literal_mcp } definida para a conexão { $connection }.

journal.cli.host.mcp.permission.set.tiles.unavailable = { $command_solstone_journal_mcp_permission_set }: as permissões de tiles não foram compiladas neste build

journal.cli.host.mcp.permission.show.help = usage: { $syntax }{ $line_break }{ $line_break }exibir as permissões, de todas as conexões ou de uma.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }uma conexão com token Bearer, pelo rótulo dela{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }uma conexão { $term }, pelo id de cliente dela{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }com { $flag }, qual concessão, quando um id de cliente tem várias{ $line_break }

journal.cli.host.mcp.permission.tiles.off = Tiles: desativados

journal.cli.host.mcp.permission.tiles.on = Tiles: ativados (ler e sugerir)

journal.cli.host.mcp.permission.tiles.unreadable = Tiles: ilegíveis (tratados como desativados)

journal.cli.host.mcp.probe.help = usage: { $syntax }{ $line_break }{ $spaces_34 }{ $flag } { $argument } { $flag_6 } { $term }{ $line_break }{ $line_break }Fazer uma leitura { $term_8 } como uma conexão, sem abrir uma porta.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_8 }uma conexão com token Bearer, pelo rótulo dela{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_4 }uma conexão { $term_16 }, pelo id de cliente dela{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_2 }com { $flag_18 }, qual concessão, quando um id de cliente tem várias{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_10 }a ferramenta a chamar{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_5 }os argumentos da ferramenta, como um objeto { $term }{ $line_break }

journal.cli.host.mcp.service.help = usage: { $syntax }{ $line_break }{ $line_break }Executar o endpoint { $term }.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }

journal.cli.host.mcp.service.mcp.service.failed = o serviço mcp falhou: { $class }

journal.cli.host.mcp.service.service.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_service } não foi compilado neste build

journal.cli.host.mcp.status.capability.compiled.in.true = capacidade compilada neste build: true

journal.cli.host.mcp.status.capability.disabled = capacidade: desativada

journal.cli.host.mcp.status.capability.enabled = capacidade: ativada

journal.cli.host.mcp.status.capability.error = capacidade: erro

journal.cli.host.mcp.status.help = usage: { $syntax }{ $line_break }{ $line_break }Exibir o estado do endpoint { $term }.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }

journal.cli.host.mcp.status.lan.disabled = conexão pela rede local: desativada na porta { $port }

journal.cli.host.mcp.status.lan.enabled = conexão pela rede local: ativada na porta { $port }

journal.cli.host.mcp.status.local.disabled = conexão local: não ativada em { $resource }

journal.cli.host.mcp.status.local.enabled = conexão local: ativada em { $resource }

journal.cli.host.mcp.status.mcp.capability.config.status.only.this.does.not.report.service = somente o estado de capacidade/configuração do { $literal_mcp }; isto não informa se o serviço está em execução.

journal.cli.host.mcp.status.status.could.not.read.bearer.token.ledger = { $command_solstone_journal_mcp_status }: não foi possível ler o registro de tokens Bearer: { $error }

journal.cli.host.mcp.status.status.could.not.read.mcp.capability.configuration = { $command_solstone_journal_mcp_status }: não foi possível ler a configuração da capacidade { $literal_mcp }: { $error }

journal.cli.host.mcp.status.status.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_status } não foi compilado neste build

journal.cli.host.mcp.status.status.mcp.capability.configuration.is.invalid = { $command_solstone_journal_mcp_status }: a configuração da capacidade { $literal_mcp } é inválida: { $error }

journal.cli.host.mcp.status.token.count = número de tokens: { $count }

journal.cli.host.mcp.status.token.unavailable = número de tokens: indisponível

journal.cli.host.mcp.token.create.help = usage: { $syntax }{ $line_break }{ $line_break }Criar um token Bearer para uma conexão. O token é exibido uma vez.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }um nome para a conexão à qual o token se destina{ $line_break }

journal.cli.host.mcp.token.created.bearer.token.for.label = Token Bearer criado para o rótulo { $label }.

journal.cli.host.mcp.token.grant.before.the.agent.connects.an.agent.that.connected.first = Permita o acesso antes de o agente se conectar. Um agente que se conectou antes continua com a lista antiga de ferramentas até se reconectar.

journal.cli.host.mcp.token.help = usage: { $syntax }{ $line_break }{ $line_break }Gerenciar os tokens Bearer do { $term }.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }{ $line_break }subcomandos:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_6 }Criar um token Bearer para uma conexão{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_8 }Listar os tokens{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_6 }Revogar um token{ $line_break }

journal.cli.host.mcp.token.list.help = usage: { $syntax }{ $line_break }{ $line_break }Listar o rótulo de cada token e quando ele foi criado.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }

journal.cli.host.mcp.token.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }Revogar o token Bearer de um rótulo.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }o rótulo do token a revogar{ $line_break }

journal.cli.host.mcp.token.revoked.bearer.token.for.label = Token Bearer do rótulo { $label } revogado.

journal.cli.host.mcp.token.save.this.token.now.it.will.not.be.shown.again = Guarde este token agora. Ele não será exibido de novo e não pode ser recuperado:

journal.cli.host.mcp.token.token.management.is.not.compiled.into.this.build = o gerenciamento de { $command_solstone_journal_mcp_token } não foi compilado neste build

journal.cli.host.mcp.token.until.you.grant.it.read.access.an.agent.using.this = até que você defina permissões para ele, um agente que use este token vê somente { $literal_save_memory } e { $literal_recall_memory }. para aplicar a predefinição do dia a dia às leituras do diário, mais a leitura e a sugestão de tiles quando disponíveis (adicione { $literal_facet } NAME para limitar as leituras do diário a essa faceta; os tiles continuam abrangendo o diário inteiro):

journal.cli.host.mcp.usage = usage: { $syntax }{ $line_break }

journal.cli.host.mcp.usage.v2 = usage: { $syntax }{ $line_break }

journal.cli.host.navigate.error.is.no.longer.supported.put.facet.selection.in.the.destination.url.for = { $command }: erro: { $option } não é mais aceito. Coloque a seleção de faceta na { $term } de destino; por exemplo, { $path }

journal.cli.host.navigate.help = usage: { $syntax }{ $line_break }{ $line_break }Levar o navegador a um caminho.{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_18 }Caminho da { $term } de destino.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }exibir esta mensagem de ajuda e sair{ $line_break }

journal.cli.host.navigate.print.navigation.navigate.path = Navegar: { $path }

journal.cli.host.navigate.run.navigate.callosum.socket.unavailable.path = solstone journal navigate: erro: socket do { $literal_1 } indisponível: { $path }

journal.cli.host.navigate.run.navigate.failed.encode.callosum.request = solstone journal navigate: erro: falha ao codificar a solicitação do { $literal_1 }: { $error }

journal.cli.host.navigate.usage = usage: { $syntax }{ $line_break }

journal.cli.host.open.help = usage: { $syntax }{ $line_break }{ $line_break }abrir seu diário no navegador com um link de uso único.{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_10 }página a abrir (padrão: /){ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_3 }exibir o link de uso único em vez de abrir um navegador{ $line_break }

journal.cli.host.open.mint.could.not.make.link = seu diário não conseguiu criar um link: { $error }

journal.cli.host.open.mint.could.not.make.link.try = seu diário não conseguiu criar um link. tente novamente.

journal.cli.host.open.mint.response.from.could.not.be = não foi possível ler a resposta do seu diário. tente novamente.

journal.cli.host.open.run.browser.could.not.be.opened = não foi possível abrir um navegador aqui. execute este comando novamente com { $literal_1 } e abra em até um minuto o link que ele exibir.

journal.cli.host.open.run.open.it.from.another.computer = para abri-lo de outro computador, primeiro encaminhe as portas do diário por { $literal_1 } e mantenha esse terminal aberto:

journal.cli.host.open.run.open.url.path = abra seu diário: { $url }{ $path }

journal.cli.host.open.socket.linux.down.isn.t.running.for.this = seu diário não está em execução para esta conta neste computador, então não há nada para abrir. inicie-o com { $literal_1 }.

journal.cli.host.open.socket.linux.old.running.older.than.this.command = seu diário em execução é mais antigo que este comando. reinicie-o com { $literal_1 }, depois { $literal_2 }, e tente novamente.

journal.cli.host.open.socket.mac.down.isn.t.running.for.this = seu diário não está em execução para esta conta neste computador, então não há nada para abrir. abra o app do diário para iniciá-lo.

journal.cli.host.open.socket.mac.old.running.older.than.this.command = seu diário em execução é mais antigo que este comando. encerre o app do diário, abra-o de novo e tente novamente.

journal.cli.host.open.socket.windows.down.isn.t.running.for.this = seu diário não está em execução para esta conta neste computador, então não há nada para abrir. inicie-o pelo app do diário e tente novamente.

journal.cli.host.open.socket.windows.old.running.older.than.this.command = seu diário em execução é mais antigo que este comando. reinicie-o pelo app do diário e tente novamente.

journal.cli.host.open.usage = usage: { $syntax }{ $line_break }

journal.cli.host.parser.convey.argument.journal.expected.one.argument = { $command }: erro: argumento { $flag }: era esperado um argumento

journal.cli.host.parser.convey.argument.port.expected.one.argument = { $command }: erro: argumento { $flag }: era esperado um argumento

journal.cli.host.parser.convey.argument.port.invalid.int.value = { $command }: erro: argumento { $flag }: valor inteiro inválido

journal.cli.host.parser.convey.argument.port.invalid.int.value.value = { $command }: erro: argumento { $flag }: valor inteiro inválido: '{ $value }'

journal.cli.host.parser.convey.argument.port.must.be.between.n1.and.n65535 = { $command }: erro: argumento { $flag }: precisa estar entre 1 e 65535

journal.cli.host.parser.convey.the.following.arguments.are.required.port = { $command }: erro: os seguintes argumentos são obrigatórios: { $flag }

journal.cli.host.parser.convey.unrecognized.arguments.arguments = { $command }: erro: argumentos não reconhecidos: { $arguments }

journal.cli.host.parser.cortex.unrecognized.arguments.arguments = { $command }: erro: argumentos não reconhecidos: { $arguments }

journal.cli.host.parser.direct.port.value.argument.direct.port.invalid.int.value.value = { $command }: erro: argumento { $flag }: valor inteiro inválido: '{ $value }'

journal.cli.host.parser.direct.port.value.argument.direct.port.must.be.between.n1.and.n65535 = { $command }: erro: argumento { $flag }: precisa estar entre 1 e 65535

journal.cli.host.parser.grab.argument.out.expected.one.argument = { $command }: erro: argumento { $flag }: era esperado um argumento

journal.cli.host.parser.grab.path.tokens.must.be.valid.unicode = { $command }: erro: os tokens de caminho precisam ser Unicode válido

journal.cli.host.parser.grab.unrecognized.arguments.arguments = { $command }: erro: argumentos não reconhecidos: { $arguments }

journal.cli.host.parser.mcp.activity.expected.argument.after.name = { $command }: erro: era esperado um argumento depois de { $name }

journal.cli.host.parser.mcp.activity.limit.must.be.between.n1.and.n1000 = { $command }: erro: { $flag } precisa estar entre 1 e 1000

journal.cli.host.parser.mcp.activity.must.be.nonempty.name = { $command }: erro: { $name } não pode estar vazio

journal.cli.host.parser.mcp.activity.unknown.option.accepted.token.oauth.created.tool.outcome.day.from.day.to.limit.json.other = { $command }: erro: opção desconhecida { $other }; aceitas: { $flag }, { $flag_2 }, { $flag_3 }, { $flag_4 }, { $flag_5 }, { $flag_6 }, { $flag_7 }, { $flag_8 }, { $flag_9 }

journal.cli.host.parser.mcp.connect.unexpected.arg = { $command }: erro: argumento não reconhecido para { $subcommand }: { $value }

journal.cli.host.parser.mcp.invalid.mcp.command.value = { $command }: erro: comando { $term } inválido: { $value }

journal.cli.host.parser.mcp.oauth.client.id.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: erro: client-id precisa ser { $term } válido e não pode estar vazio

journal.cli.host.parser.mcp.oauth.client.id.expected.exactly.one.client.id.client.id.argument = { $command }: erro: era esperado exatamente um argumento { $flag } { $argument }

journal.cli.host.parser.mcp.oauth.client.id.the.following.arguments.are.required.client.id.client.id = { $command }: erro: os seguintes argumentos são obrigatórios: { $flag } { $argument }

journal.cli.host.parser.mcp.oauth.invalid.mcp.oauth.command.value = { $command }: erro: comando oauth de { $term } inválido: { $value }

journal.cli.host.parser.mcp.oauth.the.following.arguments.are.required.list.revoke = { $command }: erro: os seguintes argumentos são obrigatórios: { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.expected.optional.door.local.lan.solstone.me.hostname.argument = { $command }: erro: era esperado o argumento opcional { $syntax }

journal.cli.host.parser.mcp.pairing.invalid.mcp.pairing.command.value = { $command }: erro: comando pairing de { $term } inválido: { $value }

journal.cli.host.parser.mcp.pairing.the.following.arguments.are.required.generate.revoke = { $command }: erro: os seguintes argumentos são obrigatórios: { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.unknown.door.choose.one.of.local.lan.solstone.me.hostname = { $command }: erro: modo de conexão desconhecido, escolha um entre { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }

journal.cli.host.parser.mcp.permission.invalid.mcp.permission.command.value = { $command }: erro: comando permission de { $term } inválido: { $value }

journal.cli.host.parser.mcp.permission.set.at.least.one.category.is.required = { $command }: erro: é obrigatório informar pelo menos um { $flag }

journal.cli.host.parser.mcp.permission.set.category.must.be.nonempty = { $command }: erro: a categoria não pode estar vazia

journal.cli.host.parser.mcp.permission.set.category.must.be.valid.utf.n8.and.nonempty = { $command }: erro: a categoria precisa ser { $term } válido e não pode estar vazia

journal.cli.host.parser.mcp.permission.set.choice.required = { $command }: erro: informe { $flag_preset }, pelo menos um { $flag_category } ou { $flag_tiles }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.category = { $command }: erro: era esperado um argumento depois de { $flag }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.facet = { $command }: erro: era esperado um argumento depois de { $flag }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.places.precision = { $command }: erro: era esperado um argumento depois de { $flag }

journal.cli.host.parser.mcp.permission.set.expected.argument.after.preset = { $command }: erro: era esperado um argumento depois de { $flag }

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.nonempty = { $command }: erro: o nome da faceta não pode estar vazio

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.valid.utf.n8.and.nonempty = { $command }: erro: o nome da faceta precisa ser { $term } válido e não pode estar vazio

journal.cli.host.parser.mcp.permission.set.notiles.alone = { $command }: erro: { $flag_no_tiles } exige { $flag_preset } ou pelo menos um { $flag_category }; use { $sub_clear } para remover todas as permissões

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.nonempty = { $command }: erro: a precisão dos lugares não pode estar vazia

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.valid.utf.n8.and.nonempty = { $command }: erro: a precisão dos lugares precisa ser { $term } válido e não pode estar vazia

journal.cli.host.parser.mcp.permission.set.places.precision.repeated = { $command }: erro: { $flag } só pode ser informado uma vez

journal.cli.host.parser.mcp.permission.set.preset.nonempty = { $command }: erro: a predefinição precisa ser { $term } válido e não pode estar vazia

journal.cli.host.parser.mcp.permission.set.preset.repeated = { $command }: erro: { $flag } só pode ser informado uma vez

journal.cli.host.parser.mcp.permission.set.tiles.conflict = { $command }: erro: não é possível combinar { $flag_tiles } e { $flag_no_tiles }

journal.cli.host.parser.mcp.permission.the.following.arguments.are.required.show.set.clear = { $command }: erro: os seguintes argumentos são obrigatórios: { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.mcp.probe.arguments.is.required = { $command }: erro: { $flag } é obrigatório

journal.cli.host.parser.mcp.probe.expected.argument.after.arguments = { $command }: erro: era esperado um argumento depois de { $flag }

journal.cli.host.parser.mcp.probe.expected.argument.after.tool = { $command }: erro: era esperado um argumento depois de { $flag }

journal.cli.host.parser.mcp.probe.tool.is.required = { $command }: erro: { $flag } é obrigatório

journal.cli.host.parser.mcp.required.v2 = { $command }: erro: os seguintes argumentos são obrigatórios: { $literal_0 }, { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.host.parser.mcp.target.created.cannot.be.used.with.token = { $command }: erro: { $flag } não pode ser usado com { $flag_2 }

journal.cli.host.parser.mcp.target.created.timestamp.must.be.nonempty = { $command }: erro: a data e hora de criação não pode estar vazia

journal.cli.host.parser.mcp.target.created.timestamp.must.be.valid.utf.n8.and.nonempty = { $command }: erro: a data e hora de criação precisa ser { $term } válido e não pode estar vazia

journal.cli.host.parser.mcp.target.expected.argument.after.created = { $command }: erro: era esperado um argumento depois de { $flag }

journal.cli.host.parser.mcp.target.expected.argument.after.oauth = { $command }: erro: era esperado um argumento depois de { $flag }

journal.cli.host.parser.mcp.target.expected.argument.after.token = { $command }: erro: era esperado um argumento depois de { $flag }

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.nonempty = { $command }: erro: o client-id do oauth não pode estar vazio

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: erro: o client-id do oauth precisa ser { $term } válido e não pode estar vazio

journal.cli.host.parser.mcp.target.one.of.token.or.oauth.is.required = { $command }: erro: é obrigatório informar { $flag } ou { $flag_2 }

journal.cli.host.parser.mcp.target.specify.either.token.or.oauth.not.both = { $command }: erro: informe { $flag } ou { $flag_2 }, não os dois

journal.cli.host.parser.mcp.target.token.label.must.be.nonempty = { $command }: erro: o rótulo do token não pode estar vazio

journal.cli.host.parser.mcp.target.token.label.must.be.valid.utf.n8.and.nonempty = { $command }: erro: o rótulo do token precisa ser { $term } válido e não pode estar vazio

journal.cli.host.parser.mcp.target.unexpected.argument.option = { $command }: erro: argumento inesperado: { $option }

journal.cli.host.parser.mcp.the.following.arguments.are.required.service.local.door.status.token.pairing.oauth.permission.activity.probe = { $command }: erro: os seguintes argumentos são obrigatórios: { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.host.parser.mcp.token.invalid.mcp.token.command.value = { $command }: erro: comando token de { $term } inválido: { $value }

journal.cli.host.parser.mcp.token.label.expected.exactly.one.label.label.argument = { $command }: erro: era esperado exatamente um argumento { $flag } { $argument }

journal.cli.host.parser.mcp.token.label.label.must.be.valid.utf.n8.and.nonempty = { $command }: erro: o rótulo precisa ser { $term } válido e não pode estar vazio

journal.cli.host.parser.mcp.token.label.the.following.arguments.are.required.label.label = { $command }: erro: os seguintes argumentos são obrigatórios: { $flag } { $argument }

journal.cli.host.parser.mcp.token.the.following.arguments.are.required.create.list.revoke = { $command }: erro: os seguintes argumentos são obrigatórios: { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.schedule.unrecognized.arguments.arguments = { $command }: erro: argumentos não reconhecidos: { $arguments }

journal.cli.host.parser.spl.invalid.choice.choose.from.service.value = { $command }: erro: escolha inválida: { $value } (escolha entre { $literal })

journal.cli.host.parser.spl.the.following.arguments.are.required.service = { $command }: erro: os seguintes argumentos são obrigatórios: { $literal }

journal.cli.host.parser.spl.unrecognized.arguments.arguments = { $command }: erro: argumentos não reconhecidos: { $arguments }

journal.cli.host.parser.supervisor.argument.direct.port.cannot.be.repeated = { $command }: erro: argumento { $flag }: não pode ser repetido

journal.cli.host.parser.supervisor.argument.direct.port.expected.one.argument = { $command }: erro: argumento { $flag }: era esperado um argumento

journal.cli.host.parser.supervisor.argument.direct.port.invalid.int.value = { $command }: erro: argumento { $flag }: valor inteiro inválido

journal.cli.host.parser.validate.day.day.must.be.eight.digits.yyyymmdd.got.value = { $command }: erro: o dia precisa ter oito dígitos ({ $argument }); valor recebido: { $value }

journal.cli.host.process.admission = falha na admissão do processo do diário: { $error }

journal.cli.host.read.error.error.solstone.observe.utils.error.reading = { $literal_error_solstone_observe_utils }:Erro ao ler { $path }: { $error }

journal.cli.host.render.oauth.store.error.no.active.pairing.code = { $command_solstone_journal_mcp } { $command } { $operation }: não há código de pareamento ativo

journal.cli.host.render.oauth.store.error.no.such.oauth.client = { $command_solstone_journal_mcp } { $command } { $operation }: esse cliente { $literal_oauth } não existe

journal.cli.host.render.supervisor.host.outcome.supervisor.failed.to.boot = o supervisor não conseguiu iniciar: { $reason }

journal.cli.host.render.supervisor.host.outcome.supervisor.lifecycle.shutdown.failed.cause.readiness.self.heartbeat.identity = falha no encerramento do ciclo de vida do supervisor: cause={ $cause }, readiness={ $readiness }, self_heartbeat={ $self_heartbeat }, identity={ $identity }

journal.cli.host.render.token.store.error.token = { $command_solstone_journal_mcp_token } { $operation }: { $error }

journal.cli.host.render.token.store.error.token.a.bearer.token.already.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: já existe um token Bearer para o rótulo { $label }

journal.cli.host.render.token.store.error.token.invalid.label = { $command_solstone_journal_mcp_token } { $operation }: rótulo inválido: { $error }

journal.cli.host.render.token.store.error.token.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: não existe token Bearer para o rótulo { $label }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.oauth.store = { $command_solstone_journal_mcp }: falha ao consultar o armazenamento oauth: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.token.store = { $command_solstone_journal_mcp }: falha ao consultar o armazenamento de tokens: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.multiple.oauth.grants.matched.client.id.specify = { $command_solstone_journal_mcp }: várias concessões { $literal_oauth } correspondem ao { $literal_client_id } { $client_id }; informe { $literal_created } { $timestamp_arg }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp }: não existe token Bearer para o rótulo { $label }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.oauth.grant.found.matching.client.id = { $command_solstone_journal_mcp }: nenhuma concessão { $literal_oauth } encontrada para o { $literal_client_id } { $client_id }

journal.cli.host.schedule.help = usage: { $syntax }{ $line_break }{ $line_break }Exibir as tarefas programadas{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }Ativar saída detalhada{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }Ativar registros de depuração{ $line_break }

journal.cli.host.schedule.usage = usage: { $syntax }{ $line_break }

journal.cli.host.sense.help = usage: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }{ $line_break }Processador unificado dos arquivos recebidos{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_13 }Processar os arquivos de um dia específico (formato { $argument }) em vez de aguardar novos arquivos{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_2 }Máximo de tarefas simultâneas de descrição da tela ao usar { $flag } (padrão: 1).{ $line_break }{ $spaces_2 }{ $flag_14 } { $choices }{ $line_break }{ $spaces_24 }Excluir as saídas existentes de tela ou áudio e processar de novo (exige { $flag }){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_5 }Filtrar por um segmento específico (formato { $argument_19 }, exige { $flag }){ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_7 }Filtrar por um fluxo específico (exige { $flag }){ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_13 }Mostrar o que seria processado (ou excluído com { $flag_14 }), sem fazer alterações{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_9 }Ativar saída detalhada{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_11 }Ativar registros de depuração{ $line_break }

journal.cli.host.sense.sense.batch.failed = o lote do sense falhou: { $error }

journal.cli.host.sense.sense.parent.loss.admission.failed = falha na admissão do sense após a perda do processo pai: { $error }

journal.cli.host.sense.service.sense.service.failed = o serviço sense falhou: { $class }

journal.cli.host.sense.usage = usage: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }

journal.cli.host.service.argument.port = erro: argumento inesperado '{ $text }'; informe a porta como { $flag } { $port }

journal.cli.host.service.argument.range = erro: argumento inesperado '{ $text }'; informe uma porta entre 1 e 65535 como { $flag } { $argument }

journal.cli.host.service.argument.unexpected = erro: argumento inesperado '{ $text }'; informe a porta como { $flag } { $argument }

journal.cli.host.service.conflicting.absent.systemd.state = estado de ausência contraditório do { $systemd }

journal.cli.host.service.could.not.clear.the.service.s.ready.state = não foi possível limpar o estado de prontidão do serviço: { $error }

journal.cli.host.service.could.not.find.the.solstone.installation.from = não foi possível encontrar a instalação do { $solstone } a partir de { $path }

journal.cli.host.service.could.not.resolve.journal = não foi possível resolver o diário

journal.cli.host.service.could.not.resolve.the.solstone.executable = não foi possível resolver o executável do { $solstone }: { $error }

journal.cli.host.service.could.not.verify.the.saved.installation = não foi possível verificar a instalação salva: { $error }

journal.cli.host.service.could.not.verify.the.solstone.installation = não foi possível verificar a instalação do { $solstone }: { $error }

journal.cli.host.service.could.not.verify.the.solstone.setup.storage = não foi possível verificar o armazenamento de configuração do { $solstone }: { $error }

journal.cli.host.service.couldn.t.confirm.that.the.service.uses.this.journal = não foi possível confirmar que o serviço usa este diário. execute '{ $setup }' para atualizar o local que ele tem salvo.

journal.cli.host.service.create.service.directory = criar o diretório do serviço: { $source }

journal.cli.host.service.create.service.health.directory = criar o diretório de estado do serviço: { $source }

journal.cli.host.service.duplicate.systemd.property = propriedade do { $systemd } duplicada: { $key }

journal.cli.host.service.entry.is.not.a.regular.file = a entrada não é um arquivo comum

journal.cli.host.service.error.details = erro: { $detail }

journal.cli.host.service.executable.parent = o executável do serviço não tem diretório pai

journal.cli.host.service.file.absent = { $operation ->
        [change-journal-folder] alteração da pasta do diário pelo serviço recusada em { $path }: ausente
        [install] instalação do serviço recusada em { $path }: ausente
        [operate] operação do serviço recusada em { $path }: ausente
        [restart] reinício do serviço recusado em { $path }: ausente
        [route-repair] reparo de rota do serviço recusado em { $path }: ausente
        [status] consulta de estado do serviço recusada em { $path }: ausente
        [stop] parada do serviço recusada em { $path }: ausente
       *[uninstall] desinstalação do serviço recusada em { $path }: ausente
    }

journal.cli.host.service.file.foreign = { $operation ->
        [change-journal-folder] alteração da pasta do diário pelo serviço recusada em { $path }: não reconhecido como um arquivo de serviço criado pelo diário
        [install] instalação do serviço recusada em { $path }: não reconhecido como um arquivo de serviço criado pelo diário
        [operate] operação do serviço recusada em { $path }: não reconhecido como um arquivo de serviço criado pelo diário
        [restart] reinício do serviço recusado em { $path }: não reconhecido como um arquivo de serviço criado pelo diário
        [route-repair] reparo de rota do serviço recusado em { $path }: não reconhecido como um arquivo de serviço criado pelo diário
        [status] consulta de estado do serviço recusada em { $path }: não reconhecido como um arquivo de serviço criado pelo diário
        [stop] parada do serviço recusada em { $path }: não reconhecido como um arquivo de serviço criado pelo diário
       *[uninstall] desinstalação do serviço recusada em { $path }: não reconhecido como um arquivo de serviço criado pelo diário
    }

journal.cli.host.service.file.managed = { $operation ->
        [change-journal-folder] alteração da pasta do diário pelo serviço recusada em { $path }: gerenciado
        [install] instalação do serviço recusada em { $path }: gerenciado
        [operate] operação do serviço recusada em { $path }: gerenciado
        [restart] reinício do serviço recusado em { $path }: gerenciado
        [route-repair] reparo de rota do serviço recusado em { $path }: gerenciado
        [status] consulta de estado do serviço recusada em { $path }: gerenciado
        [stop] parada do serviço recusada em { $path }: gerenciado
       *[uninstall] desinstalação do serviço recusada em { $path }: gerenciado
    }

journal.cli.host.service.file.unknown = { $operation ->
        [change-journal-folder] alteração da pasta do diário pelo serviço recusada em { $path }: não foi possível verificar o arquivo de serviço: { $cause }
        [install] instalação do serviço recusada em { $path }: não foi possível verificar o arquivo de serviço: { $cause }
        [operate] operação do serviço recusada em { $path }: não foi possível verificar o arquivo de serviço: { $cause }
        [restart] reinício do serviço recusado em { $path }: não foi possível verificar o arquivo de serviço: { $cause }
        [route-repair] reparo de rota do serviço recusado em { $path }: não foi possível verificar o arquivo de serviço: { $cause }
        [status] consulta de estado do serviço recusada em { $path }: não foi possível verificar o arquivo de serviço: { $cause }
        [stop] parada do serviço recusada em { $path }: não foi possível verificar o arquivo de serviço: { $cause }
       *[uninstall] desinstalação do serviço recusada em { $path }: não foi possível verificar o arquivo de serviço: { $cause }
    }

journal.cli.host.service.incomplete.systemd.property.set = conjunto de propriedades do { $systemd } incompleto

journal.cli.host.service.inspect.launchd.directory = examinar o diretório do { $launchd }: { $error }

journal.cli.host.service.inspect.service.directory = examinar o diretório do serviço: { $error }

journal.cli.host.service.inspect.service.health.directory = examinar o diretório de estado do serviço: { $error }

journal.cli.host.service.inspect.service.journal.root = examinar a raiz do diário do serviço: { $error }

journal.cli.host.service.inspect.stale.launchd.unit = examinar a unidade desatualizada do { $launchd }: { $error }

journal.cli.host.service.installation.changed.while.waiting.for.the.new.journal.folder = a instalação mudou enquanto aguardava a nova pasta do diário

journal.cli.host.service.launchd.accepted.the.unload.request.but.the.service.is = o { $launchd } aceitou a solicitação de descarregamento, mas o serviço continua presente

journal.cli.host.service.launchd.directory.is.not.a.real.directory = o diretório do { $launchd } não é um diretório real

journal.cli.host.service.launchd.observation.was.not.utf = a observação do { $launchd } não estava em UTF-8

journal.cli.host.service.launchd.omitted.or.malformed.arguments = o { $launchd } omitiu os argumentos ou os enviou malformados

journal.cli.host.service.launchd.omitted.the.runtime.state = o { $launchd } omitiu o estado de execução

journal.cli.host.service.malformed.systemd.property = propriedade do { $systemd } malformada

journal.cli.host.service.manager.disable.service = falha ao desativar o serviço: { $result }

journal.cli.host.service.manager.disable.stale.service = falha ao desativar o serviço desatualizado: { $result }

journal.cli.host.service.manager.enable.service = falha ao ativar o serviço: { $result }

journal.cli.host.service.manager.load.installed.service = falha ao carregar o serviço instalado: { $result }

journal.cli.host.service.manager.load.service = falha ao carregar o serviço: { $result }

journal.cli.host.service.manager.load.service.after.changing.journal.folder = falha ao carregar o serviço após a alteração da pasta do diário: { $result }

journal.cli.host.service.manager.reload.service.after.changing.journal.folder = falha ao recarregar o serviço após a alteração da pasta do diário: { $result }

journal.cli.host.service.manager.reload.systemd = falha ao recarregar o systemd: { $result }

journal.cli.host.service.manager.reload.systemd.for.route.repair = falha ao recarregar o systemd para o reparo de rota: { $result }

journal.cli.host.service.manager.request.launchd.unload = falha ao pedir o descarregamento ao launchd: { $result }

journal.cli.host.service.manager.restart.service = falha ao reiniciar o serviço: { $result }

journal.cli.host.service.manager.restart.service.for.route.repair = falha ao reiniciar o serviço para o reparo de rota: { $result }

journal.cli.host.service.manager.start.after.changing.journal.folder = falha ao iniciar após a alteração da pasta do diário: { $result }

journal.cli.host.service.manager.start.service = falha ao iniciar o serviço: { $result }

journal.cli.host.service.manager.stop.service = falha ao parar o serviço: { $result }

journal.cli.host.service.manager.stop.service.before.changing.journal.folder = falha ao parar o serviço antes da alteração da pasta do diário: { $result }

journal.cli.host.service.manager.stop.service.before.restart = falha ao parar o serviço antes de reiniciar: { $result }

journal.cli.host.service.manager.stop.stale.service = falha ao parar o serviço desatualizado: { $result }

journal.cli.host.service.manager.unload.stale.launchd.service = falha ao descarregar o serviço desatualizado do launchd: { $result }

journal.cli.host.service.manager.unload.stale.service = falha ao descarregar o serviço desatualizado: { $result }

journal.cli.host.service.metadata = metadados: { $error }

journal.cli.host.service.open.your.journal = abra seu diário: { $url }

journal.cli.host.service.open.your.journal.solstone.journal.open = abra seu diário: { $open }

journal.cli.host.service.parse.stale.launchd.unit = interpretar a unidade desatualizada do { $launchd }: { $error }

journal.cli.host.service.port.invalid = erro: porta inválida '{ $value }'

journal.cli.host.service.preserved.service.unit = unidade de serviço preservada: { $path }

journal.cli.host.service.read = ler: { $error }

journal.cli.host.service.ready.timeout = o serviço não ficou pronto em 120 segundos

journal.cli.host.service.recheck.stale.launchd.unit = verificar de novo a unidade desatualizada do { $launchd }: { $error }

journal.cli.host.service.registration.a.different.unit.answers.to.this.name = { $operation ->
        [change-journal-folder] alteração da pasta do diário pelo serviço recusada: outra unidade responde por este nome. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a alteração da pasta do diário -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [clean-stale-launchd-service] limpeza do serviço desatualizado do launchd recusada: outra unidade responde por este nome. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a limpeza do serviço desatualizado do launchd -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [install] instalação do serviço recusada: outra unidade responde por este nome. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a instalação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [operate] operação do serviço recusada: outra unidade responde por este nome. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a operação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [start-after-changing-journal-folder] início do serviço após a alteração da pasta do diário recusado: outra unidade responde por este nome. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria o início após a alteração da pasta do diário -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [status] consulta de estado do serviço recusada: outra unidade responde por este nome. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a consulta de estado -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [stop] parada do serviço recusada: outra unidade responde por este nome. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a parada -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [uninstall] desinstalação do serviço recusada: outra unidade responde por este nome. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a desinstalação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [up] subida do serviço (up) recusada: outra unidade responde por este nome. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria o up -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [verify-service-stop] verificação da parada do serviço recusada: outra unidade responde por este nome. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a verificação da parada do serviço -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
       *[verify-unload] verificação do descarregamento do serviço recusada: outra unidade responde por este nome. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a verificação do descarregamento -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
    }

journal.cli.host.service.registration.the.launch.agent.is.not.the.one.journal.manages = { $operation ->
        [change-journal-folder] alteração da pasta do diário pelo serviço recusada: o launch agent não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a alteração da pasta do diário -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [clean-stale-launchd-service] limpeza do serviço desatualizado do launchd recusada: o launch agent não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a limpeza do serviço desatualizado do launchd -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [install] instalação do serviço recusada: o launch agent não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a instalação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [operate] operação do serviço recusada: o launch agent não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a operação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [start-after-changing-journal-folder] início do serviço após a alteração da pasta do diário recusado: o launch agent não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria o início após a alteração da pasta do diário -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [status] consulta de estado do serviço recusada: o launch agent não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a consulta de estado -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [stop] parada do serviço recusada: o launch agent não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a parada -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [uninstall] desinstalação do serviço recusada: o launch agent não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a desinstalação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [up] subida do serviço (up) recusada: o launch agent não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria o up -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [verify-service-stop] verificação da parada do serviço recusada: o launch agent não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a verificação da parada do serviço -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
       *[verify-unload] verificação do descarregamento do serviço recusada: o launch agent não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a verificação do descarregamento -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
    }

journal.cli.host.service.registration.the.launch.agent.s.program.is.not.a.journal = { $operation ->
        [change-journal-folder] alteração da pasta do diário pelo serviço recusada: o programa do launch agent não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a alteração da pasta do diário -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [clean-stale-launchd-service] limpeza do serviço desatualizado do launchd recusada: o programa do launch agent não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a limpeza do serviço desatualizado do launchd -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [install] instalação do serviço recusada: o programa do launch agent não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a instalação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [operate] operação do serviço recusada: o programa do launch agent não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a operação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [start-after-changing-journal-folder] início do serviço após a alteração da pasta do diário recusado: o programa do launch agent não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria o início após a alteração da pasta do diário -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [status] consulta de estado do serviço recusada: o programa do launch agent não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a consulta de estado -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [stop] parada do serviço recusada: o programa do launch agent não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a parada -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [uninstall] desinstalação do serviço recusada: o programa do launch agent não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a desinstalação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [up] subida do serviço (up) recusada: o programa do launch agent não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria o up -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [verify-service-stop] verificação da parada do serviço recusada: o programa do launch agent não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a verificação da parada do serviço -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
       *[verify-unload] verificação do descarregamento do serviço recusada: o programa do launch agent não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a verificação do descarregamento -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
    }

journal.cli.host.service.registration.the.unit.carries.a.drop.in.journal.did.not = { $operation ->
        [change-journal-folder] alteração da pasta do diário pelo serviço recusada: a unidade tem um drop-in que o diário não gravou. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a alteração da pasta do diário -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [clean-stale-launchd-service] limpeza do serviço desatualizado do launchd recusada: a unidade tem um drop-in que o diário não gravou. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a limpeza do serviço desatualizado do launchd -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [install] instalação do serviço recusada: a unidade tem um drop-in que o diário não gravou. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a instalação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [operate] operação do serviço recusada: a unidade tem um drop-in que o diário não gravou. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a operação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [start-after-changing-journal-folder] início do serviço após a alteração da pasta do diário recusado: a unidade tem um drop-in que o diário não gravou. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria o início após a alteração da pasta do diário -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [status] consulta de estado do serviço recusada: a unidade tem um drop-in que o diário não gravou. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a consulta de estado -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [stop] parada do serviço recusada: a unidade tem um drop-in que o diário não gravou. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a parada -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [uninstall] desinstalação do serviço recusada: a unidade tem um drop-in que o diário não gravou. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a desinstalação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [up] subida do serviço (up) recusada: a unidade tem um drop-in que o diário não gravou. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria o up -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [verify-service-stop] verificação da parada do serviço recusada: a unidade tem um drop-in que o diário não gravou. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a verificação da parada do serviço -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
       *[verify-unload] verificação do descarregamento do serviço recusada: a unidade tem um drop-in que o diário não gravou. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a verificação do descarregamento -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
    }

journal.cli.host.service.registration.the.unit.file.is.not.the.one.journal.manages = { $operation ->
        [change-journal-folder] alteração da pasta do diário pelo serviço recusada: o arquivo de unidade não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a alteração da pasta do diário -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [clean-stale-launchd-service] limpeza do serviço desatualizado do launchd recusada: o arquivo de unidade não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a limpeza do serviço desatualizado do launchd -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [install] instalação do serviço recusada: o arquivo de unidade não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a instalação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [operate] operação do serviço recusada: o arquivo de unidade não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a operação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [start-after-changing-journal-folder] início do serviço após a alteração da pasta do diário recusado: o arquivo de unidade não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria o início após a alteração da pasta do diário -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [status] consulta de estado do serviço recusada: o arquivo de unidade não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a consulta de estado -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [stop] parada do serviço recusada: o arquivo de unidade não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a parada -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [uninstall] desinstalação do serviço recusada: o arquivo de unidade não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a desinstalação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [up] subida do serviço (up) recusada: o arquivo de unidade não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria o up -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [verify-service-stop] verificação da parada do serviço recusada: o arquivo de unidade não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a verificação da parada do serviço -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
       *[verify-unload] verificação do descarregamento do serviço recusada: o arquivo de unidade não é o que o diário gerencia. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a verificação do descarregamento -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
    }

journal.cli.host.service.registration.the.unit.is.in.an.unexpected.state = { $operation ->
        [change-journal-folder] alteração da pasta do diário pelo serviço recusada: a unidade está em um estado inesperado. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a alteração da pasta do diário -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [clean-stale-launchd-service] limpeza do serviço desatualizado do launchd recusada: a unidade está em um estado inesperado. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a limpeza do serviço desatualizado do launchd -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [install] instalação do serviço recusada: a unidade está em um estado inesperado. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a instalação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [operate] operação do serviço recusada: a unidade está em um estado inesperado. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a operação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [start-after-changing-journal-folder] início do serviço após a alteração da pasta do diário recusado: a unidade está em um estado inesperado. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria o início após a alteração da pasta do diário -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [status] consulta de estado do serviço recusada: a unidade está em um estado inesperado. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a consulta de estado -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [stop] parada do serviço recusada: a unidade está em um estado inesperado. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a parada -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [uninstall] desinstalação do serviço recusada: a unidade está em um estado inesperado. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a desinstalação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [up] subida do serviço (up) recusada: a unidade está em um estado inesperado. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria o up -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [verify-service-stop] verificação da parada do serviço recusada: a unidade está em um estado inesperado. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a verificação da parada do serviço -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
       *[verify-unload] verificação do descarregamento do serviço recusada: a unidade está em um estado inesperado. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a verificação do descarregamento -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
    }

journal.cli.host.service.registration.the.unit.s.execstart.is.not.a.journal.launcher = { $operation ->
        [change-journal-folder] alteração da pasta do diário pelo serviço recusada: o ExecStart da unidade não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a alteração da pasta do diário -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [clean-stale-launchd-service] limpeza do serviço desatualizado do launchd recusada: o ExecStart da unidade não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a limpeza do serviço desatualizado do launchd -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [install] instalação do serviço recusada: o ExecStart da unidade não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a instalação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [operate] operação do serviço recusada: o ExecStart da unidade não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a operação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [start-after-changing-journal-folder] início do serviço após a alteração da pasta do diário recusado: o ExecStart da unidade não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria o início após a alteração da pasta do diário -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [status] consulta de estado do serviço recusada: o ExecStart da unidade não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a consulta de estado -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [stop] parada do serviço recusada: o ExecStart da unidade não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a parada -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [uninstall] desinstalação do serviço recusada: o ExecStart da unidade não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a desinstalação -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [up] subida do serviço (up) recusada: o ExecStart da unidade não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria o up -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
        [verify-service-stop] verificação da parada do serviço recusada: o ExecStart da unidade não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a verificação da parada do serviço -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
       *[verify-unload] verificação do descarregamento do serviço recusada: o ExecStart da unidade não é um iniciador do diário. o diário não vai sobrescrever isso. se for intencional, conclua por conta própria a verificação do descarregamento -- no Linux: `{ $restart_command }` -- e depois confirme o build em execução com `{ $inspect_command }`
    }

journal.cli.host.service.registration.unknown = { $operation ->
        [change-journal-folder] alteração da pasta do diário pelo serviço: não foi possível verificar o registro do serviço: { $cause }
        [clean-stale-launchd-service] limpeza do serviço desatualizado do launchd: não foi possível verificar o registro do serviço: { $cause }
        [install] instalação do serviço: não foi possível verificar o registro do serviço: { $cause }
        [operate] operação do serviço: não foi possível verificar o registro do serviço: { $cause }
        [start-after-changing-journal-folder] início do serviço após a alteração da pasta do diário: não foi possível verificar o registro do serviço: { $cause }
        [status] consulta de estado do serviço: não foi possível verificar o registro do serviço: { $cause }
        [stop] parada do serviço: não foi possível verificar o registro do serviço: { $cause }
        [uninstall] desinstalação do serviço: não foi possível verificar o registro do serviço: { $cause }
        [up] subida do serviço (up): não foi possível verificar o registro do serviço: { $cause }
        [verify-service-stop] verificação da parada do serviço: não foi possível verificar o registro do serviço: { $cause }
       *[verify-unload] verificação do descarregamento do serviço: não foi possível verificar o registro do serviço: { $cause }
    }

journal.cli.host.service.remove.service.unit = remover a unidade de serviço: { $error }

journal.cli.host.service.remove.stale.launchd.unit = remover a unidade desatualizada do { $launchd }: { $error }

journal.cli.host.service.removed = removido: { $path }

journal.cli.host.service.removed.stale.launchd.plist = plist desatualizado do { $launchd } removido: { $path }

journal.cli.host.service.removed.stale.service.registration = registro desatualizado do serviço removido

journal.cli.host.service.route.repair.service.launcher.is.not.an.executable.regular = reparo de rota: o iniciador do serviço não é um arquivo comum executável

journal.cli.host.service.route.repair.service.launcher.is.unavailable = reparo de rota: o iniciador do serviço está indisponível: { $error }

journal.cli.host.service.route.repair.service.unit.has.an.invalid.command.tail = reparo de rota: a unidade do serviço tem um final de comando inválido

journal.cli.host.service.route.repair.service.unit.has.an.invalid.execstart = reparo de rota: a unidade do serviço tem um { $exec_start } inválido

journal.cli.host.service.route.repair.service.unit.has.no.execstart = reparo de rota: a unidade do serviço não tem { $exec_start }

journal.cli.host.service.route.repair.service.unit.is.not.utf = reparo de rota: a unidade do serviço não está em UTF-8

journal.cli.host.service.run.solstone.journal.setup.or.solstone.journal.service.install = execute '{ $setup }' ou '{ $install }' para instalá-lo.

journal.cli.host.service.scan.launchd.directory = analisar o diretório do { $launchd }: { $error }

journal.cli.host.service.scan.launchd.entry = analisar a entrada do { $launchd }: { $error }

journal.cli.host.service.service.became.active.during.the.journal.folder.change = o serviço ficou ativo durante a alteração da pasta do diário

journal.cli.host.service.service.command.output.exceeded.kib = a saída do comando de serviço passou de 256 KiB

journal.cli.host.service.service.command.output.failed = falha na saída do comando de serviço: { $error }

journal.cli.host.service.service.command.spawn.failed = falha ao iniciar o processo do comando de serviço: { $error }

journal.cli.host.service.service.command.timed.out = tempo esgotado no comando de serviço

journal.cli.host.service.service.command.wait.failed = falha ao aguardar o comando de serviço: { $error }

journal.cli.host.service.service.directory.contains.unsafe.component = o diretório do serviço contém um componente inseguro

journal.cli.host.service.service.directory.escaped.home = o diretório do serviço saiu do diretório pessoal

journal.cli.host.service.service.enabled = serviço ativado

journal.cli.host.service.service.health.path.is.not.a.real.directory = o caminho de estado do serviço não é um diretório real

journal.cli.host.service.service.home = diretório pessoal do serviço: { $error }

journal.cli.host.service.service.install.could.not.resolve.journal = instalação do serviço: não foi possível resolver o diário

journal.cli.host.service.service.install.current.executable.has.no.directory = instalação do serviço: o executável atual não tem diretório

journal.cli.host.service.service.install.invalid.installation.identity.arguments = instalação do serviço: argumentos de identidade da instalação inválidos: { $error }

journal.cli.host.service.service.install.requires.installation.identity.arguments = a instalação do serviço exige argumentos de identidade da instalação

journal.cli.host.service.service.installed = serviço: instalado

journal.cli.host.service.service.journal.root.is.not.a.real.directory = a raiz do diário do serviço não é um diretório real

journal.cli.host.service.service.launcher.is.not.an.executable.regular.file = o iniciador do serviço não é um arquivo comum executável

journal.cli.host.service.service.launcher.is.unavailable = o iniciador do serviço está indisponível: { $error }

journal.cli.host.service.service.loaded.into.launchd = serviço carregado no { $launchd }

journal.cli.host.service.service.lock = bloqueio do serviço: { $error }

journal.cli.host.service.service.management.is.supported.only.on.linux.and.mac = o gerenciamento do serviço só é aceito no linux e no mac

journal.cli.host.service.service.not.installed = serviço: não instalado

journal.cli.host.service.service.not.installed.run.solstone.journal.service.install.first = serviço não instalado. execute '{ $install }' primeiro.

journal.cli.host.service.service.path.is.not.utf = o caminho do serviço não está em UTF-8

journal.cli.host.service.service.registration.has.no.matching.managed.file = o registro do serviço não tem um arquivo gerenciado correspondente

journal.cli.host.service.service.registration.has.no.valid.port = o registro do serviço não tem uma porta válida

journal.cli.host.service.service.restarted = serviço reiniciado

journal.cli.host.service.service.runtime.state.was.unexpected = { $operation ->
        [change-journal-folder] alteração da pasta do diário pelo serviço: o estado de execução não era o esperado
        [clean-stale-launchd-service] limpeza do serviço desatualizado do launchd: o estado de execução não era o esperado
        [install] instalação do serviço: o estado de execução não era o esperado
        [operate] operação do serviço: o estado de execução não era o esperado
        [start-after-changing-journal-folder] início do serviço após a alteração da pasta do diário: o estado de execução não era o esperado
        [status] consulta de estado do serviço: o estado de execução não era o esperado
        [stop] parada do serviço: o estado de execução não era o esperado
        [uninstall] desinstalação do serviço: o estado de execução não era o esperado
        [up] subida do serviço (up): o estado de execução não era o esperado
        [verify-service-stop] verificação da parada do serviço: o estado de execução não era o esperado
       *[verify-unload] verificação do descarregamento do serviço: o estado de execução não era o esperado
    }

journal.cli.host.service.service.started = serviço iniciado

journal.cli.host.service.service.stderr.reader.panicked = o leitor de stderr do serviço teve uma falha interna

journal.cli.host.service.service.stderr.unavailable = stderr do serviço indisponível

journal.cli.host.service.service.stdout.reader.panicked = o leitor de stdout do serviço teve uma falha interna

journal.cli.host.service.service.stdout.unavailable = stdout do serviço indisponível

journal.cli.host.service.service.stopped = serviço parado

journal.cli.host.service.service.stopped.but.its.ready.state.could.not.be = serviço parado, mas não foi possível limpar o estado de prontidão dele: { $error }

journal.cli.host.service.service.unit.changed.before.publication.nothing.was.written = a unidade de serviço mudou antes da publicação; nada foi gravado

journal.cli.host.service.service.unit.changed.during.operation.preserved.replacement = a unidade de serviço mudou durante a operação; a substituta foi preservada

journal.cli.host.service.service.unit.has.no.parent = a unidade de serviço não tem diretório pai

journal.cli.host.service.service.unit.has.no.trusted.home.ancestor = a unidade de serviço não tem um diretório pessoal confiável acima dela

journal.cli.host.service.service.unit.publication.failed = falha na publicação da unidade de serviço: { $error }

journal.cli.host.service.service.unit.published.with.uncertain.durability = unidade de serviço publicada com durabilidade incerta: { $other }

journal.cli.host.service.service.was.not.installed = o serviço não estava instalado

journal.cli.host.service.sign.in.invalid = erro: { $flag } espera { $literal } ou { $literal_3 }

journal.cli.host.service.stale.launchd.plist.changed.during.cleanup.preserved = o plist desatualizado do { $launchd } mudou durante a limpeza; { $path } foi preservado

journal.cli.host.service.stale.launchd.unit.has.a.foreign.label = a unidade desatualizada do { $launchd } tem um rótulo alheio

journal.cli.host.service.stale.launchd.unit.has.conflicting.program.fields = a unidade desatualizada do { $launchd } tem campos de programa conflitantes

journal.cli.host.service.stale.launchd.unit.has.no.label = a unidade desatualizada do { $launchd } não tem rótulo

journal.cli.host.service.stale.launchd.unit.has.no.launcher = a unidade desatualizada do { $launchd } não tem iniciador

journal.cli.host.service.stale.launchd.unit.is.foreign.or.unrecognized = a unidade desatualizada do { $launchd } é alheia ou não foi reconhecida

journal.cli.host.service.stale.launchd.unit.is.not.a.dictionary = a unidade desatualizada do { $launchd } não é um dicionário

journal.cli.host.service.state.running = estado: em execução ({ $manager })

journal.cli.host.service.state.stopped = estado: parado

journal.cli.host.service.subcommand.unknown = subcomando desconhecido: { $value }; disponíveis: { $literal }

journal.cli.host.service.systemd.observation.was.not.utf = a observação do { $systemd } não estava em UTF-8

journal.cli.host.service.the.previous.service.did.not.stop.before.replacement = o serviço anterior não parou antes da substituição

journal.cli.host.service.the.solstone.executable.has.no.containing.directory = o executável do { $solstone } não está dentro de nenhum diretório

journal.cli.host.service.unit.exceeds.mib = a unidade passa de 1 MiB

journal.cli.host.service.unit.path.has.no.trusted.home.ancestor = o caminho da unidade não tem um diretório pessoal confiável acima dele

journal.cli.host.service.unrecognized.systemd.active.substate.pair = par de estado active/substate do { $systemd } não reconhecido

journal.cli.host.service.unsafe.service.directory = diretório de serviço inseguro: { $path }

journal.cli.host.service.usage = Uso: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $spaces_2 }(padrão: 5015; somente { $term }){ $line_break }{ $spaces_7 }{ $syntax_7 }{ $spaces_2 }(reiniciar; { $flag } não faz nada se não estiver instalado){ $line_break }{ $spaces_7 }{ $syntax_9 }{ $spaces_29 }(iniciar + estado; o serviço precisa estar instalado){ $line_break }{ $spaces_7 }{ $syntax_11 }{ $spaces_27 }(parar){ $line_break }

journal.cli.host.service.windows.only = este comando de serviço só está disponível no Windows

journal.cli.host.service.wrote = { $path } gravado

journal.cli.host.settings.bind = convey{ $line_break }{ $space_2 }bind:{ $space_14 }{ $address }

journal.cli.host.settings.convey.error.argument.convey.command.invalid.choice.choose.from.status = { $command }: erro: argumento { $literal }: escolha inválida: '{ $value }' (escolha entre { $literal_3 })

journal.cli.host.settings.convey.help = usage: { $syntax }{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_4 }Exibir o endereço de escuta do convey e o estado da { $term } do painel{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }

journal.cli.host.settings.convey.usage = usage: { $syntax }{ $line_break }

journal.cli.host.settings.error.argument.section.invalid.choice.choose.from.convey = { $command }: erro: argumento { $literal }: escolha inválida: '{ $value }' (escolha entre { $literal_3 })

journal.cli.host.settings.error.unrecognized.arguments = { $command }: erro: argumentos não reconhecidos: { $value }

journal.cli.host.settings.help = usage: { $syntax }{ $line_break }{ $line_break }Gerenciar as configurações locais do diário{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_7 }Gerenciar as configurações do convey{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_2 }Ativar saída detalhada{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }Ativar registros de depuração{ $line_break }

journal.cli.host.settings.open = abra com:{ $space_6 }{ $command }

journal.cli.host.settings.port.read = Erro: { $path }: { $detail }

journal.cli.host.settings.status.help = usage: { $syntax }{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }Exibir o estado em formato legível por máquina.{ $line_break }

journal.cli.host.settings.url = url do painel:{ $space_5 }{ $url }

journal.cli.host.settings.usage = usage: { $syntax }{ $line_break }

journal.cli.host.setup.error = { $literal }: erro: { $detail }

journal.cli.host.setup.usage = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $spaces_21 }{ $syntax_8 }{ $line_break }{ $spaces_21 }{ $syntax_9 } (somente { $term }){ $line_break }

journal.cli.host.spl.help = usage: { $syntax }{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }Ativar saída detalhada{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }Ativar registros de depuração{ $line_break }

journal.cli.host.spl.service.spl.service.failed = o serviço spl falhou: { $class }

journal.cli.host.spl.usage = usage: { $syntax }{ $line_break }

journal.cli.host.start.help = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $line_break }Acompanhar o estado do sistema do diário{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }Porta do { $term } (0 = escolher automaticamente uma porta livre){ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }Desativar o processamento diário da meia-noite{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }Não iniciar o servidor { $term_17 } (execute-o manualmente para{ $line_break }{ $spaces_21 }depurar){ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_11 }Não iniciar o retransmissor da rede privada{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_8 }Não iniciar o aplicativo web { $term }{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_6 }Não inicializar nem executar o mecanismo de programação{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_4 }Exigir que o processo pai direto continue ativo{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_2 }Usar este caminho como raiz do diário, em vez da resolução{ $line_break }{ $spaces_21 }normal do diário.{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }Porta de conexão dos dispositivos pareados (padrão: 7657){ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_6 }Ativar saída detalhada{ $line_break }{ $spaces_2 }{ $option_29 }{ $spaces_8 }Ativar registros de depuração{ $line_break }

journal.cli.host.start.usage = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.admission.wait.active = outra inicialização do { $brand } está aguardando depois de encontrar atividade recente no diário.{ $break_line }esta inicialização não prosseguiu enquanto essa espera estava ativa.{ $break_line }aguarde um momento e tente novamente.

journal.cli.host.supervisor.admission.wait.terminal = há um sinal de vida recente de outra execução.{ $break_line }o app solstone não foi iniciado enquanto esse sinal de vida ainda estava presente.{ $break_line }aguarde um momento e tente novamente.

journal.cli.host.supervisor.admission.wait.unverifiable = não foi possível verificar o estado da inicialização.{ $break_line }aguarde um momento e tente novamente.

journal.cli.host.supervisor.already.running = seu diário já está em execução.{ $break_line }{ $break_line }esta inicialização saiu do caminho para não atrapalhar a que está em execução. não é preciso fazer nada.{ $break_line }

journal.cli.host.supervisor.binding.home = diretório pessoal: { $error }

journal.cli.host.supervisor.binding.installation.root = raiz da instalação: { $error }

journal.cli.host.supervisor.binding.journal.token = token do diário: { $error }

journal.cli.host.supervisor.binding.owner.storage = armazenamento do usuário: { $error }

journal.cli.host.supervisor.binding.root.token = token de raiz: { $error }

journal.cli.host.supervisor.binding.saved.binding = vínculo salvo: { $error }

journal.cli.host.supervisor.binding.unreadable = não foi possível carregar o vínculo salvo da instalação

journal.cli.host.supervisor.help = usage: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }{ $line_break }Acompanhar o estado do sistema do diário{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }Porta do { $term } (0 = escolher automaticamente uma porta livre){ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }Desativar o processamento diário da meia-noite{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }Não iniciar o servidor { $term_17 } (execute-o manualmente para{ $line_break }{ $spaces_21 }depurar){ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }Não iniciar o retransmissor da rede privada{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_8 }Não iniciar o aplicativo web { $term }{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_6 }Não inicializar nem executar o mecanismo de programação{ $line_break }{ $spaces_2 }{ $option_24 }{ $spaces_2 }Usar este caminho como raiz do diário, em vez da resolução{ $line_break }{ $spaces_21 }normal do diário.{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }Porta de conexão dos dispositivos pareados (padrão: 7657){ $line_break }{ $spaces_2 }{ $option_27 }{ $spaces_6 }Ativar saída detalhada{ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_8 }Ativar registros de depuração{ $line_break }

journal.cli.host.supervisor.journal.program.folder = Reinstalar ou desinstalar remove esta pasta do programa. Escolha um local para o diário fora dela. Se o seu diário já estiver ali, encerre o app do diário. Se a configuração inicial terminou, execute `{ $stop }`, depois `{ $uninstall }` e aguarde a conclusão. Mova a pasta inteira do diário para fora da pasta do programa antes de reinstalar ou desinstalar e, em seguida, selecione o novo local com `{ $setup }`, substituindo { $path } pelo novo local.

journal.cli.host.supervisor.journal.token.mismatch = não foi possível verificar esta instalação.{ $line_break }execute `{ $setup }` para verificá-la. se a configuração inicial terminar com sucesso, tente novamente.{ $line_break }detalhes: o vínculo salvo da instalação é de outro diário

journal.cli.host.supervisor.lifecycle.redirect = { $supervisor } é o comando de inicialização do servidor (recebe uma porta). Para o ciclo de vida, use: { $service_verb }. Você quis dizer: { $requested } ?

journal.cli.host.supervisor.recovery.closing = esta inicialização não pôde continuar.{ $line_break }{ $line_break }a última execução ainda está encerrando. aguarde um momento e tente novamente.{ $line_break }{ $line_break }suas lembranças continuam intactas.{ $line_break }

journal.cli.host.supervisor.recovery.coordinator.retirement.unverified = detalhes: não foi possível confirmar que um processo auxiliar parou

journal.cli.host.supervisor.recovery.coordinator.stopped.before.ready = detalhes: um processo auxiliar parou antes de ficar pronto

journal.cli.host.supervisor.recovery.identity.establishment = detalhes: não foi possível identificar um processo auxiliar

journal.cli.host.supervisor.recovery.initial.admission.handshake = detalhes: um processo auxiliar não respondeu a tempo

journal.cli.host.supervisor.recovery.launch = detalhes: não foi possível iniciar um processo auxiliar

journal.cli.host.supervisor.recovery.retry = esta inicialização não pôde continuar.{ $line_break }{ $line_break }aguarde um momento e tente novamente.{ $line_break }{ $line_break }suas lembranças continuam intactas.{ $line_break }

journal.cli.host.supervisor.supervisor.runtime.unavailable = ambiente de execução do supervisor indisponível: { $error }

journal.cli.host.supervisor.supervisor.service.capture.unavailable = captura de serviço do supervisor indisponível: { $error }

journal.cli.host.supervisor.usage = usage: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.your.journal.can.t.start.because.another.account.on.this = seu diário não pode ser iniciado porque outra conta neste computador está executando o diário dela. um computador executa um diário por vez, então o seu poderá ser iniciado quando essa conta parar o diário dela ou encerrar a sessão.

journal.cli.host.supervisor.your.journal.can.t.start.because.port.on.this.computer = seu diário não pode ser iniciado porque a porta { $port } deste computador já está em uso, normalmente por um diário executado em outra conta. só um diário pode ser executado neste computador por vez.

journal.cli.host.thinking.chatgpt.help = usage: { $syntax }{ $line_break }{ $line_break }Gerenciar o acesso ao { $term }, os tokens e o catálogo de modelos.{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_14 }Entrar no { $term } por { $term_9 } no navegador{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_13 }Sair e revogar as credenciais ativas do { $term }{ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_15 }Exibir o estado atual da autenticação do { $term }{ $line_break }{ $spaces_4 }{ $subcommand_14 }{ $spaces_15 }Listar os modelos disponíveis do { $term }{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }exibir esta mensagem de ajuda e sair{ $line_break }

journal.cli.host.thinking.chatgpt.models.help = usage: { $syntax }{ $line_break }{ $line_break }Listar os modelos disponíveis do { $term }.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }Raiz do diário{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }Emitir { $term_11 } legível por máquina{ $line_break }

journal.cli.host.thinking.chatgpt.models.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.help = usage: { $syntax }{ $line_break }{ $line_break }Entrar no { $term } por { $term_4 } no navegador.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_8 }Raiz do diário{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }Não abrir o navegador padrão automaticamente{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.help = usage: { $syntax }{ $line_break }{ $line_break }Sair e revogar as credenciais ativas do { $term }.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }Raiz do diário{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_14 }Remover o arquivo de credenciais armazenado e o registro do cliente{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.status.help = usage: { $syntax }{ $line_break }{ $line_break }Exibir o estado atual da autenticação do { $term }.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }Raiz do diário{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }Emitir { $term_11 } legível por máquina{ $line_break }

journal.cli.host.thinking.chatgpt.status.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.credential.chatgpt.auth.server.temporarily.unavailable = o servidor de autenticação do { $literal_1 } está temporariamente indisponível (429 ou 5xx)

journal.cli.host.thinking.credential.chatgpt.credential.store.busy = o armazenamento de credenciais do { $literal_1 } está ocupado

journal.cli.host.thinking.credential.chatgpt.request.was.by.auth = a solicitação do { $literal_1 } foi recusada pelo servidor de autenticação

journal.cli.host.thinking.credential.chatgpt.request.was.code = a solicitação do { $literal_1 } foi recusada: { $code }

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload = o servidor do { $literal_1 } devolveu um conteúdo malformado ({ $field } ausente ou inválido)

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload.server.returned.malformed.payload = o servidor do { $literal_1 } devolveu um conteúdo malformado

journal.cli.host.thinking.credential.chatgpt.token.grant.was.received = a concessão de token do { $literal_1 } foi recebida do servidor, mas não foi possível salvá-la em disco

journal.cli.host.thinking.credential.i.o.during.credential.operation = erro de E/S durante a operação com credenciais: { $msg }

journal.cli.host.thinking.credential.network.communicating.with.chatgpt.auth = erro de rede ao se comunicar com os servidores de autenticação do { $literal_1 }

journal.cli.host.thinking.credential.path.credential.storage.unreadable.or = { $path }: o armazenamento de credenciais está ilegível ou corrompido; execute '{ $literal_1 }'

journal.cli.host.thinking.credential.this.chatgpt.account.isn.t = esta conta do { $literal_1 } não é elegível

journal.cli.host.thinking.help = usage: { $syntax }{ $line_break }{ $line_break }Selecionar a faixa de pensamento do diário ou gerenciar a autenticação do { $term }.{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_13 }Definir a faixa de pensamento ({ $literal }, { $literal_10 } ou { $literal_11 }){ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_14 }Gerenciar o acesso ao { $term } e os tokens{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }exibir esta mensagem de ajuda e sair{ $line_break }

journal.cli.host.thinking.run.chatgpt.sign.in.account.mismatch.run.thinking.chatgpt = a conta não é a mesma: execute '{ $literal_1 }'

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.failed.outcome = falha ao entrar no { $literal_1 }: { $outcome }

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.required.run = é preciso entrar no { $literal_2 }: execute '{ $literal_1 }'

journal.cli.host.thinking.run.chatgpt.sign.in.signed.in.chatgpt.successfully = acesso ao { $literal_1 } realizado com sucesso.

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt = sessão do { $literal_1 } encerrada.

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt.complete.sign = sessão do { $literal_1 } encerrada.{ $line_break }Para concluir a saída, desconecte o solstone nas configurações da sua conta do { $literal_1 }.

journal.cli.host.thinking.run.chatgpt.status.plan.usage.declined = uso do plano: recusado

journal.cli.host.thinking.run.chatgpt.status.status.not.signed.in = estado: sem sessão iniciada

journal.cli.host.thinking.run.chatgpt.status.status.signed.in = estado: com sessão iniciada

journal.cli.host.thinking.set.lane.help = usage: { $syntax }{ $line_break }{ $line_break }Definir a faixa de pensamento usada por { $literal }.{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_24 }Faixa de pensamento a ativar.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_3 }Provedor { $argument }: { $literal_12 }, { $literal_13 }, { $literal_14 }, { $literal_15 } ou { $literal_16 }{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }Nome do modelo { $argument } na nuvem{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_8 }Raiz do diário{ $line_break }

journal.cli.host.thinking.set.lane.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.usage = usage: { $syntax }{ $line_break }

journal.cli.host.top.failure = { $command_solstone_journal } top: { $error }

journal.cli.host.top.help = usage: { $syntax }{ $line_break }{ $line_break }Exibir de forma interativa a atividade de serviços, observação, tarefas e cérebro.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }exibir esta mensagem de ajuda e sair{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }ativar saída detalhada{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }ativar saída de depuração{ $line_break }

journal.cli.host.top.usage = usage: { $syntax }{ $line_break }

journal.cli.host.up.help = usage: { $syntax }{ $line_break }{ $line_break }Iniciar o serviço do diário instalado, se não estiver em execução, e aguardar até ficar pronto.{ $line_break }{ $line_break }opções:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }exibir esta mensagem de ajuda e sair{ $line_break }

journal.cli.host.usage.commands = Uso:{ $line_break }{ $commands }

journal.cli.host.warm.development = Um GAP é um binário vizinho do layout de desenvolvimento que não foi compilado e, por isso, não foi testado; ele é informado pelo nome, mas não faz o warm falhar.

journal.cli.host.warm.inventory = O warm verifica os { $count } binários nativos declarados pelos pacotes-folha maturin { $bindings } do host.

journal.cli.host.warm.linux.dynamic = No Linux, { $solstone_core_speakers_analyze } e { $solstone_core_vad_analyze } carregam dinamicamente o { $onnx } incluído, e { $solstone_core_vulkan_probe } carrega dinamicamente o carregador { $vulkan } do host. O warm comprova tanto a resolução desses carregamentos quanto a inicialização deles. Aqui não se afirma que { $solstone_core_describe } seja estático nem dinâmico; a validação do wheel só proíbe o { $ffmpeg } vinculado dinamicamente.

journal.cli.host.warm.linux.static = No Linux, { $solstone_core }, { $solstone_core_journal }, { $solstone_retention }, { $solstone_core_sol } e { $solstone_core_depict } são vinculados estaticamente com musl. O warm comprova que eles iniciam e chegam ao próprio código; não há resolução do carregador dinâmico a comprovar.

journal.cli.host.warm.mac = No macOS, todo Mach-O é vinculado à { $library }. A propriedade não é vazia, mas difere da do Linux: nele o warm revela falhas de assinatura, quarentena e { $dyld }.

journal.cli.host.warm.platforms = Linhas do warm restritas a certas plataformas: { $rows }. Elas informam NÃO SE APLICA quando não valem para este host e não fazem o warm falhar.

journal.cli.host.warm.repair.development = { $space_2 }reparo: Compile este crate em um ambiente de desenvolvimento configurado.

journal.cli.host.warm.repair.execution = { $space_2 }reparo: Corrija a falha de execução informada no host e, se necessário, reinstale a ferramenta do host responsável.

journal.cli.host.warm.repair.missing = { $space_2 }reparo: Reinstale ou atualize a ferramenta do host responsável usando a mesma família de instaladores que criou este ambiente.

journal.cli.host.warm.repair.platform = { $space_2 }reparo: Nenhum reparo é necessário nesta plataforma.

journal.cli.host.warm.row.development = GAP { $binary }: { $path } não está ao lado do executável de desenvolvimento

journal.cli.host.warm.row.executable = NÃO CARREGA { $binary }: não foi possível resolver o executável atual: { $error }

journal.cli.host.warm.row.exit = EXECUTADO { $binary }: retornou o código de saída { $code }

journal.cli.host.warm.row.library = NÃO CARREGA { $binary }: não foi possível carregar a biblioteca compartilhada { $library }

journal.cli.host.warm.row.missing = AUSENTE { $binary }: { $path } não está ao lado do executável em execução

journal.cli.host.warm.row.no.code = NÃO CARREGA { $binary }: encerrado sem código de saída

journal.cli.host.warm.row.platform = NÃO SE APLICA { $binary }: binário exclusivo do Linux, não se aplica a esta plataforma

journal.cli.host.warm.row.signal = NÃO CARREGA { $binary }: encerrado pelo sinal { $signal }

journal.cli.host.warm.row.spawn = NÃO CARREGA { $binary }: falha ao iniciar o processo de { $path }: { $error }

journal.cli.host.warm.summary = { $quantity ->
        [one] Resumo: executados: { $ran }, ausentes: { $missing }, sem carregar: { $cannot_load }, GAP: { $gaps }, não se aplicam: { $not_applicable }.
        [many] Resumo: executados: { $ran }, ausentes: { $missing }, sem carregar: { $cannot_load }, GAPs: { $gaps }, não se aplicam: { $not_applicable }.
       *[other] Resumo: executados: { $ran }, ausentes: { $missing }, sem carregar: { $cannot_load }, GAPs: { $gaps }, não se aplicam: { $not_applicable }.
    }

journal.cli.host.warm.unresolved = { $space_2 }biblioteca não resolvida: { $library }

journal.cli.host.windows.service.adopted.installation.has.no.journal.path = a instalação adotada não tem caminho do diário

journal.cli.host.windows.service.background.service.is.not.installed = o serviço em segundo plano não está instalado

journal.cli.host.windows.service.background.service.stopped = serviço em segundo plano parado

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.changed.run = não foi possível alterar o suporte em segundo plano do seu diário.{ $break_line }execute `{ $command_solstone_journal_service_status }` para verificá-lo.{ $break_line }detalhes: { $reason }

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.checked.try = não foi possível verificar o suporte em segundo plano do seu diário.{ $break_line }tente novamente em instantes. se a falha continuar, inclua os detalhes abaixo em uma solicitação de suporte.{ $break_line }detalhes: { $reason }

journal.cli.host.windows.service.before.uninstall.deadline.is.out.of.range = o prazo anterior à desinstalação está fora do intervalo

journal.cli.host.windows.service.cannot.identify.one.running.service.task = não é possível identificar uma única tarefa de serviço em execução

journal.cli.host.windows.service.cannot.resolve.task.artifact.directory = não é possível resolver o diretório de artefatos da tarefa

journal.cli.host.windows.service.clean.uninstall.requires.an.adopted.installation.identity = a desinstalação limpa exige uma identidade de instalação adotada

journal.cli.host.windows.service.could.not.clear.prior.update.intent = não foi possível limpar a intenção de atualização anterior: { $error }

journal.cli.host.windows.service.could.not.clear.windows.sign.in.resume = não foi possível cancelar a retomada ao entrar no { $literal_windows }: { $error }

journal.cli.host.windows.service.could.not.consume.update.intent = não foi possível consumir a intenção de atualização: { $error }

journal.cli.host.windows.service.could.not.inspect.current.executable = não foi possível examinar o executável atual: { $error }

journal.cli.host.windows.service.could.not.load.installation.binding = não foi possível carregar o vínculo da instalação: { $error }

journal.cli.host.windows.service.could.not.locate.owner.base = não foi possível localizar a base do usuário: { $error }

journal.cli.host.windows.service.could.not.prepare.windows.sign.in.resume = não foi possível preparar a retomada ao entrar no { $literal_windows }: { $error }

journal.cli.host.windows.service.could.not.read.update.intent.record = não foi possível ler o registro da intenção de atualização: { $error }

journal.cli.host.windows.service.could.not.resolve.identity.root.from.executable.directory = não foi possível resolver a raiz da identidade a partir do diretório do executável

journal.cli.host.windows.service.could.not.resolve.root.token = não foi possível resolver o token de raiz: { $error }

journal.cli.host.windows.service.could.not.resolve.uninstall.root = não foi possível resolver a raiz para a desinstalação

journal.cli.host.windows.service.could.not.retrieve.user.sid = não foi possível obter o { $literal_sid } do usuário: { $error }

journal.cli.host.windows.service.could.not.write.update.intent.record = não foi possível gravar o registro da intenção de atualização: { $error }

journal.cli.host.windows.service.direct.worker.stop.request.direct.worker.observation = solicitação de parada do processo de trabalho direto: { $termination }; observação do processo de trabalho direto: { $observed }

journal.cli.host.windows.service.error.invalid.port = erro: porta inválida '{ $port }'

journal.cli.host.windows.service.installation.identity.census.is.unreadable = o inventário das identidades de instalação está ilegível

journal.cli.host.windows.service.installation.provider.location.is.unavailable = o local do provedor de instalação está indisponível

journal.cli.host.windows.service.installed.command.contains.invalid.text = o comando instalado contém texto inválido

journal.cli.host.windows.service.installed.task.action.did.not.match.its.readback = a ação da tarefa instalada não corresponde à leitura de confirmação

journal.cli.host.windows.service.is.registered.expected = o registrado é { $registered }; o esperado era { $expected }

journal.cli.host.windows.service.it.belongs.to.a.different.installation.of.the.journal = pertence a outra instalação do diário

journal.cli.host.windows.service.it.is.registered.to.another.account = está registrado em outra conta

journal.cli.host.windows.service.it.runs.the.journal.at.expected = executa o diário em { $registered }; o esperado era { $journal }

journal.cli.host.windows.service.journal = diário: { $error }

journal.cli.host.windows.service.journal.path.contains.invalid.text = o caminho do diário contém texto inválido

journal.cli.host.windows.service.native.process.birth.changed = o momento de criação do processo nativo mudou

journal.cli.host.windows.service.native.process.birth.is.missing = falta o momento de criação do processo nativo

journal.cli.host.windows.service.native.process.pid.is.invalid = o PID do processo nativo é inválido

journal.cli.host.windows.service.native.windows.directory.is.unavailable = o diretório nativo do { $literal_windows } está indisponível

journal.cli.host.windows.service.no.reason = o windows não informou o motivo.

journal.cli.host.windows.service.scheduler.returned.no.task.run.instance = o agendador não retornou nenhuma instância de execução da tarefa

journal.cli.host.windows.service.scheduler.rpc.may.have.changed.state.re.inspection.required = { $reason }; { $observation }; a chamada RPC ao agendador pode ter alterado o estado; é preciso examinar de novo

journal.cli.host.windows.service.selected.journal.differs.from.the.saved.installation.binding = o diário selecionado é diferente do que consta no vínculo salvo da instalação

journal.cli.host.windows.service.service.exited.abnormally.cleanup.remains.unverified = o serviço terminou de forma anormal; a limpeza continua sem confirmação

journal.cli.host.windows.service.service.forwarder.admission.is.invalid = a admissão do encaminhador do serviço é inválida

journal.cli.host.windows.service.service.installation.guard.differs.from.the.saved.binding = a proteção da instalação do serviço difere do vínculo salvo

journal.cli.host.windows.service.service.readiness.has.no.exact.native.identity = a prontidão do serviço não tem uma identidade nativa exata

journal.cli.host.windows.service.service.readiness.has.no.installed.forwarder.admission = a prontidão do serviço não tem uma admissão de encaminhador instalada

journal.cli.host.windows.service.service.readiness.identity.changed = a identidade de prontidão do serviço mudou

journal.cli.host.windows.service.service.run.exited.during.admission = a execução do serviço terminou durante a admissão

journal.cli.host.windows.service.service.scheduler.instance.does.not.match.its.admitted.forwarder = a instância do serviço no agendador não corresponde ao encaminhador admitido

journal.cli.host.windows.service.service.stop.deadline.elapsed.cleanup.remains.unverified = o prazo para parar o serviço acabou; a limpeza continua sem confirmação

journal.cli.host.windows.service.service.task.changed.during.run.admission = a tarefa do serviço mudou durante a admissão da execução

journal.cli.host.windows.service.service.task.changed.during.start = a tarefa do serviço mudou durante a inicialização

journal.cli.host.windows.service.service.task.changed.during.stop = a tarefa do serviço mudou durante a parada

journal.cli.host.windows.service.service.task.changed.while.recording.its.state = a tarefa do serviço mudou enquanto o estado dela era registrado

journal.cli.host.windows.service.service.task.deletion.was.not.observed = a exclusão da tarefa do serviço não foi observada

journal.cli.host.windows.service.service.task.differs.from.the.current.installation.binding = a tarefa do serviço é diferente do vínculo atual da instalação

journal.cli.host.windows.service.service.task.instance.changed.during.stop = a instância da tarefa do serviço mudou durante a parada

journal.cli.host.windows.service.service.task.instance.changed.while.retaining.native.handles = a instância da tarefa do serviço mudou enquanto os handles nativos eram mantidos

journal.cli.host.windows.service.service.task.is.absent.and.its.forwarder.cleanup.cannot.be = a tarefa do serviço não existe e não é possível confirmar a limpeza do encaminhador dela

journal.cli.host.windows.service.service.task.is.not.installed = a tarefa do serviço não está instalada

journal.cli.host.windows.service.stop.before.switching = pare seu diário antes de trocar para outra pasta

journal.cli.host.windows.service.stopped.background.support.for.your.journal.starts.again.when.you = Parado: o suporte em segundo plano do seu diário volta a iniciar quando você entrar de novo.

journal.cli.host.windows.service.stopped.background.support.for.your.journal.stays.off.until.you = Parado: o suporte em segundo plano do seu diário fica desativado até você iniciá-lo ou abrir o app do diário.

journal.cli.host.windows.service.supervisor.readiness.not.ready = Prontidão do supervisor: não está pronto

journal.cli.host.windows.service.supervisor.readiness.ready = Prontidão do supervisor: pronto

journal.cli.host.windows.service.switch.changed = as configurações de pasta do seu diário mudaram durante a troca. confira qual pasta você quer usar antes de tentar novamente.

journal.cli.host.windows.service.switch.check.folder = não foi possível confirmar a troca de { $previous } para { $target }. confira qual pasta você quer usar e tente escolhê-la de novo. se não conseguir, fale com o suporte.

journal.cli.host.windows.service.switch.config.unreadable = não foi possível ler as configurações salvas do diário: { $error }

journal.cli.host.windows.service.switch.folder.missing = essa pasta do diário não está lá

journal.cli.host.windows.service.switch.folder.unwritable = o windows não deixa você salvar arquivos em { $path }, então um diário não pode funcionar ali. você continua no seu diário em { $current }. obtenha permissão para salvar arquivos nessa pasta e tente novamente.

journal.cli.host.windows.service.switch.restart = o diário em { $target } ainda não parou. reinicie o computador antes de trocar de pasta.

journal.cli.host.windows.service.switch.returned.not.started = o diário em { $target } não iniciou, então você voltou para o de { $previous }, mas esse também não iniciou. espere um minuto e depois inicie seu diário.

journal.cli.host.windows.service.switch.returned.running = o diário em { $target } não iniciou, então você voltou para o de { $previous }, e ele está em execução.

journal.cli.host.windows.service.switch.returned.stopped = o diário em { $target } não iniciou, então você voltou para o de { $previous }. ele continua parado, como estava antes da troca.

journal.cli.host.windows.service.switch.rollback.failed = não foi possível confirmar qual pasta seu diário usa ({ $error })

journal.cli.host.windows.service.switch.stayed = seu diário continua configurado para { $target }. se quiser voltar para { $previous }, espere alguns minutos e tente trocar de volta.

journal.cli.host.windows.service.systemroot.is.unavailable = SystemRoot está indisponível

journal.cli.host.windows.service.task = Tarefa: { $task }

journal.cli.host.windows.service.task.control.deadline.elapsed.before.spawn = o prazo de controle da tarefa acabou antes de o processo iniciar

journal.cli.host.windows.service.task.control.exchange.failed = falha na comunicação de controle da tarefa: { $error }

journal.cli.host.windows.service.task.control.exchange.failed.worker.channel.closed = falha na comunicação de controle da tarefa: o canal do processo de trabalho foi fechado

journal.cli.host.windows.service.task.control.exchange.timed.out = tempo esgotado na comunicação de controle da tarefa

journal.cli.host.windows.service.task.control.input.exceeds.its.byte.limit = a entrada do controle de tarefas passa do limite de bytes

journal.cli.host.windows.service.task.control.output.exceeds.its.byte.limit = a saída do controle de tarefas passa do limite de bytes

journal.cli.host.windows.service.task.control.spawn.failed = falha ao iniciar o processo de controle da tarefa: { $error }

journal.cli.host.windows.service.task.control.stdio.missing = falta o stdio do controle de tarefas

journal.cli.host.windows.service.task.control.worker.exited = o processo de trabalho do controle de tarefas terminou

journal.cli.host.windows.service.task.operation.returned.inconsistent.evidence = a operação da tarefa retornou indícios inconsistentes

journal.cli.host.windows.service.task.operation.returned.invalid.json = a operação da tarefa retornou { $literal_json } inválido

journal.cli.host.windows.service.task.profile.unconfirmed = não foi possível confirmar o perfil salvo da tarefa do serviço

journal.cli.host.windows.service.task.request.is.not.a.json.object = a solicitação da tarefa não é um objeto { $literal_json }

journal.cli.host.windows.service.task.xml.readback.missing = falta a leitura de confirmação do XML da tarefa

journal.cli.host.windows.service.the.installed.solstone.exe.facade.is.unavailable = a fachada solstone.exe instalada está indisponível

journal.cli.host.windows.service.the.registered.task.has.no.readable.definition = a tarefa registrada não tem uma definição legível

journal.cli.host.windows.service.update.intent.record.is.invalid = o registro da intenção de atualização é inválido

journal.cli.host.windows.service.windows.run.key.was.not.opened = a chave Run do { $literal_windows } não foi aberta

journal.cli.host.windows.service.windows.service.action.contains.non.unicode.text = a ação do serviço do windows contém texto que não é Unicode

journal.cli.host.windows.service.windows.service.action.differs.from.the.complete.saved.binding = a ação do serviço do windows difere do vínculo salvo completo

journal.cli.host.windows.service.windows.service.binding.unavailable = o vínculo do serviço do windows está indisponível

journal.cli.host.windows.service.windows.sign.in.resume.command.exceeds.the.run.key.limit = o comando de retomada ao entrar no { $literal_windows } passa do limite da chave Run ou tem um caminho inválido

journal.cli.host.windows.service.windows.sign.in.resume.failed.windows.error = a retomada ao entrar no { $literal_windows } falhou na operação { $action } (erro { $code } do { $literal_windows })

journal.cli.host.windows.service.windows.sign.in.resume.registry.readback.differed = a leitura de confirmação do registro do { $literal_windows } para a retomada ao entrar não correspondeu

journal.cli.host.windows.service.your.journal.didn.t.report.ready.so.the.start.can = seu diário não informou que está pronto, então não é possível confirmar a inicialização. execute `{ $command_solstone_journal_service } logs` para ver o motivo

journal.cli.host.windows.service.your.journal.is.ready = seu diário está pronto

journal.cli.share.activities = não foi possível ler as atividades de { $facet } em { $day }: { $detail }

journal.cli.share.activity.missing = não há a atividade '{ $activity }' em { $facet } no dia { $day }

journal.cli.share.activity.unmatched = a atividade '{ $activity }' não corresponde a { $person }

journal.cli.share.facets = não foi possível listar as facetas: { $detail }

journal.cli.share.failure = { $command }: { $detail }

journal.cli.share.help.match = usage: { $syntax }{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }id de entidade, ou um nome ou alias exclusivo de uma pessoa{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }o dia a ler{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }somente esta faceta (padrão: todas as facetas)

journal.cli.share.help.package = usage: { $syntax }{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }id de entidade, ou um nome ou alias exclusivo de uma pessoa{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }o dia da atividade{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }a faceta da atividade{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_5 }o id da atividade

journal.cli.share.help.root = usage: { $syntax }{ $line_break }{ $line_break }Encontrar atividades compartilhadas com uma pessoa vinculada e ver uma prévia do que seria compartilhado.{ $line_break }Os dois subcomandos apenas leem o diário.{ $line_break }{ $line_break }comandos:{ $line_break }{ $match_command }Listar as atividades do dia que correspondem a uma pessoa, uma linha { $json } para cada{ $line_break }{ $package_command }Exibir o pacote de resumo, limitado a esse escopo, de uma atividade correspondente

journal.cli.share.parse.argument = { $command }: erro: argumento não reconhecido '{ $argument }'

journal.cli.share.parse.duplicate = { $command }: erro: { $flag } foi informado mais de uma vez

journal.cli.share.parse.encoding = { $command }: erro: os argumentos precisam ser { $encoding } válido

journal.cli.share.parse.missing = { $command }: erro: é obrigatório informar um subcomando

journal.cli.share.parse.required = { $command }: erro: { $option } é obrigatório

journal.cli.share.parse.unknown = { $command }: erro: subcomando desconhecido '{ $argument }'

journal.cli.share.parse.value = { $command }: erro: { $flag } precisa de um valor

journal.cli.share.provider.activity.unavailable = resumo da atividade indisponível: { $detail }

journal.cli.share.provider.child.cleanup = { $primary } (limpeza: { $cleanup })

journal.cli.share.provider.child.exit = código de saída { $code }

journal.cli.share.provider.child.exit.signal = código de saída { $code }, sinal { $signal }

journal.cli.share.provider.child.invalid = resposta inválida do processo filho ({ $status }): { $detail }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.process = falha de E/S do processo: { $primary }; { $status_field }{ $status }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.process.cleanup = falha de E/S do processo: { $primary }; { $status_field }{ $status }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }; { $cleanup_field }{ $cleanup }

journal.cli.share.provider.child.protocol = protocolo { $reason } ({ $status }): { $detail }; { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.child.signal = sinal { $signal }

journal.cli.share.provider.child.status.unknown = estado desconhecido

journal.cli.share.provider.child.truncated = { $bytes } [truncado]

journal.cli.share.provider.child.unavailable = indisponível

journal.cli.share.provider.child.unexpected = processo filho inesperado ({ $status }); { $stdin_closed_early_field }{ $early }; { $stdout_field }{ $out }; { $stderr_field }{ $err }

journal.cli.share.provider.entities.read = não foi possível ler as entidades: { $detail }

journal.cli.share.provider.entity.invalid = falha ao carregar a entidade { $entity } do diário: { $detail }

journal.cli.share.provider.matching = comparando { $facet }/{ $day }/{ $activity } com { $entity }

journal.cli.share.provider.model.unconfigured = Nenhum modelo foi escolhido ainda. Escolha um em Pensamento.

journal.cli.share.provider.person.absent = nenhuma pessoa neste diário se chama '{ $query }'

journal.cli.share.provider.person.ambiguous = '{ $query }' se refere a mais de uma pessoa ({ $people }); use um id de entidade

journal.cli.share.provider.presence.unavailable = verificação de presença indisponível: { $detail }

journal.cli.share.provider.segment.unavailable = resumo do segmento indisponível: { $detail }

journal.cli.share.provider.talent.invalid = a tarefa de processamento '{ $talent }' retornou { $json } inválido: { $error }

journal.cli.share.provider.talent.prepare = tarefa de processamento '{ $talent }': { $detail }

journal.cli.share.provider.talent.timeout.numeric = a configuração '{ $talent }' declara um { $timeout_s_field } que não é numérico

journal.cli.share.provider.talent.timeout.range = a configuração '{ $talent }' declara { $timeout_s_field } fora do intervalo aceito

journal.cli.share.provider.talent.tokens = a tarefa de processamento '{ $talent }' não declara { $max_output_tokens_field }

journal.cli.share.provider.talent.type = tipo de tarefa de processamento não aceito: { $kind }

journal.cli.share.provider.talent.unfinished = a tarefa de processamento '{ $talent }' não terminou: { $outcome }

journal.cli.share.startup.failed = { $command } falhou: { $detail }

journal.cli.share.startup.runtime.current = não foi possível resolver o executável do processo de trabalho: { $error }

journal.cli.share.startup.runtime.parent = o executável do processo de trabalho não tem diretório pai: { $path }

journal.cli.share.startup.runtime.root = não foi possível resolver a raiz da instalação a partir do diretório do executável: { $path }

journal.cli.share.startup.sibling.missing = { $command } falhou: falta o executável vizinho { $path }

journal.cli.share.startup.sibling.parent = { $command } falhou: o executável atual não tem diretório pai

journal.cli.share.transport.child.inspect = examinar o processo filho antes de encerrá-lo: { $detail }

journal.cli.share.transport.child.reap = recolher o processo filho: { $detail }

journal.cli.share.transport.child.retry = tentar de novo recolher o processo filho: { $detail }

journal.cli.share.transport.child.terminate = encerrar o processo filho: { $detail }

journal.cli.share.transport.collector = coletor de { $pipe }: { $detail }

journal.cli.share.transport.collector.panic = coletor de { $pipe }: a thread teve uma falha interna

journal.cli.share.transport.field.array = { $field } precisa ser um array ou null

journal.cli.share.transport.field.boolean = { $field } precisa ser um booleano

journal.cli.share.transport.field.optional = { $field } precisa ser uma string ou null

journal.cli.share.transport.field.string = { $field } precisa ser uma string

journal.cli.share.transport.field.strings = { $field } precisa conter somente strings

journal.cli.share.transport.object = o registro precisa ser um objeto { $json }

journal.cli.share.transport.outcome = o resultado da resposta não é aceito

journal.cli.share.transport.pipe.missing = o canal { $pipe } está indisponível

journal.cli.share.transport.request.empty = { $contents } não pode estar vazio

journal.cli.share.transport.request.overflow = { $overflow } exige que a primeira parte do conteúdo seja texto

journal.cli.share.transport.schema = o esquema do registro não é aceito

journal.cli.share.transport.stdout.limit = { $stdout } truncado em { $limit } bytes

journal.cli.share.transport.usage = { $usage } é obrigatório

journal.cli.share.transport.worker.channel = canal de conclusão das threads de pipe: { $detail }

journal.cli.share.transport.worker.join = espera pela thread de { $pipe }: a thread teve uma falha interna

journal.cli.share.transport.worker.start = iniciar a thread de { $pipe }: { $detail }

journal.cli.share.transport.writer = processo de escrita em { $stdin }: { $detail }

journal.cli.share.transport.writer.panic = processo de escrita em { $stdin }: a thread teve uma falha interna

journal.cli.share.usage.match = usage: { $syntax }

journal.cli.share.usage.package = usage: { $syntax }

journal.cli.share.usage.root = usage: { $syntax }

journal.cli.streams.arguments = usage: { $syntax }{ $break }{ $command }: erro: argumentos não reconhecidos: { $arguments }

journal.cli.streams.empty = Nenhum fluxo encontrado

journal.cli.streams.header.day = Último dia

journal.cli.streams.header.name = Nome

journal.cli.streams.header.segment = Último segmento

journal.cli.streams.header.sequence = Seq

journal.cli.streams.header.type = Tipo

journal.cli.streams.help = usage: { $syntax }{ $paragraph }Examinar e gerenciar a identidade dos fluxos{ $paragraph }argumentos posicionais:{ $break }{ $indent }{ $name_input }{ $name_space }Nome do fluxo a examinar (omita para listar todos os fluxos){ $paragraph }opções:{ $break }{ $indent }{ $help_input }{ $help_space }exibir esta mensagem de ajuda e sair{ $break }{ $indent }{ $rebuild_input }{ $rebuild_space }Reconstruir o estado dos fluxos a partir dos marcadores de cada segmento{ $break }{ $indent }{ $verbose_input }{ $verbose_space }Ativar saída detalhada{ $break }{ $indent }{ $debug_input }{ $debug_space }Ativar registros de depuração

journal.cli.streams.inspect.malformed = Não foi possível ler o fluxo { $path }: registro malformado

journal.cli.streams.inspect.not.found = Fluxo não encontrado: { $name }

journal.cli.streams.list.error = Não foi possível listar os fluxos: { $error }

journal.cli.streams.marker.sequence = marcador ilegível { $path }: sequência inválida

journal.cli.streams.marker.unreadable = marcador ilegível { $path }: não foi possível ler o marcador

journal.cli.streams.rebuild.empty = { $segment_quantity ->
        [one] Nenhum fluxo encontrado ({ $segments } segmento analisado)
        [many] Nenhum fluxo encontrado ({ $segments } de segmentos analisados)
       *[other] Nenhum fluxo encontrado ({ $segments } segmentos analisados)
    }

journal.cli.streams.rebuild.result = { $stream_quantity ->
        [one] { $streams } fluxo reconstruído a partir de { $segment_quantity ->
            [one] { $segments } segmento:
            [many] { $segments } de segmentos:
           *[other] { $segments } segmentos:
        }
        [many] { $streams } de fluxos reconstruídos a partir de { $segment_quantity ->
            [one] { $segments } segmento:
            [many] { $segments } de segmentos:
           *[other] { $segments } segmentos:
        }
       *[other] { $streams } fluxos reconstruídos a partir de { $segment_quantity ->
            [one] { $segments } segmento:
            [many] { $segments } de segmentos:
           *[other] { $segments } segmentos:
        }
    }

journal.cli.streams.record.malformed = Não foi possível ler o registro de fluxo { $path }: registro malformado

journal.cli.streams.repair.ahead = { $stream }: a sequência no estado do fluxo está à frente dos marcadores; nada foi alterado

journal.cli.streams.repair.locked = { $stream }: não foi possível bloquear { $path }; nada foi alterado

journal.cli.streams.repair.malformed = { $stream }: registro de fluxo malformado em { $path }; nada foi alterado

journal.cli.streams.repair.missing = { $stream }: não há registro de fluxo em { $path }; nada foi alterado

journal.cli.streams.repair.write.failed = { $stream }: falha na gravação de { $path }: a publicação atômica falhou

journal.cli.streams.segments.error = Não foi possível listar os segmentos: { $error }

journal.cli.streams.supervisor = o diário não está em execução. inicie-o com '{ $command }' e tente novamente.

journal.cli.talent.compose.facet.missing = faceta '{ $facet }' não encontrada

journal.cli.talent.compose.prompt.path.has.no.parent = tarefa de processamento { $talent }: o caminho do prompt não tem diretório pai

journal.cli.talent.compose.prompt.path.is.missing = tarefa de processamento { $talent }: falta o caminho do prompt

journal.cli.talent.compose.schema.directory.is.unavailable = tarefa de processamento { $talent }: o diretório de esquemas está indisponível: { $error }

journal.cli.talent.compose.schema.file.could.not.be.read = tarefa de processamento { $talent }: não foi possível ler o arquivo de esquema: { $error }

journal.cli.talent.compose.schema.file.is.not.a.valid.json.schema = tarefa de processamento { $talent }: o arquivo de esquema não é um { $schema_format } válido: { $path }

journal.cli.talent.compose.schema.file.is.not.valid.json = tarefa de processamento { $talent }: o arquivo de esquema não é { $json } válido: { $path }

journal.cli.talent.compose.schema.file.not.found.cause = tarefa de processamento { $talent }: arquivo de esquema não encontrado: { $error }

journal.cli.talent.compose.schema.file.not.found.path = tarefa de processamento { $talent }: arquivo de esquema não encontrado: { $path }

journal.cli.talent.compose.schema.must.be.a.string.got = tarefa de processamento { $talent }: o esquema precisa ser uma string, mas veio { $type_name }: { $value }

journal.cli.talent.compose.schema.path.escapes.talent.directory = tarefa de processamento { $talent }: o caminho do esquema sai do diretório da tarefa: { $path }

journal.cli.talent.compose.schema.path.must.be.relative = tarefa de processamento { $talent }: o caminho do esquema precisa ser relativo: { $path }

journal.cli.talent.compose.schema.path.must.not.contain = tarefa de processamento { $talent }: o caminho do esquema não pode conter '..': { $path }

journal.cli.talent.compose.settings = falha ao ler a configuração do diário: { $detail }

journal.cli.talent.config.access.retired = O prompt '{ $talent }' define { $access_tier }, que foi descontinuado

journal.cli.talent.config.activities = O prompt programado por atividade '{ $talent }' precisa ter uma lista { $activities } que não esteja vazia (tipos de atividade que devem corresponder, ou { $all_types } para todos os tipos).

journal.cli.talent.config.budget.invalid = O prompt '{ $talent }' tem um { $max_output_tokens } inválido: { $value }. Era esperado um número inteiro positivo, medido com o modelo incluído.

journal.cli.talent.config.budget.required = Falta no prompt '{ $talent }' o campo obrigatório { $max_output_tokens }. Meça a maior saída dele no modelo incluído e declare 1,5 vez esse valor, arredondado para cima até um múltiplo de 256.

journal.cli.talent.config.budget.retired = O prompt '{ $talent }' declara { $thinking_budget }, que foi descontinuado. O pensamento é definido somente em Pensamento, para o modelo do próprio titular.

journal.cli.talent.config.cwd.retired = O prompt '{ $talent }' define { $cwd }, que foi descontinuado

journal.cli.talent.config.frontmatter = falha ao interpretar o frontmatter de { $path }

journal.cli.talent.config.output.required = O prompt '{ $talent }' tem type={ $generate }, mas falta o campo obrigatório { $output }.

journal.cli.talent.config.priority = Falta no prompt programado '{ $talent }' o campo obrigatório { $priority }. Todo prompt com { $schedule } precisa declarar uma prioridade explícita.

journal.cli.talent.config.read = falha ao ler { $path }: { $error }

journal.cli.talent.config.stat = falha ao consultar os metadados de { $path }: { $error }

journal.cli.talent.config.stem = o nome do arquivo da tarefa de processamento não tem um nome-base { $encoding }: { $path }

journal.cli.talent.config.type.invalid = O prompt '{ $talent }' tem um type inválido: { $value }. Era esperado { $generate }.

journal.cli.talent.config.type.required = O prompt '{ $talent }' tem output, mas falta o campo obrigatório { $type }.

journal.cli.talent.daily.accepted.response = falta a resposta aceita

journal.cli.talent.daily.accepted.result = falta o resultado diário aceito

journal.cli.talent.daily.artifact.before = conflito: um artefato obrigatório mudou depois da preparação do prompt

journal.cli.talent.daily.artifact.changed = conflito: uma saída obrigatória mudou depois da preparação

journal.cli.talent.daily.artifact.snapshot = falta o instantâneo congelado dos artefatos obrigatórios

journal.cli.talent.daily.artifact.snapshot.invalid = instantâneo congelado de artefatos inválido: { $error }

journal.cli.talent.daily.attempt.day = falta o dia da tentativa diária

journal.cli.talent.daily.attempt.day.invalid = dia da tentativa diária inválido

journal.cli.talent.daily.attempt.mismatch = o { $key } diário não corresponde

journal.cli.talent.daily.attempt.token = falta o token da tentativa diária

journal.cli.talent.daily.commit.observer = era esperado o estado de fatos da entidade

journal.cli.talent.daily.commit.suggest = era esperado o estado de sugestões de entidades

journal.cli.talent.daily.commit.text = era esperada uma saída de texto

journal.cli.talent.daily.facet.changed = conflito: a faceta responsável mudou depois da preparação do prompt

journal.cli.talent.daily.facet.identity = falta a identidade congelada da faceta

journal.cli.talent.daily.facet.path = caminho de saída inválido da faceta

journal.cli.talent.daily.maintenance.changed = conflito: o horário diário mudou depois da preparação do prompt

journal.cli.talent.daily.maintenance.output = saída de manutenção inválida: { $error }

journal.cli.talent.daily.maintenance.primary = a saída de manutenção não tem primary

journal.cli.talent.daily.maintenance.snapshot = falta o instantâneo congelado do horário diário

journal.cli.talent.daily.observer.changed = conflito: a observação mudou depois da preparação do prompt

journal.cli.talent.daily.observer.conflict = conflito: { $error }

journal.cli.talent.daily.observer.entity.gone = conflito: a entidade da observação desapareceu

journal.cli.talent.daily.observer.validation = validação: { $error }

journal.cli.talent.daily.output.outside = a saída diária fica fora do diário

journal.cli.talent.daily.output.path = caminho da saída diária inválido

journal.cli.talent.daily.owner.alias.claimed = conflito: o alias da promoção foi reivindicado depois da preparação

journal.cli.talent.daily.owner.alias.target.detached = conflito: o destino do alias não está mais associado

journal.cli.talent.daily.owner.identity.blocked.facet = conflito: o nome da promoção está oculto nesta faceta

journal.cli.talent.daily.owner.identity.blocked.hidden = conflito: a entidade está oculta, então os nomes dela não foram alterados

journal.cli.talent.daily.owner.identity.blocked.identity = conflito: a identidade da promoção está oculta

journal.cli.talent.daily.owner.identity.changed = conflito: a identidade promovida mudou depois da preparação

journal.cli.talent.daily.owner.identity.deleted = conflito: a identidade promovida foi excluída depois da preparação

journal.cli.talent.daily.owner.identity.disappeared = conflito: a identidade da promoção desapareceu

journal.cli.talent.daily.owner.identity.map.group.lost = conflito: a promoção { $name } corresponde a { $directory }, que perdeu o grupo no mapa de identidades

journal.cli.talent.daily.owner.identity.merged = conflito: a identidade promovida foi absorvida em uma mesclagem depois da preparação

journal.cli.talent.daily.owner.identity.moved = conflito: a identidade promovida foi movida depois da preparação

journal.cli.talent.daily.owner.identity.unreadable = conflito: a promoção { $name } gera o id de entidade { $slug }, cuja identidade em { $directory } não pode ser lida

journal.cli.talent.daily.owner.merge.proposals.changed = conflito: as propostas de mesclagem mudaram depois da preparação

journal.cli.talent.daily.owner.name.matches.multiple = conflito: a promoção { $name } corresponde pelo nome a várias identidades: { $count }

journal.cli.talent.daily.owner.no.usable.entity.id = conflito: a promoção { $name } não tem um id de entidade utilizável

journal.cli.talent.daily.owner.owning.facet.changed.absent = conflito: a faceta responsável não existe mais

journal.cli.talent.daily.owner.owning.facet.changed.invalid = conflito: a faceta responsável não tem uma identidade estável válida

journal.cli.talent.daily.owner.owning.facet.changed.replaced = conflito: a faceta responsável foi substituída depois da preparação

journal.cli.talent.daily.owner.principal.grant.refused.exists = conflito: o diário já tem um titular, então esta pessoa não foi marcada

journal.cli.talent.daily.owner.principal.grant.refused.name = conflito: o nome configurado do titular não corresponde mais a esta pessoa

journal.cli.talent.daily.owner.principal.settings = não foi possível ler as configurações do diário, então esta pessoa não foi marcada como titular

journal.cli.talent.daily.owner.promoted.entity.blocked.hidden = conflito: a entidade promovida está oculta

journal.cli.talent.daily.owner.promoted.entity.blocked.name = conflito: a entidade promovida { $name } está oculta

journal.cli.talent.daily.owner.relationship.changed = conflito: a relação da promoção mudou depois da preparação

journal.cli.talent.daily.owner.relationship.occupied = conflito: a promoção { $name } precisa do diretório de relação { $relationship_dir }, que já está ocupado

journal.cli.talent.daily.packet.absent = a tentativa diária não tem um pacote congelado

journal.cli.talent.daily.packet.digest = o digest do pacote diário não corresponde

journal.cli.talent.daily.packet.scope = o escopo do pacote diário não corresponde

journal.cli.talent.daily.packet.talent = a tarefa de processamento do pacote diário não corresponde

journal.cli.talent.daily.parse.entities = entities precisa ser um array

journal.cli.talent.daily.parse.output = não foi possível interpretar a saída como JSON: { $error }

journal.cli.talent.daily.publication.plan = a publicação exige o resultado gerado que foi mantido e exatamente o plano preparado

journal.cli.talent.daily.publication.record = falta o registro da publicação

journal.cli.talent.daily.response.malformed = a resposta diária mantida está malformada

journal.cli.talent.daily.retry.scope = o escopo da nova tentativa diária mudou

journal.cli.talent.daily.review.aliases = a promoção da revisão não tem aliases

journal.cli.talent.daily.review.eligibility = falta a elegibilidade congelada da revisão

journal.cli.talent.daily.review.hints = faltam as dicas congeladas da revisão

journal.cli.talent.daily.review.inputs = faltam as entradas congeladas de admissão da revisão

journal.cli.talent.daily.review.merges = a saída da revisão não tem merges

journal.cli.talent.daily.review.name = o candidato congelado não tem nome

journal.cli.talent.daily.review.owner = falta o estado congelado do titular na revisão

journal.cli.talent.daily.review.promotion = falta o estado congelado do titular na promoção

journal.cli.talent.daily.review.promotion.changed = conflito: o estado do titular na promoção mudou depois da preparação do prompt

journal.cli.talent.daily.review.promotions = a saída da revisão não tem promotions

journal.cli.talent.daily.review.proposals = falta o estado congelado das propostas

journal.cli.talent.daily.review.proposals.changed = conflito: a proposta de mesclagem mudou depois da preparação do prompt

journal.cli.talent.daily.review.type = o candidato congelado não tem tipo

journal.cli.talent.daily.type = tipo de tarefa de processamento não aceito: { $kind }

journal.cli.talent.daily.validation.aliases = validação: o candidato promovido da revisão precisa incluir um array aliases

journal.cli.talent.daily.validation.json = validação: JSON de { $shape } inválido: { $error }

journal.cli.talent.daily.validation.maintenance.missing = validação: falta o primary de manutenção

journal.cli.talent.daily.validation.maintenance.time = validação: o primary de manutenção precisa estar no formato HH:MM

journal.cli.talent.daily.validation.merges = validação: merges da revisão precisa ser um array

journal.cli.talent.daily.validation.observer = validação: entities:entity_observer exige um array entities

journal.cli.talent.daily.validation.promotions = validação: promotions da revisão precisa ser um array

journal.cli.talent.daily.validation.suggest = validação: entities das sugestões precisa ser um array

journal.cli.talent.daily.write.contract = contrato de gravação diária não aceito para { $talent }

journal.cli.talent.error.list.choice = usage: { $syntax }{ $line_break }{ $program }: erro: argumento { $flag }: escolha inválida: '{ $value }' (escolha entre { $choices })

journal.cli.talent.error.list.unknown = usage: { $syntax }{ $line_break }{ $program }: erro: argumentos não reconhecidos: { $arguments }

journal.cli.talent.error.list.value = usage: { $syntax }{ $line_break }{ $program }: erro: argumento { $flag }: era esperado um argumento

journal.cli.talent.error.log.required = usage: { $syntax }{ $line_break }{ $program }: erro: os seguintes argumentos são obrigatórios: { $arguments }

journal.cli.talent.error.logs.count = usage: { $syntax }{ $line_break }{ $program }: erro: argumento { $count_options }: valor inteiro inválido: '{ $value }'

journal.cli.talent.error.logs.value = usage: { $syntax }{ $line_break }{ $program }: erro: argumento { $flag }: era esperado um argumento

journal.cli.talent.error.passages.required = usage: { $syntax }{ $line_break }{ $program }: erro: os seguintes argumentos são obrigatórios: { $arguments }

journal.cli.talent.error.passages.unknown = usage: { $syntax }{ $line_break }{ $program }: erro: argumentos não reconhecidos: { $arguments }

journal.cli.talent.error.passages.value = usage: { $syntax }{ $line_break }{ $program }: erro: argumento { $flag }: era esperado um argumento

journal.cli.talent.error.root.choice = usage: { $syntax }{ $line_break }{ $program }: erro: argumento { $subcommand }: escolha inválida: '{ $value }' (escolha entre { $choices })

journal.cli.talent.error.root.encoding = usage: { $syntax }{ $line_break }{ $program }: erro: os argumentos não são { $encoding } válido

journal.cli.talent.error.root.unknown = usage: { $syntax }{ $line_break }{ $program }: erro: argumentos não reconhecidos: { $arguments }

journal.cli.talent.error.show.required = usage: { $syntax }{ $line_break }{ $program }: erro: os seguintes argumentos são obrigatórios: { $arguments }

journal.cli.talent.error.show.unknown = usage: { $syntax }{ $line_break }{ $program }: erro: argumentos não reconhecidos: { $arguments }

journal.cli.talent.error.show.value = usage: { $syntax }{ $line_break }{ $program }: erro: argumento { $flag }: era esperado um argumento

journal.cli.talent.facet.malformed = dados malformados em { $path }

journal.cli.talent.facet.malformed.line = dados malformados em { $path } na linha { $line }

journal.cli.talent.facet.object = a declaração da faceta não é um objeto: { $path }

journal.cli.talent.floor.invalid.budget = { $budget } ausente ou inválido

journal.cli.talent.floor.mismatch = { $entries ->
        [one] a contagem de entradas não corresponde: foi interpretada { $entries } entrada, mas há { $sources ->
            [one] { $sources } fonte de entrada
            [many] { $sources } de fontes de entrada
           *[other] { $sources } fontes de entrada
        }
        [many] a contagem de entradas não corresponde: foram interpretadas { $entries } de entradas, mas há { $sources ->
            [one] { $sources } fonte de entrada
            [many] { $sources } de fontes de entrada
           *[other] { $sources } fontes de entrada
        }
       *[other] a contagem de entradas não corresponde: foram interpretadas { $entries } entradas, mas há { $sources ->
            [one] { $sources } fonte de entrada
            [many] { $sources } de fontes de entrada
           *[other] { $sources } fontes de entrada
        }
    }

journal.cli.talent.help.list = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $syntax_continuation_5 }{ $line_break }                        Filtrar por tipo de programação{ $line_break }{ $syntax_continuation_7 }{ $line_break }                        Filtrar por procedência{ $line_break }{ $indent_2 }{ $disabled_option }{ $gap_12 }Incluir prompts desativados{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }Saída como { $jsonl }

journal.cli.talent.help.log = usage: { $syntax }{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }  { $id }ID do agente{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }exibir esta mensagem de ajuda e sair{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }Saída { $jsonl } bruta{ $line_break }{ $indent_2 }{ $full_option }{ $gap_6 }Expandir os detalhes dos eventos

journal.cli.talent.help.logs = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }  { $agent }Filtrar por um agente específico{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $syntax_continuation_9 }{ $line_break }                        Número de execuções a exibir (padrão: 20){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }Exibir somente as execuções deste dia{ $line_break }{ $indent_2 }{ $daily_option }{ $gap_15 }Exibir somente as execuções da programação diária{ $line_break }{ $indent_2 }{ $errors_option }{ $gap_14 }Exibir somente as execuções com erro{ $line_break }{ $indent_2 }{ $summary_option }{ $gap_13 }Exibir um resumo agrupado

journal.cli.talent.help.passages = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }                           name{ $line_break }{ $line_break }Copiar trechos exatos da fonte que uma tarefa de processamento de atividade lê.{ $line_break }Uma unidade curta da fonte é mantida inteira, sem chamar o modelo; uma mais longa{ $line_break }exige uma resposta do modelo para escolher o que copiar. Nenhum trecho é gravado no{ $line_break }diário; o consumo dessa resposta é registrado como qualquer outro.{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }  { $name }Nome da tarefa de processamento de atividade, como work ou conversation{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }Emitir o documento de trechos como { $json }{ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }Dia da atividade{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }Faceta da atividade{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }ID da atividade

journal.cli.talent.help.root = usage: { $syntax }{ $line_break }{ $line_break }Examinar as configurações de prompt das tarefas de processamento{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $list }Listar os prompts agrupados por programação{ $line_break }    { $show }Exibir os detalhes de um prompt específico{ $line_break }    { $passages }Copiar trechos da fonte de uma atividade{ $line_break }    { $logs }Exibir o registro das execuções recentes{ $line_break }    { $log }Exibir os eventos de uma execução de agente{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }Ativar saída detalhada{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }Ativar registros de depuração

journal.cli.talent.help.show = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                           name{ $line_break }{ $line_break }argumentos posicionais:{ $line_break }  { $name }Nome do prompt{ $line_break }{ $line_break }opções:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }exibir esta mensagem de ajuda e sair{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }Saída como { $jsonl }{ $line_break }{ $indent_2 }{ $prompt_option }{ $gap_14 }Exibir o contexto completo do prompt (modo de simulação){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }Dia usado no contexto do prompt{ $line_break }{ $indent_2 }{ $segment_option }{ $gap_2 }Segmento, para prompts programados por segmento{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }Faceta, para prompts de várias facetas{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }ID da atividade, para prompts programados por atividade{ $line_break }{ $indent_2 }{ $query_option }{ $gap_10 }Consulta de exemplo para agentes de ferramentas{ $line_break }{ $indent_2 }{ $full_option }{ $gap_16 }Exibir o conteúdo completo, sem truncar

journal.cli.talent.hook.briefing.date.overflow = estouro na data do resumo da manhã

journal.cli.talent.hook.briefing.failed = o pre-hook do resumo da manhã falhou: { $error }

journal.cli.talent.hook.budget = a solicitação preparada não cabe no limite de entrada do piso

journal.cli.talent.hook.daily.lookback = período retroativo da programação diária fora de { $range }

journal.cli.talent.hook.day.invalid = dia inválido ou que não pode ser interpretado: '{ $day }'

journal.cli.talent.hook.day.missing = falta o dia

journal.cli.talent.hook.document.stream = não é um segmento de importação de documento

journal.cli.talent.hook.entity.minimum = o pacote da entidade { $entity } tem pelo menos { $count } caracteres; o máximo é { $maximum }

journal.cli.talent.hook.entity.name = falta o nome da entidade

journal.cli.talent.hook.entity.size = o pacote da entidade { $entity } tem { $count } caracteres; o máximo é { $maximum }

journal.cli.talent.hook.facet.missing = falta a faceta

journal.cli.talent.hook.facet.read = não foi possível ler a faceta { $facet }: { $error }

journal.cli.talent.hook.facets.list = não foi possível listar as facetas: { $error }

journal.cli.talent.hook.facts.size = o contexto de fatos da entidade tem { $count } caracteres; o máximo é { $maximum }

journal.cli.talent.hook.failure = hook { $phase } '{ $stage }' da tarefa de processamento '{ $talent }': { $detail }

journal.cli.talent.hook.identities.read = não foi possível ler as identidades de entidades: { $error }

journal.cli.talent.hook.identity.object = a identidade da entidade não é um objeto: { $path }

journal.cli.talent.hook.lookup.control = componente de caminho inválido '{ $candidate }': o nome contém um caractere de controle

journal.cli.talent.hook.lookup.dotcomponent = componente de caminho inválido '{ $candidate }': { $dot } e { $parent } não são nomes válidos

journal.cli.talent.hook.lookup.empty = componente de caminho inválido '{ $candidate }': o nome está vazio

journal.cli.talent.hook.lookup.kind = { $path } não é um diretório ({ $kind })

journal.cli.talent.hook.lookup.layout = o layout direto exige o fluxo "{ $default_stream }", mas veio { $stream }

journal.cli.talent.hook.lookup.rootorprefix = componente de caminho inválido '{ $candidate }': o nome precisa ser um único componente relativo

journal.cli.talent.hook.lookup.separator = componente de caminho inválido '{ $candidate }': o nome contém um separador de caminho

journal.cli.talent.hook.possible.no.prompt = a tarefa de processamento não tem prompt

journal.cli.talent.hook.resolution.absent = a ambiguidade resolvida { $ambiguity } cita a entidade { $entity }, que não está nesta chamada de resolução

journal.cli.talent.hook.resolution.hidden = a ambiguidade resolvida { $ambiguity } cita a entidade oculta { $entity }

journal.cli.talent.hook.review.changed = as entradas da revisão mudaram durante a preparação

journal.cli.talent.hook.stream.layout = o layout direto exige o fluxo "{ $default_stream }", mas veio "{ $stream }"

journal.cli.talent.hook.suggest.size = o contexto de sugestões de entidades tem { $count } caracteres; o máximo é { $maximum }

journal.cli.talent.hook.suggestions.array = falta o array { $entities } no JSON de sugestões

journal.cli.talent.hook.suggestions.json = JSON de sugestões inválido em { $path }: { $error }

journal.cli.talent.hook.suggestions.missing = falta o artefato de sugestões: { $path }

journal.cli.talent.hook.sunday = o dia da solicitação, { $day }, não é um domingo

journal.cli.talent.hook.transcript.bytes = os bytes da transcrição não são UTF-8 válido

journal.cli.talent.hook.transcript.read = não foi possível ler a transcrição { $file }: { $error }

journal.cli.talent.hook.transcript.utf8 = a transcrição { $file } não está em UTF-8: { $error }

journal.cli.talent.hook.week.incomplete = a semana que termina em { $end } ainda não se completou antes de hoje, { $today }

journal.cli.talent.last.age = há { $age }

journal.cli.talent.last.age.duration = há { $age } ({ $duration })

journal.cli.talent.list.empty = Nenhum prompt encontrado com esses filtros.

journal.cli.talent.list.group.activity = atividade:

journal.cli.talent.list.group.cadence = ciclo:

journal.cli.talent.list.group.daily = por dia:

journal.cli.talent.list.group.segment = segmento:

journal.cli.talent.list.group.unscheduled = sem programação:

journal.cli.talent.list.group.weekly = por semana:

journal.cli.talent.list.header.last = ÚLTIMA EXECUÇÃO

journal.cli.talent.list.header.name = NOME

journal.cli.talent.list.header.tags = ETIQUETAS

journal.cli.talent.list.header.title = TÍTULO

journal.cli.talent.list.tag.disabled = desligado

journal.cli.talent.list.tag.fail = FALHA

journal.cli.talent.list.visible = { $count ->
        [one] { $count } prompt (desativados ocultos: { $hidden }; use { $disabled_flag })
        [many] { $count } de prompts (desativados ocultos: { $hidden }; use { $disabled_flag })
       *[other] { $count } prompts (desativados ocultos: { $hidden }; use { $disabled_flag })
    }

journal.cli.talent.log.event.thinking = pensamento

journal.cli.talent.log.event.tool = ferramenta

journal.cli.talent.log.event.updated = atualizado

journal.cli.talent.log.missing = Execução de tarefa de processamento não encontrada: { $run }

journal.cli.talent.log.tokens = { $result } [{ $input } entrada/{ $output } saída]

journal.cli.talent.logs.date = { $month } { $day_time }

journal.cli.talent.logs.day.invalid = Formato de { $day_flag } inválido: { $day }. Era esperado { $day_format }.

journal.cli.talent.logs.total = total

journal.cli.talent.outcome.facet.write = FacetEntityWriteError: { $error }

journal.cli.talent.outcome.object = o resultado não é um objeto JSON

journal.cli.talent.outcome.observation.write = ObservationWriteError: { $error }

journal.cli.talent.outcome.observer.entities = entities não é uma lista

journal.cli.talent.outcome.observer.parse = não foi possível interpretar o resultado como JSON

journal.cli.talent.outcome.review.arrays = o resultado não tem os arrays esperados

journal.cli.talent.outcome.review.candidate = EntityReviewCandidateError: { $error }

journal.cli.talent.outcome.review.parse = JSON inválido

journal.cli.talent.passages.generate = os trechos da fonte não chegaram ao generate: { $error }

journal.cli.talent.passages.generate.missing = os trechos da fonte não chegaram ao generate: falta o executável vizinho { $path }

journal.cli.talent.passages.generate.parent = os trechos da fonte não chegaram ao generate: o executável atual não tem diretório pai

journal.cli.talent.passages.incomplete = algumas unidades da fonte não têm trechos; veja o resultado de cada unidade

journal.cli.talent.passages.unavailable = trechos da fonte indisponíveis: { $detail }

journal.cli.talent.passages.unit.failed = # unidade { $index } · { $kind } · sem trechos: { $reason }

journal.cli.talent.passages.unit.failed.time = # unidade { $index } · { $kind } · { $time } · sem trechos: { $reason }

journal.cli.talent.passages.unit.not.attempted = # unidade { $index } · { $kind } · sem tentativa

journal.cli.talent.passages.unit.not.attempted.time = # unidade { $index } · { $kind } · { $time } · sem tentativa

journal.cli.talent.passages.unit.passages = { $count ->
        [one] # unidade { $index } · { $kind } · { $count } trecho
        [many] # unidade { $index } · { $kind } · { $count } de trechos
       *[other] # unidade { $index } · { $kind } · { $count } trechos
    }

journal.cli.talent.passages.unit.passages.time = { $count ->
        [one] # unidade { $index } · { $kind } · { $time } · { $count } trecho
        [many] # unidade { $index } · { $kind } · { $time } · { $count } de trechos
       *[other] # unidade { $index } · { $kind } · { $time } · { $count } trechos
    }

journal.cli.talent.passages.verbatim = Literal da fonte:

journal.cli.talent.path.absolute = o caminho do diário precisa ser relativo

journal.cli.talent.path.backslash = o caminho do diário precisa usar barras normais (/)

journal.cli.talent.path.component = o caminho do diário contém um componente inválido

journal.cli.talent.path.day = o dia precisa estar no formato { $day_format }

journal.cli.talent.path.empty = o caminho do diário não pode estar vazio

journal.cli.talent.path.escape = { $relative } sai da raiz do diário (resolvido como { $path })

journal.cli.talent.path.unreadable = não é possível ler o caminho do diário

journal.cli.talent.prepare.configuration.name.declares.an.invalid.mobile.local.timeout = a configuração '{ $name }' declara um { $timeout } inválido

journal.cli.talent.prepare.invalid.config.must.have.type.day.or.prompt = Configuração inválida: precisa ter { $type }, { $day } ou { $prompt }

journal.cli.talent.prepare.invalid.config.segment.or.span.requires.day = Configuração inválida: { $segment } ou { $span } exige { $day }

journal.cli.talent.prepare.invalid.talent.type.kind = tipo de tarefa de processamento inválido: '{ $kind }'

journal.cli.talent.prepare.memory.incomplete = o contexto da memória privada está incompleto

journal.cli.talent.prepare.request.field.field.is.retired = o campo '{ $field }' da solicitação foi descontinuado

journal.cli.talent.prepare.request.overrides.field.for.talent.name.are.not.allowed = A solicitação não pode substituir '{ $field }' na tarefa de processamento '{ $name }' ({ $declared } != { $requested })

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed = a solicitação não pode substituir '{ $field }'; o provedor e o modelo de pensamento são configurados somente em Pensamento

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed.budget = a solicitação não pode substituir '{ $field }'; os limites de uma tarefa de processamento são dela

journal.cli.talent.prepare.segment.missing = { $count ->
        [one] Diretório de segmento não encontrado: { $segments }
        [many] Diretórios de segmentos não encontrados: { $segments }
       *[other] Diretórios de segmentos não encontrados: { $segments }
    }

journal.cli.talent.prepare.talent.name.declares.field.in.frontmatter = a tarefa de processamento '{ $name }' declara '{ $field }' no frontmatter; o provedor e o modelo de pensamento são configurados somente em Pensamento

journal.cli.talent.prepare.talent.name.declares.outbound.approval.in.frontmatter = a tarefa de processamento '{ $name }' declara { $outbound_approval } no frontmatter; este campo só vale na configuração de inicialização e não pode vir da definição de uma tarefa de processamento

journal.cli.talent.prepare.talent.name.not.found = tarefa de processamento '{ $name }' não encontrada

journal.cli.talent.prepare.talent.request.missing.name = falta o nome na solicitação da tarefa de processamento

journal.cli.talent.preview.all.lines = (use { $full_flag } para ver o total de linhas: { $count })

journal.cli.talent.preview.banner = Prévia do que esta tarefa de processamento enviaria. A montagem é a mesma de uma execução real; o modelo não é chamado.

journal.cli.talent.preview.effective = Prompt em vigor para: { $talent }

journal.cli.talent.preview.empty = (vazio)

journal.cli.talent.preview.instruction = INSTRUÇÃO

journal.cli.talent.preview.no.day = Nenhum dia foi informado, então esta prévia não tem os segmentos de nenhum dia. Informe { $day_flag } { $day_format } para incluí-los.

journal.cli.talent.preview.omitted = { $count ->
        [one] ... ({ $count } linha omitida)
        [many] ... ({ $count } de linhas omitidas)
       *[other] ... ({ $count } linhas omitidas)
    }

journal.cli.talent.preview.omitted.legacy = ... (linhas omitidas: { $count })

journal.cli.talent.preview.prestep = A prévia do prompt não consegue montar esta tarefa de processamento: uma etapa prévia obrigatória não está disponível.

journal.cli.talent.preview.recovery.choose.a.completed.owner.activity.not.an.anticipated.or.cogi = Escolha uma atividade concluída do titular, não um registro previsto nem um registro cogitate.

journal.cli.talent.preview.recovery.choose.a.talent.configured.for.this.activity.kind = Escolha uma tarefa de processamento configurada para este tipo de atividade.

journal.cli.talent.preview.recovery.choose.a.talent.that.loads.its.activity.s.sources = Escolha uma tarefa de processamento que carregue as fontes da atividade dela.

journal.cli.talent.preview.recovery.choose.a.talent.that.reads.its.activity.source.without.a.pre = Escolha uma tarefa de processamento que leia a fonte da atividade sem uma etapa prévia.

journal.cli.talent.preview.recovery.choose.a.talent.whose.required.pre.step.is.available.in.the = Escolha uma tarefa de processamento cuja etapa prévia obrigatória esteja disponível no ambiente de execução nativo.

journal.cli.talent.preview.recovery.choose.a.talent.whose.schedule.is.activity = Escolha uma tarefa de processamento cuja programação seja { $schedule }

journal.cli.talent.preview.recovery.choose.an.activity.id.stored.in.the.requested.day.and.facet = Escolha um ID de atividade armazenado no dia e na faceta pedidos.

journal.cli.talent.preview.recovery.choose.an.activity.with.at.least.one.recorded.segment = Escolha uma atividade com pelo menos um segmento.

journal.cli.talent.preview.recovery.choose.either.activity.or.segment.not.both = Escolha { $activity_flag } ou { $segment_flag }, não os dois.

journal.cli.talent.preview.recovery.correct.the.activity.preview.input.then.retry.detail = Corrija a entrada da prévia da atividade e tente novamente: { $detail }

journal.cli.talent.preview.recovery.correct.the.talent.configuration.detail = Corrija a configuração da tarefa de processamento: { $detail }

journal.cli.talent.preview.recovery.make.the.selected.activity.and.talent.eligible.then.retry = Torne elegíveis a atividade e a tarefa de processamento selecionadas e tente novamente.

journal.cli.talent.preview.recovery.make.the.selected.talent.eligible.then.retry = Torne elegível a tarefa de processamento selecionada e tente novamente.

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.facet.name.and.activity.id = Informe { $day_flag } { $yyyymmdd }, { $facet_flag } { $name } e { $activity_flag } ID.

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.with.activity = Informe { $day_flag } { $yyyymmdd } junto com { $activity_flag }.

journal.cli.talent.preview.recovery.pass.facet.name.with.activity = Informe { $facet_flag } { $name } junto com { $activity_flag }.

journal.cli.talent.preview.recovery.remove.duplicate.records.with.this.id.in.the.requested.day.a = Remova os registros duplicados com este ID no dia e na faceta pedidos.

journal.cli.talent.preview.recovery.repair.the.activity.span.so.every.segment.is.a.non.empty.str = Repare o intervalo da atividade para que todo segmento seja uma string não vazia.

journal.cli.talent.preview.recovery.restore.a.readable.activity.record.file.then.retry.detail = Restaure um arquivo de registro de atividade legível e tente novamente: { $detail }

journal.cli.talent.preview.recovery.restore.a.readable.segment.directory.then.retry.detail = Restaure um diretório de segmento legível e tente novamente: { $detail }

journal.cli.talent.preview.recovery.restore.readable.segment.directories.then.retry.detail = Restaure diretórios de segmentos legíveis e tente novamente: { $detail }

journal.cli.talent.preview.recovery.restore.the.selected.activity.segment.then.retry = Restaure o segmento da atividade selecionada e tente novamente.

journal.cli.talent.preview.skipped = Esta tarefa de processamento não seria executada: { $reason }

journal.cli.talent.show.body = corpo:

journal.cli.talent.show.body.lines = { $count ->
        [one] { $count } linha
        [many] { $count } de linhas
       *[other] { $count } linhas
    }

journal.cli.talent.show.hook = O prompt '{ $talent }' é um prompt de hook e não pode ser executado diretamente.

journal.cli.talent.show.missing = Prompt não encontrado: { $talent }

journal.cli.talent.show.missing.path = Prompt não encontrado: { $talent }{ $line_break }  procurado em: { $path }

journal.cli.talent.show.variables = variáveis:

journal.cli.talent.startup.executable = talent falhou: não foi possível examinar o executável atual: { $error }

journal.cli.talent.startup.package = talent falhou: não foi possível localizar o pacote { $package } instalado

journal.cli.talent.work.duration = duração inválida da fonte Work: { $error }

journal.cli.talent.work.duration.range = a duração da fonte Work está fora do intervalo aceito

journal.cli.talent.work.interval = intervalo inválido da fonte Work: { $error }

journal.cli.talent.work.interval.range = o intervalo da fonte Work está fora da faixa aceita

journal.cli.talent.work.key = segmento inválido da fonte Work: { $segment }

journal.cli.talent.work.read = não é possível ler os resultados dos segmentos de Work: { $error }

journal.cli.talent.work.unavailable = o segmento da fonte Work está indisponível: { $day }/{ $segment }
